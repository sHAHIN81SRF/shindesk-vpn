#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod engine;

use api::{build_router, pick_best_server, theme_from_str, ServerState};
use axum::Router;
use engine::*;
use http_body_util::BodyExt;
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::{Duration, Instant};
#[cfg(windows)]
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Icon as WindowIcon, Theme, WindowBuilder},
};
use tokio::sync::{mpsc, Mutex};
use tower::ServiceExt;
#[cfg(windows)]
use tray_icon::{
    Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
};
use wry::{WebContext, WebViewBuilder};

const EMBEDDED_ICON: &[u8] = include_bytes!("../assets/icon.ico");

pub enum AppEvent {
    SetTheme(Theme),
    ShowWindow,
    ToggleTrayPopup(f64, f64),
    VpnChanged(bool),
    ToggleVpn,
    WinMinimize,
    WinMaximize,
    WinCloseToTray,
    WinDrag,
    Quit,
}

enum BackendCmd {
    ToggleVpn,
}

fn load_window_icon() -> Option<WindowIcon> {
    let img = image::load_from_memory_with_format(EMBEDDED_ICON, image::ImageFormat::Ico).ok()?;
    let rgba = img.into_rgba8();
    let (w, h) = rgba.dimensions();
    WindowIcon::from_rgba(rgba.into_raw(), w, h).ok()
}

#[cfg(windows)]
fn load_tray_icon(connected: bool) -> Option<TrayIconImage> {
    let img = image::load_from_memory_with_format(EMBEDDED_ICON, image::ImageFormat::Ico).ok()?;
    let mut rgba = img.into_rgba8();
    let (w, h) = rgba.dimensions();
    // Luminance-masked tint: vivid coral-red when connected, neutral slate-gray when disconnected,
    // preserving the crisp white center shield emblem.
    let (tr, tg, tb) = if connected {
        (225.0f32, 29.0f32, 72.0f32)
    } else {
        (100.0f32, 116.0f32, 139.0f32)
    };
    for p in rgba.pixels_mut() {
        if p[3] == 0 {
            continue;
        }
        let lum = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) / 255.0;
        // Keep bright white foreground pixels sharp white; tint mid/dark badge background
        let white_mix = ((lum - 0.72) / 0.28).clamp(0.0, 1.0);
        let r = tr * (1.0 - white_mix) + 255.0 * white_mix;
        let g = tg * (1.0 - white_mix) + 255.0 * white_mix;
        let b = tb * (1.0 - white_mix) + 255.0 * white_mix;
        p[0] = r.round().clamp(0.0, 255.0) as u8;
        p[1] = g.round().clamp(0.0, 255.0) as u8;
        p[2] = b.round().clamp(0.0, 255.0) as u8;
    }
    TrayIconImage::from_rgba(rgba.into_raw(), w, h).ok()
}

#[cfg(windows)]
fn apply_win11_rounded_corners(hwnd_isize: isize) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    unsafe {
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2
        let pref: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd_isize as *mut std::ffi::c_void,
            33,
            &pref as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(windows)]
fn bring_hwnd_to_front(hwnd_isize: isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
    unsafe {
        let _ = SetForegroundWindow(hwnd_isize as *mut std::ffi::c_void);
    }
}

#[cfg(windows)]
fn prompt_missing_webview2(details: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDYES, MB_ICONWARNING, MB_YESNO};
    let msg = format!(
        "Microsoft Edge WebView2 Runtime is not installed on this Windows system.\n\nDetails: {details}\n\nOpen the official Microsoft download page now?"
    );
    let wide_msg: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
    let wide_title: Vec<u16> = "SHINDESK VPN - WebView2 Required"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let ans = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_YESNO | MB_ICONWARNING,
        )
    };
    if ans == IDYES {
        let _ = open_url_in_browser("https://go.microsoft.com/fwlink/p/?LinkId=2124703");
    }
}

#[cfg(windows)]
fn spawn_global_hotkey_listener(proxy: EventLoopProxy<AppEvent>) {
    std::thread::spawn(move || {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
            RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
        unsafe {
            if RegisterHotKey(
                std::ptr::null_mut(),
                1,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                0x56,
            ) == 0
            {
                return;
            }
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY && msg.wParam == 1 {
                    let _ = proxy.send_event(AppEvent::ToggleVpn);
                }
            }
        }
    });
}

