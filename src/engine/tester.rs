use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream as AsyncTcpStream;
use tokio::process::{Child, Command};
use tokio::sync::Semaphore;

use super::config::{gen_id, now_secs, save_data, AppSettings, ServerItem};
use super::network::{reserve_free_port, TempFileGuard};
use super::parser::{
    apply_fragment_if_enabled, apply_global_tls_overrides, apply_outbound_interface,
    build_fragment_outbound, extract_host_port, is_unsupported_by_xray, parse_uri,
};
use super::updater::get_core_asset_info;
use super::{AppState, BG_DNS_SERVERS, BG_PING_URL, BG_TEST_TIMEOUT_SEC, CREATE_NO_WINDOW};

pub struct StreamTestJob {
    pub cancelled: AtomicBool,
    pub done: AtomicBool,
    pub ready: std::sync::Mutex<Vec<ServerItem>>,
}

pub(crate) async fn wait_for_port_or_exit(child: &mut Child, port: u16, max_wait_ms: u64) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let start = Instant::now();
    while start.elapsed().as_millis() < max_wait_ms as u128 {
        if let Ok(Some(_)) = child.try_wait() {
            return false;
        }
        if matches!(
            tokio::time::timeout(Duration::from_millis(80), AsyncTcpStream::connect(addr)).await,
            Ok(Ok(_))
        ) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    false
}

async fn fetch_country(client: &reqwest::Client) -> Option<String> {
    let resp = client
        .get("https://www.cloudflare.com/cdn-cgi/trace")
        .timeout(Duration::from_secs(5))
        .send()
        .await
        .ok()?;
    let text = resp.text().await.ok()?;
    for line in text.lines() {
        if let Some(code) = line.strip_prefix("loc=") {
            let trimmed = code.trim();
            if trimmed.len() == 2 && trimmed != "XX" {
                return Some(trimmed.to_uppercase());
            }
        }
    }
    None
}

async fn check_gemini(client: &reqwest::Client) -> String {
    match client.get("https://gemini.google.com/").send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let final_url = resp.url().to_string().to_lowercase();
            let body = resp.text().await.unwrap_or_default().to_lowercase();

            if status == 200
                && !final_url.contains("sorry/index")
                && !body.contains("unsupported country")
                && !body.contains("not available in your country")
                && !body.contains("isn't available in your country")
                && !body.contains("isn't currently supported")
            {
                "OK".to_string()
            } else if status == 429 || final_url.contains("sorry/index") {
                "429".to_string()
            } else {
                "BLOCK".to_string()
            }
        }
        Err(_) => "TIMEOUT".to_string(),
    }
}

fn xray_version_tuple(core_path: &Path) -> Option<(u32, u32, u32)> {
    let info = get_core_asset_info(core_path, None, None, None);
    let ver = info.xray_version;
    let tok = ver.split_whitespace().nth(1)?;
    let mut parts = tok.split('.').map(|s| s.parse::<u32>().ok());
    Some((parts.next()??, parts.next()??, parts.next().flatten().unwrap_or(0)))
}

pub(crate) fn adapt_outbound_for_xray(outbound: &mut Value, core_path: &Path) {
    if let Some((maj, min, _)) = xray_version_tuple(core_path) {
        if maj > 26 || (maj == 26 && min >= 12) {
            if let Some(tls) = outbound
                .get_mut("streamSettings")
                .and_then(|s| s.get_mut("tlsSettings"))
                .and_then(|t| t.as_object_mut())
            {
                if tls.get("allowInsecure").and_then(|v| v.as_bool()) == Some(true) {
                    tls.remove("allowInsecure");
                }
            }
        }
    }
}

