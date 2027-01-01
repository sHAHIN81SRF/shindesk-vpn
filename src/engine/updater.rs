use futures_util::StreamExt;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, UNIX_EPOCH};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use super::config::{
    exe_dir, gen_id, resolve_app_dir, resolve_core_dir, resolve_tun2proxy_path, resolve_tun_path,
    resolve_wintun_path, CoreAssetInfo,
};
use super::{connect_vpn_inner, disconnect_vpn_inner, AppState, CACHED_VERSIONS, CREATE_NO_WINDOW};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Clone, Default)]
pub struct UpdateDownloadStatus {
    pub in_progress: bool,
    pub ready_to_install: bool,
    pub verified: bool,
    pub percent: u8,
    pub downloaded: u64,
    pub total: u64,
    pub version: String,
    pub error: Option<String>,
    #[serde(skip)]
    pub file_path: Option<PathBuf>,
}

pub fn resolve_asset_dir(core_path: &Path) -> PathBuf {
    if let Some(dir) = core_path.parent() {
        if !dir.as_os_str().is_empty() && dir.exists() {
            return dir.to_path_buf();
        }
    }
    resolve_core_dir()
}

pub(crate) fn probe_binary_version(bin: &Path, arg: &str) -> String {
    if !bin.exists() {
        return "Not found".to_string();
    }
    let mut cmd = std::process::Command::new(bin);
    cmd.arg(arg).stdin(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    match cmd.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let first = text
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or("");
            if first.is_empty() {
                let err = String::from_utf8_lossy(&out.stderr);
                err.lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty())
                    .unwrap_or("Ready")
                    .to_string()
            } else {
                first
                    .split('(')
                    .next()
                    .unwrap_or(first)
                    .trim()
                    .to_string()
            }
        }
        Err(_) => "Unknown".to_string(),
    }
}

pub(crate) fn clear_cached_versions() {
    if let Some(m) = CACHED_VERSIONS.get() {
        *m.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

fn file_meta_info(path: &Path) -> (bool, u64, Option<u64>) {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => {
            let modified = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs());
            (true, m.len(), modified)
        }
        _ => (false, 0, None),
    }
}

pub fn get_core_asset_info(
    core_path: &Path,
    tun_path: Option<&Path>,
    tun2proxy_path: Option<&Path>,
    wintun_path: Option<&Path>,
) -> CoreAssetInfo {
    let eff_tun = tun_path
        .map(|p| p.to_path_buf())
        .or_else(resolve_tun_path);
    let eff_t2p = tun2proxy_path
        .map(|p| p.to_path_buf())
        .or_else(resolve_tun2proxy_path);
    let eff_wt = wintun_path
        .map(|p| p.to_path_buf())
        .or_else(resolve_wintun_path);

    let cache = CACHED_VERSIONS.get_or_init(|| std::sync::Mutex::new(None));
    let (xray_ver, tun_ver, t2p_ver) = {
        let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref v) = *guard {
            v.clone()
        } else {
            let xv = probe_binary_version(core_path, "version");
            let tv = eff_tun
                .as_deref()
                .map(|p| probe_binary_version(p, "-version"))
                .unwrap_or_else(|| "Not found".to_string());
            let pv = eff_t2p
                .as_deref()
                .map(|p| probe_binary_version(p, "--version"))
                .unwrap_or_else(|| "Not found".to_string());
            *guard = Some((xv.clone(), tv.clone(), pv.clone()));
            (xv, tv, pv)
        }
    };

    let asset_dir = resolve_asset_dir(core_path);
    let (geoip_exists, geoip_size, geoip_updated) = file_meta_info(&asset_dir.join("geoip.dat"));
    let (geosite_exists, geosite_size, geosite_updated) =
        file_meta_info(&asset_dir.join("geosite.dat"));

    CoreAssetInfo {
        xray_version: xray_ver,
        tun_version: tun_ver,
        tun2proxy_version: t2p_ver,
        wintun_exists: eff_wt.map(|p| p.exists()).unwrap_or(false),
        geoip_exists,
        geoip_size,
        geoip_updated,
        geosite_exists,
        geosite_size,
        geosite_updated,
    }
}

