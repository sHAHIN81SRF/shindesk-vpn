use axum::{
    body::Bytes,
    extract::{Path, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use qrcode::{render::svg, QrCode};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tao::{event_loop::EventLoopProxy, window::Theme};
use url::Url;

use crate::engine::*;
use crate::AppEvent;

const UI_HTML: &str = include_str!("ui/index.html");
const UI_CSS: &str = include_str!("ui/styles.css");
const UI_JS: &str = include_str!("ui/app.js");
const TRAY_HTML: &str = include_str!("ui/tray.html");

const FONT_400: &[u8] = include_bytes!("ui/fonts/vazirmatn-400.ttf");
const FONT_500: &[u8] = include_bytes!("ui/fonts/vazirmatn-500.ttf");
const FONT_600: &[u8] = include_bytes!("ui/fonts/vazirmatn-600.ttf");
const FONT_700: &[u8] = include_bytes!("ui/fonts/vazirmatn-700.ttf");

#[derive(Clone)]
pub struct ServerState {
    pub app: AppState,
    pub event_tx: EventLoopProxy<AppEvent>,
    pub api_token: Arc<String>,
}

pub fn theme_from_str(name: &str) -> Theme {
    if name == "light" {
        Theme::Light
    } else {
        Theme::Dark
    }
}

pub(crate) fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn settings_require_reconnect(old: &AppSettings, new: &AppSettings) -> bool {
    old.connection_mode != new.connection_mode
        || old.routing_mode != new.routing_mode
        || old.bypass_iran != new.bypass_iran
        || old.block_ads != new.block_ads
        || old.block_quic != new.block_quic
        || old.allow_lan != new.allow_lan
        || old.enable_ipv6 != new.enable_ipv6
        || old.sniffing_enabled != new.sniffing_enabled
        || old.domain_strategy != new.domain_strategy
        || old.mux_enabled != new.mux_enabled
        || old.mux_concurrency != new.mux_concurrency
        || old.fragment_enabled != new.fragment_enabled
        || old.fragment_length != new.fragment_length
        || old.fragment_interval != new.fragment_interval
        || old.remote_dns != new.remote_dns
        || old.direct_dns != new.direct_dns
        || old.tun_mtu != new.tun_mtu
        || old.socks_port != new.socks_port
        || old.http_port != new.http_port
        || old.chain_server_id != new.chain_server_id
        || old.default_fingerprint != new.default_fingerprint
        || old.allow_insecure_global != new.allow_insecure_global
        || old.custom_direct_domains != new.custom_direct_domains
        || old.custom_proxy_domains != new.custom_proxy_domains
}

fn status_payload(state: &AppState, data: &AppData, vpn: &VpnStatus) -> Value {
    let core_ok = state.core_path.exists();
    let wt_ok = resolve_wintun_path().is_some();
    let t2s_ok = resolve_tun_path().is_some();
    let t2p_ok = resolve_tun2proxy_path().is_some();
    json!({
        "app_version": APP_VERSION,
        "subscriptions": data.subscriptions,
        "servers": data.servers,
        "settings": data.settings,
        "usage_history": data.usage_history,
        "vpn": vpn,
        "capabilities": {
            "core_found": core_ok,
            "xray_tun_ready": core_ok && wt_ok,
            "tun2socks_ready": core_ok && wt_ok && t2s_ok,
            "tun2proxy_ready": core_ok && wt_ok && t2p_ok,
            "is_admin": state.is_admin,
            "concurrency": data.settings.test_concurrency
        }
    })
}

pub(crate) fn prune_dangling_last_server(data: &mut AppData) {
    if let Some(lid) = data.settings.last_server_id.as_deref() {
        if !data.servers.iter().any(|s| s.id == lid) {
            data.settings.last_server_id = None;
        }
    }
    data.settings
        .recent_server_ids
        .retain(|rid| data.servers.iter().any(|s| &s.id == rid));
}

async fn sync_after_sub_update(
    state: &AppState,
    data: &mut AppData,
    sub_id: &str,
    remaps: &HashMap<String, String>,
) {
    if let Some(lid) = data.settings.last_server_id.clone() {
        if let Some(new_id) = remaps.get(&lid) {
            data.settings.last_server_id = Some(new_id.clone());
        }
    }
    for rid in data.settings.recent_server_ids.iter_mut() {
        if let Some(new_id) = remaps.get(rid) {
            *rid = new_id.clone();
        }
    }
    let mut mgr = state.vpn.lock().await;
    if let Some(active_id) = mgr.status.server_id.clone() {
        let current_id = if let Some(new_id) = remaps.get(&active_id) {
            mgr.status.server_id = Some(new_id.clone());
            new_id.clone()
        } else {
            active_id
        };
        if let Some(srv) = data.servers.iter().find(|s| s.id == current_id) {
            if srv.source_id.as_deref() == Some(sub_id) {
                mgr.status.server_name = Some(srv.name.clone());
                mgr.status.ping_ms = None;
                mgr.status.country = None;
            }
        }
    }
}

async fn auth_middleware(State(state): State<ServerState>, req: Request, next: Next) -> Response {
    if let Some(origin) = req.headers().get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
        let ok = origin == "http://shindesk.localhost"
            || origin == "https://shindesk.localhost"
            || origin == "shindesk://localhost"
            || origin == "null";
        if !ok {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "ok": false, "error": "Unauthorized request (invalid Origin)." })),
            )
                .into_response();
        }
    }

    let provided = req
        .headers()
        .get("x-pd-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if !constant_time_eq(provided.as_bytes(), state.api_token.as_bytes()) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "ok": false, "error": "Unauthorized request (invalid token)." })),
        )
            .into_response();
    }

    next.run(req).await
}

async fn index(State(state): State<ServerState>) -> impl IntoResponse {
    let token_script = format!(
        "<script>window.__PD_TOKEN__ = {};</script></head>",
        serde_json::to_string(state.api_token.as_str()).unwrap_or_else(|_| "\"\"".to_string())
    );
    let html = UI_HTML
        .replacen("/*__STYLES__*/", UI_CSS, 1)
        .replacen("/*__APP_JS__*/", UI_JS, 1)
        .replacen("</head>", &token_script, 1);
    (
        [(header::CACHE_CONTROL, "no-store, no-cache, must-revalidate")],
        Html(html),
    )
}

async fn tray_page(State(state): State<ServerState>) -> impl IntoResponse {
    let token_script = format!(
        "<script>window.__PD_TOKEN__ = {};</script></head>",
        serde_json::to_string(state.api_token.as_str()).unwrap_or_else(|_| "\"\"".to_string())
    );
    let html = TRAY_HTML.replacen("</head>", &token_script, 1);
    (
        [(header::CACHE_CONTROL, "no-store, no-cache, must-revalidate")],
        Html(html),
    )
}