fn attach_custom_protocol(
    builder: WebViewBuilder<'_>,
    router: Router,
    rt_handle: tokio::runtime::Handle,
) -> WebViewBuilder<'_> {
    builder.with_asynchronous_custom_protocol(
        "shindesk".to_string(),
        move |_webview_id, request, responder| {
        let router = router.clone();
        rt_handle.spawn(async move {
            let uri = request.uri();
            let path_and_query = uri
                .path_and_query()
                .map(|pq| pq.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("/");

            let mut req_builder = axum::http::Request::builder()
                .method(request.method().as_str())
                .uri(path_and_query);

            for (k, v) in request.headers() {
                if let Ok(val_str) = v.to_str() {
                    req_builder = req_builder.header(k.as_str(), val_str);
                }
            }

            let axum_req = match req_builder.body(axum::body::Body::from(request.body().clone())) {
                Ok(r) => r,
                Err(_) => {
                    let fallback = wry::http::Response::builder()
                        .status(400)
                        .body(Cow::Borrowed(&b"Bad Request"[..]))
                        .unwrap();
                    responder.respond(fallback);
                    return;
                }
            };

            match router.oneshot(axum_req).await {
                Ok(axum_resp) => {
                    let status = axum_resp.status().as_u16();
                    let headers = axum_resp.headers().clone();
                    let body_bytes = axum_resp
                        .into_body()
                        .collect()
                        .await
                        .map(|c| c.to_bytes().to_vec())
                        .unwrap_or_default();

                    let mut resp_builder = wry::http::Response::builder().status(status);
                    for (k, v) in &headers {
                        resp_builder = resp_builder.header(k.as_str(), v.as_bytes());
                    }
                    let wry_resp = resp_builder
                        .body(Cow::Owned(body_bytes))
                        .unwrap_or_else(|_| {
                            wry::http::Response::builder()
                                .status(500)
                                .body(Cow::Borrowed(&b"Internal Error"[..]))
                                .unwrap()
                        });
                    responder.respond(wry_resp);
                }
                Err(_) => {
                    let err_resp = wry::http::Response::builder()
                        .status(500)
                        .body(Cow::Borrowed(&b"Router Error"[..]))
                        .unwrap();
                    responder.respond(err_resp);
                }
            }
        });
    })
}

