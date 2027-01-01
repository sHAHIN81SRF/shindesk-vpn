(() => {
  const $ = (id) => document.getElementById(id);

  const state = {
    subscriptions: [],
    servers: [],
    settings: {},
    vpn: { connected: false, mode: "system_proxy" },
    capabilities: {},
    usageHistory: [],
    appVersion: "1.5.1",
    visibleLimit: 80,
    countryFilter: "",
    gridLayout: (() => { try { return localStorage.getItem("pd_grid_layout") === "1"; } catch (_) { return false; } })(),
    livePingAuto: (() => { try { return localStorage.getItem("pd_live_ping_auto") !== "0"; } catch (_) { return true; } })(),
    editingServerId: null,
    localIp: "",
    localCountry: "",
    exitIp: "",
    exitCountry: "",
    exitIpForServer: null,
    filter: "all",
    search: "",
    sortByPing: false,
    selectedGroup: (() => { try { return localStorage.getItem("pd_selected_group") || ""; } catch (_) { return ""; } })(),
    collapsed: new Set(),
    manualToggledByUser: false,
    subRev: null,
    testing: false,
    testingGroup: null,
    testingIds: new Set(),
    testJobId: "",
    testAbort: false,
    connecting: false,
    connectingServerId: null,
    disconnecting: false,
    justConnected: false,
    editingSubId: null,
    qrServerId: null,
    qrServerUri: "",
    ctxServerId: null,
    rawLogs: [],
    pendingUpdate: null,
    runningProcs: [],
    selectedProcs: new Set(),
    chartDown: new Array(40).fill(0),
    chartUp: new Array(40).fill(0),
    miniSpark: new Array(20).fill(0),
    pollTimer: null,
    idleTicks: 0,
  };

  async function api(path, opts = {}) {
    const headers = Object.assign(
      { "X-PD-Token": window.__PD_TOKEN__ || "" },
      opts.body ? { "Content-Type": "application/json" } : {},
      opts.headers || {}
    );
    const res = await fetch(path, Object.assign({}, opts, { headers }));
    let data = null;
    try { data = await res.json(); } catch (_) {}
    if (!res.ok) throw new Error((data && data.error) || `HTTP ${res.status}`);
    return data || {};
  }

  function toast(msg, kind = "") {
    const host = $("toastHost");
    const el = document.createElement("div");
    el.className = `toast ${kind}`;
    el.textContent = msg;
    host.appendChild(el);
    setTimeout(() => el.remove(), 3200);
  }

  function esc(str) {
    return String(str ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");
  }

  function fmtBytes(b) {
    if (!b || b < 0) return "0 B";
    const u = ["B", "KB", "MB", "GB", "TB"];
    let i = 0; let v = b;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return `${v.toFixed(i > 1 ? 2 : i === 1 ? 1 : 0)} ${u[i]}`;
  }

  function fmtSpeed(bps) { return `${fmtBytes(bps)}/s`; }

  function fmtUptime(startedAt) {
    if (!startedAt) return "";
    const diff = Math.max(0, Math.floor(Date.now() / 1000) - startedAt);
    const h = String(Math.floor(diff / 3600)).padStart(2, "0");
    const m = String(Math.floor((diff % 3600) / 60)).padStart(2, "0");
    const s = String(diff % 60).padStart(2, "0");
    return `${h}:${m}:${s}`;
  }

  function modeLabel(m) {
    if (m === "xray_tun") return "Xray TUN";
    if (m === "tun2socks") return "tun2socks TUN";
    if (m === "tun2proxy") return "tun2proxy TUN";
    return "System Proxy";
  }
  function isGeminiOk(s) { return (s.gemini || "").toUpperCase() === "OK"; }
  function isGeminiBlocked(s) {
    const g = (s.gemini || "").toUpperCase();
    return g === "BLOCK" || g === "BLOCKED" || g === "FAIL" || g === "429" || g === "TIMEOUT" || g === "UNSUPPORTED";
  }

  function detectImportKind(raw) {
    const clean = (raw || "").trim();
    if (!clean) return "empty";
    const lines = clean.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
    if (lines.length === 1 && /^https?:\/\/\S+$/i.test(lines[0])) {
      return "subscription";
    }
    if (/^(vless|vmess|trojan|ss|hysteria2|hy2|tuic|wireguard|wg):\/\//im.test(clean)) {
      return "servers";
    }
    if (lines.length >= 1 && /^[A-Za-z0-9+/=_\-]{16,}$/.test(lines.join(""))) {
      return "servers";
    }
    return "unknown";
  }

  function applyTheme(theme) {
    const t = theme === "light" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", t);
    $("themeIconSun").style.display = t === "dark" ? "" : "none";
    $("themeIconMoon").style.display = t === "dark" ? "none" : "";
    document.querySelectorAll("#themeChoiceBtns [data-theme-pick]").forEach((b) => {
      b.classList.toggle("btn-primary", b.dataset.themePick === t);
    });
  }

  function applyAccent(accent) {
    const allowed = ["rose", "indigo", "emerald", "cyan", "amber", "slate"];
    const a = allowed.includes(accent) ? accent : "rose";
    if (a === "rose") document.documentElement.removeAttribute("data-accent");
    else document.documentElement.setAttribute("data-accent", a);
    try { localStorage.setItem("pd_accent", a); } catch (_) {}
    document.querySelectorAll("#accentSwatches .accent-swatch").forEach((sw) => {
      sw.classList.toggle("active", sw.dataset.accentPick === a);
    });
  }
  applyAccent((() => { try { return localStorage.getItem("pd_accent") || "rose"; } catch (_) { return "rose"; } })());

  function applyDensity(d) {
    const mode = d === "compact" ? "compact" : "cozy";
    document.documentElement.setAttribute("data-density", mode);
    try { localStorage.setItem("pd_density", mode); } catch (_) {}
    document.querySelectorAll("#densityChoiceBtns [data-density-pick]").forEach((b) => {
      b.classList.toggle("btn-primary", b.dataset.densityPick === mode);
    });
  }
  function applyReducedMotion(on) {
    if (on) document.documentElement.setAttribute("data-reduced-motion", "1");
    else document.documentElement.removeAttribute("data-reduced-motion");
    try { localStorage.setItem("pd_reduced_motion", on ? "1" : "0"); } catch (_) {}
    if ($("setReducedMotion")) $("setReducedMotion").checked = !!on;
  }
  applyDensity((() => { try { return localStorage.getItem("pd_density") || "cozy"; } catch (_) { return "cozy"; } })());
  applyReducedMotion((() => { try { return localStorage.getItem("pd_reduced_motion") === "1"; } catch (_) { return false; } })());
  if ($("setLivePingAuto")) $("setLivePingAuto").checked = state.livePingAuto;

  const flagSvgCache = new Map();
  function renderFlagSvg(code) {
    const c = (code || "").toUpperCase();
    if (flagSvgCache.has(c)) return flagSvgCache.get(c);
    const map = {
      DE: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#111827"/><rect y=".67" width="3" height=".67" fill="#dc2626"/><rect y="1.33" width="3" height=".67" fill="#facc15"/></svg>`,
      NL: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#1d4ed8"/><rect width="3" height=".67" fill="#dc2626"/><rect y=".67" width="3" height=".67" fill="#fff"/></svg>`,
      FR: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#1d4ed8"/><rect x="1" width="1" height="2" fill="#fff"/><rect x="2" width="1" height="2" fill="#dc2626"/></svg>`,
      IT: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#16a34a"/><rect x="1" width="1" height="2" fill="#fff"/><rect x="2" width="1" height="2" fill="#dc2626"/></svg>`,
      FI: `<svg viewBox="0 0 18 11"><rect width="18" height="11" fill="#fff"/><rect x="5" width="3" height="11" fill="#1d4ed8"/><rect y="4" width="18" height="3" fill="#1d4ed8"/></svg>`,
      SE: `<svg viewBox="0 0 16 10"><rect width="16" height="10" fill="#0284c7"/><rect x="5" width="2" height="10" fill="#facc15"/><rect y="4" width="16" height="2" fill="#facc15"/></svg>`,
      GB: `<svg viewBox="0 0 60 30"><rect width="60" height="30" fill="#012169"/><path d="M0,0 60,30 M60,0 0,30" stroke="#fff" stroke-width="6"/><path d="M0,0 60,30 M60,0 0,30" stroke="#c8102e" stroke-width="3"/><path d="M30,0 v30 M0,15 h60" stroke="#fff" stroke-width="10"/><path d="M30,0 v30 M0,15 h60" stroke="#c8102e" stroke-width="6"/></svg>`,
      US: `<svg viewBox="0 0 19 10"><rect width="19" height="10" fill="#b91c1c"/><path d="M0,1.5h19M0,3.5h19M0,5.5h19M0,7.5h19M0,9.5h19" stroke="#fff" stroke-width=".8"/><rect width="8" height="5.4" fill="#1e3a8a"/></svg>`,
      CA: `<svg viewBox="0 0 4 2"><rect width="4" height="2" fill="#fff"/><rect width="1" height="2" fill="#dc2626"/><rect x="3" width="1" height="2" fill="#dc2626"/><circle cx="2" cy="1" r=".42" fill="#dc2626"/></svg>`,
      TR: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#dc2626"/><circle cx="1.2" cy="1" r=".5" fill="#fff"/><circle cx="1.35" cy="1" r=".4" fill="#dc2626"/><circle cx="1.9" cy="1" r=".16" fill="#fff"/></svg>`,
      JP: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#fff"/><circle cx="1.5" cy="1" r=".56" fill="#dc2626"/></svg>`,
      CH: `<svg viewBox="0 0 5 5"><rect width="5" height="5" fill="#dc2626"/><rect x="2" y="1" width="1" height="3" fill="#fff"/><rect x="1" y="2" width="3" height="1" fill="#fff"/></svg>`,
      PL: `<svg viewBox="0 0 2 2"><rect width="2" height="1" fill="#fff"/><rect y="1" width="2" height="1" fill="#dc2626"/></svg>`,
      AT: `<svg viewBox="0 0 3 3"><rect width="3" height="3" fill="#dc2626"/><rect y="1" width="3" height="1" fill="#fff"/></svg>`,
      RU: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#fff"/><rect y="1" width="3" height="1" fill="#1d4ed8"/><rect y="2" width="3" height="1" fill="#dc2626"/></svg>`,
      SG: `<svg viewBox="0 0 3 2"><rect width="3" height="1" fill="#dc2626"/><rect y="1" width="3" height="1" fill="#fff"/></svg>`,
      IR: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#16a34a"/><rect y="1" width="3" height="1" fill="#fff"/><rect y="2" width="3" height="1" fill="#dc2626"/></svg>`,
      AE: `<svg viewBox="0 0 4 3"><rect width="4" height="1" fill="#16a34a"/><rect y="1" width="4" height="1" fill="#fff"/><rect y="2" width="4" height="1" fill="#111827"/><rect width="1" height="3" fill="#dc2626"/></svg>`,
      ES: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#dc2626"/><rect y=".5" width="3" height="1" fill="#facc15"/></svg>`,
      RO: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#1d4ed8"/><rect x="1" width="1" height="2" fill="#facc15"/><rect x="2" width="1" height="2" fill="#dc2626"/></svg>`,
      UA: `<svg viewBox="0 0 3 2"><rect width="3" height="1" fill="#2563eb"/><rect y="1" width="3" height="1" fill="#facc15"/></svg>`,
      NO: `<svg viewBox="0 0 22 16"><rect width="22" height="16" fill="#dc2626"/><rect x="6" width="4" height="16" fill="#fff"/><rect y="6" width="22" height="4" fill="#fff"/><rect x="7" width="2" height="16" fill="#1e3a8a"/><rect y="7" width="22" height="2" fill="#1e3a8a"/></svg>`,
      CZ: `<svg viewBox="0 0 3 2"><rect width="3" height="1" fill="#fff"/><rect y="1" width="3" height="1" fill="#dc2626"/><polygon points="0,0 1.4,1 0,2" fill="#1d4ed8"/></svg>`,
      BE: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#111827"/><rect x="1" width="1" height="2" fill="#facc15"/><rect x="2" width="1" height="2" fill="#dc2626"/></svg>`,
      IE: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#16a34a"/><rect x="1" width="1" height="2" fill="#fff"/><rect x="2" width="1" height="2" fill="#f97316"/></svg>`,
      BG: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#fff"/><rect y="1" width="3" height="1" fill="#16a34a"/><rect y="2" width="3" height="1" fill="#dc2626"/></svg>`,
      HU: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#dc2626"/><rect y="1" width="3" height="1" fill="#fff"/><rect y="2" width="3" height="1" fill="#16a34a"/></svg>`,
      LV: `<svg viewBox="0 0 5 3"><rect width="5" height="3" fill="#991b1b"/><rect y="1.2" width="5" height=".6" fill="#fff"/></svg>`,
      LT: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#facc15"/><rect y="1" width="3" height="1" fill="#16a34a"/><rect y="2" width="3" height="1" fill="#dc2626"/></svg>`,
      EE: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#2563eb"/><rect y="1" width="3" height="1" fill="#111827"/><rect y="2" width="3" height="1" fill="#fff"/></svg>`,
      HK: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#dc2626"/><circle cx="1.5" cy="1" r=".42" fill="#fff"/></svg>`,
      KR: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#fff"/><circle cx="1.5" cy="1" r=".48" fill="#dc2626"/><path d="M1.02 1a.48.48 0 0 0 .96 0z" fill="#1d4ed8"/></svg>`,
      IN: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#f97316"/><rect y="1" width="3" height="1" fill="#fff"/><rect y="2" width="3" height="1" fill="#16a34a"/><circle cx="1.5" cy="1.5" r=".25" fill="#1e3a8a"/></svg>`,
      BR: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#16a34a"/><polygon points="1.5,.2 2.7,1 1.5,1.8 .3,1" fill="#facc15"/><circle cx="1.5" cy="1" r=".36" fill="#1e3a8a"/></svg>`,
      AU: `<svg viewBox="0 0 6 3"><rect width="6" height="3" fill="#1e3a8a"/><rect width="3" height="1.5" fill="#dc2626"/><circle cx="4.5" cy="1.5" r=".35" fill="#fff"/></svg>`,
      CY: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#fff"/><ellipse cx="1.5" cy="1" rx=".6" ry=".35" fill="#d97706"/></svg>`,
      AM: `<svg viewBox="0 0 3 3"><rect width="3" height="1" fill="#dc2626"/><rect y="1" width="3" height="1" fill="#1d4ed8"/><rect y="2" width="3" height="1" fill="#f97316"/></svg>`,
      KZ: `<svg viewBox="0 0 3 2"><rect width="3" height="2" fill="#0ea5e9"/><circle cx="1.5" cy="1" r=".38" fill="#facc15"/></svg>`,
      MD: `<svg viewBox="0 0 3 2"><rect width="1" height="2" fill="#1d4ed8"/><rect x="1" width="1" height="2" fill="#facc15"/><rect x="2" width="1" height="2" fill="#dc2626"/></svg>`,
    };
    const svg = map[c];
    let res = "";
    if (svg) {
      res = svg.replace("<svg ", '<svg preserveAspectRatio="xMidYMid slice" ');
    } else if (/^[A-Z]{2}$/.test(c)) {
      // Compact full-bleed vector flag specs for ALL remaining 200+ ISO-3166-1 countries
      // Format: [kind, c1, c2, c3] where kind: h=horiz-3, v=vert-3, b=horiz-2, d=vert-2, c=cross, k=canton, o=disc
      const ext = {
        AF:["v","#111827","#dc2626","#16a34a"],AX:["c","#0284c7","#facc15","#dc2626"],AL:["o","#dc2626","#111827"],
        DZ:["d","#16a34a","#fff","#dc2626"],AS:["k","#1e3a8a","#dc2626","#fff"],AD:["v","#1d4ed8","#facc15","#dc2626"],
        AO:["b","#dc2626","#111827","#facc15"],AI:["k","#1e3a8a","#dc2626","#fff"],AQ:["o","#38bdf8","#fff"],
        AG:["h","#dc2626","#111827","#0284c7"],AR:["h","#38bdf8","#fff","#38bdf8"],AW:["h","#0284c7","#0284c7","#facc15"],
        AZ:["h","#0284c7","#dc2626","#16a34a"],BS:["h","#06b6d4","#facc15","#06b6d4"],BH:["d","#fff","#dc2626"],
        BD:["o","#15803d","#dc2626"],BB:["v","#1d4ed8","#facc15","#1d4ed8"],BY:["b","#dc2626","#16a34a"],
        BZ:["h","#dc2626","#1d4ed8","#dc2626"],BJ:["v","#16a34a","#facc15","#dc2626"],BM:["k","#dc2626","#1e3a8a","#fff"],
        BT:["b","#facc15","#f97316"],BO:["h","#dc2626","#facc15","#16a34a"],BQ:["h","#dc2626","#fff","#1d4ed8"],
        BA:["d","#1d4ed8","#facc15"],BW:["h","#38bdf8","#111827","#38bdf8"],BV:["c","#dc2626","#fff","#1e3a8a"],
        IO:["k","#1e3a8a","#fff","#dc2626"],BN:["h","#facc15","#fff","#111827"],BF:["b","#dc2626","#16a34a"],
        BI:["c","#dc2626","#fff","#16a34a"],KH:["h","#1d4ed8","#dc2626","#1d4ed8"],CM:["v","#16a34a","#dc2626","#facc15"],
        CV:["h","#1d4ed8","#fff","#dc2626"],KY:["k","#1e3a8a","#dc2626","#fff"],CF:["h","#1d4ed8","#fff","#16a34a"],
        TD:["v","#1e3a8a","#facc15","#dc2626"],CL:["b","#fff","#dc2626","#1d4ed8"],CN:["k","#dc2626","#facc15"],
        CX:["b","#1d4ed8","#16a34a"],CC:["o","#15803d","#facc15"],CO:["h","#facc15","#1d4ed8","#dc2626"],
        KM:["h","#facc15","#fff","#dc2626"],CG:["v","#16a34a","#facc15","#dc2626"],CD:["h","#0284c7","#dc2626","#0284c7"],
        CK:["k","#1e3a8a","#dc2626","#fff"],CR:["h","#1d4ed8","#dc2626","#1d4ed8"],CI:["v","#f97316","#fff","#16a34a"],
        HR:["h","#dc2626","#fff","#1d4ed8"],CU:["h","#1d4ed8","#fff","#1d4ed8"],CW:["h","#1d4ed8","#1d4ed8","#facc15"],
        DK:["c","#dc2626","#fff","#fff"],DJ:["b","#38bdf8","#16a34a"],DM:["c","#15803d","#facc15","#111827"],
        DO:["c","#1d4ed8","#fff","#dc2626"],EC:["h","#facc15","#1d4ed8","#dc2626"],EG:["h","#dc2626","#fff","#111827"],
        SV:["h","#1d4ed8","#fff","#1d4ed8"],GQ:["h","#16a34a","#fff","#dc2626"],ER:["b","#16a34a","#0284c7"],
        SZ:["h","#1d4ed8","#dc2626","#1d4ed8"],ET:["h","#16a34a","#facc15","#dc2626"],FK:["k","#1e3a8a","#dc2626","#fff"],
        FO:["c","#fff","#1d4ed8","#dc2626"],FJ:["k","#38bdf8","#dc2626","#1e3a8a"],GF:["v","#1d4ed8","#fff","#dc2626"],
        PF:["h","#dc2626","#fff","#dc2626"],TF:["k","#1e3a8a","#dc2626","#fff"],GA:["h","#16a34a","#facc15","#1d4ed8"],
        GM:["h","#dc2626","#1d4ed8","#16a34a"],GE:["c","#fff","#dc2626","#dc2626"],GH:["h","#dc2626","#facc15","#16a34a"],
        GI:["b","#fff","#dc2626"],GR:["h","#0284c7","#fff","#0284c7"],GL:["b","#fff","#dc2626"],
        GD:["h","#dc2626","#facc15","#16a34a"],GP:["v","#1d4ed8","#fff","#dc2626"],GU:["o","#1d4ed8","#dc2626"],
        GT:["v","#38bdf8","#fff","#38bdf8"],GG:["c","#fff","#dc2626","#facc15"],GN:["v","#dc2626","#facc15","#16a34a"],
        GW:["v","#dc2626","#facc15","#16a34a"],GY:["h","#16a34a","#facc15","#dc2626"],HT:["b","#1d4ed8","#dc2626"],
        HM:["k","#1e3a8a","#dc2626","#fff"],VA:["d","#facc15","#fff"],HN:["h","#0284c7","#fff","#0284c7"],
        IS:["c","#1d4ed8","#fff","#dc2626"],ID:["b","#dc2626","#fff"],IQ:["h","#dc2626","#fff","#111827"],
        IM:["o","#dc2626","#fff"],IL:["h","#fff","#1d4ed8","#fff"],JM:["c","#16a34a","#facc15","#111827"],
        JE:["c","#fff","#dc2626","#dc2626"],JO:["h","#111827","#fff","#16a34a"],KE:["h","#111827","#dc2626","#16a34a"],
        KI:["b","#dc2626","#1d4ed8"],KP:["h","#1d4ed8","#dc2626","#1d4ed8"],KW:["h","#16a34a","#fff","#dc2626"],
        KG:["o","#dc2626","#facc15"],LA:["h","#dc2626","#1d4ed8","#dc2626"],LB:["h","#dc2626","#fff","#dc2626"],
        LS:["h","#1d4ed8","#fff","#16a34a"],LR:["k","#dc2626","#1e3a8a","#fff"],LY:["h","#dc2626","#111827","#16a34a"],
        LI:["b","#1d4ed8","#dc2626"],LU:["h","#dc2626","#fff","#38bdf8"],MO:["o","#15803d","#facc15"],
        MG:["v","#fff","#dc2626","#16a34a"],MW:["h","#111827","#dc2626","#16a34a"],MY:["k","#dc2626","#1e3a8a","#fff"],
        MV:["o","#dc2626","#15803d"],ML:["v","#16a34a","#facc15","#dc2626"],MT:["d","#fff","#dc2626"],
        MH:["b","#1d4ed8","#f97316"],MQ:["v","#dc2626","#16a34a","#111827"],MR:["h","#dc2626","#16a34a","#dc2626"],
        MU:["h","#dc2626","#1d4ed8","#facc15"],YT:["v","#1d4ed8","#fff","#dc2626"],MX:["v","#15803d","#fff","#dc2626"],
        FM:["o","#38bdf8","#fff"],MC:["b","#dc2626","#fff"],MN:["v","#dc2626","#1d4ed8","#dc2626"],
        ME:["o","#dc2626","#facc15"],MS:["k","#1e3a8a","#dc2626","#fff"],MA:["o","#dc2626","#15803d"],
        MZ:["h","#16a34a","#111827","#facc15"],MM:["h","#facc15","#16a34a","#dc2626"],NA:["h","#1d4ed8","#dc2626","#16a34a"],
        NR:["h","#1e3a8a","#facc15","#1e3a8a"],NP:["b","#dc2626","#1d4ed8"],NC:["h","#1d4ed8","#dc2626","#16a34a"],
        NZ:["k","#1e3a8a","#dc2626","#fff"],NI:["h","#0284c7","#fff","#0284c7"],NE:["h","#f97316","#fff","#16a34a"],
        NG:["v","#15803d","#fff","#15803d"],NU:["k","#facc15","#1e3a8a","#dc2626"],NF:["v","#15803d","#fff","#15803d"],
        MK:["o","#dc2626","#facc15"],MP:["o","#0284c7","#fff"],OM:["h","#fff","#dc2626","#16a34a"],
        PK:["d","#fff","#15803d"],PW:["o","#38bdf8","#facc15"],PS:["h","#111827","#fff","#16a34a"],
        PA:["b","#fff","#1d4ed8"],PG:["b","#dc2626","#111827"],PY:["h","#dc2626","#fff","#1d4ed8"],
        PE:["v","#dc2626","#fff","#dc2626"],PH:["b","#1d4ed8","#dc2626"],PN:["k","#1e3a8a","#dc2626","#fff"],
        PT:["d","#15803d","#dc2626"],PR:["h","#dc2626","#fff","#dc2626"],QA:["d","#fff","#881337"],
        RE:["v","#1d4ed8","#fff","#dc2626"],RW:["h","#0284c7","#facc15","#16a34a"],BL:["v","#1d4ed8","#fff","#dc2626"],
        SH:["k","#1e3a8a","#dc2626","#fff"],KN:["h","#16a34a","#111827","#dc2626"],LC:["o","#38bdf8","#111827"],
        MF:["v","#1d4ed8","#fff","#dc2626"],PM:["v","#1d4ed8","#fff","#dc2626"],VC:["v","#1d4ed8","#facc15","#16a34a"],
        WS:["k","#dc2626","#1e3a8a"],SM:["b","#fff","#38bdf8"],ST:["h","#16a34a","#facc15","#16a34a"],
        SA:["o","#15803d","#fff"],SN:["v","#16a34a","#facc15","#dc2626"],RS:["h","#dc2626","#1d4ed8","#fff"],
        SC:["v","#1d4ed8","#facc15","#dc2626"],SL:["h","#16a34a","#fff","#0284c7"],SX:["b","#dc2626","#1d4ed8"],
        SK:["h","#fff","#1d4ed8","#dc2626"],SI:["h","#fff","#1d4ed8","#dc2626"],SB:["b","#1d4ed8","#16a34a"],
        SO:["o","#38bdf8","#fff"],ZA:["h","#dc2626","#16a34a","#1d4ed8"],GS:["k","#1e3a8a","#dc2626","#fff"],
        SS:["h","#111827","#dc2626","#16a34a"],LK:["o","#991b1b","#facc15"],SD:["h","#dc2626","#fff","#111827"],
        SR:["h","#16a34a","#dc2626","#16a34a"],SJ:["c","#dc2626","#fff","#1e3a8a"],SY:["h","#dc2626","#fff","#111827"],
        TW:["k","#dc2626","#1e3a8a"],TJ:["h","#dc2626","#fff","#16a34a"],TZ:["h","#16a34a","#111827","#0284c7"],
        TH:["h","#dc2626","#1e3a8a","#dc2626"],TL:["o","#dc2626","#111827"],TG:["h","#16a34a","#facc15","#16a34a"],
        TK:["o","#1e3a8a","#facc15"],TO:["k","#dc2626","#fff"],TT:["o","#dc2626","#111827"],
        TN:["o","#dc2626","#fff"],TM:["o","#15803d","#dc2626"],TC:["k","#1e3a8a","#dc2626","#fff"],
        TV:["k","#38bdf8","#1e3a8a","#dc2626"],UG:["h","#111827","#facc15","#dc2626"],UM:["k","#b91c1c","#1e3a8a"],
        UY:["h","#fff","#0284c7","#fff"],UZ:["h","#0284c7","#fff","#16a34a"],VU:["b","#dc2626","#16a34a"],
        VE:["h","#facc15","#1d4ed8","#dc2626"],VN:["o","#dc2626","#facc15"],VG:["k","#1e3a8a","#dc2626","#fff"],
        VI:["o","#fff","#1d4ed8"],WF:["v","#1d4ed8","#fff","#dc2626"],EH:["h","#111827","#fff","#16a34a"],
        YE:["h","#dc2626","#fff","#111827"],ZM:["o","#15803d","#f97316"],ZW:["h","#16a34a","#facc15","#dc2626"],
        XK:["o","#1d4ed8","#facc15"]
      };
      const spec = ext[c];
      if (spec) {
        const [k, c1, c2, c3] = spec;
        if (k === "h") res = `<svg viewBox="0 0 3 3" preserveAspectRatio="xMidYMid slice"><rect width="3" height="1" fill="${c1}"/><rect y="1" width="3" height="1" fill="${c2}"/><rect y="2" width="3" height="1" fill="${c3}"/></svg>`;
        else if (k === "v") res = `<svg viewBox="0 0 3 2" preserveAspectRatio="xMidYMid slice"><rect width="1" height="2" fill="${c1}"/><rect x="1" width="1" height="2" fill="${c2}"/><rect x="2" width="1" height="2" fill="${c3}"/></svg>`;
        else if (k === "b") res = `<svg viewBox="0 0 3 2" preserveAspectRatio="xMidYMid slice"><rect width="3" height="1" fill="${c1}"/><rect y="1" width="3" height="1" fill="${c2}"/></svg>`;
        else if (k === "d") res = `<svg viewBox="0 0 3 2" preserveAspectRatio="xMidYMid slice"><rect width="1.2" height="2" fill="${c1}"/><rect x="1.2" width="1.8" height="2" fill="${c2}"/></svg>`;
        else if (k === "c") res = `<svg viewBox="0 0 18 12" preserveAspectRatio="xMidYMid slice"><rect width="18" height="12" fill="${c1}"/><rect x="5" width="3" height="12" fill="${c2}"/><rect y="4.5" width="18" height="3" fill="${c2}"/><rect x="5.7" width="1.6" height="12" fill="${c3 || c2}"/><rect y="5.2" width="18" height="1.6" fill="${c3 || c2}"/></svg>`;
        else if (k === "k") res = `<svg viewBox="0 0 6 4" preserveAspectRatio="xMidYMid slice"><rect width="6" height="4" fill="${c1}"/><rect width="3" height="2" fill="${c2}"/></svg>`;
        else res = `<svg viewBox="0 0 3 2" preserveAspectRatio="xMidYMid slice"><rect width="3" height="2" fill="${c1}"/><circle cx="1.5" cy="1" r=".48" fill="${c2}"/></svg>`;
      }
    }
    if (!res) {
      res = `<svg viewBox="0 0 24 24" fill="none" stroke="#8a94a6" stroke-width="1.6"><circle cx="12" cy="12" r="9"/><path d="M3.6 9h16.8M3.6 15h16.8"/><path d="M12 3a13 13 0 0 1 0 18M12 3a13 13 0 0 0 0 18"/></svg>`;
    }
    flagSvgCache.set(c, res);
    return res;
  }

  function detectCountryFromName(name) {
    const raw = String(name || "");
    if (!raw) return "";
    // Regional indicator flag emoji pairs (e.g. 🇩🇪 -> DE, 🇫🇮 -> FI)
    const cps = Array.from(raw);
    for (let i = 0; i < cps.length - 1; i++) {
      const a = cps[i].codePointAt(0);
      const b = cps[i + 1].codePointAt(0);
      if (a >= 0x1F1E6 && a <= 0x1F1FF && b >= 0x1F1E6 && b <= 0x1F1FF) {
        return String.fromCharCode(65 + (a - 0x1F1E6), 65 + (b - 0x1F1E6));
      }
    }
    const low = raw.toLowerCase();
    const checks = [
      ["DE", /\b(germany|frankfurt|munich|berlin|de)\b/],
      ["FI", /\b(finland|helsinki|fi)\b/],
      ["NL", /\b(netherlands|holland|amsterdam|nl)\b/],
      ["GB", /\b(united kingdom|uk|london|england|britain|gb)\b/],
      ["US", /\b(united states|usa|new york|ashburn|los angeles|dallas|miami|seattle|chicago|us)\b/],
      ["FR", /\b(france|paris|marseille|fr)\b/],
      ["IT", /\b(italy|milan|rome|it)\b/],
      ["TR", /\b(turkey|turkiye|istanbul|ankara|tr)\b/],
      ["SE", /\b(sweden|stockholm|se)\b/],
      ["CH", /\b(switzerland|zurich|geneva|ch)\b/],
      ["PL", /\b(poland|warsaw|pl)\b/],
      ["AT", /\b(austria|vienna|at)\b/],
      ["CA", /\b(canada|toronto|montreal|vancouver|ca)\b/],
      ["JP", /\b(japan|tokyo|osaka|jp)\b/],
      ["SG", /\b(singapore|sg)\b/],
      ["AE", /\b(uae|dubai|abu dhabi|emirates|ae)\b/],
      ["ES", /\b(spain|madrid|barcelona|es)\b/],
      ["RO", /\b(romania|bucharest|ro)\b/],
      ["RU", /\b(russia|moscow|ru)\b/],
      ["IR", /\b(iran|tehran|ir)\b/],
    ];
    for (const [code, re] of checks) {
      if (re.test(low)) return code;
    }
    return "";
  }

  function renderSidebarStatus() {
    const v = state.vpn || {};
    const caps = state.capabilities || {};
    const activeMode = v.connected ? v.mode : (state.settings.connection_mode || "system_proxy");
    document.querySelectorAll("#modeSwitcher .mode-btn, #hzModeCards .hz-mode-card").forEach((btn) => {
      const m = btn.dataset.mode;
      btn.classList.toggle("active", m === activeMode);
      btn.disabled = (m === "xray_tun" && caps.xray_tun_ready === false)
        || (m === "tun2socks" && caps.tun2socks_ready === false)
        || (m === "tun2proxy" && caps.tun2proxy_ready === false);
    });
    $("sbStatusDot").classList.toggle("on", !!v.connected);
    $("sbStatusText").textContent = v.connected ? "Protected" : "Offline";
    $("sbVersionText").textContent = `v${state.appVersion}`;
    $("adminBanner").style.display = caps.is_admin === false ? "flex" : "none";
    $("ksBanner").style.display = v.kill_switch_tripped ? "flex" : "none";
  }

  const COUNTRY_META = {
    DE: { name: "Germany", x: 410, y: 104 },
    NL: { name: "Netherlands", x: 394, y: 98 },
    FR: { name: "France", x: 384, y: 118 },
    IT: { name: "Italy", x: 416, y: 132 },
    FI: { name: "Finland", x: 444, y: 72 },
    SE: { name: "Sweden", x: 422, y: 74 },
    GB: { name: "United Kingdom", x: 360, y: 104 },
    US: { name: "United States", x: 146, y: 138 },
    CA: { name: "Canada", x: 154, y: 92 },
    TR: { name: "Turkey", x: 466, y: 142 },
    JP: { name: "Japan", x: 704, y: 142 },
    CH: { name: "Switzerland", x: 404, y: 120 },
    PL: { name: "Poland", x: 430, y: 102 },
    AT: { name: "Austria", x: 420, y: 116 },
    RU: { name: "Russia", x: 540, y: 84 },
    SG: { name: "Singapore", x: 634, y: 244 },
    IR: { name: "Iran", x: 510, y: 156 },
    AE: { name: "United Arab Emirates", x: 516, y: 184 },
    ES: { name: "Spain", x: 366, y: 136 },
    RO: { name: "Romania", x: 446, y: 124 },
    AU: { name: "Australia", x: 678, y: 332 },
    HK: { name: "Hong Kong", x: 656, y: 186 },
    KR: { name: "South Korea", x: 684, y: 144 },
    IN: { name: "India", x: 572, y: 188 },
    BR: { name: "Brazil", x: 224, y: 282 },
    UA: { name: "Ukraine", x: 454, y: 110 },
    NO: { name: "Norway", x: 406, y: 72 },
    CZ: { name: "Czechia", x: 418, y: 108 },
  };

  const regionDisplay = (() => {
    try { return new Intl.DisplayNames(["en"], { type: "region" }); } catch (_) { return null; }
  })();
  function countryName(code) {
    const c = (code || "").toUpperCase();
    if (!c) return "Global";
    if (COUNTRY_META[c] && COUNTRY_META[c].name) return COUNTRY_META[c].name;
    if (regionDisplay && /^[A-Z]{2}$/.test(c)) {
      try { const n = regionDisplay.of(c); if (n) return n; } catch (_) {}
    }
    return c;
  }

  function setPanelIpDisplay(ipText) {
    const el = $("rightExitIp");
    if (!el) return;
    const text = ipText || "—";
    el.textContent = text;
    const parent = el.closest(".sf-info-item");
    if (parent) {
      parent.classList.toggle("sf-span-2", text.includes(":") && text.length > 15);
    }
  }

  let localIpFetching = false;
  async function fetchLocalIpForPanel() {
    if (state.vpn.connected || localIpFetching) return;
    localIpFetching = true;
    try {
      const r = await api("/api/system/ip");
      if (r.ok && r.ip && !state.vpn.connected) {
        state.localIp = r.ip;
        state.localCountry = r.country && r.country.length > 2 ? r.country : countryName(r.country_code || r.country);
        setPanelIpDisplay(state.localIp);
        $("rightLocation").textContent = state.localCountry || "Local Network";
      }
    } catch (_) {
    } finally {
      localIpFetching = false;
    }
  }

  let ipFetching = false;
  async function fetchExitIpForPanel() {
    if (!state.vpn.connected || ipFetching) return;
    const sid = state.vpn.server_id;
    if (state.exitIpForServer === sid && state.exitIp) return;
    ipFetching = true;
    setPanelIpDisplay("Checking...");
    try {
      const r = await api("/api/system/ip");
      if (r.ok && r.ip && state.vpn.connected && state.vpn.server_id === sid) {
        state.exitIp = r.ip;
        state.exitCountry = r.country && r.country.length > 2 ? r.country : countryName(r.country_code || r.country);
        state.exitIpForServer = sid;
        setPanelIpDisplay(state.exitIp);
        if (state.exitCountry && state.exitCountry !== "Unknown") {
          $("rightLocation").textContent = state.exitCountry;
        }
      } else if (state.vpn.connected && state.vpn.server_id === sid) {
        setPanelIpDisplay("Connected");
      }
    } catch (_) {
      if (state.vpn.connected) setPanelIpDisplay("Connected");
    } finally {
      ipFetching = false;
    }
  }

  function renderHero() {
    const v = state.vpn || {};
    const card = $("heroCard");
    const btn = $("btnPower");
    const qcBtn = $("btnRightQuick");
    const isConnBusy = !!state.connecting;
    const isDiscBusy = !!state.disconnecting;
    const isBusy = isConnBusy || isDiscBusy;
    const selectedSrv = state.servers.find((s) => s.id === state.settings.last_server_id) || null;
    const switchingSrv = v.connected && selectedSrv && selectedSrv.id !== v.server_id ? selectedSrv : null;

    card.classList.toggle("connected", !!v.connected && !isBusy);
    card.classList.toggle("connecting", isConnBusy);
    card.classList.toggle("disconnecting", isDiscBusy);
    card.classList.toggle("just-connected", !!state.justConnected && !isBusy);
    btn.classList.toggle("connected", !!v.connected && !isBusy);
    btn.classList.toggle("connecting", isConnBusy);
    btn.classList.toggle("disconnecting", isDiscBusy);
    btn.disabled = isBusy;
    if (qcBtn) {
      const showAsDisconnect = !!v.connected && !switchingSrv;
      qcBtn.classList.toggle("connected", showAsDisconnect && !isBusy);
      qcBtn.classList.toggle("is-connecting", isConnBusy);
      qcBtn.classList.toggle("is-disconnecting", isDiscBusy);
      qcBtn.disabled = isBusy;
      if (isDiscBusy) {
        qcBtn.innerHTML = `<span class="btn-spin"></span><span>Disconnecting...</span>`;
      } else if (isConnBusy) {
        qcBtn.innerHTML = `<span class="btn-spin"></span><span>Connecting...</span>`;
      } else {
        qcBtn.textContent = showAsDisconnect ? "Disconnect" : "Connect";
      }
    }

    $("rightHeadline").textContent = isDiscBusy ? "Disconnecting" : isConnBusy ? "Connecting" : v.connected ? "Connected" : "Connect";
    $("rightSubline").textContent = isDiscBusy ? "closing tunnel safely..." : isConnBusy ? "establishing tunnel..." : v.connected ? "and protected" : "to stay safe";
    const rMode = state.settings.routing_mode || "bypass_iran";
    $("rightAutoConn").textContent = rMode === "global" ? "Global" : rMode === "bypass_lan" ? "Bypass LAN" : "Bypass Iran";

    const qDot = $("rightQualityDot");
    const qTxt = $("rightQualityText");
    if (qDot && qTxt) {
      qDot.className = "sf-q-dot";
      if (isDiscBusy) {
        qTxt.textContent = "Closing tunnel...";
      } else if (isConnBusy) {
        qTxt.textContent = "Establishing tunnel...";
      } else if (!v.connected) {
        qTxt.textContent = selectedSrv ? "Ready" : "Standby";
      } else if (typeof v.ping_ms === "number" && v.ping_ms > 0) {
        if (v.ping_ms < 220) { qDot.classList.add("good"); qTxt.textContent = `Excellent · ${v.ping_ms} ms`; }
        else if (v.ping_ms < 500) { qDot.classList.add("mid"); qTxt.textContent = `Good · ${v.ping_ms} ms`; }
        else { qDot.classList.add("bad"); qTxt.textContent = `High latency · ${v.ping_ms} ms`; }
      } else {
        qDot.classList.add("good");
        qTxt.textContent = "Protected";
      }
    }

    $("statusLabel").textContent = isDiscBusy ? "DISCONNECTING..." : isConnBusy ? "CONNECTING..." : v.connected ? "CONNECTED" : "DISCONNECTED";
    $("uptimeLabel").textContent = v.connected ? fmtUptime(v.connected_at) : "00:00:00";

    const effMode = v.connected ? v.mode : (state.settings.connection_mode || "system_proxy");
    $("enginePill").textContent = modeLabel(effMode);
    $("fakeIpPill").style.display = "none";
    const shortMode = effMode === "xray_tun" ? "Xray TUN" : effMode === "tun2socks" ? "tun2socks" : effMode === "tun2proxy" ? "tun2proxy" : "Proxy";
    $("rightProtoMode").textContent = v.protocol ? `${v.protocol} · ${shortMode}` : shortMode;
    const tbBadge = $("tbStatusBadge");
    if (tbBadge) {
      tbBadge.classList.toggle("on", !!v.connected && !isBusy);
      tbBadge.classList.toggle("connecting", isConnBusy);
      tbBadge.classList.toggle("disconnecting", isDiscBusy);
      tbBadge.textContent = isDiscBusy ? "Disconnecting..." : isConnBusy ? "Connecting..." : v.connected ? `Protected · ${shortMode}` : "Standby";
    }

    const pingBtn = $("livePingBtn");
    const pingText = $("livePingText");
    const protoPill = $("heroProtoPill");
    if (v.connected) {
      const activeSrv = state.servers.find((s) => s.id === v.server_id);
      const actCc = (activeSrv && (activeSrv.country || detectCountryFromName(activeSrv.name))) || v.country || detectCountryFromName(v.server_name);
      $("rightLocation").textContent = state.exitIpForServer === v.server_id && state.exitCountry ? state.exitCountry : countryName(actCc);
      setPanelIpDisplay(state.exitIpForServer === v.server_id && state.exitIp ? state.exitIp : "Checking...");
      if (state.exitIpForServer !== v.server_id) fetchExitIpForPanel();

      if (switchingSrv) {
        const swCc = switchingSrv.country || detectCountryFromName(switchingSrv.name);
        $("heroFlag").innerHTML = renderFlagSvg(swCc);
        $("heroCountryName").textContent = countryName(swCc);
        $("heroServerName").textContent = switchingSrv.name;
        pingBtn.style.display = "none";
      } else {
        $("heroFlag").innerHTML = renderFlagSvg(actCc);
        $("heroCountryName").textContent = countryName(actCc);
        $("heroServerName").textContent = v.server_name || "Active Server";
        pingBtn.style.display = "";
        pingBtn.classList.remove("good", "mid", "bad");
        if (typeof v.ping_ms === "number" && v.ping_ms > 0) {
          pingText.textContent = `${v.ping_ms} ms`;
          pingBtn.classList.add(v.ping_ms < 250 ? "good" : v.ping_ms < 550 ? "mid" : "bad");
        } else {
          pingText.textContent = "Ping";
        }
      }
      if (v.protocol) { protoPill.textContent = v.protocol; protoPill.style.display = ""; }
      else protoPill.style.display = "none";
    } else {
      state.exitIp = "";
      state.exitCountry = "";
      state.exitIpForServer = null;
      const lc = selectedSrv ? (selectedSrv.country || detectCountryFromName(selectedSrv.name)) : "";
      $("heroFlag").innerHTML = renderFlagSvg(lc);
      $("heroCountryName").textContent = selectedSrv ? countryName(lc) : "No Server Selected";
      $("heroServerName").textContent = selectedSrv ? selectedSrv.name : "Click a server to select, then Connect";
      $("rightLocation").textContent = state.localCountry || "Checking...";
      setPanelIpDisplay(state.localIp || "Checking...");
      if (!state.localIp) fetchLocalIpForPanel();
      pingBtn.style.display = "none";
      protoPill.style.display = "none";
    }
    renderSidebarStatus();
  }

  function filteredServers(list) {
    const q = state.search.trim().toLowerCase();
    let out = list.filter((s) => {
      if (state.filter === "gemini" && !isGeminiOk(s)) return false;
      if (state.filter === "favorites" && !s.favorite) return false;
      if (state.countryFilter) {
        const cc = (s.country || detectCountryFromName(s.name) || "").toUpperCase();
        if (cc !== state.countryFilter) return false;
      }
      if (q && !`${s.name} ${s.protocol} ${s.country || ""} ${s.note || ""}`.toLowerCase().includes(q)) return false;
      return true;
    });
    if (state.sortByPing) {
      out = out.slice().sort((a, b) => {
        const pa = typeof a.ping_ms === "number" ? a.ping_ms : 999999;
        const pb = typeof b.ping_ms === "number" ? b.ping_ms : 999999;
        return pa - pb;
      });
    }
    return out;
  }

  function pingClass(s) {
    if (typeof s.ping_ms === "number") return s.ping_ms < 250 ? "good" : s.ping_ms < 550 ? "mid" : "bad";
    return s.tested_at ? "bad" : "none";
  }
  function pingLabel(s) {
    if (typeof s.ping_ms === "number") return `${s.ping_ms} ms`;
    return s.tested_at ? "Down" : "—";
  }
  function geminiHtml(s) {
    const g = (s.gemini || "").toUpperCase();
    if (g === "OK") return `<span class="gemini-badge ok">Gemini OK</span>`;
    if (g === "429") return `<span class="gemini-badge no">429</span>`;
    if (g === "TIMEOUT") return `<span class="gemini-badge no">Timeout</span>`;
    if (g === "UNSUPPORTED") return `<span class="gemini-badge no">Unsupported</span>`;
    if (g === "BLOCK" || g === "BLOCKED" || g === "FAIL") return `<span class="gemini-badge no">Blocked</span>`;
    return `<span class="gemini-badge none">—</span>`;
  }

  function signalBarsHtml(s) {
    if (typeof s.ping_ms !== "number" || s.ping_ms <= 0) return "";
    const lvl = s.ping_ms < 150 ? 4 : s.ping_ms < 260 ? 3 : s.ping_ms < 500 ? 2 : 1;
    const cls = lvl >= 3 ? "good" : lvl === 2 ? "mid" : "bad";
    let bars = "";
    for (let i = 1; i <= 4; i++) bars += `<span class="sig-bar ${i <= lvl ? "on" : ""}"></span>`;
    return `<span class="sig-bars ${cls}" aria-hidden="true">${bars}</span>`;
  }

  function renderServerRowHtml(s) {
    const isActive = state.vpn.connected && state.vpn.server_id === s.id;
    const isSelected = state.settings.last_server_id === s.id;
    const isConnectingThis = state.connecting && state.connectingServerId === s.id;
    const isDisconnectingThis = state.disconnecting && isActive;
    const isBusy = state.connecting || state.disconnecting;
    const isTesting = state.testingIds.has(s.id);
    const cc = s.country || detectCountryFromName(s.name);
    const starHtml = s.favorite ? `<span class="srv-star" title="Starred">★</span>` : "";
    const noteHtml = s.note ? `<span class="srv-note" title="${esc(s.note)}">${esc(s.note)}</span>` : "";
    const metaText = cc ? `${countryName(cc)} · ${s.protocol}` : s.protocol;
    const pCls = pingClass(s);
    const pTxt = pCls === "none" ? "Ping" : pingLabel(s);
    const pingHtml = isTesting
      ? `<span class="ping-badge testing" title="Pinging..."><span class="ping-spinner"></span></span>`
      : `<button class="ping-badge clickable ${pCls}" data-act="ping" title="Click to test ping">${signalBarsHtml(s)}${pTxt}</button>`;
    const rowCls = `server-row ${isActive ? "active" : ""} ${isSelected ? "selected" : ""} ${isConnectingThis ? "is-connecting" : ""} ${isDisconnectingThis ? "is-disconnecting" : ""}`;
    const btnCls = `btn-connect ${isActive && !isDisconnectingThis ? "connected" : ""} ${isConnectingThis ? "is-connecting" : ""} ${isDisconnectingThis ? "is-disconnecting" : ""}`;
    const btnHtml = isConnectingThis
      ? `<span class="btn-spin sm"></span><span>Connecting...</span>`
      : isDisconnectingThis
        ? `<span class="btn-spin sm"></span><span>Disconnecting...</span>`
        : isActive ? "Disconnect" : "Connect";
    return `
      <div class="${rowCls}" data-id="${esc(s.id)}">
        <div class="srv-top">
          <span class="srv-flag-svg" title="${esc(cc ? countryName(cc) : "Server")}">${renderFlagSvg(cc)}</span>
          <div class="srv-name-wrap">
            <span class="srv-name" title="${esc(s.name)}">${esc(s.name)} ${starHtml}${noteHtml}</span>
            <div class="srv-meta">
              <span>${esc(metaText)}</span>
            </div>
          </div>
        </div>
        <div class="srv-bottom">
          ${geminiHtml(s)}
          ${pingHtml}
          <div class="srv-actions">
            <button class="${btnCls}" data-act="connect" ${isBusy ? "disabled" : ""}>${btnHtml}</button>
            <button class="btn-more" data-act="menu" title="More actions">
              <svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></svg>
            </button>
          </div>
        </div>
      </div>`;
  }

  function updateServerRowInPlace(s) {
    state.testingIds.delete(s.id);
    const row = document.querySelector(`.server-row[data-id="${CSS.escape(s.id)}"]`);
    if (!row) return;
    const cc = s.country || detectCountryFromName(s.name);
    const flag = row.querySelector(".srv-flag-svg");
    if (flag) { flag.title = cc ? countryName(cc) : "Server"; flag.innerHTML = renderFlagSvg(cc); }
    const gem = row.querySelector(".gemini-badge");
    if (gem) {
      const g = (s.gemini || "").toUpperCase();
      gem.className = `gemini-badge ${g === "OK" ? "ok" : isGeminiBlocked(s) ? "no" : "none"}`;
      gem.textContent = g === "OK" ? "Gemini OK" : g === "429" ? "429" : g === "TIMEOUT" ? "Timeout" : g === "UNSUPPORTED" ? "Unsupported" : isGeminiBlocked(s) ? "Blocked" : "—";
    }
    const ping = row.querySelector(".ping-badge");
    if (ping) {
      const pCls = pingClass(s);
      ping.className = `ping-badge clickable ${pCls}`;
      ping.innerHTML = `${signalBarsHtml(s)}${pCls === "none" ? "Ping" : pingLabel(s)}`;
      ping.title = "Click to test ping";
      ping.disabled = false;
    }
  }

  function setRowTesting(id) {
    state.testingIds.add(id);
    const row = document.querySelector(`.server-row[data-id="${CSS.escape(id)}"]`);
    if (!row) return;
    const ping = row.querySelector(".ping-badge");
    if (ping) {
      ping.className = "ping-badge testing";
      ping.title = "Pinging...";
      ping.innerHTML = `<span class="ping-spinner"></span>`;
      ping.disabled = true;
    }
  }

  function renderGroups() {
    const tabsBar = $("subTabsBar");
    const container = $("groupsContainer");
    const manualAll = state.servers.filter((s) => !s.source_id);
    const subCount = state.subscriptions.length;
    if ($("serversSubtitle")) {
      $("serversSubtitle").textContent = subCount > 0
        ? `${state.servers.length} servers · ${subCount} subscription${subCount === 1 ? "" : "s"}`
        : `${state.servers.length} server${state.servers.length === 1 ? "" : "s"}`;
    }

    // Ensure selected group is valid
    const validSubIds = state.subscriptions.map((s) => s.id);
    if (
      state.selectedGroup !== "manual" &&
      !validSubIds.includes(state.selectedGroup)
    ) {
      state.selectedGroup = validSubIds.length ? validSubIds[0] : "manual";
    }

    // Build horizontal One UI pill selector bar (Subscriptions + Manual) with miniature 2px quota bar
    const tabs = [];
    for (const sub of state.subscriptions) {
      const cnt = state.servers.filter((s) => s.source_id === sub.id).length;
      const active = state.selectedGroup === sub.id;
      let miniQuotaHtml = "";
      if (sub.usage && sub.usage.total > 0) {
        const used = (sub.usage.upload || 0) + (sub.usage.download || 0);
        const pct = Math.min(100, Math.round((used / sub.usage.total) * 100));
        const lvl = pct >= 90 ? "danger" : pct >= 75 ? "warn" : "";
        miniQuotaHtml = `<span class="sub-tab-quota"><span class="sub-tab-quota-fill ${lvl}" style="width:${pct}%"></span></span>`;
      }
      tabs.push(`
        <button class="sub-tab ${active ? "active" : ""}" data-tab-group="${esc(sub.id)}" role="tab" aria-selected="${active}" title="${esc(sub.name)} (${cnt})">
          <span class="sub-tab-name">${esc(sub.name)}</span>
          <span class="sub-tab-count">${cnt}</span>
          ${miniQuotaHtml}
        </button>`);
    }
    const manualActive = state.selectedGroup === "manual";
    tabs.push(`
      <button class="sub-tab is-manual ${manualActive ? "active" : ""}" data-tab-group="manual" role="tab" aria-selected="${manualActive}" title="Manual Servers (${manualAll.length})">
        <span class="sub-tab-name">Manual</span>
        <span class="sub-tab-count">${manualAll.length}</span>
      </button>`);
    if (tabsBar) tabsBar.innerHTML = tabs.join("");

    const renderWindowedRows = (list) => {
      const sliced = list.slice(0, state.visibleLimit);
      const rem = list.length - sliced.length;
      const moreHtml = rem > 0
        ? `<div class="show-more-row"><button class="btn btn-soft btn-sm" data-gact="show-more">Show more (${rem} remaining)</button></div>`
        : "";
      return sliced.map(renderServerRowHtml).join("") + moreHtml;
    };

    const renderCountryChips = (rawGroupServers) => {
      const bar = $("countryFilterBar");
      if (!bar) return;
      const counts = new Map();
      for (const s of rawGroupServers) {
        const cc = (s.country || detectCountryFromName(s.name) || "").toUpperCase();
        if (cc) counts.set(cc, (counts.get(cc) || 0) + 1);
      }
      if (counts.size < 2) {
        if (state.countryFilter && !counts.has(state.countryFilter)) state.countryFilter = "";
        bar.style.display = "none";
        return;
      }
      if (state.countryFilter && !counts.has(state.countryFilter)) state.countryFilter = "";
      const sorted = Array.from(counts.entries()).sort((a, b) => b[1] - a[1]);
      bar.style.display = "flex";
      bar.innerHTML = `<button class="country-chip ${!state.countryFilter ? "active" : ""}" data-cc="">All (${rawGroupServers.length})</button>` +
        sorted.map(([cc, cnt]) => `<button class="country-chip ${state.countryFilter === cc ? "active" : ""}" data-cc="${esc(cc)}"><span class="cc-flag">${renderFlagSvg(cc)}</span><span>${esc(cc)}</span><span>${cnt}</span></button>`).join("");
    };

    const bodyCls = state.gridLayout ? "group-body grid-mode" : "group-body";
    if ($("btnLayoutToggle")) $("btnLayoutToggle").classList.toggle("btn-soft", state.gridLayout);

    // Render ONLY the currently selected group (no vertical stack of subscriptions!)
    if (state.selectedGroup === "manual") {
      renderCountryChips(manualAll);
      const manualList = filteredServers(manualAll);
      const manualTesting = state.testing && state.testingGroup === "manual";
      container.innerHTML = `
        <div class="group-card group-manual" data-group="manual">
          <div class="group-head">
            <div class="group-head-left">
              <svg class="group-kind-ico" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="4" width="20" height="6" rx="1.5"/><rect x="2" y="14" width="20" height="6" rx="1.5"/><line x1="6" y1="7" x2="6.01" y2="7"/><line x1="6" y1="17" x2="6.01" y2="17"/></svg>
              <span class="group-title">Manual Servers</span>
              <span class="group-count">${manualList.length}</span>
            </div>
            <div class="group-head-right">
              ${manualAll.length ? `<button class="btn btn-soft btn-sm" data-gact="test-group" data-group-id="manual">${manualTesting ? "Stop" : "Test Ping"}</button>` : ""}
              <button class="btn btn-sm" data-gact="add-manual">+ Add</button>
              ${manualAll.length ? `<button class="btn btn-sm" data-gact="clear-manual">Clear</button>` : ""}
            </div>
          </div>
          <div class="${bodyCls}">
            ${manualList.length ? renderWindowedRows(manualList) : `<div class="empty-state">No manual servers yet. Click <b>+ Add</b> or press <b>Ctrl+V</b> to import.</div>`}
          </div>
        </div>`;
      return;
    }

    const sub = state.subscriptions.find((x) => x.id === state.selectedGroup);
    if (!sub) { container.innerHTML = ""; return; }
    const subAll = state.servers.filter((s) => s.source_id === sub.id);
    renderCountryChips(subAll);
    const subList = filteredServers(subAll);
    const subTesting = state.testing && state.testingGroup === sub.id;
    let quotaPanelHtml = "";
    if (sub.usage && sub.usage.total > 0) {
      const used = (sub.usage.upload || 0) + (sub.usage.download || 0);
      const total = sub.usage.total;
      const pct = Math.min(100, Math.round((used / total) * 100));
      const lvl = pct >= 90 ? "danger" : pct >= 75 ? "warn" : "";
      let expHtml = "";
      if (sub.usage.expire > 0) {
        const dateStr = new Date(sub.usage.expire * 1000).toISOString().slice(0, 10);
        const remDays = Math.floor((sub.usage.expire - Date.now() / 1000) / 86400);
        const expCls = remDays <= 3 ? "quota-exp-happ danger" : "quota-exp-happ";
        expHtml = `<span class="${expCls}">Expires: ${dateStr}</span>`;
      }
      quotaPanelHtml = `
        <div class="sub-quota-panel">
          <div class="quota-bar-happ">
            <div class="quota-bar-happ-fill ${lvl}" style="width:${pct}%"></div>
            <span class="quota-bar-happ-text">${fmtBytes(used)} / ${fmtBytes(total)}</span>
          </div>
          ${expHtml}
        </div>`;
    }
    container.innerHTML = `
      <div class="group-card group-sub" data-group="${esc(sub.id)}">
        <div class="group-head">
          <div class="group-head-left">
            <svg class="group-kind-ico" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>
            <span class="group-title">${esc(sub.name)}</span>
            <button type="button" class="sub-info-btn" data-gact="open-sub-url" data-sub="${esc(sub.id)}" title="Open subscription link in browser">!</button>
            <span class="group-count">${subList.length}</span>
          </div>
          <div class="group-head-right">
            ${subAll.length ? `<button class="btn btn-soft btn-sm" data-gact="test-group" data-group-id="${esc(sub.id)}">${subTesting ? "Stop" : "Test Ping"}</button>` : ""}
            <button class="btn btn-sm" data-gact="update-sub" data-sub="${esc(sub.id)}">Update</button>
            <button class="btn btn-sm" data-gact="edit-sub" data-sub="${esc(sub.id)}">Edit</button>
            <button class="btn btn-sm" data-gact="del-sub" data-sub="${esc(sub.id)}">Delete</button>
          </div>
        </div>
        ${quotaPanelHtml}
        <div class="${bodyCls}">
          ${subList.length ? renderWindowedRows(subList) : `<div class="empty-state">No matching servers in this subscription.</div>`}
        </div>
      </div>`;
  }

  function populateSettings() {
    const s = state.settings || {};
    const validModes = ["system_proxy", "xray_tun", "tun2socks", "tun2proxy"];
    const curMode = validModes.includes(s.connection_mode) ? s.connection_mode : "system_proxy";
    $("setMode").value = curMode;
    const caps = state.capabilities || {};
    document.querySelectorAll("#setModeCards .set-mode-card").forEach((c) => {
      const m = c.dataset.smode;
      c.classList.toggle("active", m === curMode);
      c.disabled = (m === "xray_tun" && caps.xray_tun_ready === false)
        || (m === "tun2socks" && caps.tun2socks_ready === false)
        || (m === "tun2proxy" && caps.tun2proxy_ready === false);
    });
    if ($("floatingSaveBar")) $("floatingSaveBar").style.display = "none";
    $("setRouting").value = s.routing_mode || "bypass_iran";
    $("setBlockAds").checked = !!s.block_ads;
    $("setAllowLan").checked = !!s.allow_lan;
    $("setIpv6").checked = !!s.enable_ipv6;
    $("setAutoStart").checked = !!s.auto_start;
    $("setAutoConnect").checked = !!s.auto_connect;
    $("setRemoteDns").value = s.remote_dns || "1.1.1.1";
    $("setDirectDns").value = s.direct_dns || "auto";
    $("setDomainStrategy").value = s.domain_strategy || "AsIs";
    $("setSniffing").checked = s.sniffing_enabled !== false;
    $("setMux").checked = !!s.mux_enabled;
    $("setMuxConc").value = s.mux_concurrency || 8;
    $("setFragment").checked = !!s.fragment_enabled;
    $("setFragLen").value = s.fragment_length || "10-20";
    $("setFragInt").value = s.fragment_interval || "10-20";
    $("setMtu").value = s.tun_mtu || 1500;
    $("setSocksPort").value = s.socks_port || 10828;
    $("setHttpPort").value = s.http_port || 10829;
    $("setTestUrl").value = s.test_url || "http://www.gstatic.com/generate_204";
    $("setTestConc").value = s.test_concurrency || 30;
    $("setGeoSource").value = s.geo_source || "iran";
    $("setKillSwitch").checked = !!s.kill_switch;
    $("setHotkey").checked = s.hotkey_enabled !== false;
    $("setSubAutoUpdate").value = String(s.sub_auto_update_hours ?? 6);
    $("setCustomDirect").value = (s.custom_direct_domains || []).join("\n");
    $("setCustomProxy").value = (s.custom_proxy_domains || []).join("\n");
    $("setAutoUpdate").checked = s.auto_check_updates !== false;
    $("setGithubRepo").value = s.github_repo || "sHAHIN81SRF/shindesk-vpn";
    $("setAutoWifi").checked = !!s.auto_connect_untrusted_wifi;
    $("setTrustedWifi").value = (s.trusted_wifi_ssids || []).join("\n");
    if ($("setDefaultFp")) $("setDefaultFp").value = s.default_fingerprint || "";
    if ($("setAllowInsecure")) $("setAllowInsecure").checked = !!s.allow_insecure_global;
    if ($("setSubUa")) {
      const savedUa = s.sub_user_agent || "v2rayN/7.0";
      $("setSubUa").value = (savedUa === "SHINDESK/1.3" || savedUa === "SHINDESK/1.4") ? "SHINDESK/1.5" : savedUa;
    }
    $("appVersionBadge").textContent = `v${state.appVersion}`;

    const chainSel = $("setChainServer");
    chainSel.innerHTML = `<option value="">None (Direct to Primary)</option>` +
      state.servers.map((srv) => `<option value="${esc(srv.id)}">${esc(srv.name)} (${esc(srv.protocol)})</option>`).join("");
    chainSel.value = s.chain_server_id || "";
  }

  function renderUsageHistory() {
    const host = $("usageBars");
    if (!host) return;
    const hist = (state.usageHistory || []).slice(-7);
    const days = [];
    for (let i = 6; i >= 0; i--) {
      const d = new Date(Date.now() - i * 86400000);
      const key = d.toISOString().slice(0, 10);
      const found = hist.find((x) => x.date === key);
      const total = found ? (found.rx_bytes || 0) + (found.tx_bytes || 0) : 0;
      days.push({ label: key.slice(5), total });
    }
    const maxB = Math.max(1024 * 1024, ...days.map((d) => d.total));
    const sum7d = days.reduce((a, b) => a + b.total, 0);
    $("usage7dTotal").textContent = `${fmtBytes(sum7d)} (7 days)`;
    host.innerHTML = days.map((d) => {
      const h = Math.max(4, Math.round((d.total / maxB) * 70));
      return `<div class="ubar-col"><span class="ubar-val">${d.total > 0 ? fmtBytes(d.total) : "0"}</span><div class="ubar-fill" style="height:${h}px"></div><span class="ubar-day">${d.label}</span></div>`;
    }).join("");
  }

  function renderStatsDetails() {
    const v = state.vpn || {};
    const s = state.settings || {};
    $("statsEngineSummary").textContent = v.connected ? `${v.server_name || "Connected"} • ${modeLabel(v.mode)}` : "Disconnected";
    $("statsKvGrid").innerHTML = `
      <div class="kv-item"><span class="kv-k">Engine</span><span class="kv-v">${esc(modeLabel(v.connected ? v.mode : s.connection_mode))}</span></div>
      <div class="kv-item"><span class="kv-k">Routing</span><span class="kv-v">${esc(s.routing_mode || "bypass_iran")}</span></div>
      <div class="kv-item"><span class="kv-k">SOCKS5 / HTTP</span><span class="kv-v">${s.socks_port || 10828} / ${s.http_port || 10829}</span></div>
      <div class="kv-item"><span class="kv-k">Web / Gaming UDP</span><span class="kv-v">Smart Auto</span></div>
      <div class="kv-item"><span class="kv-k">Block Ads</span><span class="kv-v">${s.block_ads ? "ON" : "OFF"}</span></div>
      <div class="kv-item"><span class="kv-k">Remote DNS</span><span class="kv-v">${esc(s.remote_dns || "1.1.1.1")}</span></div>
      <div class="kv-item"><span class="kv-k">Uptime</span><span class="kv-v">${v.connected ? fmtUptime(v.connected_at) : "—"}</span></div>
    `;
  }

  function drawMiniSpark() {
    const c = $("miniSpark");
    if (!c) return;
    const ctx = c.getContext("2d");
    const w = c.width; const h = c.height;
    ctx.clearRect(0, 0, w, h);
    const maxV = Math.max(8192, ...state.miniSpark);
    ctx.beginPath();
    state.miniSpark.forEach((v, i) => {
      const x = (i / (state.miniSpark.length - 1)) * w;
      const y = h - 3 - (v / maxV) * (h - 6);
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.strokeStyle = state.vpn.connected ? "#22c55e" : "#64748b";
    ctx.lineWidth = 1.6;
    ctx.stroke();
    ctx.lineTo(w, h); ctx.lineTo(0, h); ctx.closePath();
    ctx.fillStyle = state.vpn.connected ? "rgba(34,197,94,0.14)" : "rgba(100,116,139,0.08)";
    ctx.fill();
  }

  function drawChart() {
    const canvas = $("trafficChart");
    if (!canvas || !canvas.offsetWidth) return;
    const dpr = window.devicePixelRatio || 1;
    const w = canvas.offsetWidth; const h = 150;
    if (canvas.width !== w * dpr) { canvas.width = w * dpr; canvas.height = h * dpr; }
    const ctx = canvas.getContext("2d");
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    const maxVal = Math.max(10240, ...state.chartDown, ...state.chartUp);
    const drawLine = (arr, color, fill) => {
      ctx.beginPath();
      arr.forEach((v, i) => {
        const x = (i / (arr.length - 1)) * w;
        const y = h - 8 - (v / maxVal) * (h - 20);
        if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
      });
      ctx.strokeStyle = color; ctx.lineWidth = 2; ctx.stroke();
      ctx.lineTo(w, h); ctx.lineTo(0, h); ctx.closePath();
      ctx.fillStyle = fill; ctx.fill();
    };
    drawLine(state.chartDown, "#22c55e", "rgba(34, 197, 94, 0.13)");
    drawLine(state.chartUp, "#4c7bf4", "rgba(76, 123, 244, 0.10)");
  }

  async function refreshState() {
    try {
      const data = await api("/api/state");
      state.subscriptions = data.subscriptions || [];
      state.servers = data.servers || [];
      state.settings = data.settings || {};
      state.vpn = data.vpn || { connected: false };
      state.capabilities = data.capabilities || {};
      state.usageHistory = data.usage_history || [];
      if (data.app_version) state.appVersion = data.app_version;
      applyTheme(state.settings.theme);
      renderHero();
      renderGroups();
      populateSettings();
      renderStatsDetails();
      renderUsageHistory();
    } catch (e) { toast(e.message || "Failed to load state", "err"); }
  }

  function scheduleNextPoll() {
    clearTimeout(state.pollTimer);
    if (document.hidden) return;
    const onStats = $("view-stats").classList.contains("active");
    let delay = 1500;
    if (onStats) delay = 1000;
    else if (!state.vpn.connected) delay = 6000;
    else if (state.idleTicks > 30) delay = 2500;
    state.pollTimer = setTimeout(pollTraffic, delay);
  }

  async function pollTraffic() {
    if (document.hidden) return;
    try {
      const t = await api("/api/traffic");
      if (t.vpn) {
        const changed = t.vpn.connected !== state.vpn.connected || t.vpn.kill_switch_tripped !== state.vpn.kill_switch_tripped;
        state.vpn = t.vpn;
        if (changed) { renderHero(); renderGroups(); }
      }
      if (typeof t.sub_rev === "number") {
        if (state.subRev !== null && t.sub_rev !== state.subRev && !state.testing) {
          state.subRev = t.sub_rev;
          refreshState();
        } else {
          state.subRev = t.sub_rev;
        }
      }
      const rx = t.rx_bps || 0; const tx = t.tx_bps || 0;
      $("heroDown").textContent = fmtSpeed(rx);
      $("heroUp").textContent = fmtSpeed(tx);
      $("statDownSpeed").textContent = fmtSpeed(rx);
      $("statUpSpeed").textContent = fmtSpeed(tx);
      $("statDownTotal").textContent = fmtBytes(t.rx_total || 0);
      $("statUpTotal").textContent = fmtBytes(t.tx_total || 0);
      if (state.vpn.connected) $("uptimeLabel").textContent = fmtUptime(state.vpn.connected_at);
      state.chartDown.push(rx); state.chartDown.shift();
      state.chartUp.push(tx); state.chartUp.shift();
      state.miniSpark.push(rx + tx); state.miniSpark.shift();
      if ($("view-home").classList.contains("active")) drawMiniSpark();
      if ($("view-stats").classList.contains("active")) { drawChart(); renderStatsDetails(); }
      state.idleTicks++;
    } catch (_) {}
    scheduleNextPoll();
  }

  async function loadCoreInfo() {
    const applyCoreState = (el, text, isMissing) => {
      if (!el) return;
      el.textContent = text;
      el.classList.toggle("ok", !isMissing);
      el.classList.toggle("warn", isMissing);
    };
    try {
      const r = await api("/api/core/info");
      const c = r.core_info || {};
      const xTxt = c.xray_version || "Not found";
      const t2sTxt = c.tun_version || "Not found";
      const t2pTxt = c.tun2proxy_version || "Not found";
      const geoTxt = `${c.geoip_exists ? fmtBytes(c.geoip_size) : "Missing"} / ${c.geosite_exists ? fmtBytes(c.geosite_size) : "Missing"}`;
      applyCoreState($("infoXray"), xTxt, xTxt === "Not found" || xTxt === "Unknown");
      applyCoreState($("infoWintun"), c.wintun_exists ? "Ready (wintun.dll)" : "Missing", !c.wintun_exists);
      applyCoreState($("infoMihomo"), t2sTxt, t2sTxt === "Not found" || t2sTxt === "Unknown");
      applyCoreState($("infoTun2proxy"), t2pTxt, t2pTxt === "Not found" || t2pTxt === "Unknown");
      applyCoreState($("infoGeo"), geoTxt, !c.geoip_exists || !c.geosite_exists);
    } catch (_) {}
  }

  function renderLogs() {
    const q = ($("logSearchInput").value || "").trim().toLowerCase();
    const filtered = q ? state.rawLogs.filter((l) => l.toLowerCase().includes(q)) : state.rawLogs;
    $("logBox").textContent = filtered.length ? filtered.join("\n") : "No logs yet.";
    $("logBox").scrollTop = $("logBox").scrollHeight;
  }

  async function loadLogs() {
    try { const r = await api("/api/logs"); state.rawLogs = r.logs || []; renderLogs(); } catch (_) {}
  }

  function selectServer(serverId) {
    if (!serverId) return;
    const srv = state.servers.find((s) => s.id === serverId);
    if (!srv) return;
    state.settings.last_server_id = serverId;
    document.querySelectorAll(".server-row.selected").forEach((el) => el.classList.remove("selected"));
    const row = document.querySelector(`.server-row[data-id="${CSS.escape(serverId)}"]`);
    if (row) row.classList.add("selected");
    renderHero();
    api(`/api/servers/${encodeURIComponent(serverId)}/select`, { method: "POST" }).catch(() => {});
  }

  function syncRowTransitionUi() {
    const isBusy = state.connecting || state.disconnecting;
    document.querySelectorAll(".server-row").forEach((row) => {
      const sid = row.dataset.id;
      const isActive = state.vpn.connected && state.vpn.server_id === sid;
      const isConn = state.connecting && state.connectingServerId === sid;
      const isDisc = state.disconnecting && isActive;
      row.classList.toggle("is-connecting", isConn);
      row.classList.toggle("is-disconnecting", isDisc);
      const btn = row.querySelector(".btn-connect");
      if (!btn) return;
      btn.disabled = isBusy;
      btn.classList.toggle("is-connecting", isConn);
      btn.classList.toggle("is-disconnecting", isDisc);
      btn.classList.toggle("connected", isActive && !isDisc);
      if (isConn) {
        btn.innerHTML = `<span class="btn-spin sm"></span><span>Connecting...</span>`;
      } else if (isDisc) {
        btn.innerHTML = `<span class="btn-spin sm"></span><span>Disconnecting...</span>`;
      } else {
        btn.textContent = isActive ? "Disconnect" : "Connect";
      }
    });
  }

  async function connectServer(serverId) {
    if (state.connecting || state.disconnecting) return;
    state.settings.last_server_id = serverId;
    state.connecting = true;
    state.connectingServerId = serverId;
    state.justConnected = false;
    state.idleTicks = 0;
    renderHero();
    syncRowTransitionUi();
    try {
      const r = await api("/api/vpn/connect", { method: "POST", body: JSON.stringify({ id: serverId }) });
      if (!r.ok) toast(r.error || "Connection failed", "err");
      else {
        state.vpn = r.vpn;
        state.settings.last_server_id = serverId;
        state.justConnected = true;
        setTimeout(() => {
          state.justConnected = false;
          const card = $("heroCard");
          if (card) card.classList.remove("just-connected");
        }, 720);
        toast(`Connected to ${r.vpn.server_name}`, "ok");
      }
    } catch (e) { toast(e.message || "Connection failed", "err"); }
    finally {
      state.connecting = false;
      state.connectingServerId = null;
      renderHero();
      renderGroups();
    }
  }

  async function disconnectVpn() {
    if (state.connecting || state.disconnecting) return;
    state.disconnecting = true;
    state.justConnected = false;
    renderHero();
    syncRowTransitionUi();
    try {
      const r = await api("/api/vpn/disconnect", { method: "POST" });
      state.vpn = r.vpn || { connected: false, mode: state.settings.connection_mode };
      state.localIp = "";
      state.localCountry = "";
      toast("Disconnected");
    } catch (e) {
      toast(e.message || "Disconnect failed", "err");
    } finally {
      state.disconnecting = false;
      renderHero();
      renderGroups();
      fetchLocalIpForPanel();
    }
  }

  async function connectSelectedServer() {
    if (state.connecting || state.disconnecting) return;
    const target = state.servers.find((s) => s.id === state.settings.last_server_id);
    if (!target) {
      toast(state.servers.length ? "Select a server from the list first" : "Add a server first", "err");
      return;
    }
    await connectServer(target.id);
  }

  async function pingActiveVpn() {
    if (!state.vpn.connected) return;
    $("livePingText").textContent = "...";
    try {
      const r = await api("/api/vpn/ping", { method: "POST" });
      if (r.ok && typeof r.ping_ms === "number") {
        state.vpn.ping_ms = r.ping_ms;
        const srv = state.servers.find((s) => s.id === state.vpn.server_id);
        if (srv) { srv.ping_ms = r.ping_ms; updateServerRowInPlace(srv); }
      } else { state.vpn.ping_ms = null; toast(r.error || "Ping failed", "err"); }
    } catch (e) { toast(e.message || "Ping failed", "err"); }
    renderHero();
  }

  async function testOneServer(id, pingOnly = false) {
    setRowTesting(id);
    const row = document.querySelector(`.server-row[data-id="${CSS.escape(id)}"]`);
    const pBtn = row ? row.querySelector(".btn-ping") : null;
    if (pBtn && pingOnly) pBtn.disabled = true;
    try {
      const r = await api("/api/test", { method: "POST", body: JSON.stringify({ id, ping_only: pingOnly }) });
      if (r.ok && r.server) {
        const idx = state.servers.findIndex((s) => s.id === id);
        if (idx >= 0) state.servers[idx] = r.server;
        updateServerRowInPlace(r.server);
        if (state.vpn.connected && state.vpn.server_id === id) {
          state.vpn.ping_ms = r.server.ping_ms;
          renderHero();
        }
      }
    } catch (e) { toast(e.message || "Test failed", "err"); }
    finally { if (pBtn && pingOnly) pBtn.disabled = false; }
  }

  // Real-time Streaming Batch Tester: spins ALL servers immediately & updates each ping the instant it finishes!
  async function testGroupServers(groupId) {
    if (state.testing) {
      state.testAbort = true;
      if (state.testJobId) {
        api(`/api/test/stream/${encodeURIComponent(state.testJobId)}/cancel`, { method: "POST" }).catch(() => {});
      }
      return;
    }
    const rawTargets = groupId === "manual"
      ? state.servers.filter((s) => !s.source_id)
      : state.servers.filter((s) => s.source_id === groupId);
    const targets = filteredServers(rawTargets);
    if (!targets.length) return toast("No servers to test in this group");

    const groupLabel = groupId === "manual"
      ? "Manual Servers"
      : ((state.subscriptions.find((x) => x.id === groupId) || {}).name || "Subscription");

    state.testing = true;
    state.testingGroup = groupId;
    state.testAbort = false;
    state.testingIds = new Set(targets.map((s) => s.id));
    renderGroups();
    $("testProgressStrip").style.display = "flex";

    let done = 0;
    const updateProg = () => {
      const pct = Math.round((done / targets.length) * 100);
      $("testProgressFill").style.width = `${pct}%`;
      $("testProgressText").textContent = `Testing ${groupLabel}: ${done} / ${targets.length}`;
    };
    updateProg();

    try {
      const start = await api("/api/test/stream/start", {
        method: "POST",
        body: JSON.stringify({ ids: targets.map((s) => s.id), ping_only: false }),
      });
      if (!start.ok || !start.job_id) throw new Error(start.error || "Failed to start ping stream");
      state.testJobId = start.job_id;

      let finished = false;
      while (!finished) {
        await new Promise((res) => setTimeout(res, 110));
        if (state.testAbort) {
          api(`/api/test/stream/${encodeURIComponent(start.job_id)}/cancel`, { method: "POST" }).catch(() => {});
        }
        const poll = await api(`/api/test/stream/${encodeURIComponent(start.job_id)}`);
        if (Array.isArray(poll.servers) && poll.servers.length) {
          for (const srv of poll.servers) {
            const idx = state.servers.findIndex((x) => x.id === srv.id);
            if (idx >= 0) state.servers[idx] = srv;
            updateServerRowInPlace(srv);
            done++;
            if (state.vpn.connected && state.vpn.server_id === srv.id) {
              state.vpn.ping_ms = srv.ping_ms;
              renderHero();
            }
          }
          updateProg();
        }
        finished = !!poll.done || state.testAbort;
      }
    } catch (e) {
      toast(e.message || "Ping test failed", "err");
    }

    const aborted = state.testAbort;
    state.testing = false;
    state.testingGroup = null;
    state.testJobId = "";
    state.testingIds.clear();
    $("testProgressStrip").style.display = "none";
    renderGroups();

    if (!aborted) {
      toast(`Tested ${done} servers in ${groupLabel}`, "ok");
    }
  }

  async function openQrModal(sid) {
    try {
      const r = await api(`/api/servers/${encodeURIComponent(sid)}/qr`);
      if (!r.ok) return toast(r.error || "QR error", "err");
      state.qrServerId = sid;
      state.qrServerUri = r.uri || "";
      $("modalQrTitle").textContent = r.name || "Server QR & Note";
      $("qrSvgHost").innerHTML = r.svg || "";
      $("qrNoteInput").value = r.note || "";
      $("modalQr").style.display = "grid";
    } catch (e) { toast(e.message || "QR error", "err"); }
  }

  async function switchMode(mode) {
    if (state.connecting || state.disconnecting) return;
    const wasConnected = !!state.vpn.connected;
    if (wasConnected) {
      state.connecting = true;
      state.connectingServerId = state.vpn.server_id || null;
      renderHero();
      syncRowTransitionUi();
    }
    try {
      const r = await api("/api/mode", { method: "POST", body: JSON.stringify({ mode }) });
      if (!r.ok) return toast(r.error || "Failed to switch mode", "err");
      if (r.settings) state.settings = r.settings;
      if (r.vpn) state.vpn = r.vpn;
      toast(`Mode: ${modeLabel(mode)}`, "ok");
    } catch (e) { toast(e.message || "Failed to switch mode", "err"); }
    finally {
      state.connecting = false;
      state.connectingServerId = null;
      renderHero();
      populateSettings();
      if (wasConnected) renderGroups();
    }
  }

  async function saveSettings() {
    const payload = {
      theme: state.settings.theme || "dark",
      connection_mode: $("setMode").value,
      routing_mode: $("setRouting").value,
      bypass_iran: $("setRouting").value === "bypass_iran",
      block_quic: true,
      block_ads: $("setBlockAds").checked,
      allow_lan: $("setAllowLan").checked,
      enable_ipv6: $("setIpv6").checked,
      auto_start: $("setAutoStart").checked,
      auto_connect: $("setAutoConnect").checked,
      remote_dns: $("setRemoteDns").value.trim(),
      direct_dns: $("setDirectDns").value.trim(),
      domain_strategy: $("setDomainStrategy").value,
      sniffing_enabled: $("setSniffing").checked,
      mux_enabled: $("setMux").checked,
      mux_concurrency: Number($("setMuxConc").value) || 8,
      fragment_enabled: $("setFragment").checked,
      fragment_length: $("setFragLen").value.trim() || "10-20",
      fragment_interval: $("setFragInt").value.trim() || "10-20",
      tun_mtu: Number($("setMtu").value) || 1500,
      socks_port: Number($("setSocksPort").value) || 10828,
      http_port: Number($("setHttpPort").value) || 10829,
      test_url: $("setTestUrl").value.trim(),
      test_concurrency: Number($("setTestConc").value) || 30,
      geo_source: $("setGeoSource").value,
      kill_switch: $("setKillSwitch").checked,
      hotkey_enabled: $("setHotkey").checked,
      sub_auto_update_hours: Number($("setSubAutoUpdate").value) ?? 6,
      sub_auto_update_configured: true,
      split_tunnel_mode: "off",
      split_tunnel_apps: [],
      custom_direct_domains: $("setCustomDirect").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean),
      custom_proxy_domains: $("setCustomProxy").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean),
      fakeip_enabled: false,
      urltest_enabled: false,
      chain_server_id: $("setChainServer").value || null,
      auto_check_updates: $("setAutoUpdate").checked,
      github_repo: $("setGithubRepo").value.trim() || "sHAHIN81SRF/shindesk-vpn",
      auto_connect_untrusted_wifi: $("setAutoWifi").checked,
      trusted_wifi_ssids: $("setTrustedWifi").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean),
      tun_stack: "mixed",
      default_fingerprint: $("setDefaultFp") ? $("setDefaultFp").value : "",
      allow_insecure_global: $("setAllowInsecure") ? $("setAllowInsecure").checked : false,
      sub_user_agent: $("setSubUa") ? $("setSubUa").value : "v2rayN/7.0",
      last_server_id: state.settings.last_server_id || null,
    };
    try {
      const r = await api("/api/settings", { method: "POST", body: JSON.stringify(payload) });
      if (!r.ok) return toast(r.error || "Failed to save settings", "err");
      if (r.settings) state.settings = r.settings;
      if (r.vpn) state.vpn = r.vpn;
      renderHero();
      populateSettings();
      toast(r.reconnected ? "Saved & reconnected" : "Settings saved", "ok");
    } catch (e) { toast(e.message || "Failed to save settings", "err"); }
  }

  function confirmAction(title, msg, confirmLabel = "Delete") {
    return new Promise((resolve) => {
      const modal = $("modalConfirm");
      $("confirmTitle").textContent = title;
      $("confirmMsg").textContent = msg;
      $("btnConfirmOk").textContent = confirmLabel;
      modal.style.display = "grid";

      const cleanup = (val) => {
        modal.style.display = "none";
        $("btnConfirmOk").removeEventListener("click", onOk);
        $("btnConfirmCancel").removeEventListener("click", onCancel);
        $("btnConfirmClose").removeEventListener("click", onCancel);
        document.removeEventListener("keydown", onKey);
        resolve(val);
      };
      const onOk = () => cleanup(true);
      const onCancel = () => cleanup(false);
      const onKey = (e) => { if (e.key === "Escape") cleanup(false); };
      $("btnConfirmOk").addEventListener("click", onOk);
      $("btnConfirmCancel").addEventListener("click", onCancel);
      $("btnConfirmClose").addEventListener("click", onCancel);
      document.addEventListener("keydown", onKey);
    });
  }

  function hideCtx() { $("ctxMenu").style.display = "none"; state.ctxServerId = null; }
  function openCtx(sid, x, y) {
    state.ctxServerId = sid;
    const menu = $("ctxMenu");
    menu.style.display = "flex";
    const mw = 200; const mh = 250;
    menu.style.left = `${Math.min(x, window.innerWidth - mw - 10)}px`;
    menu.style.top = `${Math.min(y, window.innerHeight - mh - 10)}px`;
  }

  function bindEvents() {
    document.querySelectorAll(".sb-item").forEach((tab) => {
      tab.addEventListener("click", () => {
        state.idleTicks = 0;
        document.querySelectorAll(".sb-item").forEach((t) => t.classList.remove("active"));
        document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
        tab.classList.add("active");
        const vid = tab.dataset.view;
        $(`view-${vid}`).classList.add("active");
        if (vid === "stats") { drawChart(); renderStatsDetails(); renderUsageHistory(); }
        if (vid === "logs") { loadCoreInfo(); loadLogs(); }
      });
    });

    $("modeSwitcher").addEventListener("click", (e) => {
      const btn = e.target.closest(".mode-btn");
      if (btn && !btn.disabled) switchMode(btn.dataset.mode);
    });
    $("hzModeCards").addEventListener("click", (e) => {
      const btn = e.target.closest(".hz-mode-card");
      if (btn && !btn.disabled) switchMode(btn.dataset.mode);
    });

    $("btnTheme").addEventListener("click", async () => {
      const next = state.settings.theme === "light" ? "dark" : "light";
      state.settings.theme = next;
      applyTheme(next);
      try { await api("/api/theme", { method: "POST", body: JSON.stringify({ theme: next }) }); } catch (_) {}
    });

    $("btnElevate").addEventListener("click", async () => {
      try { const r = await api("/api/elevate", { method: "POST" }); if (!r.ok) toast(r.error || "Elevation failed", "err"); } catch (_) {}
    });
    $("btnKsReconnect").addEventListener("click", connectSelectedServer);

    $("btnPower").addEventListener("click", () => {
      if (state.connecting || state.disconnecting) return;
      if (state.vpn.connected) disconnectVpn();
      else connectSelectedServer();
    });
    if ($("btnRightQuick")) {
      $("btnRightQuick").addEventListener("click", () => {
        if (state.connecting || state.disconnecting) return;
        const selectedSrv = state.servers.find((s) => s.id === state.settings.last_server_id) || null;
        if (state.vpn.connected && selectedSrv && selectedSrv.id !== state.vpn.server_id) {
          connectServer(selectedSrv.id);
        } else if (state.vpn.connected) {
          disconnectVpn();
        } else {
          connectSelectedServer();
        }
      });
    }

    $("livePingBtn").addEventListener("click", pingActiveVpn);
    if ($("rightExitIp")) {
      $("rightExitIp").addEventListener("click", () => {
        const ip = ($("rightExitIp").textContent || "").trim();
        if (!ip || ip === "Offline" || ip === "Checking..." || ip === "Connected" || ip === "—") return;
        navigator.clipboard.writeText(ip).then(() => toast("IP copied to clipboard", "ok")).catch(() => {});
      });
    }
    $("btnSortPing").addEventListener("click", () => {
      state.sortByPing = !state.sortByPing;
      $("btnSortPing").classList.toggle("btn-soft", state.sortByPing);
      renderGroups();
    });

    $("btnExportWorking").addEventListener("click", async () => {
      const raw = state.selectedGroup === "manual"
        ? state.servers.filter((s) => !s.source_id)
        : state.servers.filter((s) => s.source_id === state.selectedGroup);
      const healthy = filteredServers(raw).filter((s) => typeof s.ping_ms === "number" && s.ping_ms > 0 && s.ping_ms < 600);
      if (!healthy.length) return toast("No healthy tested servers (<600ms) in this group");
      try {
        await navigator.clipboard.writeText(healthy.map((s) => s.uri).join("\n"));
        toast(`Copied ${healthy.length} healthy server(s) to clipboard`, "ok");
      } catch (_) {
        toast("Clipboard write failed", "err");
      }
    });

    $("btnLayoutToggle").addEventListener("click", () => {
      state.gridLayout = !state.gridLayout;
      try { localStorage.setItem("pd_grid_layout", state.gridLayout ? "1" : "0"); } catch (_) {}
      renderGroups();
    });

    $("countryFilterBar").addEventListener("click", (e) => {
      const chip = e.target.closest(".country-chip");
      if (!chip) return;
      state.countryFilter = chip.dataset.cc || "";
      state.visibleLimit = 80;
      renderGroups();
    });

    let searchDebounce = null;
    $("searchInput").addEventListener("input", (e) => {
      const val = e.target.value;
      clearTimeout(searchDebounce);
      searchDebounce = setTimeout(() => { state.search = val; renderGroups(); }, 100);
    });
    $("filterPills").addEventListener("click", (e) => {
      const pill = e.target.closest(".pill");
      if (!pill) return;
      document.querySelectorAll("#filterPills .pill").forEach((p) => p.classList.remove("active"));
      pill.classList.add("active");
      state.filter = pill.dataset.filter;
      renderGroups();
    });

    // Smart import helper used by both Paste button and unified + Add modal
    async function smartImport(text, subName = "") {
      const kind = detectImportKind(text);
      if (kind === "subscription") {
        toast("Adding subscription...");
        const r = await api("/api/subscriptions", {
          method: "POST",
          body: JSON.stringify({ name: subName, url: text.trim() }),
        });
        if (!r.ok) return { ok: false, error: r.error || "Subscription error" };
        await refreshState();
        return { ok: true, msg: `Subscription added (${r.added || 0} servers)` };
      }
      const r = await api("/api/servers/manual", { method: "POST", body: JSON.stringify({ text }) });
      await refreshState();
      return {
        ok: true,
        msg: r.added > 0 ? `Added ${r.added} server(s)` : "No new valid server links found",
        kind: r.added > 0 ? "ok" : "",
      };
    }

    $("btnScanQr").addEventListener("click", () => {
      $("modalManual").style.display = "none";
      $("qrFileInput").click();
    });
    $("qrFileInput").addEventListener("change", async (e) => {
      const file = e.target.files && e.target.files[0];
      if (!file) return;
      try {
        const buf = await file.arrayBuffer();
        const res = await fetch("/api/servers/scan-qr", {
          method: "POST",
          headers: { "X-PD-Token": window.__PD_TOKEN__ || "", "Content-Type": "application/octet-stream" },
          body: buf,
        });
        const r = await res.json();
        if (!r.ok) return toast(r.error || "QR scan failed", "err");
        await refreshState();
        toast(r.added > 0 ? `Imported ${r.added} server(s) from QR` : "Server already exists", "ok");
      } catch (err) { toast(err.message || "QR scan failed", "err"); }
      e.target.value = "";
    });

    const updateSmartDetectUi = () => {
      const kind = detectImportKind($("manualInput").value);
      const badge = $("smartDetectBadge");
      const wrap = $("smartSubNameWrap");
      const btn = $("btnSubmitManual");
      if (kind === "subscription") {
        badge.textContent = "Subscription URL";
        badge.style.display = "";
        wrap.style.display = "";
        btn.textContent = "Add Subscription";
      } else if (kind === "servers") {
        badge.textContent = "Server Config(s)";
        badge.style.display = "";
        wrap.style.display = "none";
        btn.textContent = "Add Server(s)";
      } else {
        badge.style.display = "none";
        wrap.style.display = "none";
        btn.textContent = "Add";
      }
    };
    const openSmartAdd = () => {
      $("manualInput").value = "";
      $("smartSubNameInput").value = "";
      updateSmartDetectUi();
      $("modalManual").style.display = "grid";
      $("manualInput").focus();
    };
    $("btnSmartAdd").addEventListener("click", openSmartAdd);
    $("manualInput").addEventListener("input", updateSmartDetectUi);
    document.querySelectorAll("[data-close]").forEach((el) => el.addEventListener("click", () => { $(el.dataset.close).style.display = "none"; }));

    $("btnSubmitManual").addEventListener("click", async () => {
      const text = $("manualInput").value.trim();
      if (!text) return;
      const btn = $("btnSubmitManual");
      btn.disabled = true;
      try {
        const res = await smartImport(text, $("smartSubNameInput").value.trim());
        if (!res.ok) return toast(res.error, "err");
        $("modalManual").style.display = "none";
        toast(res.msg, res.kind ?? "ok");
      } catch (e) { toast(e.message || "Import failed", "err"); }
      finally { btn.disabled = false; }
    });

    $("btnSubmitSub").addEventListener("click", async () => {
      const name = $("subNameInput").value.trim(); const url = $("subUrlInput").value.trim();
      if (!url) return toast("Subscription URL is required", "err");
      try {
        const ep = state.editingSubId ? `/api/subscriptions/${encodeURIComponent(state.editingSubId)}/edit` : "/api/subscriptions";
        const r = await api(ep, { method: "POST", body: JSON.stringify({ name, url }) });
        if (!r.ok) return toast(r.error || "Subscription error", "err");
        $("modalSub").style.display = "none";
        await refreshState();
        toast(state.editingSubId ? "Subscription updated" : "Subscription added", "ok");
      } catch (e) { toast(e.message || "Subscription error", "err"); }
    });

    $("btnUpdateAllSubs").addEventListener("click", async () => {
      const btn = $("btnUpdateAllSubs");
      if (btn.classList.contains("spinning")) return;
      btn.classList.add("spinning");
      btn.disabled = true;
      toast("Updating subscriptions...");
      try {
        const r = await api("/api/subscriptions/update-all", { method: "POST" });
        await refreshState();
        toast(r.ok ? "Subscriptions updated" : (r.error || "Update failed"), r.ok ? "ok" : "err");
      } catch (e) { toast(e.message || "Update failed", "err"); }
      finally { btn.classList.remove("spinning"); btn.disabled = false; }
    });

    // Custom Frameless Titlebar Controls
    $("btnWinMin").addEventListener("click", () => api("/api/window/minimize", { method: "POST" }).catch(() => {}));
    $("btnWinMax").addEventListener("click", () => api("/api/window/maximize", { method: "POST" }).catch(() => {}));
    $("btnWinClose").addEventListener("click", () => api("/api/window/close", { method: "POST" }).catch(() => {}));
    $("winDragRegion").addEventListener("mousedown", (e) => {
      if (e.button === 0 && e.detail === 1) {
        api("/api/window/drag", { method: "POST" }).catch(() => {});
      }
    });
    $("winDragRegion").addEventListener("dblclick", () => api("/api/window/maximize", { method: "POST" }).catch(() => {}));

    // Subscription / Manual Horizontal Tab Switching
    $("subTabsBar").addEventListener("click", (e) => {
      const tab = e.target.closest("[data-tab-group]");
      if (!tab) return;
      state.selectedGroup = tab.dataset.tabGroup;
      state.visibleLimit = 80;
      try { localStorage.setItem("pd_selected_group", state.selectedGroup); } catch (_) {}
      renderGroups();
    });

    // Group & Server Row Delegation: clicking a row selects it; clicking Connect connects to it
    $("groupsContainer").addEventListener("click", async (e) => {
      const gact = e.target.closest("[data-gact]");
      if (gact) {
        e.stopPropagation();
        const act = gact.dataset.gact; const subId = gact.dataset.sub;
        if (act === "show-more") { state.visibleLimit += 80; renderGroups(); }
        else if (act === "test-group") { await testGroupServers(gact.dataset.groupId); }
        else if (act === "add-manual") { openSmartAdd(); }
        else if (act === "clear-manual") {
          const count = state.servers.filter((s) => !s.source_id).length;
          const ok = await confirmAction("Clear Manual Servers?", `Remove all ${count} manual server(s)? This cannot be undone.`, "Clear All");
          if (!ok) return;
          await api("/api/servers/clear", { method: "POST", body: JSON.stringify({ source_id: "manual" }) });
          await refreshState();
          toast("Manual servers cleared");
        }
        else if (act === "open-sub-url") {
          const sub = state.subscriptions.find((x) => x.id === subId);
          if (sub && sub.url) {
            await api("/api/system/open-url", { method: "POST", body: JSON.stringify({ url: sub.url }) });
            toast("Opened subscription link in browser", "ok");
          }
        }
        else if (act === "update-sub") { toast("Updating subscription..."); const r = await api(`/api/subscriptions/${encodeURIComponent(subId)}/update`, { method: "POST" }); await refreshState(); toast(r.ok ? "Subscription updated" : (r.error || "Update failed"), r.ok ? "ok" : "err"); }
        else if (act === "edit-sub") {
          const sub = state.subscriptions.find((x) => x.id === subId);
          if (!sub) return;
          state.editingSubId = subId; $("modalSubTitle").textContent = "Edit Subscription";
          $("subNameInput").value = sub.name || ""; $("subUrlInput").value = sub.url || ""; $("modalSub").style.display = "grid";
        } else if (act === "del-sub") {
          const sub = state.subscriptions.find((x) => x.id === subId);
          const sName = sub ? sub.name : "this subscription";
          const ok = await confirmAction("Delete Subscription?", `Remove "${sName}" and all its servers? This cannot be undone.`, "Delete");
          if (!ok) return;
          await api(`/api/subscriptions/${encodeURIComponent(subId)}`, { method: "DELETE" });
          await refreshState();
          toast("Subscription removed");
        }
        return;
      }

      const toggle = e.target.closest("[data-toggle]");
      if (toggle) {
        const gid = toggle.dataset.toggle;
        const card = toggle.closest(".group-card");
        const nowCollapsed = !card.classList.contains("collapsed");
        if (gid === "manual") state.manualToggledByUser = true;
        if (nowCollapsed) state.collapsed.add(gid); else state.collapsed.delete(gid);
        card.classList.toggle("collapsed", nowCollapsed);
        return;
      }

      const actBtn = e.target.closest("[data-act]");
      if (!actBtn) {
        const clickedRow = e.target.closest(".server-row");
        if (clickedRow && clickedRow.dataset.id) {
          selectServer(clickedRow.dataset.id);
        }
        return;
      }
      e.stopPropagation();
      const row = actBtn.closest(".server-row");
      if (!row) return;
      const sid = row.dataset.id;
      const act = actBtn.dataset.act;
      if (act === "connect") {
        if (state.vpn.connected && state.vpn.server_id === sid) disconnectVpn();
        else connectServer(sid);
      } else if (act === "ping") {
        testOneServer(sid, true);
      } else if (act === "menu") {
        const rect = actBtn.getBoundingClientRect();
        openCtx(sid, rect.left - 165, rect.bottom + 4);
      }
    });

    // Right-click Context Menu on server rows
    $("groupsContainer").addEventListener("contextmenu", (e) => {
      const row = e.target.closest(".server-row");
      if (!row) return;
      e.preventDefault();
      openCtx(row.dataset.id, e.clientX, e.clientY);
    });

    $("ctxMenu").addEventListener("click", async (e) => {
      const item = e.target.closest("[data-ctx]");
      if (!item || !state.ctxServerId) return;
      const sid = state.ctxServerId;
      const act = item.dataset.ctx;
      hideCtx();
      if (act === "connect") connectServer(sid);
      else if (act === "test") await testOneServer(sid);
      else if (act === "edit") {
        const srv = state.servers.find((s) => s.id === sid);
        if (!srv) return;
        state.editingServerId = sid;
        $("editSrvName").value = srv.name || "";
        $("editSrvUri").value = srv.uri || "";
        $("modalEditServer").style.display = "grid";
      }
      else if (act === "qr") await openQrModal(sid);
      else if (act === "fav") { await api(`/api/servers/${encodeURIComponent(sid)}/favorite`, { method: "POST" }); await refreshState(); }
      else if (act === "chain") { $("setChainServer").value = sid; await saveSettings(); toast("Set as Chain Exit server", "ok"); }
      else if (act === "copy") {
        const srv = state.servers.find((s) => s.id === sid);
        if (srv) navigator.clipboard.writeText(srv.uri).then(() => toast("Link copied", "ok")).catch(() => {});
      } else if (act === "del") {
        const srv = state.servers.find((s) => s.id === sid);
        const sName = srv ? srv.name : "this server";
        const ok = await confirmAction("Delete Server?", `Remove "${sName}" from your list?`, "Delete");
        if (!ok) return;
        await api(`/api/servers/${encodeURIComponent(sid)}`, { method: "DELETE" });
        await refreshState();
        toast("Server deleted");
      }
    });

    document.addEventListener("click", (e) => {
      if (!e.target.closest("#ctxMenu") && !e.target.closest("[data-act='menu']")) hideCtx();
    });

    // Global Ctrl+V smart import anywhere outside text inputs
    document.addEventListener("paste", async (e) => {
      const el = document.activeElement;
      if (el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.isContentEditable)) {
        return;
      }
      const text = ((e.clipboardData || window.clipboardData)?.getData("text") || "").trim();
      if (!text) return;
      const kind = detectImportKind(text);
      if (kind !== "subscription" && kind !== "servers") {
        toast("No valid VPN or subscription link found");
        return;
      }
      e.preventDefault();
      try {
        const res = await smartImport(text);
        if (!res.ok) return toast(res.error, "err");
        toast(res.msg, res.kind ?? "ok");
      } catch (err) {
        toast(err.message || "Import failed", "err");
      }
    });

    // Keyboard shortcuts: Ctrl+K search, Esc close modals/menu
    document.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        document.querySelector('.sb-item[data-view="home"]').click();
        $("searchInput").focus();
        $("searchInput").select();
      } else if (e.key === "Escape") {
        hideCtx();
        ["modalManual", "modalSub", "modalEditServer", "modalQr"].forEach((id) => {
          const el = $(id);
          if (el) el.style.display = "none";
        });
      }
    });

    // Stats & Network Tools
    $("btnCheckServices").addEventListener("click", async () => {
      const btn = $("btnCheckServices"); btn.disabled = true; btn.textContent = "Checking...";
      try {
        const r = await api("/api/vpn/check-services", { method: "POST" });
        if (!r.ok) return toast(r.error || "Check failed", "err");
        const res = r.result || {};
        $("toolExitIp").textContent = `${res.ip || "?"} (${res.country_code || res.country || "?"}) • ${res.isp || ""}`;
        const svcs = res.services || {};
        const names = [["gemini", "Gemini"], ["chatgpt", "ChatGPT"], ["claude", "Claude"], ["museai", "MuseAI"], ["youtube", "YouTube"], ["netflix", "Netflix"]];
        $("servicePills").innerHTML = names.map(([k, label]) => {
          const val = svcs[k] || "—";
          const cls = val.toUpperCase() === "OK" ? "ok" : (val === "Blocked" || val === "Fail") ? "no" : "";
          return `<span class="svc-pill ${cls}">${label}: ${esc(val)}</span>`;
        }).join("");
      } catch (e) { toast(e.message || "Check failed", "err"); }
      finally { btn.disabled = false; btn.textContent = "Check IP & Services"; }
    });

    $("btnDnsLeak").addEventListener("click", async () => {
      const btn = $("btnDnsLeak"); btn.disabled = true; btn.textContent = "Testing...";
      try {
        const r = await api("/api/vpn/dns-leak", { method: "POST" });
        if (!r.ok) { $("toolDnsLeak").textContent = "Failed"; return toast(r.error || "DNS leak test failed", "err"); }
        const res = r.result || {};
        $("toolDnsLeak").textContent = `${res.dns_ip} (${res.dns_geo}) — ${res.leaked ? "LEAK!" : "Clean"}`;
        toast(res.leaked ? "DNS leak detected!" : "DNS is clean", res.leaked ? "err" : "ok");
      } catch (e) { toast(e.message || "DNS leak test failed", "err"); }
      finally { btn.disabled = false; btn.textContent = "DNS Leak"; }
    });

    $("btnRunSpeedtest").addEventListener("click", async () => {
      const btn = $("btnRunSpeedtest"); btn.disabled = true; btn.textContent = "Testing...";
      $("toolSpeedtest").textContent = "Downloading 5 MB...";
      try {
        const r = await api("/api/vpn/speedtest", { method: "POST" });
        if (!r.ok) { $("toolSpeedtest").textContent = "Failed"; return toast(r.error || "Speedtest failed", "err"); }
        const res = r.result || {};
        $("toolSpeedtest").textContent = `${res.mbps} Mbps (${res.elapsed_ms} ms)`;
        toast(`Speed: ${res.mbps} Mbps`, "ok");
      } catch (e) { $("toolSpeedtest").textContent = "Failed"; toast(e.message || "Speedtest failed", "err"); }
      finally { btn.disabled = false; btn.textContent = "Speedtest"; }
    });

    // DownDetector (29 categorized services in clean linear rows)
    let ddItems = [];
    let ddFilter = "all";
    const renderDownDetector = () => {
      if (!ddItems.length) {
        $("ddGrid").innerHTML = `<div class="panel empty-state">Click <b>Check All (29)</b> to probe service availability.</div>`;
        return;
      }
      const filtered = ddItems.filter((s) => {
        const st = (s.status || "DOWN").toLowerCase();
        if (ddFilter === "up") return st === "up";
        if (ddFilter === "slow") return st === "slow";
        if (ddFilter === "down") return st === "down" || st === "blocked";
        return true;
      });
      if (!filtered.length) {
        $("ddGrid").innerHTML = `<div class="panel empty-state">No services match this filter.</div>`;
        return;
      }
      const groups = new Map();
      for (const item of filtered) {
        const cat = item.category || "Services";
        if (!groups.has(cat)) groups.set(cat, []);
        groups.get(cat).push(item);
      }
      const html = [];
      for (const [cat, list] of groups.entries()) {
        const rows = list.map((s) => {
          const st = (s.status || "DOWN").toLowerCase();
          const msText = typeof s.ms === "number" ? `${s.ms} ms` : "Timeout";
          const codeText = s.http_code ? `HTTP ${s.http_code}` : "—";
          return `<div class="dd-row"><div class="dd-row-left"><span class="dd-dot ${st}"></span><span class="dd-name">${esc(s.name)}</span></div><span class="dd-code">${codeText}</span><span class="dd-status ${st}">${esc(s.status)}</span><span class="dd-ms">${msText}</span></div>`;
        }).join("");
        html.push(`<div class="dd-group"><div class="dd-group-head"><span>${esc(cat)}</span><span>${list.length}</span></div>${rows}</div>`);
      }
      $("ddGrid").innerHTML = html.join("");
    };
    $("ddSummary").addEventListener("click", (e) => {
      const btn = e.target.closest("[data-dd-filter]");
      if (!btn) return;
      ddFilter = btn.dataset.ddFilter;
      document.querySelectorAll("#ddSummary .dd-stat").forEach((b) => b.classList.toggle("active", b === btn));
      renderDownDetector();
    });
    $("btnRunDownDetector").addEventListener("click", async () => {
      const btn = $("btnRunDownDetector");
      btn.disabled = true; btn.textContent = "Checking...";
      $("ddGrid").innerHTML = `<div class="panel">${'<div class="skel-row"></div>'.repeat(6)}</div>`;
      try {
        const r = await api("/api/tools/downdetector", { method: "POST" });
        if (!r.ok) return toast(r.error || "DownDetector check failed", "err");
        const res = r.result || {};
        ddItems = res.services || [];
        let up = 0, slow = 0, down = 0;
        for (const s of ddItems) {
          const st = (s.status || "DOWN").toLowerCase();
          if (st === "up") up++; else if (st === "slow") slow++; else down++;
        }
        $("ddViaPill").textContent = res.via === "VPN" ? "Via VPN" : "Direct";
        $("ddMeta").textContent = `Last checked at ${new Date().toLocaleTimeString()} • ${ddItems.length} services`;
        $("ddCountUp").textContent = String(up);
        $("ddCountSlow").textContent = String(slow);
        $("ddCountDown").textContent = String(down);
        renderDownDetector();
      } catch (e) {
        toast(e.message || "DownDetector check failed", "err");
      } finally {
        btn.disabled = false; btn.textContent = "Check All (29)";
      }
    });

    // Settings, Routing, Presets, Tabs, Search, Accent Picker & Floating Save Bar
    const markSettingsDirty = () => {
      if ($("floatingSaveBar")) $("floatingSaveBar").style.display = "flex";
    };
    $("view-settings").addEventListener("input", (e) => {
      if (e.target.id === "settingsSearchInput") return;
      markSettingsDirty();
    });
    $("view-settings").addEventListener("change", (e) => {
      if (e.target.id === "settingsSearchInput") return;
      markSettingsDirty();
    });
    $("btnResetSettings").addEventListener("click", () => {
      populateSettings();
      toast("Changes discarded");
    });

    $("setModeCards").addEventListener("click", (e) => {
      const card = e.target.closest(".set-mode-card");
      if (!card || card.disabled) return;
      $("setMode").value = card.dataset.smode;
      document.querySelectorAll("#setModeCards .set-mode-card").forEach((c) => {
        c.classList.toggle("active", c === card);
      });
      markSettingsDirty();
    });

    $("settingsTabs").addEventListener("click", (e) => {
      const tab = e.target.closest(".set-tab");
      if (!tab) return;
      $("settingsSearchInput").value = "";
      document.querySelectorAll("#view-settings [data-skey]").forEach((el) => { el.style.display = ""; });
      document.querySelectorAll("#settingsTabs .set-tab").forEach((t) => t.classList.toggle("active", t === tab));
      document.querySelectorAll("#view-settings .set-pane").forEach((p) => {
        p.classList.remove("search-open");
        p.classList.toggle("active", p.dataset.spane === tab.dataset.stab);
      });
    });

    $("settingsSearchInput").addEventListener("input", (e) => {
      const q = e.target.value.trim().toLowerCase();
      const panes = document.querySelectorAll("#view-settings .set-pane");
      if (!q) {
        document.querySelectorAll("#view-settings [data-skey]").forEach((el) => { el.style.display = ""; });
        panes.forEach((p) => p.classList.remove("search-open"));
        return;
      }
      panes.forEach((p) => p.classList.add("search-open"));
      document.querySelectorAll("#view-settings [data-skey]").forEach((el) => {
        const hay = `${el.dataset.skey || ""} ${el.textContent || ""}`.toLowerCase();
        el.style.display = hay.includes(q) ? "" : "none";
      });
    });

    $("themeChoiceBtns").addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-theme-pick]");
      if (!btn) return;
      const next = btn.dataset.themePick;
      state.settings.theme = next;
      applyTheme(next);
      try { await api("/api/theme", { method: "POST", body: JSON.stringify({ theme: next }) }); } catch (_) {}
    });

    $("accentSwatches").addEventListener("click", (e) => {
      const sw = e.target.closest("[data-accent-pick]");
      if (!sw) return;
      applyAccent(sw.dataset.accentPick);
    });

    $("btnSaveEditServer").addEventListener("click", async () => {
      if (!state.editingServerId) return;
      const name = $("editSrvName").value.trim();
      const uri = $("editSrvUri").value.trim();
      if (!uri) return toast("Server URI is required", "err");
      try {
        const r = await api(`/api/servers/${encodeURIComponent(state.editingServerId)}/edit`, {
          method: "POST",
          body: JSON.stringify({ name, uri }),
        });
        if (!r.ok) return toast(r.error || "Edit failed", "err");
        $("modalEditServer").style.display = "none";
        await refreshState();
        toast("Server updated", "ok");
      } catch (e) { toast(e.message || "Edit failed", "err"); }
    });

    $("densityChoiceBtns").addEventListener("click", (e) => {
      const b = e.target.closest("[data-density-pick]");
      if (b) applyDensity(b.dataset.densityPick);
    });
    $("setReducedMotion").addEventListener("change", (e) => applyReducedMotion(e.target.checked));
    $("setLivePingAuto").addEventListener("change", (e) => {
      state.livePingAuto = e.target.checked;
      try { localStorage.setItem("pd_live_ping_auto", state.livePingAuto ? "1" : "0"); } catch (_) {}
    });

    const loadLiveConnActivity = async () => {
      try {
        const r = await api("/api/logs");
        const lines = (r.logs || []).slice(-35);
        $("liveConnBox").textContent = lines.length ? lines.join("\n") : "No recent routing activity.";
        $("liveConnBox").scrollTop = $("liveConnBox").scrollHeight;
      } catch (_) {}
    };
    $("btnRefreshLiveConn").addEventListener("click", loadLiveConnActivity);
    setInterval(() => {
      if (state.livePingAuto && state.vpn.connected && !document.hidden && !state.testing) {
        api("/api/vpn/ping", { method: "POST" }).then((r) => {
          if (r && r.ok && typeof r.ping_ms === "number") {
            state.vpn.ping_ms = r.ping_ms;
            renderHero();
          }
        }).catch(() => {});
      }
    }, 45000);

    $("btnUpdateTun2proxy").addEventListener("click", async () => {
      const btn = $("btnUpdateTun2proxy"); btn.disabled = true; btn.textContent = "Updating...";
      try { const r = await api("/api/core/update-tun2proxy", { method: "POST", body: JSON.stringify({ use_proxy: !!state.vpn.connected }) }); toast(r.ok ? `tun2proxy updated (${r.tag || "latest"})` : (r.error || "Update failed"), r.ok ? "ok" : "err"); await loadCoreInfo(); }
      catch (e) { toast(e.message || "tun2proxy update failed", "err"); } finally { btn.disabled = false; btn.textContent = "Update tun2proxy"; }
    });
    $("btnUpdateTun2socks").addEventListener("click", async () => {
      const btn = $("btnUpdateTun2socks"); btn.disabled = true; btn.textContent = "Updating...";
      try { const r = await api("/api/core/update-tun2socks", { method: "POST", body: JSON.stringify({ use_proxy: !!state.vpn.connected }) }); toast(r.ok ? `tun2socks updated (${r.tag || "latest"})` : (r.error || "Update failed"), r.ok ? "ok" : "err"); await loadCoreInfo(); }
      catch (e) { toast(e.message || "tun2socks update failed", "err"); } finally { btn.disabled = false; btn.textContent = "Update tun2socks"; }
    });

    $("btnSaveSettings").addEventListener("click", saveSettings);
    $("btnSaveRouting").addEventListener("click", saveSettings);
    if ($("btnCleanUninstall")) {
      $("btnCleanUninstall").addEventListener("click", async () => {
        const ok = await confirmAction(
          "Clean Uninstall?",
          "This will permanently delete SHINDESK VPN along with all servers, subscriptions, settings, logs, WebView cache, and scheduled tasks. Continue?",
          "Uninstall Everything"
        );
        if (!ok) return;
        const btn = $("btnCleanUninstall");
        btn.disabled = true;
        btn.textContent = "Uninstalling...";
        try {
          const r = await api("/api/app/clean-uninstall", { method: "POST" });
          if (!r.ok) {
            btn.disabled = false;
            btn.textContent = "Uninstall";
            return toast(r.error || "Clean uninstall failed", "err");
          }
          toast("Removing SHINDESK VPN and all data...", "ok");
        } catch (e) {
          btn.disabled = false;
          btn.textContent = "Uninstall";
          toast(e.message || "Clean uninstall failed", "err");
        }
      });
    }
    $("dnsPresets").addEventListener("click", (e) => {
      const chip = e.target.closest(".preset-chip");
      if (chip) { $("setRemoteDns").value = chip.dataset.dns; markSettingsDirty(); toast(`Remote DNS: ${chip.textContent}`); }
    });

    $("btnTrustCurrentWifi").addEventListener("click", async () => {
      try {
        const r = await api("/api/system/wifi");
        if (!r.ssid) return toast("No active Wi-Fi detected");
        const cur = $("setTrustedWifi").value.split(/\r?\n/).map((x) => x.trim()).filter(Boolean);
        if (!cur.includes(r.ssid)) cur.push(r.ssid);
        $("setTrustedWifi").value = cur.join("\n");
        toast(`Added Wi-Fi: ${r.ssid}`, "ok");
      } catch (_) {}
    });

    $("btnSaveNote").addEventListener("click", async () => {
      if (!state.qrServerId) return;
      try {
        const r = await api(`/api/servers/${encodeURIComponent(state.qrServerId)}/note`, { method: "POST", body: JSON.stringify({ note: $("qrNoteInput").value.trim() }) });
        if (r.ok) { await refreshState(); toast("Note saved", "ok"); }
      } catch (e) { toast(e.message || "Failed to save note", "err"); }
    });
    $("btnCopyQrUri").addEventListener("click", () => {
      if (state.qrServerUri) navigator.clipboard.writeText(state.qrServerUri).then(() => toast("Link copied", "ok")).catch(() => {});
    });

    $("btnRefreshCore").addEventListener("click", loadCoreInfo);
    $("btnUpdateCore").addEventListener("click", async () => {
      const btn = $("btnUpdateCore"); btn.disabled = true; btn.textContent = "Updating...";
      try { const r = await api("/api/core/update", { method: "POST", body: JSON.stringify({ use_proxy: !!state.vpn.connected }) }); toast(r.ok ? `Xray updated (${r.tag || "latest"})` : (r.error || "Update failed"), r.ok ? "ok" : "err"); await loadCoreInfo(); }
      catch (e) { toast(e.message || "Core update failed", "err"); } finally { btn.disabled = false; btn.textContent = "Update Xray"; }
    });
    $("btnUpdateGeo").addEventListener("click", async () => {
      const btn = $("btnUpdateGeo"); btn.disabled = true; btn.textContent = "Updating...";
      try { const r = await api("/api/geo/update", { method: "POST", body: JSON.stringify({ source: $("setGeoSource").value, use_proxy: !!state.vpn.connected }) }); toast(r.ok ? "Geo files updated" : (r.error || "Update failed"), r.ok ? "ok" : "err"); await loadCoreInfo(); }
      catch (e) { toast(e.message || "Geo update failed", "err"); } finally { btn.disabled = false; btn.textContent = "Update Geo Files"; }
    });

    $("btnExportBackup").addEventListener("click", async () => {
      try {
        const r = await api("/api/backup/export");
        const blob = new Blob([JSON.stringify(r.backup, null, 2)], { type: "application/json" });
        const a = document.createElement("a"); a.href = URL.createObjectURL(blob); a.download = "shindesk-vpn-backup.json"; a.click(); URL.revokeObjectURL(a.href);
        toast("Backup exported", "ok");
      } catch (e) { toast(e.message || "Export failed", "err"); }
    });
    $("btnImportBackup").addEventListener("click", () => $("backupFileInput").click());
    $("backupFileInput").addEventListener("change", async (e) => {
      const file = e.target.files && e.target.files[0]; if (!file) return;
      try { const r = await api("/api/backup/import", { method: "POST", body: await file.text() }); if (!r.ok) return toast(r.error || "Import failed", "err"); await refreshState(); toast("Backup restored", "ok"); }
      catch (err) { toast(err.message || "Import failed", "err"); }
      e.target.value = "";
    });

    $("logSearchInput").addEventListener("input", renderLogs);
    $("btnRefreshLogs").addEventListener("click", loadLogs);
    $("btnClearLogs").addEventListener("click", async () => { try { await api("/api/logs/clear", { method: "POST" }); state.rawLogs = []; renderLogs(); } catch (_) {} });

    let updatePollTimer = null;
    let updateReadyToInstall = false;

    async function promptConfirmInstallUpdate() {
      const ver = (state.pendingUpdate && state.pendingUpdate.latest_version) || "new version";
      const ok = await confirmAction(
        `Install v${ver}?`,
        `SHINDESK VPN v${ver} has finished downloading and is ready. Close the app and install it now?`,
        "Install Now"
      );
      if (!ok) return;
      try {
        const r = await api("/api/app/install-downloaded-update", { method: "POST" });
        if (!r.ok) return toast(r.error || "Failed to launch installer", "err");
        toast("Launching installer...", "ok");
      } catch (e) {
        toast(e.message || "Failed to launch installer", "err");
      }
    }

    function pollUpdateDownload() {
      clearTimeout(updatePollTimer);
      updatePollTimer = setTimeout(async () => {
        try {
          const r = await api("/api/app/download-update/status");
          const st = r.status || {};
          const pct = st.percent || 0;
          $("updateProgWrap").style.display = "flex";
          $("updateProgFill").style.width = `${pct}%`;
          const sizeTxt = st.total > 0
            ? `${pct}% (${fmtBytes(st.downloaded)} / ${fmtBytes(st.total)})`
            : `${fmtBytes(st.downloaded)}`;
          $("updateProgText").textContent = sizeTxt;

          if (st.in_progress) {
            $("updateBannerText").textContent = `Downloading v${st.version || ""}...`;
            $("btnInstallUpdateBanner").disabled = true;
            $("btnInstallUpdateBanner").textContent = `${pct}%`;
            pollUpdateDownload();
            return;
          }
          if (st.ready_to_install) {
            updateReadyToInstall = true;
            $("updateProgFill").style.width = "100%";
            $("updateProgText").textContent = st.verified ? "100% ✓ Verified" : "100% ✓ Ready";
            $("updateBannerText").textContent = `v${st.version || ""} downloaded — ready to install`;
            $("btnInstallUpdateBanner").disabled = false;
            $("btnInstallUpdateBanner").textContent = "Install Now";
            toast(`v${st.version || ""} downloaded! Confirm to install.`, "ok");
            await promptConfirmInstallUpdate();
            return;
          }
          if (st.error) {
            $("updateBannerText").textContent = `Download failed: ${st.error}`;
            $("updateProgWrap").style.display = "none";
            $("btnInstallUpdateBanner").disabled = false;
            $("btnInstallUpdateBanner").textContent = "Retry Download";
            toast(st.error, "err");
          }
        } catch (_) {
          pollUpdateDownload();
        }
      }, 250);
    }

    async function startUpdateDownloadFlow() {
      if (updateReadyToInstall) {
        await promptConfirmInstallUpdate();
        return;
      }
      if (!state.pendingUpdate || !state.pendingUpdate.download_url) return;
      $("modalUpdateAlert").style.display = "none";
      $("updateBanner").style.display = "flex";
      $("updateProgWrap").style.display = "flex";
      $("updateProgFill").style.width = "0%";
      $("updateProgText").textContent = "0%";
      $("updateBannerText").textContent = `Downloading v${state.pendingUpdate.latest_version || ""}...`;
      $("btnInstallUpdateBanner").disabled = true;
      $("btnInstallUpdateBanner").textContent = "Downloading...";
      try {
        const r = await api("/api/app/download-update/start", {
          method: "POST",
          body: JSON.stringify({
            download_url: state.pendingUpdate.download_url,
            sha256_url: state.pendingUpdate.sha256_url || null,
            version: state.pendingUpdate.latest_version || "",
          }),
        });
        if (!r.ok) {
          $("btnInstallUpdateBanner").disabled = false;
          $("btnInstallUpdateBanner").textContent = "Download";
          return toast(r.error || "Download failed", "err");
        }
        pollUpdateDownload();
      } catch (e) {
        $("btnInstallUpdateBanner").disabled = false;
        $("btnInstallUpdateBanner").textContent = "Download";
        toast(e.message || "Download failed", "err");
      }
    }

    async function checkAppUpdate(silent = false) {
      const btn = $("btnCheckAppUpdate");
      if (!silent) { btn.disabled = true; btn.textContent = "Checking..."; }
      try {
        const r = await api("/api/app/check-update");
        if (!r.ok) { if (!silent) toast(r.error || "Update check failed", "err"); return; }
        const u = r.update || {};
        if (u.update_available && u.download_url) {
          state.pendingUpdate = u;
          updateReadyToInstall = false;
          $("updateBannerText").textContent = `SHINDESK VPN v${u.latest_version} is available (current: v${u.current_version})`;
          $("updateProgWrap").style.display = "none";
          $("btnInstallUpdateBanner").disabled = false;
          $("btnInstallUpdateBanner").textContent = "Download";
          $("updateBanner").style.display = "flex";
          $("updateStatusDesc").textContent = `New version v${u.latest_version} available!`;
          $("updAlertTitle").textContent = `Update Available: v${u.latest_version}`;
          $("updAlertMsg").textContent = `A new version of SHINDESK VPN (v${u.latest_version}) is available on GitHub. Your current version is v${u.current_version}. Click Download to get it now.`;
          $("modalUpdateAlert").style.display = "grid";
          if (!silent) toast(`Update v${u.latest_version} available!`, "ok");
        } else {
          $("updateStatusDesc").textContent = `You are up to date (v${u.current_version || state.appVersion}).`;
          if (!silent) toast("You are on the latest version", "ok");
        }
      } catch (e) { if (!silent) toast(e.message || "Update check failed", "err"); }
      finally { if (!silent) { btn.disabled = false; btn.textContent = "Check Updates"; } }
    }
    $("btnCheckAppUpdate").addEventListener("click", () => checkAppUpdate(false));
    $("btnDismissUpdate").addEventListener("click", () => { $("updateBanner").style.display = "none"; });
    $("btnInstallUpdateBanner").addEventListener("click", startUpdateDownloadFlow);
    $("btnModalStartDownload").addEventListener("click", startUpdateDownloadFlow);
    setTimeout(() => { if (state.settings.auto_check_updates !== false) checkAppUpdate(true); }, 3500);

    document.addEventListener("visibilitychange", () => {
      if (!document.hidden) {
        state.idleTicks = 0;
        pollTraffic();
        if (!state.vpn.connected) fetchLocalIpForPanel();
      } else clearTimeout(state.pollTimer);
    });
  }

  bindEvents();
  refreshState();
  scheduleNextPoll();
})();