fn build_updater_client(use_proxy: bool, socks_port: u16) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .user_agent("SHINDESK-VPN/1.5");
    if use_proxy {
        let proxy = reqwest::Proxy::all(format!("socks5h://127.0.0.1:{socks_port}"))
            .map_err(|e| format!("Failed to configure download proxy: {e}"))?;
        builder = builder.proxy(proxy);
    } else {
        builder = builder.no_proxy();
    }
    builder
        .build()
        .map_err(|e| format!("Failed to create download client: {e}"))
}

pub async fn update_geo_files(
    state: &AppState,
    source: &str,
    use_proxy: bool,
) -> Result<CoreAssetInfo, String> {
    let (vpn_connected, socks_port) = {
        let mgr = state.vpn.lock().await;
        (mgr.status.connected, mgr.status.socks_port)
    };
    let via_proxy = use_proxy && vpn_connected;
    let client = build_updater_client(via_proxy, socks_port)?;

    let (geoip_url, geosite_url) = if source == "loyalsoldier" {
        (
            "https://github.com/Loyalsoldier/v2ray-rules-dat/releases/latest/download/geoip.dat",
            "https://github.com/Loyalsoldier/v2ray-rules-dat/releases/latest/download/geosite.dat",
        )
    } else {
        (
            "https://github.com/chocolate4u/Iran-v2ray-rules/releases/latest/download/geoip.dat",
            "https://github.com/chocolate4u/Iran-v2ray-rules/releases/latest/download/geosite.dat",
        )
    };

    let asset_dir = resolve_asset_dir(&state.core_path);
    let _ = tokio::fs::create_dir_all(&asset_dir).await;

    for (name, url) in [("geoip.dat", geoip_url), ("geosite.dat", geosite_url)] {
        let resp = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Failed to download {name}: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Server returned {} for {name}.", resp.status()));
        }
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| format!("Failed to read {name}: {e}"))?;
        if bytes.len() < 50_000 {
            return Err(format!("Downloaded {name} is invalid (unexpected size)."));
        }
        let dest = asset_dir.join(name);
        let tmp = asset_dir.join(format!("{name}.tmp"));
        tokio::fs::write(&tmp, &bytes)
            .await
            .map_err(|e| format!("Failed to save {name}: {e}"))?;
        if tokio::fs::rename(&tmp, &dest).await.is_err() {
            tokio::fs::write(&dest, &bytes)
                .await
                .map_err(|e| format!("Failed to replace {name}: {e}"))?;
            let _ = tokio::fs::remove_file(&tmp).await;
        }
    }

    let core_path = state.core_path.clone();
    let info = tokio::task::spawn_blocking(move || get_core_asset_info(&core_path, None, None, None))
        .await
        .map_err(|e| format!("Failed to read core info: {e}"))?;
    Ok(info)
}

