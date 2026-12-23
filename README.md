# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core** and **sing-box TUN**.

[![Latest Release](https://img.shields.io/github/v/release/sHAHIN81SRF/=Download&color=0d9488)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue)](#installation)

---

## What's New in v1.1.1

- **Per-Group Test Button**: Each subscription (and Manual Servers) now has its own independent Test button next to Update / Edit / Delete so testing never runs across all subscriptions at once.
- **Per-Server Ping Button**: Dedicated Ping button right beside Connect on every server row for instant single-server latency checks.
- **Unified Smart + Add Button**: Replaces separate + Server and + Sub buttons with a single smart modal (and smart Paste) that automatically detects Subscription URLs vs. Server Configs / Base64.
- **Hardened Check IP & Services**: 3-tier Exit IP fallback (ipwho.is → ipinfo.io → Cloudflare trace), improved ChatGPT / Claude detection via cdn-cgi/trace, and accurate Gemini 429 / Timeout badges.
- **UI Rendering Optimizations**: Added CSS layout containment, lighter hover transitions, and debounced search input while keeping the clean 2-column v1.1.0 desktop design.

## Core Features

- **Dual Engines**: **System Proxy (Xray-core)** and full-device **sing-box TUN** (instant connect, zero blackout).
- **7 Protocols**: VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.
- **Fast YouTube & Unpoisoned DNS**: **QUIC (UDP 443) blocker**, **FakeIP mode**, **DoH presets**, and remote proxy DNS routing.
- **Advanced Routing**: **Per-App Split Tunneling** with visual Windows **Process Picker**, **Custom Domain Rules**, **URL-Test Balance**, **Chain Proxy / WARP Exit**, **Bypass Iran & LAN**, **Ad Blocker**, and **Kill Switch**.
- **Built-in Tools**: **Exit IP & Unlock Checker** (Gemini, ChatGPT, Claude, YouTube, Netflix), **Speedtest**, **DNS Leak Test**, **QR Generator & Image Scanner**, **7-Day Usage Chart**, **Live Logs**, **Backup Export/Import**, **Smart System Tray**, **Ctrl+Alt+V Hotkey**, **Trusted Wi-Fi Auto-Connect**, and **GitHub Auto-Updater**.

---

## Installation

1. Download **SHINDESK_VPN_Setup.exe** from the [**Latest Release**](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest).
2. Run the installer (Administrator privileges are requested to cleanly close any running instance and support sing-box TUN).
3. Existing 1.0.0 / 1.1.0 users can update directly from inside the app via **Logs & Updates → Check Updates**.

### Verify Checksum (1.1.1)

```text
6df663c6b9585e8f8196e813b85a62f57b1432f942e0678593cf57c30915ca8c  SHINDESK_VPN_Setup.exe
```