fn start_backend(
    cleanup: Arc<CleanupState>,
    event_tx: EventLoopProxy<AppEvent>,
) -> (
    Router,
    tokio::runtime::Handle,
    Theme,
    mpsc::UnboundedSender<BackendCmd>,
) {
    let (tx, rx) = std::sync::mpsc::channel();
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<BackendCmd>();
    std::thread::spawn(move || {
        let workers = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 4))
            .unwrap_or(2);
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(workers)
            .enable_all()
            .build()
            .expect("failed to build runtime");
        let handle = rt.handle().clone();

        rt.block_on(async move {
            let data_path = resolve_data_path();
            let core_path = resolve_core_path();
            let is_admin = check_is_admin();

            let initial_data = load_data(&data_path);
            let initial_theme = theme_from_str(&initial_data.settings.theme);
            let init_mode = initial_data.settings.connection_mode.clone();
            let socks_port = initial_data.settings.socks_port;
            let http_port = initial_data.settings.http_port;
            let auto_connect = initial_data.settings.auto_connect;

            let api_token = Arc::new(generate_session_token());

            let app_state = AppState {
                store: Arc::new(Mutex::new(initial_data)),
                vpn: Arc::new(Mutex::new(VpnManager::new(&init_mode, socks_port, http_port))),
                op_lock: Arc::new(Mutex::new(())),
                cleanup,
                traffic: Arc::new(TrafficCounters::new()),
                sub_rev: Arc::new(AtomicU64::new(0)),
                test_jobs: Arc::new(std::sync::Mutex::new(HashMap::new())),
                update_dl: Arc::new(std::sync::Mutex::new(UpdateDownloadStatus::default())),
                data_path,
                core_path,
                is_admin,
                logs: Arc::new(std::sync::Mutex::new(VecDeque::with_capacity(300))),
            };
            app_state.push_log("SHINDESK VPN started.");

            // Auto-verify & download any missing core/geo assets silently in background
            tokio::spawn(auto_verify_and_download_missing_assets(app_state.clone()));

            // Auto-connect on launch if enabled
            if auto_connect {
                let ac_app = app_state.clone();
                let ac_ev = event_tx.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(600)).await;
                    let target = {
                        let data = ac_app.store.lock().await;
                        data.settings
                            .last_server_id
                            .as_deref()
                            .and_then(|lid| data.servers.iter().find(|s| s.id == lid).cloned())
                            .or_else(|| pick_best_server(&data.servers))
                    };
                    if let Some(srv) = target {
                        if connect_vpn_inner(&ac_app, &srv, None).await.is_ok() {
                            let _ = ac_ev.send_event(AppEvent::VpnChanged(true));
                        }
                    }
                });
            }

            // Global Hotkey / Tray toggle handler
            let cmd_app = app_state.clone();
            let cmd_ev = event_tx.clone();
            tokio::spawn(async move {
                while let Some(cmd) = cmd_rx.recv().await {
                    match cmd {
                        BackendCmd::ToggleVpn => {
                            let (connected, hotkey_ok) = {
                                let c = cmd_app.vpn.lock().await.status.connected;
                                let hk = cmd_app.store.lock().await.settings.hotkey_enabled;
                                (c, hk)
                            };
                            if !hotkey_ok && !connected {
                                continue;
                            }
                            if connected {
                                let _ = disconnect_vpn_inner(&cmd_app).await;
                                let _ = cmd_ev.send_event(AppEvent::VpnChanged(false));
                            } else {
                                let target = {
                                    let data = cmd_app.store.lock().await;
                                    data.settings
                                        .last_server_id
                                        .as_deref()
                                        .and_then(|lid| {
                                            data.servers.iter().find(|s| s.id == lid).cloned()
                                        })
                                        .or_else(|| pick_best_server(&data.servers))
                                };
                                if let Some(srv) = target {
                                    if connect_vpn_inner(&cmd_app, &srv, None).await.is_ok() {
                                        let _ = cmd_ev.send_event(AppEvent::VpnChanged(true));
                                    }
                                }
                            }
                        }
                    }
                }
            });

            // Auto-update subscriptions (on launch + every N hours)
            let sub_app = app_state.clone();
            tokio::spawn(async move {
                let mut first_run = true;
                loop {
                    if first_run {
                        tokio::time::sleep(Duration::from_secs(4)).await;
                    } else {
                        tokio::time::sleep(Duration::from_secs(900)).await;
                    }
                    let (hours, subs, socks_port, connected, ua) = {
                        let data = sub_app.store.lock().await;
                        let mgr = sub_app.vpn.lock().await;
                        (
                            data.settings.sub_auto_update_hours,
                            data.subscriptions.clone(),
                            mgr.status.socks_port,
                            mgr.status.connected,
                            data.settings.sub_user_agent.clone(),
                        )
                    };
                    if hours == 0 || subs.is_empty() {
                        first_run = false;
                        continue;
                    }
                    let interval_secs = (hours as u64) * 3600;
                    let now = now_secs();
                    let mut any_updated = false;
                    for sub in subs {
                        if !first_run && now.saturating_sub(sub.last_updated) < interval_secs {
                            continue;
                        }
                        let use_proxy = sub.use_proxy && connected;
                        if let Ok(fetched) = fetch_subscription(
                            &sub.url,
                            use_proxy,
                            sub.allow_insecure,
                            connected,
                            socks_port,
                            &ua,
                        )
                        .await
                        {
                            let mut data = sub_app.store.lock().await;
                            let (_, _, _) = merge_sub_servers(&mut data, &sub.id, &fetched.uris);
                            if let Some(s) = data.subscriptions.iter_mut().find(|x| x.id == sub.id)
                            {
                                s.last_updated = now_secs();
                                if fetched.usage.is_some() {
                                    s.usage = fetched.usage;
                                }
                            }
                            recount_subscriptions(&mut data);
                            save_data(&sub_app.data_path, &data).await;
                            sub_app.push_log(format!("Auto-updated subscription: {}", sub.name));
                            any_updated = true;
                        }
                    }
                    if any_updated {
                        sub_app
                            .sub_rev
                            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    first_run = false;
                }
            });

            // Untrusted Wi-Fi auto-connect watcher
            let wifi_app = app_state.clone();
            let wifi_ev = event_tx.clone();
            tokio::spawn(async move {
                let mut last_ssid = String::new();
                loop {
                    tokio::time::sleep(Duration::from_secs(20)).await;
                    let (enabled, trusted, connected) = {
                        let d = wifi_app.store.lock().await;
                        let m = wifi_app.vpn.lock().await;
                        (
                            d.settings.auto_connect_untrusted_wifi,
                            d.settings.trusted_wifi_ssids.clone(),
                            m.status.connected,
                        )
                    };
                    if !enabled || connected {
                        continue;
                    }
                    let Some(ssid) = tokio::task::spawn_blocking(detect_active_wifi_ssid)
                        .await
                        .ok()
                        .flatten()
                    else {
                        continue;
                    };
                    if ssid == last_ssid {
                        continue;
                    }
                    last_ssid = ssid.clone();
                    if !trusted.iter().any(|t| t.eq_ignore_ascii_case(&ssid)) {
                        let target = {
                            let d = wifi_app.store.lock().await;
                            d.settings
                                .last_server_id
                                .as_deref()
                                .and_then(|lid| d.servers.iter().find(|s| s.id == lid).cloned())
                                .or_else(|| pick_best_server(&d.servers))
                        };
                        if let Some(srv) = target {
                            wifi_app.push_log(format!(
                                "Untrusted Wi-Fi '{}' detected — auto-connecting to {}",
                                ssid, srv.name
                            ));
                            if connect_vpn_inner(&wifi_app, &srv, None).await.is_ok() {
                                let _ = wifi_ev.send_event(AppEvent::VpnChanged(true));
                            }
                        }
                    }
                }
            });

            let state = ServerState {
                app: app_state,
                event_tx,
                api_token,
            };

            let router = build_router(state);
            let _ = tx.send((router, handle, initial_theme));

            // Keep runtime alive for the lifetime of the GUI application
            std::future::pending::<()>().await;
        });
    });

    let (router, handle, theme) = rx.recv().expect("backend did not start");
    (router, handle, theme, cmd_tx)
}