fn font_response(bytes: &'static [u8]) -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "font/ttf"),
            (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        ],
        bytes,
    )
}

async fn font_400() -> impl IntoResponse {
    font_response(FONT_400)
}
async fn font_500() -> impl IntoResponse {
    font_response(FONT_500)
}
async fn font_600() -> impl IntoResponse {
    font_response(FONT_600)
}
async fn font_700() -> impl IntoResponse {
    font_response(FONT_700)
}

async fn api_state(State(state): State<ServerState>) -> Json<Value> {
    let vpn_status = check_alive_and_recover(&state.app).await;
    let data = state.app.store.lock().await.clone();
    Json(status_payload(&state.app, &data, &vpn_status))
}

async fn api_traffic(State(state): State<ServerState>) -> Json<Value> {
    let vpn_status = check_alive_and_recover(&state.app).await;
    let (rx_bps, tx_bps, rx_total, tx_total) = state
        .app
        .traffic
        .snapshot(vpn_status.connected && vpn_status.tunnel_active);

    Json(json!({
        "rx_bps": if vpn_status.connected { rx_bps } else { 0 },
        "tx_bps": if vpn_status.connected { tx_bps } else { 0 },
        "rx_total": rx_total,
        "tx_total": tx_total,
        "vpn": vpn_status,
        "sub_rev": state.app.sub_rev.load(Ordering::Relaxed)
    }))
}

#[derive(Deserialize)]
struct ThemeReq {
    theme: String,
}

async fn api_set_theme(
    State(state): State<ServerState>,
    Json(req): Json<ThemeReq>,
) -> Json<Value> {
    let clean = if req.theme == "light" {
        "light".to_string()
    } else {
        "dark".to_string()
    };
    {
        let mut data = state.app.store.lock().await;
        data.settings.theme = clean.clone();
        save_data(&state.app.data_path, &data).await;
    }
    let _ = state
        .event_tx
        .send_event(AppEvent::SetTheme(theme_from_str(&clean)));
    Json(json!({ "ok": true, "theme": clean }))
}

fn validate_tun_mode_prereqs(state: &AppState, mode: &str) -> Result<(), (bool, String)> {
    if mode == "system_proxy" {
        return Ok(());
    }
    if !state.is_admin {
        return Err((
            true,
            "Administrator privileges are required for TUN mode.".to_string(),
        ));
    }
    if !state.core_path.exists() {
        return Err((false, "pd-core.exe is missing from the core folder.".to_string()));
    }
    if resolve_wintun_path().is_none() {
        return Err((false, "wintun.dll is missing from the core folder.".to_string()));
    }
    if mode == "tun2socks" && resolve_tun_path().is_none() {
        return Err((
            false,
            "pd-tun2socks.exe is missing from the core folder.".to_string(),
        ));
    }
    if mode == "tun2proxy" && resolve_tun2proxy_path().is_none() {
        return Err((
            false,
            "pd-tun2proxy.exe is missing from the core folder.".to_string(),
        ));
    }
    Ok(())
}

async fn api_update_settings(
    State(state): State<ServerState>,
    Json(mut incoming): Json<AppSettings>,
) -> Json<Value> {
    incoming.sanitize();
    let mut err_msg: Option<String> = None;

    let (old_settings, active_server) = {
        let mut data = state.app.store.lock().await;
        let old = data.settings.clone();
        if incoming.last_server_id.is_none() {
            incoming.last_server_id = old.last_server_id.clone();
        }
        if incoming.recent_server_ids.is_empty() && !old.recent_server_ids.is_empty() {
            incoming.recent_server_ids = old.recent_server_ids.clone();
        }
        if let Err((_, msg)) = validate_tun_mode_prereqs(&state.app, &incoming.connection_mode) {
            incoming.connection_mode = old.connection_mode.clone();
            err_msg = Some(msg);
        }
        data.settings = incoming.clone();
        save_data(&state.app.data_path, &data).await;

        let active_id = { state.app.vpn.lock().await.status.server_id.clone() };
        let srv = active_id.and_then(|aid| data.servers.iter().find(|s| s.id == aid).cloned());
        (old, srv)
    };

    let _ = state
        .event_tx
        .send_event(AppEvent::SetTheme(theme_from_str(&incoming.theme)));

    let mut reconnected = false;
    if old_settings.auto_start != incoming.auto_start {
        let want_auto = incoming.auto_start;
        if let Err(e) = tokio::task::spawn_blocking(move || apply_auto_start_sync(want_auto))
            .await
            .unwrap_or_else(|e| Err(format!("Failed to configure auto-start: {e}")))
        {
            incoming.auto_start = old_settings.auto_start;
            let mut data = state.app.store.lock().await;
            data.settings.auto_start = old_settings.auto_start;
            save_data(&state.app.data_path, &data).await;
            err_msg = Some(e);
        }
    }

    let vpn_status = if let Some(srv) = active_server {
        if settings_require_reconnect(&old_settings, &incoming) {
            match connect_vpn_inner(&state.app, &srv, Some(&incoming.connection_mode)).await {
                Ok(st) => {
                    reconnected = true;
                    st
                }
                Err(e) => {
                    err_msg = Some(e);
                    state.app.vpn.lock().await.status.clone()
                }
            }
        } else {
            state.app.vpn.lock().await.status.clone()
        }
    } else {
        let mut mgr = state.app.vpn.lock().await;
        mgr.status.mode = incoming.connection_mode.clone();
        mgr.status.socks_port = incoming.socks_port;
        mgr.status.http_port = incoming.http_port;
        mgr.status.clone()
    };

    Json(json!({
        "ok": err_msg.is_none(),
        "error": err_msg,
        "reconnected": reconnected,
        "settings": incoming,
        "vpn": vpn_status
    }))
}

#[derive(Deserialize)]
struct ModeReq {
    mode: String,
}

async fn api_set_mode(
    State(state): State<ServerState>,
    Json(req): Json<ModeReq>,
) -> Json<Value> {
    let target_mode = match req.mode.as_str() {
        "xray_tun" => "xray_tun".to_string(),
        "tun2socks" | "tunnel" | "singbox_tun" => "tun2socks".to_string(),
        "tun2proxy" => "tun2proxy".to_string(),
        _ => "system_proxy".to_string(),
    };

    if let Err((needs_admin, msg)) = validate_tun_mode_prereqs(&state.app, &target_mode) {
        return Json(json!({
            "ok": false,
            "needs_admin": needs_admin,
            "needs_driver": !needs_admin,
            "error": msg
        }));
    }

    let (active_server, settings) = {
        let mut data = state.app.store.lock().await;
        data.settings.connection_mode = target_mode.clone();
        save_data(&state.app.data_path, &data).await;
        let active_id = { state.app.vpn.lock().await.status.server_id.clone() };
        let srv = active_id.and_then(|aid| data.servers.iter().find(|s| s.id == aid).cloned());
        (srv, data.settings.clone())
    };

    if let Some(srv) = active_server {
        match connect_vpn_inner(&state.app, &srv, Some(&target_mode)).await {
            Ok(st) => {
                let _ = state.event_tx.send_event(AppEvent::VpnChanged(true));
                Json(json!({
                    "ok": true,
                    "reconnected": true,
                    "settings": settings,
                    "vpn": st
                }))
            }
            Err(e) => {
                let fallback = disconnect_vpn_inner(&state.app).await;
                let _ = state.event_tx.send_event(AppEvent::VpnChanged(false));
                Json(json!({
                    "ok": false,
                    "error": e,
                    "settings": settings,
                    "vpn": fallback
                }))
            }
        }
    } else {
        let mut mgr = state.app.vpn.lock().await;
        mgr.status.mode = target_mode;
        let st = mgr.status.clone();
        Json(json!({
            "ok": true,
            "reconnected": false,
            "settings": settings,
            "vpn": st
        }))
    }
}