async fn measure_ping_via_client(client: &reqwest::Client, ping_url: &str) -> Option<u64> {
    let t0 = Instant::now();
    let resp = client
        .get(ping_url)
        .timeout(Duration::from_secs(BG_TEST_TIMEOUT_SEC))
        .send()
        .await
        .ok()?;
    let first_ms = t0.elapsed().as_millis().max(1) as u64;
    let _ = resp.bytes().await;

    let t1 = Instant::now();
    match client
        .get(ping_url)
        .timeout(Duration::from_secs(BG_TEST_TIMEOUT_SEC))
        .send()
        .await
    {
        Ok(r2) => {
            let warm_ms = t1.elapsed().as_millis().max(1) as u64;
            let _ = r2.bytes().await;
            Some(warm_ms)
        }
        Err(_) => Some(first_ms),
    }
}

/// Happ-style entry-IP batch GeoIP lookup (preserves Iran entry tunnel flags cleanly).
async fn lookup_entry_countries(servers: &[ServerItem]) -> HashMap<String, String> {
    let mut host_to_ids: HashMap<String, Vec<String>> = HashMap::new();
    for srv in servers {
        if let Some((_, _, out)) = parse_uri(&srv.uri) {
            if let Some((host, _)) = extract_host_port(&out) {
                if !host.is_empty() {
                    host_to_ids.entry(host).or_default().push(srv.id.clone());
                }
            }
        }
    }
    if host_to_ids.is_empty() {
        return HashMap::new();
    }
    let hosts: Vec<String> = host_to_ids.keys().take(95).cloned().collect();
    let Ok(client) = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(4))
        .user_agent("SHINDESK-VPN/1.5")
        .build()
    else {
        return HashMap::new();
    };
    let Ok(resp) = client
        .post("http://ip-api.com/batch?fields=query,countryCode")
        .json(&hosts)
        .send()
        .await
    else {
        return HashMap::new();
    };
    let Ok(arr) = resp.json::<Vec<Value>>().await else {
        return HashMap::new();
    };
    let mut out_map = HashMap::new();
    for (idx, item) in arr.into_iter().enumerate() {
        let Some(cc) = item.get("countryCode").and_then(|v| v.as_str()) else {
            continue;
        };
        if cc.len() == 2 {
            if let Some(host) = hosts.get(idx) {
                if let Some(ids) = host_to_ids.get(host) {
                    for id in ids {
                        out_map.insert(id.clone(), cc.to_uppercase());
                    }
                }
            }
        }
    }
    out_map
}

pub async fn ping_active_vpn(
    state: &AppState,
    settings: &AppSettings,
) -> Result<(String, Option<u64>), String> {
    let (connected, server_id, socks_port) = {
        let mgr = state.vpn.lock().await;
        (
            mgr.status.connected,
            mgr.status.server_id.clone(),
            mgr.status.socks_port,
        )
    };
    if !connected {
        return Err("Not connected.".to_string());
    }
    let Some(sid) = server_id else {
        return Err("No active server.".to_string());
    };
    let proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{socks_port}"))
        .map_err(|e| format!("Proxy error: {e}"))?;
    let client = reqwest::Client::builder()
        .proxy(proxy)
        .pool_max_idle_per_host(1)
        .tcp_nodelay(true)
        .timeout(Duration::from_secs(BG_TEST_TIMEOUT_SEC))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("Client error: {e}"))?;
    let ping_url = if settings.test_url.starts_with("http://")
        || settings.test_url.starts_with("https://")
    {
        settings.test_url.as_str()
    } else {
        BG_PING_URL
    };
    let ping_ms = measure_ping_via_client(&client, ping_url).await;
    {
        let mut mgr = state.vpn.lock().await;
        if mgr.status.server_id.as_deref() == Some(sid.as_str()) {
            mgr.status.ping_ms = ping_ms;
        }
    }
    Ok((sid, ping_ms))
}

