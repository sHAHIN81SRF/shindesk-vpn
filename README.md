# SHINDESK VPN

Fast, lightweight, native Windows desktop VPN client powered by **Xray-core** and **sing-box TUN**.

[![Latest Release](https://img.shields.io/github/v/release/sHAHIN81SRF/=Download&color=0d9488)](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue)](#installation)

---

## What's New in v1.1.0

- **Redesigned 2-Column Desktop UI**: Mature sidebar layout (Servers, Stats & Tools, Routing & Split, Settings, Logs & Updates), crisp monochrome SVG icons, live mini sparkline, Ctrl+K quick search, and full Dark & Light themes.
- **Explicit Per-Row Connect Button + Right-Click Context Menu**: Click Connect directly on any server (clicking/double-clicking the row never triggers accidental connects), and right-click or click ⋯ for Test, QR & Note, Set as Chain Exit, Star, Copy Link, or Delete.
- **Single-Core Batch Tester**: Tests up to 10 servers concurrently inside a single core process (**3–5× faster** with half the CPU/disk overhead).
- **Idle RAM Trimming & Eco Adaptive Polling**: Automatically trims working-set memory when minimized to System Tray and adapts polling cadence when idle.
- **Smaller Ultra-Compressed Installer**: Compressed with LZMA2/ultra64 (29.9 MB).

## Core Features

- **Dual Engines**: **System Proxy (Xray-core)** and full-device **sing-box TUN** (instant connect, zero blackout).
- **7 Protocols**: VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC, and WireGuard.
- **Fast YouTube & Unpoisoned DNS**: **QUIC (UDP 443) blocker**, **FakeIP mode**, **DoH presets**, and remote proxy DNS routing.
- **Advanced Routing**: **Per-App Split Tunneling** with visual Windows **Process Picker**, **Custom Domain Rules**, **URL-Test Balance**, **Chain Proxy / WARP Exit**, **Bypass Iran & LAN**, **Ad Blocker**, and **Kill Switch**.
- **Built-in Tools**: Unified **Ping + Gemini** tester, **Exit IP & Unlock Checker** (Gemini, ChatGPT, Claude, YouTube, Netflix), **Speedtest**, **DNS Leak Test**, **QR Generator & Image Scanner**, **7-Day Usage Chart**, **Live Logs**, **Backup Export/Import**, **Smart System Tray**, **Ctrl+Alt+V Hotkey**, **Trusted Wi-Fi Auto-Connect**, and **GitHub Auto-Updater**.

---

## Installation

1. Download **SHINDESK_VPN_Setup.exe** from the [**Latest Release**](https://github.com/sHAHIN81SRF/shindesk-vpn/releases/latest).
2. Run the installer (Administrator privileges are requested for sing-box TUN).
3. Existing 1.0.0 users can update directly from inside the app via **Logs & Updates → Check Updates**.

### Verify Checksum (1.1.0)

```text
db48500b7c3b79de1fdf64d20811ff7d400adbf7f7fca0c9021c96ba5f225e8c  SHINDESK_VPN_Setup.exe
```