async fn api_elevate(State(state): State<ServerState>) -> Json<Value> {
    if state.app.is_admin {
        return Json(json!({ "ok": true, "already_admin": true }));
    }
    let res = tokio::task::spawn_blocking(relaunch_as_admin)
        .await
        .unwrap_or_else(|e| Err(format!("Failed to request administrator privileges: {e}")));

    match res {
        Ok(_) => {
            let _ = disconnect_vpn_inner(&state.app).await;
            let tx = state.event_tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                let _ = tx.send_event(AppEvent::Quit);
            });
            Json(json!({ "ok": true }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct ManualAddReq {
    text: String,
}

async fn add_uris_to_manual(state: &AppState, uris: Vec<String>) -> (usize, usize, usize, Vec<ServerItem>) {
    let mut added = 0usize;
    let mut duplicate = 0usize;
    let mut invalid = 0usize;

    let mut data = state.store.lock().await;
    let mut seen: HashMap<String, bool> = data
        .servers
        .iter()
        .filter(|s| s.source_id.is_none())
        .map(|s| (s.uri.clone(), true))
        .collect();

    for uri in uris {
        if seen.contains_key(&uri) {
            duplicate += 1;
            continue;
        }
        if let Some((proto, remark, _)) = parse_uri(&uri) {
            let id = fnv1a_hex(&format!("manual|{uri}"));
            data.servers.push(ServerItem {
                id,
                uri: uri.clone(),
                name: remark,
                protocol: proto.to_string(),
                source_id: None,
                ping_ms: None,
                country: None,
                gemini: String::new(),
                favorite: false,
                tested_at: None,
                note: String::new(),
            });
            seen.insert(uri, true);
            added += 1;
        } else {
            invalid += 1;
        }
    }
    if added > 0 {
        save_data(&state.data_path, &data).await;
    }
    (added, duplicate, invalid, data.servers.clone())
}

async fn api_add_manual(
    State(state): State<ServerState>,
    Json(req): Json<ManualAddReq>,
) -> Json<Value> {
    let uris = extract_uris_from_payload(&req.text);
    let (added, duplicate, invalid, servers) = add_uris_to_manual(&state.app, uris).await;
    Json(json!({
        "ok": true,
        "servers": servers,
        "added": added,
        "duplicate": duplicate,
        "invalid": invalid
    }))
}

async fn api_scan_qr(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    if body.len() > 8 * 1024 * 1024 {
        return Json(json!({ "ok": false, "error": "Image must be under 8 MB." }));
    }
    let decoded_texts = tokio::task::spawn_blocking(move || -> Result<Vec<String>, String> {
        let img = image::load_from_memory(&body)
            .map_err(|_| "Unsupported image format (use PNG or JPG).".to_string())?;
        let luma = img.to_luma8();
        let mut prep = rqrr::PreparedImage::prepare(luma);
        let grids = prep.detect_grids();
        if grids.is_empty() {
            return Err("No QR code detected in image.".to_string());
        }
        let mut out = Vec::new();
        for g in grids {
            if let Ok((_, content)) = g.decode() {
                out.push(content);
            }
        }
        if out.is_empty() {
            return Err("QR code could not be decoded.".to_string());
        }
        Ok(out)
    })
    .await
    .map_err(|e| format!("QR scan failed: {e}"));

    let texts = match decoded_texts {
        Ok(Ok(t)) => t,
        Ok(Err(e)) | Err(e) => return Json(json!({ "ok": false, "error": e })),
    };

    let uris = extract_uris_from_payload(&texts.join("\n"));
    if uris.is_empty() {
        return Json(json!({ "ok": false, "error": "QR code does not contain a supported VPN link." }));
    }
    let (added, duplicate, _, _) = add_uris_to_manual(&state.app, uris).await;
    Json(json!({ "ok": true, "added": added, "duplicate": duplicate }))
}

async fn api_select_server(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let mut data = state.app.store.lock().await;
    if data.servers.iter().any(|s| s.id == id) {
        data.settings.last_server_id = Some(id.clone());
        data.settings.push_recent_server(&id);
        save_data(&state.app.data_path, &data).await;
        Json(json!({ "ok": true, "last_server_id": id }))
    } else {
        Json(json!({ "ok": false, "error": "Server not found." }))
    }
}

#[derive(Deserialize)]
struct EditServerReq {
    name: String,
    uri: String,
}

async fn api_edit_server(
    State(state): State<ServerState>,
    Path(id): Path<String>,
    Json(req): Json<EditServerReq>,
) -> Json<Value> {
    let Some((proto, parsed_name, _)) = parse_uri(&req.uri) else {
        return Json(json!({ "ok": false, "error": "This server link is invalid or unsupported." }));
    };
    let mut data = state.app.store.lock().await;
    let Some(srv) = data.servers.iter_mut().find(|s| s.id == id) else {
        return Json(json!({ "ok": false, "error": "Server not found." }));
    };
    srv.uri = req.uri.trim().to_string();
    srv.protocol = proto.to_string();
    srv.name = if req.name.trim().is_empty() {
        parsed_name
    } else {
        req.name.trim().to_string()
    };
    srv.ping_ms = None;
    srv.tested_at = None;
    let updated = srv.clone();
    save_data(&state.app.data_path, &data).await;
    Json(json!({ "ok": true, "server": updated }))
}

async fn api_clear_recent(State(state): State<ServerState>) -> Json<Value> {
    let mut data = state.app.store.lock().await;
    data.settings.recent_server_ids.clear();
    save_data(&state.app.data_path, &data).await;
    Json(json!({ "ok": true }))
}

async fn api_toggle_favorite(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let mut fav = false;
    let found = {
        let mut data = state.app.store.lock().await;
        if let Some(s) = data.servers.iter_mut().find(|x| x.id == id) {
            s.favorite = !s.favorite;
            fav = s.favorite;
            save_data(&state.app.data_path, &data).await;
            true
        } else {
            false
        }
    };
    Json(json!({ "ok": found, "favorite": fav }))
}

async fn api_delete_server(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let active_id = { state.app.vpn.lock().await.status.server_id.clone() };
    let vpn_status = if active_id.as_deref() == Some(id.as_str()) {
        let st = disconnect_vpn_inner(&state.app).await;
        let _ = state.event_tx.send_event(AppEvent::VpnChanged(false));
        st
    } else {
        state.app.vpn.lock().await.status.clone()
    };

    let (servers, subs, last_server_id) = {
        let mut data = state.app.store.lock().await;
        data.servers.retain(|s| s.id != id);
        prune_dangling_last_server(&mut data);
        recount_subscriptions(&mut data);
        save_data(&state.app.data_path, &data).await;
        (
            data.servers.clone(),
            data.subscriptions.clone(),
            data.settings.last_server_id.clone(),
        )
    };

    Json(json!({
        "servers": servers,
        "subscriptions": subs,
        "vpn": vpn_status,
        "last_server_id": last_server_id
    }))
}

#[derive(Deserialize)]
struct ClearServersReq {
    source_id: Option<String>,
}

async fn api_clear_servers(
    State(state): State<ServerState>,
    Json(req): Json<ClearServersReq>,
) -> Json<Value> {
    let should_disconnect = {
        let active_id = state.app.vpn.lock().await.status.server_id.clone();
        let data = state.app.store.lock().await;
        active_id
            .and_then(|aid| {
                data.servers
                    .iter()
                    .find(|s| s.id == aid)
                    .map(|s| match req.source_id.as_deref() {
                        None => true,
                        Some("manual") => s.source_id.is_none(),
                        Some(sid) => s.source_id.as_deref() == Some(sid),
                    })
            })
            .unwrap_or(false)
    };

    let vpn_status = if should_disconnect {
        let st = disconnect_vpn_inner(&state.app).await;
        let _ = state.event_tx.send_event(AppEvent::VpnChanged(false));
        st
    } else {
        state.app.vpn.lock().await.status.clone()
    };

    let (servers, subs, last_server_id) = {
        let mut data = state.app.store.lock().await;
        match req.source_id.as_deref() {
            None => data.servers.clear(),
            Some("manual") => data.servers.retain(|s| s.source_id.is_some()),
            Some(sid) => data.servers.retain(|s| s.source_id.as_deref() != Some(sid)),
        }
        prune_dangling_last_server(&mut data);
        recount_subscriptions(&mut data);
        save_data(&state.app.data_path, &data).await;
        (
            data.servers.clone(),
            data.subscriptions.clone(),
            data.settings.last_server_id.clone(),
        )
    };

    Json(json!({
        "servers": servers,
        "subscriptions": subs,
        "vpn": vpn_status,
        "last_server_id": last_server_id
    }))
}

#[derive(Deserialize)]
struct AddSubReq {
    #[serde(default)]
    name: String,
    url: String,
    #[serde(default)]
    use_proxy: bool,
    #[serde(default)]
    allow_insecure: bool,
}

async fn api_add_subscription(
    State(state): State<ServerState>,
    Json(req): Json<AddSubReq>,
) -> Json<Value> {
    let url = req.url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Json(
            json!({ "ok": false, "error": "Subscription URL must start with http:// or https://." }),
        );
    }

    let (vpn_connected, socks_port, ua) = {
        let mgr = state.app.vpn.lock().await;
        let data = state.app.store.lock().await;
        (
            mgr.status.connected,
            mgr.status.socks_port,
            data.settings.sub_user_agent.clone(),
        )
    };

    let fetched = match fetch_subscription(
        &url,
        req.use_proxy,
        req.allow_insecure,
        vpn_connected,
        socks_port,
        &ua,
    )
    .await
    {
        Ok(f) => f,
        Err(e) => return Json(json!({ "ok": false, "error": e })),
    };

    let sub_id = gen_id("sub");
    let sub_name = if !req.name.trim().is_empty() {
        req.name.trim().to_string()
    } else if let Some(t) = fetched.title.clone() {
        t
    } else {
        Url::parse(&url)
            .ok()
            .and_then(|u| u.host_str().map(String::from))
            .unwrap_or_else(|| "New Subscription".to_string())
    };

    let (sub, added, skipped, subs, servers) = {
        let mut data = state.app.store.lock().await;
        let (added, skipped, _) = merge_sub_servers(&mut data, &sub_id, &fetched.uris);
        let sub = Subscription {
            id: sub_id,
            name: sub_name,
            url,
            use_proxy: req.use_proxy,
            allow_insecure: req.allow_insecure,
            last_updated: now_secs(),
            usage: fetched.usage,
            server_count: added,
        };
        data.subscriptions.push(sub.clone());
        save_data(&state.app.data_path, &data).await;
        (
            sub,
            added,
            skipped,
            data.subscriptions.clone(),
            data.servers.clone(),
        )
    };
    state.app.sub_rev.fetch_add(1, Ordering::Relaxed);

    Json(json!({
        "ok": true,
        "subscription": sub,
        "added": added,
        "skipped": skipped,
        "subscriptions": subs,
        "servers": servers
    }))
}

async fn api_edit_subscription(
    State(state): State<ServerState>,
    Path(id): Path<String>,
    Json(req): Json<AddSubReq>,
) -> Json<Value> {
    let url = req.url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Json(
            json!({ "ok": false, "error": "Subscription URL must start with http:// or https://." }),
        );
    }

    let subs = {
        let mut data = state.app.store.lock().await;
        let Some(sub) = data.subscriptions.iter_mut().find(|s| s.id == id) else {
            return Json(json!({ "ok": false, "error": "Subscription not found." }));
        };
        if !req.name.trim().is_empty() {
            sub.name = req.name.trim().to_string();
        }
        sub.url = url;
        sub.use_proxy = req.use_proxy;
        sub.allow_insecure = req.allow_insecure;
        save_data(&state.app.data_path, &data).await;
        data.subscriptions.clone()
    };

    Json(json!({ "ok": true, "subscriptions": subs }))
}

async fn api_update_subscription(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let (target, ua) = {
        let data = state.app.store.lock().await;
        (
            data.subscriptions.iter().find(|s| s.id == id).cloned(),
            data.settings.sub_user_agent.clone(),
        )
    };
    let Some(sub) = target else {
        return Json(json!({ "ok": false, "error": "Subscription not found." }));
    };

    let (vpn_connected, socks_port) = {
        let mgr = state.app.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };

    let fetched = match fetch_subscription(
        &sub.url,
        sub.use_proxy,
        sub.allow_insecure,
        vpn_connected,
        socks_port,
        &ua,
    )
    .await
    {
        Ok(f) => f,
        Err(e) => return Json(json!({ "ok": false, "error": e })),
    };

    let (added, skipped, subs, servers, last_server_id) = {
        let mut data = state.app.store.lock().await;
        let (added, skipped, remaps) = merge_sub_servers(&mut data, &id, &fetched.uris);
        sync_after_sub_update(&state.app, &mut data, &id, &remaps).await;
        prune_dangling_last_server(&mut data);
        if let Some(s) = data.subscriptions.iter_mut().find(|x| x.id == id) {
            s.last_updated = now_secs();
            if fetched.usage.is_some() {
                s.usage = fetched.usage;
            }
            s.server_count = added;
        }
        save_data(&state.app.data_path, &data).await;
        (
            added,
            skipped,
            data.subscriptions.clone(),
            data.servers.clone(),
            data.settings.last_server_id.clone(),
        )
    };
    state.app.sub_rev.fetch_add(1, Ordering::Relaxed);
    let vpn_status = state.app.vpn.lock().await.status.clone();

    Json(json!({
        "ok": true,
        "added": added,
        "skipped": skipped,
        "subscriptions": subs,
        "servers": servers,
        "last_server_id": last_server_id,
        "vpn": vpn_status
    }))
}

async fn api_update_all_subscriptions(State(state): State<ServerState>) -> Json<Value> {
    let (list, ua) = {
        let d = state.app.store.lock().await;
        (d.subscriptions.clone(), d.settings.sub_user_agent.clone())
    };
    let (vpn_connected, socks_port) = {
        let mgr = state.app.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    let mut updated_count = 0usize;
    let mut failed: Vec<String> = Vec::new();

    for sub in list {
        match fetch_subscription(
            &sub.url,
            sub.use_proxy,
            sub.allow_insecure,
            vpn_connected,
            socks_port,
            &ua,
        )
        .await
        {
            Ok(fetched) => {
                let mut data = state.app.store.lock().await;
                let (added, _, remaps) = merge_sub_servers(&mut data, &sub.id, &fetched.uris);
                sync_after_sub_update(&state.app, &mut data, &sub.id, &remaps).await;
                prune_dangling_last_server(&mut data);
                if let Some(s) = data.subscriptions.iter_mut().find(|x| x.id == sub.id) {
                    s.last_updated = now_secs();
                    if fetched.usage.is_some() {
                        s.usage = fetched.usage;
                    }
                    s.server_count = added;
                }
                save_data(&state.app.data_path, &data).await;
                updated_count += 1;
            }
            Err(e) => {
                failed.push(format!("{}: {}", sub.name, e));
            }
        }
    }
    if updated_count > 0 {
        state.app.sub_rev.fetch_add(1, Ordering::Relaxed);
    }

    let data = state.app.store.lock().await.clone();
    let vpn_status = state.app.vpn.lock().await.status.clone();
    Json(json!({
        "ok": true,
        "updated_count": updated_count,
        "failed": failed,
        "subscriptions": data.subscriptions,
        "servers": data.servers,
        "last_server_id": data.settings.last_server_id,
        "vpn": vpn_status
    }))
}

async fn api_delete_subscription(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let should_disconnect = {
        let active_id = state.app.vpn.lock().await.status.server_id.clone();
        let data = state.app.store.lock().await;
        active_id
            .and_then(|aid| {
                data.servers
                    .iter()
                    .find(|s| s.id == aid)
                    .map(|s| s.source_id.as_deref() == Some(id.as_str()))
            })
            .unwrap_or(false)
    };

    let vpn_status = if should_disconnect {
        let st = disconnect_vpn_inner(&state.app).await;
        let _ = state.event_tx.send_event(AppEvent::VpnChanged(false));
        st
    } else {
        state.app.vpn.lock().await.status.clone()
    };

    let (subs, servers, last_server_id) = {
        let mut data = state.app.store.lock().await;
        data.subscriptions.retain(|s| s.id != id);
        data.servers
            .retain(|s| s.source_id.as_deref() != Some(id.as_str()));
        prune_dangling_last_server(&mut data);
        save_data(&state.app.data_path, &data).await;
        (
            data.subscriptions.clone(),
            data.servers.clone(),
            data.settings.last_server_id.clone(),
        )
    };

    Json(json!({
        "subscriptions": subs,
        "servers": servers,
        "vpn": vpn_status,
        "last_server_id": last_server_id
    }))
}

#[derive(Deserialize)]
struct TestOneReq {
    id: String,
    #[serde(default)]
    ping_only: bool,
}

async fn api_test_one(
    State(state): State<ServerState>,
    Json(req): Json<TestOneReq>,
) -> Json<Value> {
    let (item, settings) = {
        let data = state.app.store.lock().await;
        let srv = data.servers.iter().find(|s| s.id == req.id).cloned();
        (srv, data.settings.clone())
    };
    let Some(server) = item else {
        return Json(json!({ "ok": false, "error": "Server not found." }));
    };

    let result = run_server_test(&state.app, server, &settings, req.ping_only).await;
    {
        let mut data = state.app.store.lock().await;
        if let Some(s) = data.servers.iter_mut().find(|x| x.id == result.id) {
            s.ping_ms = result.ping_ms;
            s.country = result.country.clone();
            s.gemini = result.gemini.clone();
            s.tested_at = result.tested_at;
        }
        save_data(&state.app.data_path, &data).await;
    }
    {
        let mut mgr = state.app.vpn.lock().await;
        if mgr.status.server_id.as_deref() == Some(result.id.as_str()) {
            mgr.status.country = result.country.clone();
            mgr.status.ping_ms = result.ping_ms;
        }
    }
    Json(json!({ "ok": true, "server": result }))
}

#[derive(Deserialize)]
struct TestBatchReq {
    ids: Vec<String>,
    #[serde(default)]
    ping_only: bool,
}

async fn api_test_stream_start(
    State(state): State<ServerState>,
    Json(req): Json<TestBatchReq>,
) -> Json<Value> {
    match start_streaming_test(state.app.clone(), req.ids, req.ping_only).await {
        Ok(job_id) => Json(json!({ "ok": true, "job_id": job_id })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_test_stream_poll(
    State(state): State<ServerState>,
    Path(job_id): Path<String>,
) -> Json<Value> {
    let job_opt = {
        state
            .app
            .test_jobs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&job_id)
            .cloned()
    };
    let Some(job) = job_opt else {
        return Json(json!({ "ok": true, "servers": [], "done": true }));
    };
    let servers = {
        let mut g = job.ready.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *g)
    };
    let done = job.done.load(Ordering::SeqCst)
        && job
            .ready
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_empty();
    if done {
        state
            .app
            .test_jobs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&job_id);
    }
    Json(json!({ "ok": true, "servers": servers, "done": done }))
}

async fn api_test_stream_cancel(
    State(state): State<ServerState>,
    Path(job_id): Path<String>,
) -> Json<Value> {
    if let Some(job) = state
        .app
        .test_jobs
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&job_id)
    {
        job.cancelled.store(true, Ordering::SeqCst);
    }
    Json(json!({ "ok": true }))
}

async fn api_test_batch(
    State(state): State<ServerState>,
    Json(req): Json<TestBatchReq>,
) -> Json<Value> {
    let Ok(job_id) = start_streaming_test(state.app.clone(), req.ids, req.ping_only).await else {
        return Json(json!({ "ok": false, "servers": [] }));
    };
    let mut all = Vec::new();
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
        let job_opt = {
            state
                .app
                .test_jobs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&job_id)
                .cloned()
        };
        let Some(job) = job_opt else { break };
        {
            let mut g = job.ready.lock().unwrap_or_else(|e| e.into_inner());
            all.extend(std::mem::take(&mut *g));
        }
        if job.done.load(Ordering::SeqCst) {
            break;
        }
    }
    Json(json!({ "ok": true, "servers": all }))
}