pub async fn run_server_test(
    state: &AppState,
    item: ServerItem,
    settings: &AppSettings,
    ping_only: bool,
) -> ServerItem {
    let mut updated = item.clone();
    updated.tested_at = Some(now_secs());

    let ping_url = if settings.test_url.starts_with("http://")
        || settings.test_url.starts_with("https://")
    {
        settings.test_url.as_str()
    } else {
        BG_PING_URL
    };

    let (active_match_port, active_tun, phys_iface, phys_gw) = {
        let mgr = state.vpn.lock().await;
        let is_active =
            mgr.status.connected && mgr.status.server_id.as_deref() == Some(item.id.as_str());
        (
            if is_active {
                Some(mgr.status.socks_port)
            } else {
                None
            },
            mgr.status.connected && mgr.status.tunnel_active,
            mgr.physical_iface.clone(),
            mgr.physical_gateway.clone(),
        )
    };

    if let Some(active_socks) = active_match_port {
        if let Ok(proxy) = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{active_socks}")) {
            if let Ok(client) = reqwest::Client::builder()
                .proxy(proxy)
                .pool_max_idle_per_host(1)
                .tcp_nodelay(true)
                .timeout(Duration::from_secs(BG_TEST_TIMEOUT_SEC))
                .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
                .build()
            {
                let ping_ms = measure_ping_via_client(&client, ping_url).await;
                updated.ping_ms = ping_ms;
                if ping_ms.is_some() {
                    if !ping_only {
                        let (country, gemini) =
                            tokio::join!(fetch_country(&client), check_gemini(&client));
                        if updated.country.is_none() {
                            updated.country = country;
                        }
                        updated.gemini = gemini;
                    }
                } else {
                    updated.gemini = "DOWN".to_string();
                }
                return updated;
            }
        }
    }

    let Some((proto, _, mut outbound)) = parse_uri(&item.uri) else {
        updated.ping_ms = None;
        updated.gemini = "ERR".to_string();
        return updated;
    };

    if is_unsupported_by_xray(proto) {
        updated.ping_ms = None;
        updated.gemini = "UNSUPPORTED".to_string();
        return updated;
    }
    if !state.core_path.exists() {
        updated.ping_ms = None;
        updated.gemini = "NO_CORE".to_string();
        return updated;
    }

    let bypass_iface = if active_tun {
        phys_iface.as_deref()
    } else {
        None
    };

    let port_guard = reserve_free_port(settings.socks_port, settings.http_port);
    let port = port_guard.port();

    outbound["tag"] = json!("proxy");
    apply_global_tls_overrides(
        &mut outbound,
        &settings.default_fingerprint,
        settings.allow_insecure_global,
    );
    adapt_outbound_for_xray(&mut outbound, &state.core_path);
    let needs_fragment = apply_fragment_if_enabled(&mut outbound, settings.fragment_enabled);
    if !needs_fragment {
        apply_outbound_interface(&mut outbound, bypass_iface);
    }

    let mut outbounds = vec![outbound];
    if needs_fragment {
        outbounds.push(build_fragment_outbound(
            bypass_iface,
            &settings.fragment_length,
            &settings.fragment_interval,
        ));
    }

    let cfg = if bypass_iface.is_some() {
        let mut direct_out = json!({ "tag": "direct", "protocol": "freedom" });
        apply_outbound_interface(&mut direct_out, bypass_iface);
        outbounds.push(direct_out);
        let mut dns_list: Vec<String> = Vec::new();
        if let Some(ref gw) = phys_gw {
            if gw.parse::<IpAddr>().is_ok() {
                dns_list.push(gw.clone());
            }
        }
        for s in BG_DNS_SERVERS {
            if !dns_list.iter().any(|x| x == s) {
                dns_list.push((*s).to_string());
            }
        }
        json!({
            "log": { "loglevel": "none" },
            "dns": {
                "tag": "dns-internal",
                "queryStrategy": if settings.enable_ipv6 { "UseIP" } else { "UseIPv4" },
                "servers": dns_list
            },
            "inbounds": [{
                "port": port,
                "listen": "127.0.0.1",
                "protocol": "socks",
                "settings": { "auth": "noauth", "udp": true }
            }],
            "outbounds": outbounds,
            "routing": {
                "domainStrategy": "AsIs",
                "rules": [{
                    "type": "field",
                    "inboundTag": ["dns-internal"],
                    "outboundTag": "direct"
                }]
            }
        })
    } else {
        json!({
            "log": { "loglevel": "none" },
            "inbounds": [{
                "port": port,
                "listen": "127.0.0.1",
                "protocol": "socks",
                "settings": { "auth": "noauth", "udp": true }
            }],
            "outbounds": outbounds
        })
    };

    let tmp_path = std::env::temp_dir().join(format!("{}.json", gen_id("pd_test")));
    if tokio::fs::write(&tmp_path, cfg.to_string()).await.is_err() {
        updated.ping_ms = None;
        updated.gemini = "ERR".to_string();
        return updated;
    }
    let _guard = TempFileGuard(tmp_path.clone());

    let mut cmd = Command::new(&state.core_path);
    cmd.args(["run", "-c", tmp_path.to_str().unwrap_or("")])
        .env("GOMEMLIMIT", "64MiB")
        .env("GOGC", "50")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = match cmd.spawn() {
        Ok(c) => {
            if let Some(pid) = c.id() {
                state.cleanup.attach_child_pid(pid);
            }
            c
        }
        Err(_) => {
            updated.ping_ms = None;
            updated.gemini = "NO_CORE".to_string();
            return updated;
        }
    };

    if !wait_for_port_or_exit(&mut child, port, 2500).await {
        let _ = child.kill().await;
        updated.ping_ms = None;
        updated.gemini = "FAIL".to_string();
        return updated;
    }

    let Ok(proxy) = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{port}")) else {
        let _ = child.kill().await;
        updated.ping_ms = None;
        updated.gemini = "ERR".to_string();
        return updated;
    };

    let Ok(client) = reqwest::Client::builder()
        .proxy(proxy)
        .pool_max_idle_per_host(1)
        .tcp_nodelay(true)
        .timeout(Duration::from_secs(BG_TEST_TIMEOUT_SEC))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
    else {
        let _ = child.kill().await;
        updated.ping_ms = None;
        updated.gemini = "ERR".to_string();
        return updated;
    };

    let ping_ms = measure_ping_via_client(&client, ping_url).await;
    updated.ping_ms = ping_ms;

    if ping_ms.is_some() {
        if !ping_only {
            let (country, gemini) = tokio::join!(fetch_country(&client), check_gemini(&client));
            if updated.country.is_none() {
                updated.country = country;
            }
            updated.gemini = gemini;
        } else if matches!(
            updated.gemini.as_str(),
            "DOWN" | "FAIL" | "TIMEOUT" | "ERR" | "NO_CORE"
        ) {
            updated.gemini.clear();
        }
    } else {
        updated.gemini = "DOWN".to_string();
    }

    let _ = child.kill().await;
    updated
}

