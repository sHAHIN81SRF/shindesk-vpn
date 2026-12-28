# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core** and **sing-box TUN**.

[![Latest Release](https://img.shields.io/github/v/release/sHAHIN81SRF/=Download&color=0d9488)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue)](#installation)

---

### What's New in v1.3.7
- **No More 127.0.0.1 UI Port (Custom Protocol)**: Migrated the entire UI & API bridge off 127.0.0.1 to the in-memory shindesk://localhost/ custom protocol with --no-proxy-server, eliminating 127.0.0.1 not responding errors completely.
- **Fixed sing-box TUN Freeze & Route Lock**: Set strict_route: false, excluded loopback (127.0.0.0/8, ::1/128), and added automatic startup healing (startup_network_heal_sync) to clean up any orphaned tunnel/core processes and stale routes.
- **Auto-Verify & Download Missing Assets**: On every launch (and after every update), the app silently checks Xray-core, sing-box, 	un2proxy, 	un2socks, geoip.dat, and geosite.dat—skipping existing files and downloading any missing ones automatically in the background.
### What's New in v1.3.6
- **Complete All-in-One Offline Installer (Zero Post-Install Downloads)**: Bundled latest **Iran geoip.dat & geosite.dat** (Chocolate4U) alongside all 4 engines (**Xray-core 26.12.22**, **sing-box 1.14.10**, **tun2proxy 0.8.10**, **tun2socks 2.7.0**) and wintun.dll so fresh installs work 100% out of the box without needing to click Update.
- **Fixed 	un2socks Path Detection on Fresh Installs**: Updated esolve_tun_path() to detect pd-tun2socks.exe directly from the core/ folder on first launch.
### What's New in v1.3.5
- **Frameless Windows 11 UI & Tabbed Settings**: Custom rounded frameless titlebar, 4-tab Settings (General, Network & DNS, Advanced, Appearance) with live search, graphic engine cards, reconnect badges, glass floating save bar, and **Crimson Red** default accent color.
- **Home Page & Tray Rebuild**: Clean compact server rows with graphical signal bars, 2-column Grid/List toggle, auto Country filter chips, ! button to open subscription links in browser, Homa Persian font for Persian server names, and a rebuilt 4-engine Tray flyout popup.
- **249 World Country Flags & Locked Entry-IP GeoIP**: Instant Happ-style entry-IP GeoIP flag detection (preserving Iran tunnel flags during ping) with vector SVG flags for all 249 ISO countries.
- **Rust Performance & v2rayN/Happ Features**: WebView2 low-memory tray sleep, GOMEMLIMIT/GOGC tuning, 10s physical route cache, Clash YAML subscription parser, Edit Server modal, Export Healthy Servers, in-app 	un2proxy/	un2socks updaters, plus TUN Stack, Default uTLS Fingerprint, llowInsecure, and Subscription User-Agent.
### What's New in v1.3.0
- **tun2proxy (Rust) TUN Mode**: Added bundled **tun2proxy 0.8.10** running directly on top of **Xray-core** for lightweight Rust-based TUN forwarding with full Xray protocol compatibility (XTLS-Vision, XHTTP, Fragment).
- **tun2socks (Go) TUN Mode**: Added bundled **tun2socks 2.7.0** (the proven gVisor TUN engine used by v2rayN) running directly on top of **Xray-core**, replacing Mihomo for much smaller size (~32 MB installer) and zero DNS deadlock issues.
- **Enhanced App Updater**: Detects new GitHub releases with a **home-screen alert modal**, displays a **live download progress bar** (percentage & MB) inside the top banner, and **requires explicit user confirmation before launching the installer**.
### What's New in v1.2.5
- **Floating Rounded Right Panel**: Added spacing around the right status panel with all four corners rounded (26px) and a soft drop shadow.
- **Real-Time Streaming Ping with Spinners**: Starting a batch ping now shows a spinning circular loader on every tested server simultaneously and streams each server's latency/status live the instant it finishes (no waiting for the whole batch).
- **Subscription Tabs Bar**: Replaced the long vertical stack of subscriptions with a sleek horizontal One UI pill selector bar at the topÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Âclick any subscription tab (or **Manual**) to view only its servers.
### What's New in v1.2.4
- **MuseAI Check**: Added MuseAI (https://museai.pro/) availability check to both **Stats & Tools ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¾Ãƒâ€šÃ‚Â¢ Check IP & Services** (museai) and **DownDetector** (now monitoring **29 services**).
- **One UI Rounded Redesign**: Refreshed the entire desktop interface with a modern rounded **One UI** aestheticÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Âsquircle cards (22px), pill buttons/inputs/search/filters (999px), OLED-friendly dark mode, airy light mode, and a refined rounded neutral right status panel.
- **Version Bump**: Updated app and installer metadata to 1.2.4.
### What's New in v1.2.3
- **Flush, Always-Visible Right Status Panel**: Anchored the dark right panel flush to the right, top, and bottom window edges with a crisp seam next to the server list. Removed narrow-window stacking so it always remains visible and smoothly scales down when resizing (760ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â500 minimum).
- **Neutral Obsidian & Warm Silver Palette**: Replaced teal/blue accents inside the right status panel and tray popup with a sleek, neutral obsidian/silver theme.
- **Full IPv6 Address Support**: Auto-expands and cleanly wraps long IPv6 addresses so they are never clipped or pushed outside the card.
- **Global Ctrl+V Smart Paste**: Pressing Ctrl+V anywhere in the app (outside text inputs) validates and auto-imports copied server configs or subscription URLs.
- **Full Foundation Audit Fixes**: Fixed vertical overflow when top banners are visible, preserved subscription usage data if a provider omits headers on refresh, made /api/system/ip auto-route through active VPN (6ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â lighter exit-IP check with ipinfo.io fallback), added country flag auto-detection to the tray popup, and refreshed offline IP on window focus.
### What's New in v1.2.2
- **Full-Bleed Edge-to-Edge Country Flags**: Added preserveAspectRatio="xMidYMid slice" to SVG country flags in both the main app and tray popup so every flag fills its entire frame cleanly with no empty borders.
- **Always-On IP & Location Readout**: Added /api/system/ip so the right status panel displays your real current **IP Address** and **Location** even when disconnected, and switches to your VPN exit IP as soon as you connect.
### What's New in v1.2.1
- **Fixed Dark-Panel Contrast in Light Theme**: Fixed unreadable dark text inside the **System Proxy / sing-box TUN** mode cards and bottom country dock inside the dark right-hand status panel.
- **Clean Happ-Style Server Rows & Quota Bar**: Single-line readable server rows with generous spacing, hidden empty placeholders, and a sleek single-row subscription quota bar displaying usage inside the bar with expiry date beside it.
- **Auto-Detected Country Flags & Clean Globe Icon**: Automatically displays colorful SVG country flags from server flag emojis or names (e.g., Germany, Finland, USA, UK, Netherlands, Turkey, Iran) and replaces the black GL fallback box with a clean globe icon.
### What's New in v1.2.0
- **Redesigned Right Status Panel**: Floating rounded dark status card with bold **Connect to stay safe / Connected and protected** headline, squircle power badge with concentric rings, live **Exit IP & Location** readout fetched automatically on connect, **Auto connect** & **Connection** info grid, **System Proxy / sing-box TUN** cards, live speed sparkline, country card, and **Quick-connect / Disconnect** button.
- **Native Rounded Tray Popup**: Enabled Windows 11 hardware-rounded window corners (DWMWCP_ROUND) on the right-click system tray popup.
- **Fixed Tray Popup Flicker & Reopen Bug**: Added focus-loss/reopen debounce and set_minimized(false) + SetForegroundWindow when clicking **Change** or right-clicking the tray icon.
- **Crisp Active Tray Icon**: Smooth luminance-masked coral-red tint when connected and neutral slate-gray when disconnected so the white center emblem stays sharp and centered.
### What's New in v1.1.9
- **Graphic System Tray Flyout Popup (Right-Click)**: Replaced the native text menu with a modern frameless dark popup card featuring location & status readout, colorful SVG country flag, **Quick-connect / Disconnect** button, **Recently used** (last 3 servers with **Clear list**), **System Proxy / sing-box TUN** toggle, expand button, and **Quit SHINDESK VPN**.
- **Dynamic Tray Icon Colors**: Neutral **gray** when disconnected and vivid **red** when connected for instant taskbar visibility.
### What's New in v1.1.8
- **Fixed WireGuard / Cloudflare WARP on sing-box 1.14+**: Migrated WireGuard config generation from deprecated outbounds to the sing-box 1.14 **endpoints** schema (ddress, private_key, peers, eserved, llowed_ips) ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â works cleanly both standalone and as a **Chain Proxy / WARP Exit Server**.
- **Fixed WebSocket Early Data (?ed=2048) on sing-box**: Automatically extracts ed= from ws paths and emits max_early_data + early_data_header_name: "Sec-WebSocket-Protocol" for reliable Cloudflare Worker & VLESS-WS connections.
### What's New in v1.1.7
- **Bundled Xray-core v26.12.22**: Updated the built-in Xray engine from 26.11.9 to the latest 26.12.22 out of the box (no manual core update needed).
- **Auto-Update Subscriptions (On Launch + Every 6h, Open or Closed)**: Refreshes subscriptions automatically on every launch, every **6 hours** in the background while running (default), and via a silent per-user Windows Task Scheduler job (SHINDESK_VPN_SubUpdate) even when the app is closed.
- **Human-Crafted Design & Typography**: Replaced generic gradient styles with a restrained native desktop cobalt/slate palette, **Bahnschrift** quick bar & headings, **Segoe UI** body text, and **Cascadia Mono / Consolas** tabular numbers. Default theme is now **Dark**.
- **Cleaner, Aligned Server Rows**: Moved Gemini status badges next to ping with fixed-width alignment columns, simplified country/protocol metadata to plain text, removed the redundant header Fastest button and sidebar server count badge.
- **Visual Group Separation & Smart Defaults**: Distinct left accent borders and header tints for **Manual Servers** vs. **Subscriptions**; empty Manual Servers starts collapsed by default and opens on the first click.
- **Delete Confirmation Modal**: Custom in-app confirmation prompt before deleting any server, clearing manual servers, or deleting a subscription.
### What's New in v1.1.6
- **30-Concurrent Batch Ping & Faster Engine**: Default batch ping concurrency increased from 10 to 30 (configurable up to 50) inside a single temporary core instance, with ping_only fast mode for per-group **Fast Server**, parallel fallback probes, and automatic upgrade for existing installs.
- **Always-Visible Sidebar Labels**: Compact 168px sidebar showing both crisp icons and tab names (Servers, Stats & Tools, DownDetector, Routing & Split, Settings, Logs & Updates), plus labeled Theme toggle and live status/version footer.
- **Graphic Full-Width Subscription Quota Panel**: Dedicated data usage bar below each subscription header showing used/total/remaining data, color-coded percentage badge, expiry date chip, and smooth gradient progress bar.
- **Prominent Graphic Mode Cards**: Bold side-by-side **System Proxy** and **sing-box TUN** cards with rounded icon badges, subtitles, active glow border, and status indicator dots.
### What's New in v1.1.5
- **Compact Carbon 3A UI**: Refined native Windows desktop proportions ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â slim 48px icon rail, high-density single-column server rows with circular SVG country flags, matte carbon right-hand power dial, segmented System Proxy | sing-box TUN switcher, and compact bottom country/telemetry dock.
- **Per-Group Fast Server**: Dedicated **Fast Server** card pinned at the top of **Manual Servers** and at the top of **every Subscription**. Clicking it pings all servers in that group and automatically connects to the lowest-latency server.
### What's New in v1.1.4
- **True Horizon 3-Pane UI**: Far-left slim icon rail, middle control & dual-card server panel, and right-hand **Live Interactive World Map**.
- **Live World Map & Connected Country Card**: Shows blue pins for all available server countries, a glowing green pulse pin + connection arc on the active country, and a floating country card displaying the full country name, colorful SVG flag, server name, and live ping.
- **Hero Country Connection Card**: Displays a large colorful SVG country flag, full country name, clickable live ping pill, and crisp Connect/Disconnect button.
- **2-Column Dual-Card Server Grid**: Full wrapping server names (no truncation), graphic SVG country flags, country name badges, and explicit Ping & Connect buttons.

## What's New in v1.1.3

- **Dual-Card Server Grid**: Servers now render in a clean 2-column card grid so many more servers fit on screen at once.
- **Full Server Names (No Clipping)**: Improved typography and wrapping so full server names are always completely visible inside each card.
- **Graphical SVG Country Flags**: Crisp inline SVG flags for popular countries (DE, NL, FR, IT, FI, SE, GB, US, CA, TR, JP, CH, PL, AT, RU, SG, IR, AE, ES, RO).
- **Horizon-Inspired Top Controls**: Kept the **Fastest Server** quick card (removed the extra Gemini card) and added **two separate side-by-side Engine Mode cards** (System Proxy | sing-box TUN).

### What's New in v1.2.3
- **Flush, Always-Visible Right Status Panel**: Anchored the dark right panel flush to the right, top, and bottom window edges with a crisp seam next to the server list. Removed narrow-window stacking so it always remains visible and smoothly scales down when resizing (760ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â500 minimum).
- **Neutral Obsidian & Warm Silver Palette**: Replaced teal/blue accents inside the right status panel and tray popup with a sleek, neutral obsidian/silver theme.
- **Full IPv6 Address Support**: Auto-expands and cleanly wraps long IPv6 addresses so they are never clipped or pushed outside the card.
- **Global Ctrl+V Smart Paste**: Pressing Ctrl+V anywhere in the app (outside text inputs) validates and auto-imports copied server configs or subscription URLs.
- **Full Foundation Audit Fixes**: Fixed vertical overflow when top banners are visible, preserved subscription usage data if a provider omits headers on refresh, made /api/system/ip auto-route through active VPN (6ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â lighter exit-IP check with ipinfo.io fallback), added country flag auto-detection to the tray popup, and refreshed offline IP on window focus.
### What's New in v1.2.2
- **Full-Bleed Edge-to-Edge Country Flags**: Added preserveAspectRatio="xMidYMid slice" to SVG country flags in both the main app and tray popup so every flag fills its entire frame cleanly with no empty borders.
- **Always-On IP & Location Readout**: Added /api/system/ip so the right status panel displays your real current **IP Address** and **Location** even when disconnected, and switches to your VPN exit IP as soon as you connect.
### What's New in v1.2.1
- **Fixed Dark-Panel Contrast in Light Theme**: Fixed unreadable dark text inside the **System Proxy / sing-box TUN** mode cards and bottom country dock inside the dark right-hand status panel.
- **Clean Happ-Style Server Rows & Quota Bar**: Single-line readable server rows with generous spacing, hidden empty placeholders, and a sleek single-row subscription quota bar displaying usage inside the bar with expiry date beside it.
- **Auto-Detected Country Flags & Clean Globe Icon**: Automatically displays colorful SVG country flags from server flag emojis or names (e.g., Germany, Finland, USA, UK, Netherlands, Turkey, Iran) and replaces the black GL fallback box with a clean globe icon.
### What's New in v1.2.0
- **Redesigned Right Status Panel**: Floating rounded dark status card with bold **Connect to stay safe / Connected and protected** headline, squircle power badge with concentric rings, live **Exit IP & Location** readout fetched automatically on connect, **Auto connect** & **Connection** info grid, **System Proxy / sing-box TUN** cards, live speed sparkline, country card, and **Quick-connect / Disconnect** button.
- **Native Rounded Tray Popup**: Enabled Windows 11 hardware-rounded window corners (DWMWCP_ROUND) on the right-click system tray popup.
- **Fixed Tray Popup Flicker & Reopen Bug**: Added focus-loss/reopen debounce and set_minimized(false) + SetForegroundWindow when clicking **Change** or right-clicking the tray icon.
- **Crisp Active Tray Icon**: Smooth luminance-masked coral-red tint when connected and neutral slate-gray when disconnected so the white center emblem stays sharp and centered.
### What's New in v1.1.9
- **Graphic System Tray Flyout Popup (Right-Click)**: Replaced the native text menu with a modern frameless dark popup card featuring location & status readout, colorful SVG country flag, **Quick-connect / Disconnect** button, **Recently used** (last 3 servers with **Clear list**), **System Proxy / sing-box TUN** toggle, expand button, and **Quit SHINDESK VPN**.
- **Dynamic Tray Icon Colors**: Neutral **gray** when disconnected and vivid **red** when connected for instant taskbar visibility.
### What's New in v1.1.8
- **Fixed WireGuard / Cloudflare WARP on sing-box 1.14+**: Migrated WireGuard config generation from deprecated outbounds to the sing-box 1.14 **endpoints** schema (ddress, private_key, peers, eserved, llowed_ips) ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â works cleanly both standalone and as a **Chain Proxy / WARP Exit Server**.
- **Fixed WebSocket Early Data (?ed=2048) on sing-box**: Automatically extracts ed= from ws paths and emits max_early_data + early_data_header_name: "Sec-WebSocket-Protocol" for reliable Cloudflare Worker & VLESS-WS connections.
### What's New in v1.1.7
- **Bundled Xray-core v26.12.22**: Updated the built-in Xray engine from 26.11.9 to the latest 26.12.22 out of the box (no manual core update needed).
- **Auto-Update Subscriptions (On Launch + Every 6h, Open or Closed)**: Refreshes subscriptions automatically on every launch, every **6 hours** in the background while running (default), and via a silent per-user Windows Task Scheduler job (SHINDESK_VPN_SubUpdate) even when the app is closed.
- **Human-Crafted Design & Typography**: Replaced generic gradient styles with a restrained native desktop cobalt/slate palette, **Bahnschrift** quick bar & headings, **Segoe UI** body text, and **Cascadia Mono / Consolas** tabular numbers. Default theme is now **Dark**.
- **Cleaner, Aligned Server Rows**: Moved Gemini status badges next to ping with fixed-width alignment columns, simplified country/protocol metadata to plain text, removed the redundant header Fastest button and sidebar server count badge.
- **Visual Group Separation & Smart Defaults**: Distinct left accent borders and header tints for **Manual Servers** vs. **Subscriptions**; empty Manual Servers starts collapsed by default and opens on the first click.
- **Delete Confirmation Modal**: Custom in-app confirmation prompt before deleting any server, clearing manual servers, or deleting a subscription.
### What's New in v1.1.6
- **30-Concurrent Batch Ping & Faster Engine**: Default batch ping concurrency increased from 10 to 30 (configurable up to 50) inside a single temporary core instance, with ping_only fast mode for per-group **Fast Server**, parallel fallback probes, and automatic upgrade for existing installs.
- **Always-Visible Sidebar Labels**: Compact 168px sidebar showing both crisp icons and tab names (Servers, Stats & Tools, DownDetector, Routing & Split, Settings, Logs & Updates), plus labeled Theme toggle and live status/version footer.
- **Graphic Full-Width Subscription Quota Panel**: Dedicated data usage bar below each subscription header showing used/total/remaining data, color-coded percentage badge, expiry date chip, and smooth gradient progress bar.
- **Prominent Graphic Mode Cards**: Bold side-by-side **System Proxy** and **sing-box TUN** cards with rounded icon badges, subtitles, active glow border, and status indicator dots.
### What's New in v1.1.5
- **Compact Carbon 3A UI**: Refined native Windows desktop proportions ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â slim 48px icon rail, high-density single-column server rows with circular SVG country flags, matte carbon right-hand power dial, segmented System Proxy | sing-box TUN switcher, and compact bottom country/telemetry dock.
- **Per-Group Fast Server**: Dedicated **Fast Server** card pinned at the top of **Manual Servers** and at the top of **every Subscription**. Clicking it pings all servers in that group and automatically connects to the lowest-latency server.
### What's New in v1.1.4
- **True Horizon 3-Pane UI**: Far-left slim icon rail, middle control & dual-card server panel, and right-hand **Live Interactive World Map**.
- **Live World Map & Connected Country Card**: Shows blue pins for all available server countries, a glowing green pulse pin + connection arc on the active country, and a floating country card displaying the full country name, colorful SVG flag, server name, and live ping.
- **Hero Country Connection Card**: Displays a large colorful SVG country flag, full country name, clickable live ping pill, and crisp Connect/Disconnect button.
- **2-Column Dual-Card Server Grid**: Full wrapping server names (no truncation), graphic SVG country flags, country name badges, and explicit Ping & Connect buttons.

## Core Features

- **Dual Engines**: **System Proxy (Xray-core)** and full-device **sing-box TUN** (instant connect, zero blackout).
- **7 Protocols**: VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.
- **DownDetector (28 Services)**: Categorized linear rows including **ClassIn** and **VooV Meeting**, with status filters and latency (ms).
- **Fast YouTube & Unpoisoned DNS**: **QUIC (UDP 443) blocker**, **FakeIP mode**, **DoH presets**, and remote proxy DNS routing.
- **Advanced Routing & Tools**: **Per-App Split Tunneling** with visual Windows **Process Picker**, **Custom Domain Rules**, **URL-Test Balance**, **Chain Proxy / WARP Exit**, **Kill Switch**, **Per-Group Test**, **Per-Server Ping**, **Unified Smart + Add**, **Exit IP & Unlock Checker**, **Speedtest**, **DNS Leak Test**, **QR Generator & Scanner**, **7-Day Usage Chart**, **Live Logs**, **Backup Export/Import**, **Smart System Tray**, **Ctrl+Alt+V Hotkey**, **Trusted Wi-Fi Auto-Connect**, and **GitHub Auto-Updater**.

---

### What's New in v1.2.3
- **Flush, Always-Visible Right Status Panel**: Anchored the dark right panel flush to the right, top, and bottom window edges with a crisp seam next to the server list. Removed narrow-window stacking so it always remains visible and smoothly scales down when resizing (760ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â500 minimum).
- **Neutral Obsidian & Warm Silver Palette**: Replaced teal/blue accents inside the right status panel and tray popup with a sleek, neutral obsidian/silver theme.
- **Full IPv6 Address Support**: Auto-expands and cleanly wraps long IPv6 addresses so they are never clipped or pushed outside the card.
- **Global Ctrl+V Smart Paste**: Pressing Ctrl+V anywhere in the app (outside text inputs) validates and auto-imports copied server configs or subscription URLs.
- **Full Foundation Audit Fixes**: Fixed vertical overflow when top banners are visible, preserved subscription usage data if a provider omits headers on refresh, made /api/system/ip auto-route through active VPN (6ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚Â lighter exit-IP check with ipinfo.io fallback), added country flag auto-detection to the tray popup, and refreshed offline IP on window focus.
### What's New in v1.2.2
- **Full-Bleed Edge-to-Edge Country Flags**: Added preserveAspectRatio="xMidYMid slice" to SVG country flags in both the main app and tray popup so every flag fills its entire frame cleanly with no empty borders.
- **Always-On IP & Location Readout**: Added /api/system/ip so the right status panel displays your real current **IP Address** and **Location** even when disconnected, and switches to your VPN exit IP as soon as you connect.
### What's New in v1.2.1
- **Fixed Dark-Panel Contrast in Light Theme**: Fixed unreadable dark text inside the **System Proxy / sing-box TUN** mode cards and bottom country dock inside the dark right-hand status panel.
- **Clean Happ-Style Server Rows & Quota Bar**: Single-line readable server rows with generous spacing, hidden empty placeholders, and a sleek single-row subscription quota bar displaying usage inside the bar with expiry date beside it.
- **Auto-Detected Country Flags & Clean Globe Icon**: Automatically displays colorful SVG country flags from server flag emojis or names (e.g., Germany, Finland, USA, UK, Netherlands, Turkey, Iran) and replaces the black GL fallback box with a clean globe icon.
### What's New in v1.2.0
- **Redesigned Right Status Panel**: Floating rounded dark status card with bold **Connect to stay safe / Connected and protected** headline, squircle power badge with concentric rings, live **Exit IP & Location** readout fetched automatically on connect, **Auto connect** & **Connection** info grid, **System Proxy / sing-box TUN** cards, live speed sparkline, country card, and **Quick-connect / Disconnect** button.
- **Native Rounded Tray Popup**: Enabled Windows 11 hardware-rounded window corners (DWMWCP_ROUND) on the right-click system tray popup.
- **Fixed Tray Popup Flicker & Reopen Bug**: Added focus-loss/reopen debounce and set_minimized(false) + SetForegroundWindow when clicking **Change** or right-clicking the tray icon.
- **Crisp Active Tray Icon**: Smooth luminance-masked coral-red tint when connected and neutral slate-gray when disconnected so the white center emblem stays sharp and centered.
### What's New in v1.1.9
- **Graphic System Tray Flyout Popup (Right-Click)**: Replaced the native text menu with a modern frameless dark popup card featuring location & status readout, colorful SVG country flag, **Quick-connect / Disconnect** button, **Recently used** (last 3 servers with **Clear list**), **System Proxy / sing-box TUN** toggle, expand button, and **Quit SHINDESK VPN**.
- **Dynamic Tray Icon Colors**: Neutral **gray** when disconnected and vivid **red** when connected for instant taskbar visibility.
### What's New in v1.1.8
- **Fixed WireGuard / Cloudflare WARP on sing-box 1.14+**: Migrated WireGuard config generation from deprecated outbounds to the sing-box 1.14 **endpoints** schema (ddress, private_key, peers, eserved, llowed_ips) ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â works cleanly both standalone and as a **Chain Proxy / WARP Exit Server**.
- **Fixed WebSocket Early Data (?ed=2048) on sing-box**: Automatically extracts ed= from ws paths and emits max_early_data + early_data_header_name: "Sec-WebSocket-Protocol" for reliable Cloudflare Worker & VLESS-WS connections.
### What's New in v1.1.7
- **Bundled Xray-core v26.12.22**: Updated the built-in Xray engine from 26.11.9 to the latest 26.12.22 out of the box (no manual core update needed).
- **Auto-Update Subscriptions (On Launch + Every 6h, Open or Closed)**: Refreshes subscriptions automatically on every launch, every **6 hours** in the background while running (default), and via a silent per-user Windows Task Scheduler job (SHINDESK_VPN_SubUpdate) even when the app is closed.
- **Human-Crafted Design & Typography**: Replaced generic gradient styles with a restrained native desktop cobalt/slate palette, **Bahnschrift** quick bar & headings, **Segoe UI** body text, and **Cascadia Mono / Consolas** tabular numbers. Default theme is now **Dark**.
- **Cleaner, Aligned Server Rows**: Moved Gemini status badges next to ping with fixed-width alignment columns, simplified country/protocol metadata to plain text, removed the redundant header Fastest button and sidebar server count badge.
- **Visual Group Separation & Smart Defaults**: Distinct left accent borders and header tints for **Manual Servers** vs. **Subscriptions**; empty Manual Servers starts collapsed by default and opens on the first click.
- **Delete Confirmation Modal**: Custom in-app confirmation prompt before deleting any server, clearing manual servers, or deleting a subscription.
### What's New in v1.1.6
- **30-Concurrent Batch Ping & Faster Engine**: Default batch ping concurrency increased from 10 to 30 (configurable up to 50) inside a single temporary core instance, with ping_only fast mode for per-group **Fast Server**, parallel fallback probes, and automatic upgrade for existing installs.
- **Always-Visible Sidebar Labels**: Compact 168px sidebar showing both crisp icons and tab names (Servers, Stats & Tools, DownDetector, Routing & Split, Settings, Logs & Updates), plus labeled Theme toggle and live status/version footer.
- **Graphic Full-Width Subscription Quota Panel**: Dedicated data usage bar below each subscription header showing used/total/remaining data, color-coded percentage badge, expiry date chip, and smooth gradient progress bar.
- **Prominent Graphic Mode Cards**: Bold side-by-side **System Proxy** and **sing-box TUN** cards with rounded icon badges, subtitles, active glow border, and status indicator dots.
### What's New in v1.1.5
- **Compact Carbon 3A UI**: Refined native Windows desktop proportions ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â slim 48px icon rail, high-density single-column server rows with circular SVG country flags, matte carbon right-hand power dial, segmented System Proxy | sing-box TUN switcher, and compact bottom country/telemetry dock.
- **Per-Group Fast Server**: Dedicated **Fast Server** card pinned at the top of **Manual Servers** and at the top of **every Subscription**. Clicking it pings all servers in that group and automatically connects to the lowest-latency server.
### What's New in v1.1.4
- **True Horizon 3-Pane UI**: Far-left slim icon rail, middle control & dual-card server panel, and right-hand **Live Interactive World Map**.
- **Live World Map & Connected Country Card**: Shows blue pins for all available server countries, a glowing green pulse pin + connection arc on the active country, and a floating country card displaying the full country name, colorful SVG flag, server name, and live ping.
- **Hero Country Connection Card**: Displays a large colorful SVG country flag, full country name, clickable live ping pill, and crisp Connect/Disconnect button.
- **2-Column Dual-Card Server Grid**: Full wrapping server names (no truncation), graphic SVG country flags, country name badges, and explicit Ping & Connect buttons.

## Installation

1. Download **SHINDESK_VPN_Setup.exe** from the [**Latest Release**](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest).
2. Run the installer (Administrator privileges are requested to cleanly close any running instance and support sing-box TUN).
3. Existing users can update directly from inside the app via **Logs & Updates ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€žÂ¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¾ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ Check Updates**.

### Verify Checksum (1.1.3)

```text
2e87956ac5b1d31ab8ade4c42370ed4edb2480fa104347b2a9f7a05a635635ff  SHINDESK_VPN_Setup.exe
```