#[derive(Deserialize)]
struct VpnConnectReq {
    id: String,
}

async fn api_vpn_connect(
    State(state): State<ServerState>,
    Json(req): Json<VpnConnectReq>,
) -> Json<Value> {
    let (server, mode) = {
        let data = state.app.store.lock().await;
        let srv = data.servers.iter().find(|s| s.id == req.id).cloned();
        (srv, data.settings.connection_mode.clone())
    };
    let Some(target) = server else {
        return Json(json!({ "ok": false, "error": "Selected server not found." }));
    };

    match connect_vpn_inner(&state.app, &target, Some(&mode)).await {
        Ok(status) => {
            {
                let mut data = state.app.store.lock().await;
                data.settings.last_server_id = Some(target.id.clone());
                data.settings.push_recent_server(&target.id);
                save_data(&state.app.data_path, &data).await;
            }
            let _ = state.event_tx.send_event(AppEvent::VpnChanged(true));
            Json(json!({ "ok": true, "vpn": status, "last_server_id": target.id }))
        }
        Err(e) => {
            let current = state.app.vpn.lock().await.status.clone();
            Json(json!({
                "ok": false,
                "error": e,
                "vpn": current
            }))
        }
    }
}

#[derive(Deserialize, Default)]
struct QuickConnectReq {
    #[serde(default)]
    prefer_best: bool,
}