pub async fn start_streaming_test(
    state: AppState,
    ids: Vec<String>,
    ping_only: bool,
) -> Result<String, String> {
    let (targets, settings) = {
        let data = state.store.lock().await;
        let list: Vec<ServerItem> = ids
            .iter()
            .filter_map(|id| data.servers.iter().find(|s| &s.id == id).cloned())
            .collect();
        (list, data.settings.clone())
    };
    if targets.is_empty() {
        return Err("No matching servers to test.".to_string());
    }

    let job_id = gen_id("stream");
    let job = Arc::new(StreamTestJob {
        cancelled: AtomicBool::new(false),
        done: AtomicBool::new(false),
        ready: std::sync::Mutex::new(Vec::new()),
    });

    {
        let mut jobs = state
            .test_jobs
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if jobs.len() > 16 {
            jobs.retain(|_, v| !v.done.load(Ordering::Relaxed));
        }
        jobs.insert(job_id.clone(), job.clone());
    }

    let concurrency = settings.test_concurrency.clamp(1, 50);
    tokio::spawn(async move {
        let entry_flags = lookup_entry_countries(&targets).await;
        let sem = Arc::new(Semaphore::new(concurrency));
        let mut handles = Vec::with_capacity(targets.len());

        for mut srv in targets {
            if let Some(cc) = entry_flags.get(&srv.id) {
                srv.country = Some(cc.clone());
            }
            let sem_c = sem.clone();
            let state_c = state.clone();
            let settings_c = settings.clone();
            let job_c = job.clone();
            handles.push(tokio::spawn(async move {
                let _permit = sem_c.acquire_owned().await.ok();
                if job_c.cancelled.load(Ordering::Relaxed) {
                    return None;
                }
                let entry_cc = srv.country.clone();
                let mut res = run_server_test(&state_c, srv, &settings_c, ping_only).await;
                // Preserve entry-IP Iran tunnel flag if detected
                if entry_cc.as_deref() == Some("IR") || res.country.is_none() {
                    if entry_cc.is_some() {
                        res.country = entry_cc;
                    }
                }
                if !job_c.cancelled.load(Ordering::Relaxed) {
                    job_c
                        .ready
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(res.clone());
                }
                Some(res)
            }));
        }

        let mut completed = Vec::new();
        for h in handles {
            if let Ok(Some(srv)) = h.await {
                completed.push(srv);
            }
        }

        if !completed.is_empty() {
            let mut data = state.store.lock().await;
            for upd in completed {
                if let Some(existing) = data.servers.iter_mut().find(|x| x.id == upd.id) {
                    existing.ping_ms = upd.ping_ms;
                    existing.country = upd.country;
                    existing.gemini = upd.gemini;
                    existing.tested_at = upd.tested_at;
                }
            }
            save_data(&state.data_path, &data).await;
        }
        job.done.store(true, Ordering::SeqCst);
    });

    Ok(job_id)
}