fn main() {
    let wait_for_previous = std::env::args().any(|a| a == "--elevated");

    #[cfg(windows)]
    if !check_is_admin() && !wait_for_previous && relaunch_as_admin().is_ok() {
        return;
    }

    let Some(single_instance) = acquire_single_instance(wait_for_previous) else {
        return;
    };

    // Ensure WebView2 never routes its internal shindesk:// custom protocol through system proxies
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--no-proxy-server");

    startup_network_heal_sync();

    let recovery_path = resolve_recovery_path();
    recover_from_previous_crash(&recovery_path);

    let cleanup = Arc::new(CleanupState::new(recovery_path));
    install_shutdown_handler(cleanup.clone());

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    #[cfg(windows)]
    let proxy_for_tray = proxy.clone();
    #[cfg(windows)]
    spawn_global_hotkey_listener(proxy.clone());

    let (router, rt_handle, initial_theme, cmd_tx) = start_backend(cleanup.clone(), proxy);

    let win_icon = load_window_icon();
    let mut main_wb = WindowBuilder::new()
        .with_title("SHINDESK VPN")
        .with_decorations(false)
        .with_resizable(true)
        .with_inner_size(LogicalSize::new(1020.0, 720.0))
        .with_min_inner_size(LogicalSize::new(760.0, 500.0))
        .with_theme(Some(initial_theme));
    if let Some(ic) = win_icon.clone() {
        main_wb = main_wb.with_window_icon(Some(ic));
    }
    let window = main_wb.build(&event_loop).expect("failed to create window");

    #[cfg(windows)]
    apply_win11_rounded_corners(window.hwnd());

    let mut web_context = WebContext::new(Some(resolve_webview_dir()));
    let main_wv_builder = attach_custom_protocol(
        WebViewBuilder::with_web_context(&mut web_context),
        router.clone(),
        rt_handle.clone(),
    )
    .with_url("shindesk://localhost/");

    let webview = match main_wv_builder.build(&window) {
        Ok(wv) => wv,
        Err(e) => {
            #[cfg(windows)]
            prompt_missing_webview2(&e.to_string());
            cleanup.force_cleanup_sync();
            return;
        }
    };

    // Graphic System Tray Flyout Popup Window
    let mut tray_wb = WindowBuilder::new()
        .with_title("SHINDESK Tray")
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_visible(false)
        .with_inner_size(LogicalSize::new(330.0, 465.0))
        .with_theme(Some(Theme::Dark));
    #[cfg(windows)]
    {
        tray_wb = tray_wb.with_skip_taskbar(true);
    }
    let tray_window = tray_wb
        .build(&event_loop)
        .expect("failed to create tray popup window");
    #[cfg(windows)]
    apply_win11_rounded_corners(tray_window.hwnd());

    let tray_webview = attach_custom_protocol(
        WebViewBuilder::with_web_context(&mut web_context),
        router,
        rt_handle,
    )
    .with_url("shindesk://localhost/tray")
    .build(&tray_window)
    .ok();

    let main_win_id = window.id();
    let tray_win_id = tray_window.id();
    let mut last_tray_blur = Instant::now()
        .checked_sub(Duration::from_secs(5))
        .unwrap_or_else(Instant::now);

    #[cfg(windows)]
    let tray_icon = {
        let mut tray_builder = TrayIconBuilder::new().with_tooltip("SHINDESK VPN (Disconnected)");
        if let Some(icon) = load_tray_icon(false) {
            tray_builder = tray_builder.with_icon(icon);
        }
        let icon = tray_builder.build().ok();

        let tray_click_tx = proxy_for_tray;
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => {
                let _ = tray_click_tx.send_event(AppEvent::ShowWindow);
            }
            TrayIconEvent::Click {
                button: MouseButton::Right,
                button_state: MouseButtonState::Up,
                position,
                ..
            } => {
                let _ =
                    tray_click_tx.send_event(AppEvent::ToggleTrayPopup(position.x, position.y));
            }
            _ => {}
        }));
        icon
    };

    #[cfg(windows)]
    let tray_available = tray_icon.is_some();
    #[cfg(not(windows))]
    let tray_available = false;

    event_loop.run(move |event, _, control_flow| {
        let _ = (&webview, &tray_webview, &web_context, &single_instance);
        #[cfg(windows)]
        let _ = &tray_icon;

        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if window_id == main_win_id => {
                if tray_available {
                    window.set_visible(false);
                } else {
                    cleanup.force_cleanup_sync();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                window_id,
                event: WindowEvent::Focused(false),
                ..
            } if window_id == tray_win_id => {
                if tray_window.is_visible() {
                    tray_window.set_visible(false);
                    last_tray_blur = Instant::now();
                }
            }
            Event::UserEvent(AppEvent::ShowWindow) => {
                tray_window.set_visible(false);
                window.set_minimized(false);
                window.set_visible(true);
                window.set_focus();
                #[cfg(windows)]
                bring_hwnd_to_front(window.hwnd());
            }
            Event::UserEvent(AppEvent::ToggleTrayPopup(cx, cy)) => {
                if tray_window.is_visible()
                    || last_tray_blur.elapsed() < Duration::from_millis(240)
                {
                    tray_window.set_visible(false);
                } else {
                    let size = tray_window.outer_size();
                    let w = size.width as i32;
                    let h = size.height as i32;
                    let mut px = (cx as i32) - (w / 2);
                    let mut py = (cy as i32) - h - 12;
                    if let Some(mon) = tray_window
                        .current_monitor()
                        .or_else(|| window.current_monitor())
                    {
                        let mpos = mon.position();
                        let msize = mon.size();
                        let min_x = mpos.x + 8;
                        let max_x = mpos.x + (msize.width as i32) - w - 8;
                        let min_y = mpos.y + 8;
                        let max_y = mpos.y + (msize.height as i32) - h - 56;
                        px = px.clamp(min_x, max_x.max(min_x));
                        if py < min_y {
                            py = ((cy as i32) + 12).min(max_y.max(min_y));
                        } else {
                            py = py.min(max_y.max(min_y));
                        }
                    }
                    tray_window.set_outer_position(PhysicalPosition::new(px, py));
                    tray_window.set_visible(true);
                    tray_window.set_focus();
                    #[cfg(windows)]
                    bring_hwnd_to_front(tray_window.hwnd());
                }
            }
            Event::UserEvent(AppEvent::SetTheme(theme)) => {
                window.set_theme(Some(theme));
            }
            Event::UserEvent(AppEvent::WinMinimize) => {
                window.set_minimized(true);
            }
            Event::UserEvent(AppEvent::WinMaximize) => {
                window.set_maximized(!window.is_maximized());
            }
            Event::UserEvent(AppEvent::WinCloseToTray) => {
                if tray_available {
                    window.set_visible(false);
                } else {
                    cleanup.force_cleanup_sync();
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(AppEvent::WinDrag) => {
                let _ = window.drag_window();
            }
            Event::UserEvent(AppEvent::VpnChanged(connected)) => {
                #[cfg(windows)]
                if let Some(ref tray) = tray_icon {
                    if let Some(ic) = load_tray_icon(connected) {
                        let _ = tray.set_icon(Some(ic));
                    }
                    let tip = if connected {
                        "SHINDESK VPN (Connected)"
                    } else {
                        "SHINDESK VPN (Disconnected)"
                    };
                    let _ = tray.set_tooltip(Some(tip));
                }
            }
            Event::UserEvent(AppEvent::ToggleVpn) => {
                let _ = cmd_tx.send(BackendCmd::ToggleVpn);
            }
            Event::UserEvent(AppEvent::Quit) => {
                tray_window.set_visible(false);
                cleanup.force_cleanup_sync();
                *control_flow = ControlFlow::Exit;
            }
            Event::LoopDestroyed => {
                cleanup.force_cleanup_sync();
            }
            _ => {}
        }
    });
}
