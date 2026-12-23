# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core** and **sing-box TUN**.

[![Latest Release](https://img.shields.io/github/v/release/sHAHIN81SRF/=Download&color=0d9488)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue)](#installation)

---

## What's New in v1.1.2

- **New DownDetector (28 Services)**: Categorized, clean linear row-by-row monitor with status filters (All, Up, Slow, Down / Blocked), HTTP status codes, and latency in ms:
  - **AI & Work**: Google, Gemini, ChatGPT, Claude, Perplexity, GitHub, Slack, Notion
  - **Education & Meetings**: **ClassIn**, **VooV Meeting**, Zoom, Google Meet, Microsoft Teams, Skype
  - **Social & Messaging**: Telegram, Instagram, WhatsApp, X (Twitter), Discord, Reddit, LinkedIn, TikTok
  - **Streaming & Gaming**: YouTube, Netflix, Spotify, Twitch, Cloudflare, Steam
- **Bug Fixes**: Fixed Clear on Manual Servers so it never deletes subscriptions, and unified lush_traffic_to_history for accurate TUN crash-recovery daily usage recording.

## Core Features

- **Dual Engines**: **System Proxy (Xray-core)** and full-device **sing-box TUN** (instant connect, zero blackout).
- **7 Protocols**: VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.
- **Fast YouTube & Unpoisoned DNS**: **QUIC (UDP 443) blocker**, **FakeIP mode**, **DoH presets**, and remote proxy DNS routing.
- **Advanced Routing**: **Per-App Split Tunneling** with visual Windows **Process Picker**, **Custom Domain Rules**, **URL-Test Balance**, **Chain Proxy / WARP Exit**, **Bypass Iran & LAN**, **Ad Blocker**, and **Kill Switch**.
- **Built-in Tools**: **Per-Group Test**, **Per-Server Ping**, **Unified Smart + Add**, **Exit IP & Unlock Checker**, **Speedtest**, **DNS Leak Test**, **QR Generator & Scanner**, **7-Day Usage Chart**, **Live Logs**, **Backup Export/Import**, **Smart System Tray**, **Ctrl+Alt+V Hotkey**, **Trusted Wi-Fi Auto-Connect**, and **GitHub Auto-Updater**.

---

## Installation

1. Download **SHINDESK_VPN_Setup.exe** from the [**Latest Release**](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest).
2. Run the installer (Administrator privileges are requested to cleanly close any running instance and support sing-box TUN).
3. Existing users can update directly from inside the app via **Logs & Updates → Check Updates**.

### Verify Checksum (1.1.2)

```text
eecda016d66098197091c9748f1868b3eba9ef41d15944b8539ec2b342ef2154  SHINDESK_VPN_Setup.exe
```