fn build_active_socks_client(socks_port: u16, timeout_secs: u64) -> Result<reqwest::Client, String> {
    let proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{socks_port}"))
        .map_err(|e| format!("Proxy client error: {e}"))?;
    reqwest::Client::builder()
        .proxy(proxy)
        .tcp_nodelay(true)
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

async fn probe_url_status(client: &reqwest::Client, url: &str, blocked_codes: &[u16]) -> String {
    match client.get(url).send().await {
        Ok(resp) => {
            let code = resp.status().as_u16();
            if blocked_codes.contains(&code) {
                "Blocked".to_string()
            } else if code < 400 {
                "OK".to_string()
            } else {
                format!("HTTP {code}")
            }
        }
        Err(_) => "Fail".to_string(),
    }
}

pub async fn fetch_system_ip(state: &AppState) -> Result<Value, String> {
    let (connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    let client = if connected {
        build_active_socks_client(socks_port, 5)?
    } else {
        reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(5))
            .user_agent("SHINDESK-VPN/1.5")
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?
    };

    if let Ok(r) = client.get("https://ipwho.is/").send().await {
        if r.status().is_success() {
            if let Ok(v) = r.json::<Value>().await {
                if let Some(ip) = v.get("ip").and_then(|x| x.as_str()) {
                    return Ok(json!({
                        "ok": true,
                        "ip": ip,
                        "country": v.get("country").and_then(|x| x.as_str()).unwrap_or(""),
                        "country_code": v.get("country_code").and_then(|x| x.as_str()).unwrap_or(""),
                        "isp": v["connection"]["isp"].as_str().unwrap_or("")
                    }));
                }
            }
        }
    }

    let r2 = client
        .get("https://ipinfo.io/json")
        .send()
        .await
        .map_err(|e| format!("IP check failed: {e}"))?;
    let v2: Value = r2
        .json()
        .await
        .map_err(|e| format!("IP parse failed: {e}"))?;
    let ip = v2
        .get("ip")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "IP unavailable".to_string())?;
    let cc = v2.get("country").and_then(|x| x.as_str()).unwrap_or("");
    Ok(json!({
        "ok": true,
        "ip": ip,
        "country": cc,
        "country_code": cc,
        "isp": v2.get("org").and_then(|x| x.as_str()).unwrap_or("")
    }))
}