pub(crate) fn pick_best_server(servers: &[ServerItem]) -> Option<ServerItem> {
    servers
        .iter()
        .min_by_key(|s| {
            let tier = if s.gemini == "OK" {
                0u8
            } else if s.ping_ms.is_some() {
                1
            } else {
                2
            };
            (tier, !s.favorite, s.ping_ms.unwrap_or(999_999))
        })
        .cloned()
}

async fn api_vpn_quick_connect(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let req: QuickConnectReq = serde_json::from_slice(&body).unwrap_or_default();

    let (picked, mode) = {
        let data = state.app.store.lock().await;
        let by_last = if req.prefer_best {
            None
        } else {
            data.settings
                .last_server_id
                .as_deref()
                .and_then(|lid| data.servers.iter().find(|s| s.id == lid).cloned())
        };
        let best = by_last.or_else(|| pick_best_server(&data.servers));
        (best, data.settings.connection_mode.clone())
    };

    let Some(target) = picked else {
        return Json(json!({ "ok": false, "error": "No servers have been added yet." }));
    };

    match connect_vpn_inner(&state.app, &target, Some(&mode)).await {
        Ok(status) => {
            {
                let mut data = state.app.store.lock().await;
                data.settings.last_server_id = Some(target.id.clone());
                data.settings.push_recent_server(&target.id);
                save_data(&state.app.data_path, &data).await;
            }
            let _ = state.event_tx.send_event(AppEvent::VpnChanged(true));
            Json(json!({ "ok": true, "vpn": status, "last_server_id": target.id }))
        }
        Err(e) => {
            let current = state.app.vpn.lock().await.status.clone();
            Json(json!({
                "ok": false,
                "error": e,
                "vpn": current
            }))
        }
    }
}