async fn download_and_extract_github_zip_exe(
    state: &AppState,
    repo: &str,
    asset_substr: &str,
    exe_candidates: &[&str],
    dest_filename: &str,
    use_proxy: bool,
) -> Result<(String, CoreAssetInfo), String> {
    if !cfg!(windows) {
        return Err("Automatic core updates are only available on Windows.".to_string());
    }

    let (vpn_connected, socks_port, active_server_id, active_mode) = {
        let mgr = state.vpn.lock().await;
        (
            mgr.status.connected,
            mgr.status.socks_port,
            mgr.status.server_id.clone(),
            mgr.status.mode.clone(),
        )
    };
    let via_proxy = use_proxy && vpn_connected;
    let client = build_updater_client(via_proxy, socks_port)?;

    let release: Value = client
        .get(format!("https://api.github.com/repos/{repo}/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed to check {repo} release: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Invalid release JSON: {e}"))?;

    let tag = release
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("latest")
        .to_string();

    let download_url = release
        .get("assets")
        .and_then(|v| v.as_array())
        .and_then(|arr| {
            arr.iter().find_map(|a| {
                let name = a.get("name")?.as_str()?;
                if name.to_ascii_lowercase().contains(&asset_substr.to_ascii_lowercase())
                    && name.to_ascii_lowercase().ends_with(".zip")
                {
                    a.get("browser_download_url")?.as_str().map(String::from)
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| format!("Matching Windows asset not found in {repo}."))?;

    let bytes = client
        .get(&download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("Read failed: {e}"))?;

    let tmp_dir = std::env::temp_dir().join(gen_id("pd_core_upd"));
    tokio::fs::create_dir_all(&tmp_dir)
        .await
        .map_err(|e| format!("Temp dir error: {e}"))?;
    let zip_path = tmp_dir.join("pkg.zip");
    tokio::fs::write(&zip_path, &bytes)
        .await
        .map_err(|e| format!("Write temp error: {e}"))?;

    let tmp_dir_cl = tmp_dir.clone();
    let zip_cl = zip_path.clone();
    let cands: Vec<String> = exe_candidates.iter().map(|s| s.to_string()).collect();
    let extracted_bin = tokio::task::spawn_blocking(move || -> Result<PathBuf, String> {
        let mut tar = std::process::Command::new("tar.exe");
        tar.args([
            "-xf",
            zip_cl.to_str().unwrap_or(""),
            "-C",
            tmp_dir_cl.to_str().unwrap_or(""),
        ]);
        #[cfg(windows)]
        tar.creation_flags(CREATE_NO_WINDOW);
        if !tar.status().map(|s| s.success()).unwrap_or(false) {
            let ps = format!(
                "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                zip_cl.to_string_lossy().replace('\'', "''"),
                tmp_dir_cl.to_string_lossy().replace('\'', "''")
            );
            let mut psc = std::process::Command::new("powershell");
            psc.args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps]);
            #[cfg(windows)]
            psc.creation_flags(CREATE_NO_WINDOW);
            let _ = psc.status();
        }
        // Locate binary recursively (up to 2 levels)
        let mut dirs = vec![tmp_dir_cl.clone()];
        if let Ok(rd) = std::fs::read_dir(&tmp_dir_cl) {
            for e in rd.flatten() {
                if e.path().is_dir() {
                    dirs.push(e.path());
                }
            }
        }
        for d in dirs {
            for cand in &cands {
                let p = d.join(cand);
                if p.exists() {
                    return Ok(p);
                }
            }
        }
        Err("Executable not found in downloaded archive.".to_string())
    })
    .await
    .map_err(|e| format!("Extract error: {e}"))??;

    let reconnect_srv = if vpn_connected {
        let _ = disconnect_vpn_inner(state).await;
        let data = state.store.lock().await;
        active_server_id.and_then(|id| data.servers.iter().find(|s| s.id == id).cloned())
    } else {
        None
    };

    let core_dir = resolve_asset_dir(&state.core_path);
    let _ = tokio::fs::create_dir_all(&core_dir).await;
    let target_bin = core_dir.join(dest_filename);
    let bak = target_bin.with_extension("exe.bak");
    let _ = tokio::fs::remove_file(&bak).await;
    if target_bin.exists() {
        let _ = tokio::fs::rename(&target_bin, &bak).await;
    }
    if let Err(e) = tokio::fs::copy(&extracted_bin, &target_bin).await {
        let _ = tokio::fs::rename(&bak, &target_bin).await;
        let _ = tokio::fs::remove_dir_all(&tmp_dir).await;
        return Err(format!("Copy failed: {e}"));
    }
    let _ = tokio::fs::remove_file(&bak).await;
    let _ = tokio::fs::remove_dir_all(&tmp_dir).await;

    clear_cached_versions();
    state.push_log(format!("Updated {dest_filename} ({tag})."));

    if let Some(srv) = reconnect_srv {
        let _ = connect_vpn_inner(state, &srv, Some(&active_mode)).await;
    }

    let cp = state.core_path.clone();
    let info = tokio::task::spawn_blocking(move || get_core_asset_info(&cp, None, None, None))
        .await
        .map_err(|e| format!("Core info error: {e}"))?;
    Ok((tag, info))
}

pub async fn update_xray_core(
    state: &AppState,
    use_proxy: bool,
) -> Result<(String, CoreAssetInfo), String> {
    download_and_extract_github_zip_exe(
        state,
        "XTLS/Xray-core",
        "Xray-windows-64",
        &["xray.exe"],
        "pd-core.exe",
        use_proxy,
    )
    .await
}

pub async fn update_tun2proxy_core(
    state: &AppState,
    use_proxy: bool,
) -> Result<(String, CoreAssetInfo), String> {
    download_and_extract_github_zip_exe(
        state,
        "tun2proxy/tun2proxy",
        "x86_64-pc-windows-msvc",
        &["tun2proxy-bin.exe", "tun2proxy.exe"],
        "pd-tun2proxy.exe",
        use_proxy,
    )
    .await
}

pub async fn update_tun2socks_core(
    state: &AppState,
    use_proxy: bool,
) -> Result<(String, CoreAssetInfo), String> {
    download_and_extract_github_zip_exe(
        state,
        "xjasonlyu/tun2socks",
        "windows-amd64",
        &["tun2socks-windows-amd64.exe", "tun2socks.exe"],
        "pd-tun2socks.exe",
        use_proxy,
    )
    .await
}

/// Silently verifies core assets on launch and downloads only missing files in the background.
pub async fn auto_verify_and_download_missing_assets(state: AppState) {
    if !cfg!(windows) {
        return;
    }
    let asset_dir = resolve_asset_dir(&state.core_path);
    if !state.core_path.exists() {
        state.push_log("Missing Xray-core detected — downloading automatically...");
        match update_xray_core(&state, false).await {
            Ok((tag, _)) => state.push_log(format!("Auto-downloaded Xray-core ({tag}).")),
            Err(e) => state.push_log(format!("Auto-download Xray-core failed: {e}")),
        }
    }
    if resolve_tun2proxy_path().is_none() {
        state.push_log("Missing tun2proxy detected — downloading automatically...");
        match update_tun2proxy_core(&state, false).await {
            Ok((tag, _)) => state.push_log(format!("Auto-downloaded tun2proxy ({tag}).")),
            Err(e) => state.push_log(format!("Auto-download tun2proxy failed: {e}")),
        }
    }
    if resolve_tun_path().is_none() {
        state.push_log("Missing tun2socks detected — downloading automatically...");
        match update_tun2socks_core(&state, false).await {
            Ok((tag, _)) => state.push_log(format!("Auto-downloaded tun2socks ({tag}).")),
            Err(e) => state.push_log(format!("Auto-download tun2socks failed: {e}")),
        }
    }
    if !asset_dir.join("geoip.dat").exists() || !asset_dir.join("geosite.dat").exists() {
        state.push_log("Missing GeoIP/GeoSite files detected — downloading automatically...");
        let src = { state.store.lock().await.settings.geo_source.clone() };
        match update_geo_files(&state, &src, false).await {
            Ok(_) => state.push_log("Auto-downloaded GeoIP/GeoSite files."),
            Err(e) => state.push_log(format!("Auto-download Geo files failed: {e}")),
        }
    }
}

fn version_tuple(v: &str) -> (u32, u32, u32) {
    let low = v.trim().to_ascii_lowercase();
    let clean = low
        .trim_start_matches("android-v")
        .trim_start_matches("win-v")
        .trim_start_matches('v');
    let mut parts = clean.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

fn is_windows_release_tag(tag: &str) -> bool {
    let low = tag.trim().to_ascii_lowercase();
    if low.is_empty()
        || low.starts_with("android")
        || low.starts_with("apk")
        || low.starts_with("macos")
        || low.starts_with("linux")
    {
        return false;
    }
    low.starts_with("win-v") || low.starts_with('v')
}

pub async fn check_app_github_update(state: &AppState) -> Result<Value, String> {
    let (repo, connected, socks_port) = {
        let d = state.store.lock().await;
        let m = state.vpn.lock().await;
        (
            d.settings.github_repo.clone(),
            m.status.connected,
            m.status.socks_port,
        )
    };
    let client = build_updater_client(connected, socks_port)?;
    let resp = client
        .get(format!("https://api.github.com/repos/{repo}/releases?per_page=30"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Failed to check GitHub updates: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub release check returned error: {}", resp.status()));
    }
    let releases: Vec<Value> = resp
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

    // Strictly select only Windows desktop releases (never Android APKs)
    let mut candidates: Vec<(Value, (u32, u32, u32))> = releases
        .into_iter()
        .filter_map(|rel| {
            if rel.get("draft").and_then(|v| v.as_bool()).unwrap_or(false)
                || rel.get("prerelease").and_then(|v| v.as_bool()).unwrap_or(false)
            {
                return None;
            }
            let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
            if !is_windows_release_tag(tag) {
                return None;
            }
            let has_exe = rel
                .get("assets")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter().any(|x| {
                        x.get("name")
                            .and_then(|n| n.as_str())
                            .map(|n| n.to_ascii_lowercase().ends_with(".exe"))
                            .unwrap_or(false)
                    })
                })
                .unwrap_or(false);
            if !has_exe {
                return None;
            }
            let ver = version_tuple(tag);
            Some((rel, ver))
        })
        .collect();

    candidates.sort_by(|a, b| b.1.cmp(&a.1));
    let win_rel = candidates.into_iter().next().map(|(rel, _)| rel);

    let Some(rel) = win_rel else {
        return Ok(json!({
            "update_available": false,
            "current_version": APP_VERSION,
            "latest_version": APP_VERSION,
            "download_url": Value::Null,
            "sha256_url": Value::Null,
            "release_notes": ""
        }));
    };

    let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    let latest_ver = tag
        .trim_start_matches("win-v")
        .trim_start_matches('v')
        .to_string();
    let update_available = version_tuple(&latest_ver) > version_tuple(APP_VERSION);

    let mut download_url: Option<String> = None;
    let mut sha256_url: Option<String> = None;
    if let Some(arr) = rel.get("assets").and_then(|v| v.as_array()) {
        for a in arr {
            let Some(name) = a.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(url) = a.get("browser_download_url").and_then(|v| v.as_str()) else {
                continue;
            };
            let low_name = name.to_ascii_lowercase();
            if low_name.ends_with(".exe") {
                if download_url.is_none() || low_name.contains("shindesk_vpn_setup") {
                    download_url = Some(url.to_string());
                }
            } else if low_name.ends_with(".exe.sha256") || low_name.ends_with(".sha256") {
                if sha256_url.is_none() || low_name.contains("shindesk_vpn_setup") {
                    sha256_url = Some(url.to_string());
                }
            }
        }
    }

    Ok(json!({
        "update_available": update_available && download_url.is_some(),
        "current_version": APP_VERSION,
        "latest_version": latest_ver,
        "download_url": download_url,
        "sha256_url": sha256_url,
        "release_notes": rel.get("body").and_then(|v| v.as_str()).unwrap_or(""),
        "html_url": rel.get("html_url").and_then(|v| v.as_str()).unwrap_or("")
    }))
}

pub async fn start_app_update_download(
    state: AppState,
    download_url: String,
    sha256_url: Option<String>,
    version: String,
) -> Result<(), String> {
    if !download_url.starts_with("https://github.com/")
        && !download_url.starts_with("https://objects.githubusercontent.com/")
    {
        return Err("Update URL must point to GitHub Releases.".to_string());
    }
    {
        let mut st = state
            .update_dl
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if st.in_progress {
            return Ok(());
        }
        *st = UpdateDownloadStatus {
            in_progress: true,
            ready_to_install: false,
            verified: false,
            percent: 0,
            downloaded: 0,
            total: 0,
            version: version.clone(),
            error: None,
            file_path: None,
        };
    }

    tokio::spawn(async move {
        let (connected, socks_port) = {
            let m = state.vpn.lock().await;
            (m.status.connected, m.status.socks_port)
        };
        let res: Result<(PathBuf, bool), String> = async {
            let client = build_updater_client(connected, socks_port)?;
            let expected_sha = if let Some(ref surl) = sha256_url {
                if let Ok(r) = client.get(surl).send().await {
                    r.text()
                        .await
                        .ok()
                        .and_then(|t| t.split_whitespace().next().map(|s| s.to_ascii_lowercase()))
                } else {
                    None
                }
            } else {
                None
            };

            let resp = client
                .get(&download_url)
                .send()
                .await
                .map_err(|e| format!("Failed to download installer: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("Installer download HTTP error: {}", resp.status()));
            }
            let total = resp.content_length().unwrap_or(0);
            {
                let mut st = state.update_dl.lock().unwrap_or_else(|e| e.into_inner());
                st.total = total;
            }

            let out_path = std::env::temp_dir().join(format!("{}.exe", gen_id("SHINDESK_VPN_Update")));
            let mut file = tokio::fs::File::create(&out_path)
                .await
                .map_err(|e| format!("Failed to create temp installer: {e}"))?;

            let mut hasher = Sha256::new();
            let mut downloaded: u64 = 0;
            let mut stream = resp.bytes_stream();
            use tokio::io::AsyncWriteExt;

            while let Some(chunk) = stream.next().await {
                let bytes = chunk.map_err(|e| format!("Download interrupted: {e}"))?;
                hasher.update(&bytes);
                file.write_all(&bytes)
                    .await
                    .map_err(|e| format!("Failed writing installer: {e}"))?;
                downloaded += bytes.len() as u64;
                let pct = if total > 0 {
                    ((downloaded.saturating_mul(100)) / total).min(99) as u8
                } else {
                    50
                };
                let mut st = state.update_dl.lock().unwrap_or_else(|e| e.into_inner());
                st.downloaded = downloaded;
                st.percent = pct;
            }
            file.flush()
                .await
                .map_err(|e| format!("Failed to save installer: {e}"))?;

            if downloaded < 500_000 {
                let _ = tokio::fs::remove_file(&out_path).await;
                return Err("Downloaded installer appears incomplete.".to_string());
            }

            let mut verified = false;
            if let Some(exp) = expected_sha {
                let got = format!("{:x}", hasher.finalize());
                if exp.len() == 64 && got != exp {
                    let _ = tokio::fs::remove_file(&out_path).await;
                    return Err("Installer SHA-256 verification failed.".to_string());
                }
                verified = exp.len() == 64;
            }
            Ok((out_path, verified))
        }
        .await;

        let mut st = state.update_dl.lock().unwrap_or_else(|e| e.into_inner());
        st.in_progress = false;
        match res {
            Ok((path, verified)) => {
                st.percent = 100;
                st.ready_to_install = true;
                st.verified = verified;
                st.file_path = Some(path);
            }
            Err(e) => {
                st.error = Some(e);
            }
        }
    });

    Ok(())
}

pub fn launch_downloaded_update(state: &AppState) -> Result<(), String> {
    let path = {
        let st = state.update_dl.lock().unwrap_or_else(|e| e.into_inner());
        st.file_path.clone()
    }
    .ok_or_else(|| "No downloaded update installer found.".to_string())?;

    if !path.exists() {
        return Err("No downloaded update installer found.".to_string());
    }

    #[cfg(windows)]
    {
        std::process::Command::new(&path)
            .args(["/SILENT", "/CLOSEAPPLICATIONS", "/RESTARTAPPLICATIONS"])
            .spawn()
            .map_err(|e| format!("Failed to launch updater: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Installer launch is only supported on Windows.".to_string())
    }
}

pub fn prepare_and_launch_clean_uninstall() -> Result<(), String> {
    #[cfg(windows)]
    {
        let install_dir = exe_dir().ok_or_else(|| "Install directory could not be resolved.".to_string())?;
        let app_data_dir = resolve_app_dir();
        let ps_path = std::env::temp_dir().join(format!("{}.ps1", gen_id("shindesk_clean_uninst")));
        let script = format!(
            "Start-Sleep -Milliseconds 900\n\
             foreach ($img in @('ProxyDesk.exe','pd-core.exe','pd-tun2proxy.exe','pd-tun2socks.exe','pd-tun.exe')) {{\n\
               taskkill /F /IM $img /T 2>$null | Out-Null\n\
             }}\n\
             schtasks /Delete /TN 'SHINDESK_VPN_AutoStart' /F 2>$null | Out-Null\n\
             schtasks /Delete /TN 'SHINDESK_VPN_SubUpdate' /F 2>$null | Out-Null\n\
             $uninst = Join-Path '{}' 'uninst.exe'\n\
             if (Test-Path $uninst) {{ Start-Process -FilePath $uninst -ArgumentList '/S' -Wait }}\n\
             Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue\n\
             Remove-Item -LiteralPath '{}' -Recurse -Force -ErrorAction SilentlyContinue\n",
            install_dir.to_string_lossy().replace('\'', "''"),
            app_data_dir.to_string_lossy().replace('\'', "''"),
            install_dir.to_string_lossy().replace('\'', "''"),
        );
        std::fs::write(&ps_path, script)
            .map_err(|e| format!("Failed to prepare uninstall script: {e}"))?;
        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                ps_path.to_str().unwrap_or(""),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed to start clean uninstall: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Clean uninstall is only supported on Windows.".to_string())
    }
}
