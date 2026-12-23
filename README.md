# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core** and **sing-box TUN**.

[![Latest Release](https://img.shields.io/github/v/release/sHAHIN81SRF/=Download&color=0d9488)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue)](#installation)

---

## Features

- **Dual High-Speed Engines**: Switch seamlessly between **System Proxy (Xray-core)** and full-device **sing-box TUN** (with instant connect & zero blackout).
- **7 Supported Protocols**: VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.
- **Fast YouTube & Unpoisoned DNS**: Built-in **QUIC (UDP 443) blocker**, **FakeIP mode**, **DoH presets** (Cloudflare, Google, Quad9, AdGuard), and remote proxy DNS routing.
- **Advanced Routing**:
  - **Per-App Split Tunneling** with a live Windows **Process Picker**
  - **Custom Direct & Proxy Domain Rules**
  - **URL-Test Multi-Server Load Balancing** & **Chain Proxy / WARP Exit Detour**
  - **Bypass Iran & LAN**, **Ad Blocker**, and **TUN Kill Switch**
- **Built-in Diagnostics & Tools**:
  - Unified **Ping + Gemini** tester with live clickable ping
  - **Exit IP & Multi-Service Unlock Checker** (Gemini, ChatGPT, Claude, YouTube, Netflix)
  - **Real Download Speedtest (Mbps)** & **DNS Leak Test**
  - **QR Code Generator & Image Scanner**, **Personal Server Notes**, **1-Click Dead/Duplicate Cleaner**
  - **7-Day Usage History**, **Live Log Viewer**, **Backup Export/Import**
- **Native Windows Experience**:
  - **Smart System Tray** (live status badge + quick Connect/Disconnect & Mode switch)
  - **Global Hotkey (Ctrl + Alt + V)** & **Trusted Wi-Fi Auto-Connect**
  - **Built-in Auto-Updater** for SHINDESK VPN, Xray-core, sing-box, and GeoIP/GeoSite rules

---

## Installation

1. Download **SHINDESK_VPN_Setup.exe** from the [**Latest Release**](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest).
2. Run the installer (Administrator privileges are requested for sing-box TUN).
3. Launch **SHINDESK VPN**, paste your server link or add a subscription, and connect.

### Verify Checksum (1.0.0)

```text
222757808e4b1aa18247c3a71f798001abb628958e939065c137a985a4403c0a  SHINDESK_VPN_Setup.exe
```

---

## Auto-Updates

SHINDESK VPN automatically checks this repository's [Releases](https://github.com/sHAHIN81SRF/shindesk-vpn/releases) for new versions, verifies the SHA-256 checksum, and installs updates seamlessly.