# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core**, **tun2proxy**, **tun2socks**, and native **Xray Wintun TUN**.

[![Windows Release](https://img.shields.io/badge/Windows-v1.5.2-0d9488?logo=windows)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/tag/v1.5.2)
[![Android Release](https://img.shields.io/badge/Android-v1.5.2-3ddc84?logo=android)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/tag/android-v1.5.2)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64%20%7C%20Android-blue)](#downloads)

---

## Downloads

Windows and Android releases are kept strictly separated so they never overwrite or mix with each other:

| Platform | Version | Tag | Download |
| :--- | :--- | :--- | :--- |
| **Windows 10/11 (x64)** | `v1.5.2` (Latest) | `v1.5.2` | [SHINDESK_VPN_Setup.exe](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/download/v1.5.2/SHINDESK_VPN_Setup.exe) · [SHA-256](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/download/v1.5.2/SHINDESK_VPN_Setup.exe.sha256) |
| **Android (ARM64)** | `v1.5.2` | `android-v1.5.2` | [SHN_VPN_arm64-v8a.apk](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/download/android-v1.5.2/SHN_VPN_arm64-v8a.apk) |
| **Android (ARMv7)** | `v1.5.2` | `android-v1.5.2` | [SHN_VPN_armeabi-v7a.apk](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/download/android-v1.5.2/SHN_VPN_armeabi-v7a.apk) |

> **Release Tagging Rule (prevents Windows/Android mix-ups):**
> - **Windows** releases use `vX.Y.Z` (or `win-vX.Y.Z`) and are marked as **Latest**.
> - **Android** releases always use `android-vX.Y.Z` and MUST be published with `--latest=false`.
> - The in-app Windows updater queries `/releases`, strictly ignores `android-*` tags, skips drafts/prereleases, and only selects releases containing a `.exe` installer.

---

## Core Features

- **4 Proxy & TUN Engines**:
  - **System Proxy (Xray-core)**
  - **tun2socks TUN (Xray + Go gVisor)**
  - **tun2proxy TUN (Xray + Rust)**
  - **Xray TUN (Native Wintun)**
- **Full Protocol Support**: VLESS, VMess, Trojan, Shadowsocks, WireGuard (plus Cloudflare WARP & Chain Proxy / entry-hop routing), with Clash YAML & base64 subscription parsers.
- **Frameless Windows 11 One UI**:
  - Rounded frameless titlebar (`DWMWCP_ROUND`), embedded **Vazirmatn** Persian font (400/500/600/700), 4-tab Settings, and **Crimson Red** default accent.
  - Graphic **System Tray flyout popup** with dynamic gray/red icon, quick connect/disconnect, recently used servers, engine switcher, and global `Ctrl+Alt+V` hotkey.
  - In-memory `shindesk://localhost/` custom protocol with `--no-proxy-server` (zero `127.0.0.1` UI port conflicts).
- **Diagnostics & Tools**:
  - **30-concurrent streaming ping** with live spinners and Happ-style entry-IP GeoIP flag detection.
  - **DownDetector (29 services)** including **MuseAI**, **ClassIn**, and **VooV Meeting**.
  - **Exit IP & Unlock Checker**, **DNS Leak Test**, **Speedtest**, **QR Generator & Scanner**, **7-Day Usage Chart**, **Live Logs**, **Backup Export/Import**, **Trusted Wi-Fi Auto-Connect**, and **Clean Uninstall**.
- **All-in-One Offline Installer**:
  - Bundles `ProxyDesk.exe`, `WebView2Loader.dll`, `pd-core.exe`, `pd-tun2proxy.exe`, `pd-tun2socks.exe`, `wintun.dll`, and Iran `geoip.dat` & `geosite.dat`.
  - Automatic startup healing (`startup_network_heal_sync`) and background verification/download for any missing core assets.

---

## Changelog

### v1.5.2 (Windows)
- **Full Source Code Restored & Published**: Reconstructed and pushed the complete Rust + WebView2 desktop source code to `main` so source and releases stay in sync.
- **Fixed Windows vs. Android Release Mix-Up**:
  - Separated Windows and Android download links/badges in `README.md`.
  - Hardened `check_app_github_update()` in `src/engine/updater.rs` to sort by semantic version, support `v*` / `win-v*` tags, strictly exclude `android-*` / draft / prerelease tags, and prefer `SHINDESK_VPN_Setup.exe` assets.
  - Restored Windows release as GitHub `Latest` (`v1.5.2`) so `android-v*` tags no longer hijack Windows updates.

### v1.5.1 / v1.3.7
- Migrated UI & API bridge to in-memory `shindesk://localhost/` custom protocol with `--no-proxy-server`.
- Added automatic startup healing (`startup_network_heal_sync`) and silent missing-asset download on launch.
- Bundled all engines (`Xray-core`, `tun2proxy`, `tun2socks`, `wintun.dll`) and Iran `geoip.dat` / `geosite.dat`.