pub async fn check_active_services(state: &AppState) -> Result<Value, String> {
    let (connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    if !connected {
        return Err("Connect to a VPN server first.".to_string());
    }
    let client = build_active_socks_client(socks_port, 8)?;

    let ip_fut = async {
        match client.get("https://ipwho.is/").send().await {
            Ok(r) if r.status().is_success() => r.json::<Value>().await.ok(),
            _ => None,
        }
    };
    let gemini_fut = check_gemini(&client);
    let chatgpt_fut = probe_url_status(&client, "https://chatgpt.com/cdn-cgi/trace", &[403, 451]);
    let claude_fut = probe_url_status(&client, "https://claude.ai/cdn-cgi/trace", &[403, 451]);
    let museai_fut = probe_url_status(&client, "https://museai.pro/", &[403, 451]);
    let youtube_fut =
        probe_url_status(&client, "https://www.youtube.com/generate_204", &[403, 451]);
    let netflix_fut = probe_url_status(
        &client,
        "https://www.netflix.com/title/80018499",
        &[403, 404, 451],
    );

    let (ip_info, gemini, chatgpt, claude, museai, youtube, netflix) = tokio::join!(
        ip_fut,
        gemini_fut,
        chatgpt_fut,
        claude_fut,
        museai_fut,
        youtube_fut,
        netflix_fut
    );

    let exit_ip = ip_info
        .as_ref()
        .and_then(|v| v["ip"].as_str())
        .unwrap_or("Unknown")
        .to_string();
    let country = ip_info
        .as_ref()
        .and_then(|v| v["country"].as_str())
        .unwrap_or("Unknown")
        .to_string();
    let country_code = ip_info
        .as_ref()
        .and_then(|v| v["country_code"].as_str())
        .unwrap_or("")
        .to_string();
    let isp = ip_info
        .as_ref()
        .and_then(|v| v["connection"]["isp"].as_str())
        .unwrap_or("Unknown")
        .to_string();

    Ok(json!({
        "ip": exit_ip,
        "country": country,
        "country_code": country_code,
        "isp": isp,
        "services": {
            "gemini": gemini,
            "chatgpt": chatgpt,
            "claude": claude,
            "museai": museai,
            "youtube": youtube,
            "netflix": netflix
        }
    }))
}

pub async fn check_dns_leak(state: &AppState) -> Result<Value, String> {
    let (connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    if !connected {
        return Err("Connect to a VPN server first.".to_string());
    }
    let client = build_active_socks_client(socks_port, 8)?;
    let resp = client
        .get("https://edns.ip-api.com/json")
        .send()
        .await
        .map_err(|e| format!("DNS leak check failed: {e}"))?;
    let val: Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse DNS leak response: {e}"))?;
    let dns_ip = val["dns"]["ip"].as_str().unwrap_or("Unknown").to_string();
    let dns_geo = val["dns"]["geo"].as_str().unwrap_or("Unknown").to_string();
    let leaked = dns_geo.to_ascii_lowercase().contains("iran");
    Ok(json!({
        "dns_ip": dns_ip,
        "dns_geo": dns_geo,
        "leaked": leaked
    }))
}

pub async fn run_active_speedtest(state: &AppState) -> Result<Value, String> {
    let (connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    if !connected {
        return Err("Connect to a VPN server first.".to_string());
    }
    let client = build_active_socks_client(socks_port, 12)?;
    let url = "https://speed.cloudflare.com/__down?bytes=5000000";
    let start = Instant::now();
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Speedtest request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Speedtest endpoint returned HTTP {}", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Speedtest download failed: {e}"))?;
    let elapsed_ms = start.elapsed().as_millis().max(1) as u64;
    let mbps = ((bytes.len() as f64) * 8.0) / ((elapsed_ms as f64) / 1000.0) / 1_000_000.0;

    Ok(json!({
        "bytes": bytes.len(),
        "elapsed_ms": elapsed_ms,
        "mbps": (mbps * 100.0).round() / 100.0
    }))
}

pub async fn run_downdetector(state: &AppState) -> Result<Value, String> {
    let (connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    let client = if connected {
        build_active_socks_client(socks_port, 6)?
    } else {
        reqwest::Client::builder()
            .no_proxy()
            .tcp_nodelay(true)
            .timeout(Duration::from_secs(6))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
            .build()
            .map_err(|e| format!("HTTP client error: {e}"))?
    };

    let catalog: &[(&str, &str, &str)] = &[
        ("AI & Work", "Google", "https://www.google.com/generate_204"),
        ("AI & Work", "Gemini", "https://gemini.google.com/"),
        ("AI & Work", "ChatGPT", "https://chatgpt.com/cdn-cgi/trace"),
        ("AI & Work", "Claude", "https://claude.ai/cdn-cgi/trace"),
        ("AI & Work", "MuseAI", "https://museai.pro/"),
        ("AI & Work", "Perplexity", "https://www.perplexity.ai/"),
        ("AI & Work", "GitHub", "https://api.github.com/zen"),
        ("AI & Work", "Slack", "https://slack.com/"),
        ("AI & Work", "Notion", "https://www.notion.so/"),
        ("Education & Meetings", "ClassIn", "https://www.classin.com/"),
        ("Education & Meetings", "VooV Meeting", "https://voovmeeting.com/"),
        ("Education & Meetings", "Zoom", "https://zoom.us/"),
        ("Education & Meetings", "Google Meet", "https://meet.google.com/"),
        ("Education & Meetings", "Microsoft Teams", "https://teams.microsoft.com/"),
        ("Education & Meetings", "Skype", "https://www.skype.com/"),
        ("Social & Messaging", "Telegram", "https://api.telegram.org/"),
        ("Social & Messaging", "Instagram", "https://www.instagram.com/"),
        ("Social & Messaging", "WhatsApp", "https://web.whatsapp.com/"),
        ("Social & Messaging", "X (Twitter)", "https://x.com/"),
        ("Social & Messaging", "Discord", "https://discord.com/api/v9/experiments"),
        ("Social & Messaging", "Reddit", "https://www.reddit.com/"),
        ("Social & Messaging", "LinkedIn", "https://www.linkedin.com/"),
        ("Social & Messaging", "TikTok", "https://www.tiktok.com/"),
        ("Streaming & Gaming", "YouTube", "https://www.youtube.com/generate_204"),
        ("Streaming & Gaming", "Netflix", "https://www.netflix.com/title/80018499"),
        ("Streaming & Gaming", "Spotify", "https://open.spotify.com/"),
        ("Streaming & Gaming", "Twitch", "https://www.twitch.tv/"),
        ("Streaming & Gaming", "Cloudflare", "https://www.cloudflare.com/cdn-cgi/trace"),
        ("Streaming & Gaming", "Steam", "https://store.steampowered.com/"),
    ];

    let mut handles = Vec::with_capacity(catalog.len());
    for &(cat, name, url) in catalog {
        let c = client.clone();
        handles.push(tokio::spawn(async move {
            let t0 = Instant::now();
            match c.get(url).send().await {
                Ok(resp) => {
                    let ms = t0.elapsed().as_millis().max(1) as u64;
                    let code = resp.status().as_u16();
                    let status = if matches!(code, 403 | 451) {
                        "BLOCKED"
                    } else if code >= 500 {
                        "DOWN"
                    } else if ms > 1800 {
                        "SLOW"
                    } else {
                        "UP"
                    };
                    json!({
                        "category": cat,
                        "name": name,
                        "url": url,
                        "status": status,
                        "ms": ms,
                        "http_code": code
                    })
                }
                Err(_) => json!({
                    "category": cat,
                    "name": name,
                    "url": url,
                    "status": "DOWN",
                    "ms": Value::Null,
                    "http_code": Value::Null
                }),
            }
        }));
    }

    let mut services = Vec::with_capacity(handles.len());
    for h in handles {
        if let Ok(v) = h.await {
            services.push(v);
        }
    }

    Ok(json!({
        "via": if connected { "VPN" } else { "Direct" },
        "checked_at": now_secs(),
        "services": services
    }))
}