async fn api_vpn_disconnect(State(state): State<ServerState>) -> Json<Value> {
    let status = disconnect_vpn_inner(&state.app).await;
    let _ = state.event_tx.send_event(AppEvent::VpnChanged(false));
    Json(json!({ "ok": true, "vpn": status }))
}

async fn api_vpn_ping(State(state): State<ServerState>) -> Json<Value> {
    let settings = { state.app.store.lock().await.settings.clone() };
    match ping_active_vpn(&state.app, &settings).await {
        Ok((server_id, ping_ms)) => {
            {
                let mut data = state.app.store.lock().await;
                if let Some(s) = data.servers.iter_mut().find(|x| x.id == server_id) {
                    s.ping_ms = ping_ms;
                    s.tested_at = Some(now_secs());
                }
                save_data(&state.app.data_path, &data).await;
            }
            let vpn = state.app.vpn.lock().await.status.clone();
            Json(json!({
                "ok": true,
                "server_id": server_id,
                "ping_ms": ping_ms,
                "vpn": vpn
            }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_core_info(State(state): State<ServerState>) -> Json<Value> {
    let core_path = state.app.core_path.clone();
    let info = tokio::task::spawn_blocking(move || get_core_asset_info(&core_path, None, None, None))
        .await
        .unwrap_or_default();
    Json(json!({ "ok": true, "core_info": info }))
}

#[derive(Deserialize, Default)]
struct CoreUpdateReq {
    #[serde(default = "default_true")]
    use_proxy: bool,
}

fn default_true() -> bool {
    true
}

async fn api_update_core(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let req: CoreUpdateReq = serde_json::from_slice(&body).unwrap_or_default();
    match update_xray_core(&state.app, req.use_proxy).await {
        Ok((tag, info)) => {
            let vpn = state.app.vpn.lock().await.status.clone();
            Json(json!({ "ok": true, "tag": tag, "core_info": info, "vpn": vpn }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_update_tun2proxy(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let req: CoreUpdateReq = serde_json::from_slice(&body).unwrap_or_default();
    match update_tun2proxy_core(&state.app, req.use_proxy).await {
        Ok((tag, info)) => {
            let vpn = state.app.vpn.lock().await.status.clone();
            Json(json!({ "ok": true, "tag": tag, "core_info": info, "vpn": vpn }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_update_tun2socks(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let req: CoreUpdateReq = serde_json::from_slice(&body).unwrap_or_default();
    match update_tun2socks_core(&state.app, req.use_proxy).await {
        Ok((tag, info)) => {
            let vpn = state.app.vpn.lock().await.status.clone();
            Json(json!({ "ok": true, "tag": tag, "core_info": info, "vpn": vpn }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize, Default)]
struct GeoUpdateReq {
    source: Option<String>,
    #[serde(default = "default_true")]
    use_proxy: bool,
}

async fn api_update_geo(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let req: GeoUpdateReq = serde_json::from_slice(&body).unwrap_or_default();
    let source = match req.source {
        Some(s) if s == "iran" || s == "loyalsoldier" => s,
        _ => state.app.store.lock().await.settings.geo_source.clone(),
    };
    match update_geo_files(&state.app, &source, req.use_proxy).await {
        Ok(info) => {
            let settings = {
                let mut data = state.app.store.lock().await;
                if data.settings.geo_source != source {
                    data.settings.geo_source = source.clone();
                    save_data(&state.app.data_path, &data).await;
                }
                data.settings.clone()
            };
            Json(json!({
                "ok": true,
                "source": source,
                "core_info": info,
                "settings": settings
            }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct CleanServersReq {
    #[serde(default)]
    remove_dead: bool,
    #[serde(default)]
    remove_duplicates: bool,
}

async fn api_clean_servers(
    State(state): State<ServerState>,
    Json(req): Json<CleanServersReq>,
) -> Json<Value> {
    let active_id = { state.app.vpn.lock().await.status.server_id.clone() };
    let (removed, servers, subs) = {
        let mut data = state.app.store.lock().await;
        let before = data.servers.len();
        if req.remove_dead {
            data.servers.retain(|s| {
                if active_id.as_deref() == Some(s.id.as_str()) {
                    return true;
                }
                !(s.tested_at.is_some() && s.ping_ms.is_none())
            });
        }
        if req.remove_duplicates {
            let mut seen = HashSet::new();
            data.servers.retain(|s| seen.insert(s.uri.trim().to_string()));
        }
        let removed = before.saturating_sub(data.servers.len());
        recount_subscriptions(&mut data);
        prune_dangling_last_server(&mut data);
        save_data(&state.app.data_path, &data).await;
        (removed, data.servers.clone(), data.subscriptions.clone())
    };
    Json(json!({
        "ok": true,
        "removed": removed,
        "servers": servers,
        "subscriptions": subs
    }))
}

#[derive(Deserialize)]
struct ServerNoteReq {
    note: String,
}

async fn api_set_server_note(
    State(state): State<ServerState>,
    Path(id): Path<String>,
    Json(req): Json<ServerNoteReq>,
) -> Json<Value> {
    let clean = req.note.trim().chars().take(120).collect::<String>();
    let found = {
        let mut data = state.app.store.lock().await;
        if let Some(s) = data.servers.iter_mut().find(|x| x.id == id) {
            s.note = clean.clone();
            save_data(&state.app.data_path, &data).await;
            true
        } else {
            false
        }
    };
    Json(json!({ "ok": found, "note": clean }))
}

async fn api_server_qr(
    State(state): State<ServerState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let uri = {
        let data = state.app.store.lock().await;
        data.servers
            .iter()
            .find(|s| s.id == id)
            .map(|s| (s.name.clone(), s.uri.clone(), s.note.clone()))
    };
    let Some((name, uri, note)) = uri else {
        return Json(json!({ "ok": false, "error": "Server not found." }));
    };
    match QrCode::new(uri.as_bytes()) {
        Ok(code) => {
            let svg_str = code
                .render::<svg::Color>()
                .min_dimensions(220, 220)
                .dark_color(svg::Color("#0f172a"))
                .light_color(svg::Color("#ffffff"))
                .build();
            Json(json!({
                "ok": true,
                "name": name,
                "uri": uri,
                "note": note,
                "svg": svg_str
            }))
        }
        Err(e) => Json(json!({ "ok": false, "error": format!("QR generation failed: {e}") })),
    }
}

async fn api_check_services(State(state): State<ServerState>) -> Json<Value> {
    match check_active_services(&state.app).await {
        Ok(result) => Json(json!({ "ok": true, "result": result })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_dns_leak(State(state): State<ServerState>) -> Json<Value> {
    match check_dns_leak(&state.app).await {
        Ok(result) => Json(json!({ "ok": true, "result": result })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_speedtest(State(state): State<ServerState>) -> Json<Value> {
    match run_active_speedtest(&state.app).await {
        Ok(result) => Json(json!({ "ok": true, "result": result })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_downdetector(State(state): State<ServerState>) -> Json<Value> {
    match run_downdetector(&state.app).await {
        Ok(result) => Json(json!({ "ok": true, "result": result })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_system_ip(State(state): State<ServerState>) -> Json<Value> {
    match fetch_system_ip(&state.app).await {
        Ok(val) => Json(val),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_system_wifi() -> Json<Value> {
    let ssid = tokio::task::spawn_blocking(detect_active_wifi_ssid)
        .await
        .ok()
        .flatten();
    Json(json!({ "ok": true, "ssid": ssid }))
}

async fn api_system_processes() -> Json<Value> {
    let list = tokio::task::spawn_blocking(list_running_processes)
        .await
        .unwrap_or_default();
    Json(json!({ "ok": true, "processes": list }))
}

#[derive(Deserialize)]
struct OpenUrlReq {
    url: String,
}

async fn api_open_url(Json(req): Json<OpenUrlReq>) -> Json<Value> {
    match tokio::task::spawn_blocking(move || open_url_in_browser(&req.url)).await {
        Ok(Ok(())) => Json(json!({ "ok": true })),
        Ok(Err(e)) => Json(json!({ "ok": false, "error": e })),
        Err(e) => Json(json!({ "ok": false, "error": e.to_string() })),
    }
}

async fn api_logs(State(state): State<ServerState>) -> Json<Value> {
    Json(json!({ "ok": true, "logs": state.app.snapshot_logs() }))
}

async fn api_clear_logs(State(state): State<ServerState>) -> Json<Value> {
    state.app.clear_logs();
    Json(json!({ "ok": true }))
}

async fn api_backup_export(State(state): State<ServerState>) -> Json<Value> {
    let data = state.app.store.lock().await.clone();
    Json(json!({ "ok": true, "backup": data }))
}

async fn api_backup_import(State(state): State<ServerState>, body: Bytes) -> Json<Value> {
    let parsed: Result<AppData, _> = serde_json::from_slice(&body).or_else(|_| {
        let wrapper: Value = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
        serde_json::from_value(wrapper["backup"].clone()).map_err(|e| e.to_string())
    });
    let Ok(mut incoming) = parsed else {
        return Json(json!({ "ok": false, "error": "Invalid backup JSON file." }));
    };
    incoming.settings.sanitize();
    recount_subscriptions(&mut incoming);
    prune_dangling_last_server(&mut incoming);
    {
        let mut data = state.app.store.lock().await;
        *data = incoming;
        save_data(&state.app.data_path, &data).await;
    }
    state.app.push_log("Backup imported successfully.");
    Json(json!({ "ok": true }))
}

async fn api_check_update(State(state): State<ServerState>) -> Json<Value> {
    match check_app_github_update(&state.app).await {
        Ok(upd) => Json(json!({ "ok": true, "update": upd })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

#[derive(Deserialize)]
struct InstallUpdateReq {
    download_url: String,
    sha256_url: Option<String>,
    #[serde(default)]
    version: String,
}

async fn api_download_update_start(
    State(state): State<ServerState>,
    Json(req): Json<InstallUpdateReq>,
) -> Json<Value> {
    match start_app_update_download(
        state.app.clone(),
        req.download_url,
        req.sha256_url,
        req.version,
    )
    .await
    {
        Ok(()) => Json(json!({ "ok": true })),
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_download_update_status(State(state): State<ServerState>) -> Json<Value> {
    let st = state
        .app
        .update_dl
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    Json(json!({ "ok": true, "status": st }))
}

async fn api_install_downloaded_update(State(state): State<ServerState>) -> Json<Value> {
    match launch_downloaded_update(&state.app) {
        Ok(()) => {
            let _ = disconnect_vpn_inner(&state.app).await;
            let tx = state.event_tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                let _ = tx.send_event(AppEvent::Quit);
            });
            Json(json!({ "ok": true }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_show_main(State(state): State<ServerState>) -> Json<Value> {
    let _ = state.event_tx.send_event(AppEvent::ShowWindow);
    Json(json!({ "ok": true }))
}

async fn api_quit(State(state): State<ServerState>) -> Json<Value> {
    let _ = disconnect_vpn_inner(&state.app).await;
    let _ = state.event_tx.send_event(AppEvent::Quit);
    Json(json!({ "ok": true }))
}

async fn api_clean_uninstall(State(state): State<ServerState>) -> Json<Value> {
    let _ = disconnect_vpn_inner(&state.app).await;
    match prepare_and_launch_clean_uninstall() {
        Ok(()) => {
            let tx = state.event_tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                let _ = tx.send_event(AppEvent::Quit);
            });
            Json(json!({ "ok": true }))
        }
        Err(e) => Json(json!({ "ok": false, "error": e })),
    }
}

async fn api_win_minimize(State(state): State<ServerState>) -> Json<Value> {
    let _ = state.event_tx.send_event(AppEvent::WinMinimize);
    Json(json!({ "ok": true }))
}

async fn api_win_maximize(State(state): State<ServerState>) -> Json<Value> {
    let _ = state.event_tx.send_event(AppEvent::WinMaximize);
    Json(json!({ "ok": true }))
}

async fn api_win_close(State(state): State<ServerState>) -> Json<Value> {
    let _ = state.event_tx.send_event(AppEvent::WinCloseToTray);
    Json(json!({ "ok": true }))
}

async fn api_win_drag(State(state): State<ServerState>) -> Json<Value> {
    let _ = state.event_tx.send_event(AppEvent::WinDrag);
    Json(json!({ "ok": true }))
}

pub fn build_router(state: ServerState) -> Router {
    let api_routes = Router::new()
        .route("/state", get(api_state))
        .route("/traffic", get(api_traffic))
        .route("/theme", post(api_set_theme))
        .route("/settings", post(api_update_settings))
        .route("/mode", post(api_set_mode))
        .route("/elevate", post(api_elevate))
        .route("/servers/manual", post(api_add_manual))
        .route("/servers/clear", post(api_clear_servers))
        .route("/servers/clean", post(api_clean_servers))
        .route("/servers/scan-qr", post(api_scan_qr))
        .route("/servers/:id/select", post(api_select_server))
        .route("/servers/:id/favorite", post(api_toggle_favorite))
        .route("/servers/:id/note", post(api_set_server_note))
        .route("/servers/:id/edit", post(api_edit_server))
        .route("/servers/:id/qr", get(api_server_qr))
        .route("/servers/:id", delete(api_delete_server))
        .route("/subscriptions", post(api_add_subscription))
        .route("/subscriptions/update-all", post(api_update_all_subscriptions))
        .route("/subscriptions/:id/edit", post(api_edit_subscription))
        .route("/subscriptions/:id/update", post(api_update_subscription))
        .route("/subscriptions/:id", delete(api_delete_subscription))
        .route("/test", post(api_test_one))
        .route("/test/batch", post(api_test_batch))
        .route("/test/stream/start", post(api_test_stream_start))
        .route("/test/stream/:job_id", get(api_test_stream_poll))
        .route("/test/stream/:job_id/cancel", post(api_test_stream_cancel))
        .route("/vpn/connect", post(api_vpn_connect))
        .route("/vpn/quick-connect", post(api_vpn_quick_connect))
        .route("/vpn/disconnect", post(api_vpn_disconnect))
        .route("/vpn/ping", post(api_vpn_ping))
        .route("/vpn/check-services", post(api_check_services))
        .route("/vpn/speedtest", post(api_speedtest))
        .route("/vpn/dns-leak", post(api_dns_leak))
        .route("/tools/downdetector", post(api_downdetector))
        .route("/system/processes", get(api_system_processes))
        .route("/system/wifi", get(api_system_wifi))
        .route("/system/ip", get(api_system_ip))
        .route("/system/open-url", post(api_open_url))
        .route("/logs", get(api_logs))
        .route("/logs/clear", post(api_clear_logs))
        .route("/core/info", get(api_core_info))
        .route("/core/update", post(api_update_core))
        .route("/core/update-tun2proxy", post(api_update_tun2proxy))
        .route("/core/update-tun2socks", post(api_update_tun2socks))
        .route("/geo/update", post(api_update_geo))
        .route("/backup/export", get(api_backup_export))
        .route("/backup/import", post(api_backup_import))
        .route("/app/check-update", get(api_check_update))
        .route("/app/install-update", post(api_download_update_start))
        .route("/app/download-update/start", post(api_download_update_start))
        .route("/app/download-update/status", get(api_download_update_status))
        .route("/app/install-downloaded-update", post(api_install_downloaded_update))
        .route("/app/show-main", post(api_show_main))
        .route("/app/quit", post(api_quit))
        .route("/app/clean-uninstall", post(api_clean_uninstall))
        .route("/window/minimize", post(api_win_minimize))
        .route("/window/maximize", post(api_win_maximize))
        .route("/window/close", post(api_win_close))
        .route("/window/drag", post(api_win_drag))
        .route("/recent/clear", post(api_clear_recent))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    Router::new()
        .route("/", get(index))
        .route("/tray", get(tray_page))
        .route("/fonts/vazirmatn-400.ttf", get(font_400))
        .route("/fonts/vazirmatn-500.ttf", get(font_500))
        .route("/fonts/vazirmatn-600.ttf", get(font_600))
        .route("/fonts/vazirmatn-700.ttf", get(font_700))
        .nest("/api", api_routes)
        .with_state(state)
}
