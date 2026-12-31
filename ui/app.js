(() => {
  "use strict";

  const THEMES = [
    {
      id: "day", cssClass: "theme-day", name: "STORM DAY", swatch: "#f8fafd", isLight: true,
      bg: "#f8fafd", bg2: "#edf2f8", surface: "#ffffff", surface2: "#f1f5fb",
      text: "#000000", muted: "#000000", border: "rgba(15, 23, 42, 0.18)"
    },
    {
      id: "night", cssClass: "theme-night", name: "STORM NIGHT", swatch: "#06070a", isLight: false,
      bg: "#06070a", bg2: "#0d1016", surface: "#12161f", surface2: "#1b212e",
      text: "#ffffff", muted: "#ffffff", border: "rgba(255, 255, 255, 0.22)"
    },
    {
      id: "midnight", cssClass: "theme-midnight", name: "STORM MIDNIGHT", swatch: "#0a091c", isLight: false,
      bg: "#0a091c", bg2: "#121030", surface: "#18163e", surface2: "#221f54",
      text: "#ffffff", muted: "#ffffff", border: "rgba(186, 198, 255, 0.26)"
    },
    {
      id: "dream", cssClass: "theme-dream", name: "STORM DREAM", swatch: "#e4d2fc", isLight: true,
      bg: "#e4d2fc", bg2: "#d6bcf9", surface: "#f7eeff", surface2: "#ecdcfb",
      text: "#000000", muted: "#000000", border: "rgba(109, 40, 217, 0.34)"
    },
    {
      id: "elements", cssClass: "theme-elements", name: "STORM ELEMENTS", swatch: "#efede4", isLight: true,
      bg: "#efede4", bg2: "#e4e1d5", surface: "#fcfbf7", surface2: "#edeae0",
      text: "#000000", muted: "#000000", border: "rgba(45, 62, 48, 0.24)"
    },
    {
      id: "gothic", cssClass: "theme-gothic", name: "STORM GOTHIC", swatch: "#100b14", isLight: false,
      bg: "#100b14", bg2: "#1a1221", surface: "#21172b", surface2: "#2d1f3a",
      text: "#ffffff", muted: "#ffffff", border: "rgba(216, 180, 254, 0.26)"
    },
    {
      id: "energy", cssClass: "theme-energy", name: "STORM ENERGY", swatch: "#09121e", isLight: false,
      bg: "#09121e", bg2: "#101e30", surface: "#15273e", surface2: "#1d3554",
      text: "#ffffff", muted: "#ffffff", border: "rgba(56, 189, 248, 0.30)"
    },
    {
      id: "blade", cssClass: "theme-blade", name: "STORM BLADE", swatch: "#0f1216", isLight: false,
      bg: "#0f1216", bg2: "#181c22", surface: "#1f252d", surface2: "#29313b",
      text: "#ffffff", muted: "#ffffff", border: "rgba(203, 213, 225, 0.24)"
    },
    {
      id: "electro", cssClass: "theme-electro", name: "STORM ELECTRO", swatch: "#061522", isLight: false,
      bg: "#061522", bg2: "#0b2236", surface: "#102d47", surface2: "#173d5e",
      text: "#ffffff", muted: "#ffffff", border: "rgba(34, 211, 238, 0.32)"
    },
    {
      id: "fantasy", cssClass: "theme-fantasy", name: "STORM FANTASY", swatch: "#130e24", isLight: false,
      bg: "#130e24", bg2: "#1d1636", surface: "#251c45", surface2: "#31255a",
      text: "#ffffff", muted: "#ffffff", border: "rgba(234, 197, 114, 0.34)"
    },
    {
      id: "cyberpunk_2077", cssClass: "theme-cyberpunk-2077", name: "STORM CYBERPUNK 2077", swatch: "#14080e", isLight: false,
      bg: "#08070c", bg2: "#14080e", surface: "#1d0c14", surface2: "#28101b",
      text: "#ffffff", muted: "#ffffff", border: "rgba(252, 238, 10, 0.48)"
    },
    {
      id: "warhammer_40k", cssClass: "theme-warhammer-40k", name: "STORM WARHAMMER 40K", swatch: "#16100e", isLight: false,
      bg: "#0b0908", bg2: "#16100e", surface: "#1f1613", surface2: "#2b1d19",
      text: "#ffffff", muted: "#ffffff", border: "rgba(212, 175, 55, 0.52)"
    },
    {
      id: "city", cssClass: "theme-city", name: "STORM CITY", swatch: "#b9c3d1", isLight: true,
      bg: "#b9c3d1", bg2: "#a8b4c5", surface: "#d3dce7", surface2: "#c6d1df",
      text: "#000000", muted: "#000000", border: "rgba(15, 23, 42, 0.40)"
    }
  ];

  const NAV_STRUCTURES = [
    { id: "s1", labelKey: "struct_s1", fallback: "1. Левый сайдбар" },
    { id: "s2", labelKey: "struct_s2", fallback: "2. Верхний хидер" },
    { id: "s3", labelKey: "struct_s3", fallback: "3. Нижний док" },
    { id: "s4", labelKey: "struct_s4", fallback: "4. Рельс + Хидер" },
    { id: "s5", labelKey: "struct_s5", fallback: "5. Плавающий остров" }
  ];

  const THEME_CODES = {
    day: "t01", night: "t02", midnight: "t03", dream: "t04", elements: "t05",
    gothic: "t06", energy: "t07", blade: "t08", electro: "t09", fantasy: "t10",
    cyberpunk_2077: "t11", warhammer_40k: "t12", city: "t13"
  };

  const ICON_PACKS = [
    { id: "prism_crystal_3d", labelKey: "ico_pack_prism_crystal_3d", fallback: "1. Кристальная призма 3D" },
    { id: "isometric_diorama_3d", labelKey: "ico_pack_isometric_diorama_3d", fallback: "2. Изометрическая диорама" },
    { id: "candy_lacquer_studio", labelKey: "ico_pack_candy_lacquer_studio", fallback: "3. Лак-студия 3D" },
    { id: "stained_glass_facets", labelKey: "ico_pack_stained_glass_facets", fallback: "4. Витражные грани" },
    { id: "cyber_hologram_tube", labelKey: "ico_pack_cyber_hologram_tube", fallback: "5. Кибер-голограмма" },
    { id: "tactile_clay_soft3d", labelKey: "ico_pack_tactile_clay_soft3d", fallback: "6. Мягкая глина 3D" },
    { id: "horology_microgear", labelKey: "ico_pack_horology_microgear", fallback: "7. Микромеханика" },
    { id: "obsidian_plasma_core", labelKey: "ico_pack_obsidian_plasma_core", fallback: "8. Обсидиан-плазма" }
  ];
  const VALID_ICON_PACK_IDS = new Set(ICON_PACKS.map((p) => p.id));
  function normalizeIconPackId(raw) {
    const k = String(raw || "").trim().toLowerCase();
    return VALID_ICON_PACK_IDS.has(k) ? k : "prism_crystal_3d";
  }

  const LAYOUT_VIEWS = [
    { id: "flagship", labelKey: "view_flagship", fallback: "Флагман 2026" },
    { id: "compact", labelKey: "view_compact", fallback: "Компакт Pro" },
    { id: "minimal", labelKey: "view_minimal", fallback: "Гиперминимал" },
    { id: "cybergrid", labelKey: "view_cybergrid", fallback: "Киберсетка" }
  ];

  function normalizeThemeId(raw) {
    const s = String(raw || "midnight").trim().toLowerCase().replace(/^storm[\s_]+|^theme-/, "");
    if (s === "dark" || s === "t08") return "blade";
    if (s === "storm" || s === "t07") return "energy";
    if (s === "elemental" || s === "t05") return "elements";
    if (s === "cyberpunk" || s === "cyberpunk-2077" || s === "cyberpunk 2077" || s === "t11") return "cyberpunk_2077";
    if (s === "warhammer" || s === "warhammer-40k" || s === "warhammer 40k" || s === "warhammer40k" || s === "t12") return "warhammer_40k";
    const found = THEMES.find((t) => t.id === s);
    return found ? found.id : "midnight";
  }

  function themeCssClass(raw) {
    const id = normalizeThemeId(raw);
    const found = THEMES.find((t) => t.id === id);
    return found ? found.cssClass : "theme-day";
  }

  const ACCENTS = [
    "#8B5CF6", "#06B6D4", "#3B82F6", "#6366F1", "#14B8A6", "#10B981",
    "#84CC16", "#F59E0B", "#F97316", "#EF4444", "#F43F5E", "#EC4899", "#E2E8F0"
  ];

  const previewHover = { theme: null, accent: null, font: null, struct: null, iconPack: null, view: null };

  const ACCENT_BUTTON_GRADIENTS = {
    "#8B5CF6": { top: "#7c3aed", bot: "#6d28d9", fg: "#ffffff" },
    "#06B6D4": { top: "#0e7490", bot: "#155e75", fg: "#ffffff" },
    "#3B82F6": { top: "#2563eb", bot: "#1d4ed8", fg: "#ffffff" },
    "#6366F1": { top: "#4f46e5", bot: "#4338ca", fg: "#ffffff" },
    "#14B8A6": { top: "#0f766e", bot: "#115e59", fg: "#ffffff" },
    "#10B981": { top: "#047857", bot: "#065f46", fg: "#ffffff" },
    "#84CC16": { top: "#4d7c0f", bot: "#3f6212", fg: "#ffffff" },
    "#F59E0B": { top: "#b45309", bot: "#92400e", fg: "#ffffff" },
    "#F97316": { top: "#c2410c", bot: "#9a3412", fg: "#ffffff" },
    "#EF4444": { top: "#dc2626", bot: "#b91c1c", fg: "#ffffff" },
    "#F43F5E": { top: "#e11d48", bot: "#be123c", fg: "#ffffff" },
    "#EC4899": { top: "#db2777", bot: "#be185d", fg: "#ffffff" },
    "#E2E8F0": { top: "#475569", bot: "#334155", fg: "#ffffff" }
  };

  function accentButtonGradient(hex) {
    const up = String(hex || "#8B5CF6").toUpperCase();
    return ACCENT_BUTTON_GRADIENTS[up] || ACCENT_BUTTON_GRADIENTS["#8B5CF6"];
  }

  function accentForegroundColor() {
    return "#ffffff";
  }

  function normalizeFontId(raw) {
    const v = String(raw || "Century Gothic").trim();
    const lc = v.toLowerCase();
    if (lc === "inter" || lc === "inter variable") return "Inter Variable";
    if (lc === "geist" || lc === "geist sans") return "Geist Sans";
    if (lc === "rajdhani" || lc === "orbitron") return "Orbitron";
    if (lc === "cascadia code" || lc === "fira code") return "Fira Code";
    return v || "Century Gothic";
  }

  function safeAvatarUrl(raw) {
    const s = String(raw || "").trim();
    return /^https:\/\/[^\s"'<>]+$/i.test(s) ? s : "";
  }

  function whenResetUrl() {
    return effectiveLang() === "ru"
      ? "https://whenreset.dev/ru/gemini"
      : "https://whenreset.dev/gemini";
  }

  const FONTS = [
    { id: "Century Gothic", label: "Century Gothic", family: '"Century Gothic", "Trebuchet MS", sans-serif' },
    { id: "Inter Variable", label: "Inter Variable", family: '"Inter", "Segoe UI", system-ui, sans-serif' },
    { id: "Plus Jakarta Sans", label: "Plus Jakarta Sans", family: '"Plus Jakarta Sans", "Bahnschrift", "Segoe UI", sans-serif' },
    { id: "Geist Sans", label: "Geist Sans", family: '"Geist", "Calibri", "Segoe UI", sans-serif' },
    { id: "Manrope", label: "Manrope", family: '"Manrope", "Corbel", "Segoe UI", sans-serif' },
    { id: "Outfit", label: "Outfit", family: '"Outfit", "Candara", "Segoe UI", sans-serif' },
    { id: "Montserrat", label: "Montserrat", family: '"Montserrat", "Trebuchet MS", "Segoe UI", sans-serif' },
    { id: "Rubik", label: "Rubik", family: '"Rubik", "Verdana", "Segoe UI", sans-serif' },
    { id: "Orbitron", label: "Orbitron", family: '"Orbitron", "Rajdhani", "Franklin Gothic Medium", "Segoe UI", sans-serif' },
    { id: "JetBrains Mono", label: "JetBrains Mono", family: '"JetBrains Mono", "Consolas", monospace' },
    { id: "Fira Code", label: "Fira Code", family: '"Fira Code", "Cascadia Code", "Cascadia Mono", "Courier New", monospace' }
  ];

  const STORM_LANGS = window.STORM_LANGS || [];
  const I18N = window.STORM_I18N || { en: {} };
  let activeUpdateInfo = null;
  let activeUpdateMirror = "storm";
  let isCheckingUpdates = false;
  let updateState = {
    stage: "idle",
    mirror: "storm",
    downloaded: 0,
    total: 0,
    pct: 0,
    speed_bps: 0,
    eta_secs: null,
    error_key: null,
    error_args: {},
    can_switch_mirror: false,
    alt_mirror: null
  };

  function isUpdateBusyStage(st) {
    const stage = st || (updateState && updateState.stage) || "idle";
    return stage === "connecting" || stage === "downloading" || stage === "verifying" || stage === "launching" || stage === "restarting";
  }
  let activeSettingsTab = "appearance";
  let activeMainTab = "home";
  let isWindowMaximized = false;
  let isWindowFullscreen = false;
  let accountSearchQuery = "";
  let accountFilterMode = "all";
  let staticBoot = null;
  let isWindowVisible = true;
  let tickerIntervalId = null;
  let lastRenderedLang = "";
  let renderFingerprints = {
    sidebar: "",
    hero: "",
    bestBar: "",
    quickStrip: "",
    activeDetails: "",
    whenreset: "",
    accounts: "",
    eco: ""
  };

  function detectOsLangFromState() {
    const osLang = (appState && appState.os_language) || (navigator.language || "en");
    const norm = String(osLang).toLowerCase();
    if (norm.startsWith("pt")) return "pt-BR";
    if (norm.startsWith("zh")) return "zh";
    const two = norm.slice(0, 2);
    if (I18N[two]) return two;
    return "en";
  }

  function effectiveLang() {
    const raw = (appState && appState.settings && appState.settings.language) || "auto";
    if (raw === "auto") {
      return detectOsLangFromState();
    }
    return I18N[raw] ? raw : "en";
  }

  function tr(key, args) {
    const lang = effectiveLang();
    const dict = I18N[lang] || I18N.en;
    let out = dict[key] || I18N.en[key] || key;
    if (args && typeof args === "object") {
      Object.keys(args).forEach((k) => {
        out = out.replace(new RegExp(`\\{${k}\\}`, "g"), String(args[k] != null ? args[k] : ""));
      });
    }
    return out;
  }

  function pluralSlavic(n, one, few, many) {
    const abs = Math.abs(n) % 100;
    const mod10 = abs % 10;
    if (abs > 10 && abs < 20) return many;
    if (mod10 > 1 && mod10 < 5) return few;
    if (mod10 === 1) return one;
    return many;
  }

  function formatModelsCountWord(count) {
    const lang = effectiveLang();
    if (lang === "ru" || lang === "uk" || lang === "be") {
      return pluralSlavic(count, tr("models_count_one"), tr("models_count_few"), tr("models_count_many"));
    }
    return count === 1 ? tr("models_count_one") : tr("models_count_many");
  }

  let appState = null;
  let uiReadySent = false;
  let peekPasswords = {};
  let totpRefreshRequestedAt = {};
  let modalTotpWindowEnd = 0;
  let modalTotpRefreshRequestedAt = 0;
  let lastAutoResetRefreshAt = 0;
  const modalCloseTimers = new Map();
  let pointerPressedInteractive = false;
  let pointerPressSafetyTimer = null;
  let pendingRenderAfterPointer = false;

  function sendIpc(cmd, payload = {}) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify({ cmd, payload }));
    }
  }

  function hexToRgbTuple(hex) {
    const s = (hex || "#8B5CF6").replace("#", "");
    if (s.length !== 6) return "139, 92, 246";
    const r = parseInt(s.slice(0, 2), 16);
    const g = parseInt(s.slice(2, 4), 16);
    const b = parseInt(s.slice(4, 6), 16);
    return `${r}, ${g}, ${b}`;
  }

  function escapeHtml(str) {
    return String(str || "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function quotaColor(frac, exhausted) {
    if (exhausted || frac <= 0.01) return "#f43f5e";
    if (frac < 0.25) return "#f43f5e";
    if (frac < 0.55) return "#f59e0b";
    return "#10b981";
  }

  function formatCountdown(isoStr) {
    if (!isoStr) return "--:--:--";
    const targetMs = Date.parse(isoStr);
    if (Number.isNaN(targetMs)) return "--:--:--";
    const diff = Math.max(0, Math.floor((targetMs - Date.now()) / 1000));
    const days = Math.floor(diff / 86400);
    const hours = Math.floor((diff % 86400) / 3600);
    const mins = Math.floor((diff % 3600) / 60);
    const secs = diff % 60;
    const pad = (v) => String(v).padStart(2, "0");
    if (days > 0) {
      return `${days}${tr("days_short")} ${pad(hours)}:${pad(mins)}:${pad(secs)}`;
    }
    return `${pad(hours)}:${pad(mins)}:${pad(secs)}`;
  }

  function formatLocalReset(isoStr) {
    if (!isoStr) return tr("no_timer");
    const d = new Date(isoStr);
    if (Number.isNaN(d.getTime())) return tr("no_timer");
    const now = new Date();
    const sameDay =
      d.getFullYear() === now.getFullYear() &&
      d.getMonth() === now.getMonth() &&
      d.getDate() === now.getDate();
    const tom = new Date(now.getTime() + 86400000);
    const isTom =
      d.getFullYear() === tom.getFullYear() &&
      d.getMonth() === tom.getMonth() &&
      d.getDate() === tom.getDate();
    const timeStr = d.toLocaleTimeString(effectiveLang(), { hour: "2-digit", minute: "2-digit" });
    if (sameDay) return `${tr("today_at")} ${timeStr}`;
    if (isTom) return `${tr("tomorrow_at")} ${timeStr}`;
    const dateStr = d.toLocaleDateString(effectiveLang(), { day: "2-digit", month: "short" });
    return `${dateStr}, ${timeStr}`;
  }

  function formatLocalizedDate(ymd) {
    if (!ymd) return "";
    const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(String(ymd).trim());
    if (!m) return String(ymd);
    const lang = effectiveLang();
    if (lang === "ru" || lang === "be" || lang === "uk" || lang === "de") {
      return `${m[3]}.${m[2]}.${m[1]}`;
    }
    const d = new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3]));
    try {
      return new Intl.DateTimeFormat(lang, { year: "numeric", month: "2-digit", day: "2-digit" }).format(d);
    } catch (_) {
      return `${m[3]}.${m[2]}.${m[1]}`;
    }
  }

  function formatElapsedDays(days) {
    if (days == null || Number.isNaN(days)) return "--";
    if (days < 1) {
      const h = Math.max(1, Math.round(days * 24));
      return `${h} ${tr("hours_short")}`;
    }
    return `${days.toFixed(1)} ${tr("days_short")}`;
  }

  function toDatetimeLocalValue(dateObj) {
    const pad = (v) => String(v).padStart(2, "0");
    return `${dateObj.getFullYear()}-${pad(dateObj.getMonth() + 1)}-${pad(dateObj.getDate())}T${pad(dateObj.getHours())}:${pad(dateObj.getMinutes())}`;
  }

  const SIDEBAR_WIDTH_DEFAULT = 224;
  const SIDEBAR_WIDTH_MIN = 224;
  const SIDEBAR_WIDTH_MAX = 420;

  function clampSidebarWidth(px) {
    const n = Number(px);
    if (!Number.isFinite(n)) return SIDEBAR_WIDTH_DEFAULT;
    const vwMax = Math.max(SIDEBAR_WIDTH_MIN, Math.floor((window.innerWidth || 1280) * 0.42));
    const upper = Math.min(SIDEBAR_WIDTH_MAX, vwMax);
    return Math.round(Math.max(SIDEBAR_WIDTH_MIN, Math.min(upper, n)));
  }

  let lastHydratedIconPack = "";
  function hydratePrismIcons(packId, force) {
    if (!window.StormPrismIcons || typeof window.StormPrismIcons.render !== "function") return;
    const pk = normalizeIconPackId(packId);
    if (!force && lastHydratedIconPack === pk) return;
    lastHydratedIconPack = pk;
    document.querySelectorAll("[data-prism-ico]").forEach((slot) => {
      const key = slot.getAttribute("data-prism-ico") || "home";
      const sz = parseInt(slot.getAttribute("data-prism-size"), 10) || 20;
      slot.innerHTML = window.StormPrismIcons.render(key, sz, pk);
    });
    if (typeof stormSyncAllSelects === "function") stormSyncAllSelects();
  }

  function renderFreshLabelIconHtml(lblIconSvg) {
    if (!lblIconSvg) return "";
    const iconKey = lblIconSvg.getAttribute("data-storm-icon");
    if (iconKey && window.StormPrismIcons && typeof window.StormPrismIcons.render === "function") {
      const pack = lblIconSvg.getAttribute("data-storm-pack") || lastHydratedIconPack || "prism_crystal_3d";
      return window.StormPrismIcons.render(iconKey, 16, pack);
    }
    return lblIconSvg.outerHTML;
  }

  function applyThemeAndSettings(settings) {
    if (!settings) return;
    const normTheme = normalizeThemeId(settings.theme || "midnight");
    const themeCode = THEME_CODES[normTheme] || "t03";
    const classes = [themeCssClass(normTheme)];
    if (settings.compact_mode) classes.push("compact-mode");
    if (settings.sidebar_collapsed) classes.push("sidebar-collapsed");
    if (settings.reduced_motion) classes.push("reduced-motion");
    if (!isWindowVisible || document.hidden) classes.push("app-hidden");
    document.body.className = classes.join(" ");
    document.body.setAttribute("data-theme", themeCode);
    document.body.setAttribute("data-reduced-motion", settings.reduced_motion ? "1" : "0");

    const navStruct = settings.nav_structure || "s1";
    const iconPack = normalizeIconPackId(settings.icon_pack);
    const layoutView = settings.layout_view || "flagship";
    document.body.setAttribute("data-struct", navStruct);
    document.body.setAttribute("data-icon-pack", iconPack);
    document.body.setAttribute("data-layout-view", layoutView);
    document.body.setAttribute("data-icon-only", settings.icon_only_nav ? "1" : "0");
    hydratePrismIcons(iconPack, false);

    const sbWidth = settings.sidebar_width ? clampSidebarWidth(settings.sidebar_width) : SIDEBAR_WIDTH_DEFAULT;
    document.documentElement.style.setProperty("--sidebar-width", `${sbWidth}px`);

    const langCode = effectiveLang();
    const lp = STORM_LANGS.find((x) => x.code === langCode) || { code: langCode, rtl: false };
    document.documentElement.lang = lp.code;
    document.documentElement.dir = lp.rtl ? "rtl" : "ltr";

    const accent = settings.accent || "#8B5CF6";
    document.documentElement.style.setProperty("--accent", accent);
    document.documentElement.style.setProperty("--accent-rgb", hexToRgbTuple(accent));
    const btnGrad = accentButtonGradient(accent);
    document.documentElement.style.setProperty("--accent-fg", btnGrad.fg);
    document.documentElement.style.setProperty("--s-btn-top", btnGrad.top);
    document.documentElement.style.setProperty("--s-btn-bot", btnGrad.bot);

    const fontId = normalizeFontId(settings.font);
    const fontEntry = FONTS.find((f) => f.id === fontId) || FONTS[0];
    document.documentElement.style.setProperty("--font-family", fontEntry.family);

    const scale = settings.scale === "auto" ? 1 : (parseInt(settings.scale, 10) || 100) / 100;
    document.documentElement.style.setProperty("--ui-scale", String(scale));
    document.documentElement.style.setProperty("--storm-ui-scale", String(scale));

    const card = document.getElementById("settingsModalCard");
    if (card) {
      const vw = window.innerWidth / scale;
      const vh = window.innerHeight / scale;
      const minW = Math.min(540, Math.max(320, vw - 24));
      const minH = Math.min(420, Math.max(320, vh - 24));
      const maxW = Math.max(minW, vw - 32);
      const maxH = Math.max(minH, vh - 32);
      const w = Math.round(Math.max(minW, Math.min(maxW, Number(settings.settings_modal_w) || 920)));
      const h = Math.round(Math.max(minH, Math.min(maxH, Number(settings.settings_modal_h) || 748)));
      card.style.width = `${w}px`;
      card.style.height = `${h}px`;
    }

    const cmpBtn = document.getElementById("btnCompact");
    if (cmpBtn) {
      const isCompact = !!settings.compact_mode;
      cmpBtn.classList.toggle("active", isCompact);
      syncCompactButtonIcon(isCompact);
    }
    const sbBtn = document.getElementById("btnToggleSidebar");
    const sbCollapsedVisual = isSidebarVisuallyCollapsed(settings);
    if (sbBtn) {
      sbBtn.classList.toggle("active", sbCollapsedVisual);
      sbBtn.setAttribute("aria-expanded", String(!sbCollapsedVisual));
    }
    requestAnimationFrame(syncWinMaxSnapRect);
  }

  /* Custom Centered Select Dropdown (Laws #50, #55, #57 - STORM READER parity) */
  function stormCloseSelectMenu() {
    const existing = document.getElementById("stormSelectPortal");
    if (existing) existing.remove();
    document.querySelectorAll(".storm-select-trigger.open").forEach((el) => el.classList.remove("open"));
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove("select-portal");
    }
  }

  function stormOpenSelectMenu(selectEl, triggerEl) {
    stormCloseSelectMenu();
    if (triggerEl) triggerEl.classList.add("open");
    const portal = document.createElement("div");
    portal.id = "stormSelectPortal";
    portal.className = "ss-portal";
    const menu = document.createElement("div");
    menu.className = "ss-menu";

    const row = selectEl.closest(".form-row");
    const lblEl = row ? row.querySelector(".form-label") : null;
    const lblIconSvg = lblEl ? lblEl.querySelector("svg") : null;
    const headTitle = (lblEl && lblEl.textContent.trim()) || selectEl.getAttribute("aria-label") || "";

    if (headTitle) {
      const head = document.createElement("div");
      head.className = "ss-head";
      const icoHtml = renderFreshLabelIconHtml(lblIconSvg);
      head.innerHTML = `<span class="ss-head-title">${icoHtml}<span>${escapeHtml(headTitle)}</span></span>`;
      menu.appendChild(head);
    }

    const list = document.createElement("div");
    list.className = "ss-list";

    const isLangSelect = selectEl.id === "setLang";
    Array.from(selectEl.options).forEach((opt) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "ss-item" + (opt.value === selectEl.value ? " active" : "");
      const flagHtml = isLangSelect && window.StormLanguageFlags
        ? window.StormLanguageFlags.renderLanguageFlag(opt.value, 20, 14) + " "
        : "";
      btn.innerHTML = `<span class="ss-mark"></span>${flagHtml}<span class="ss-label">${escapeHtml(opt.textContent)}</span>`;
      btn.addEventListener("click", () => {
        selectEl.value = opt.value;
        selectEl.dispatchEvent(new Event("change", { bubbles: true }));
        stormSyncSelectTrigger(selectEl);
        stormCloseSelectMenu();
      });
      list.appendChild(btn);
    });
    menu.appendChild(list);

    let downOnBackdrop = false;
    portal.addEventListener("pointerdown", (e) => { downOnBackdrop = e.target === portal; });
    portal.addEventListener("click", (e) => {
      if (e.target === portal && downOnBackdrop) stormCloseSelectMenu();
    });
    portal.appendChild(menu);
    document.body.appendChild(portal);
    if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
      window.StormModalStack.push("select-portal", () => { stormCloseSelectMenu(); return true; });
    }
  }

  function stormSyncSelectTrigger(selectEl) {
    if (!selectEl) return;
    selectEl.classList.add("storm-select-native");
    let trig = selectEl.nextElementSibling;
    if (!trig || !trig.classList.contains("storm-select-trigger")) {
      trig = document.createElement("button");
      trig.type = "button";
      trig.className = "storm-select-trigger";
      trig.addEventListener("click", () => stormOpenSelectMenu(selectEl, trig));
      selectEl.insertAdjacentElement("afterend", trig);
    }
    const selOpt = selectEl.options[selectEl.selectedIndex];
    const lbl = selOpt ? selOpt.textContent : "";
    const row = selectEl.closest(".form-row");
    const lblEl = row ? row.querySelector(".form-label") : null;
    const lblIconSvg = lblEl ? lblEl.querySelector("svg") : null;
    const flagHtml = selectEl.id === "setLang" && window.StormLanguageFlags
      ? window.StormLanguageFlags.renderLanguageFlag(selectEl.value || "auto", 20, 14)
      : "";
    const icoHtml = flagHtml || renderFreshLabelIconHtml(lblIconSvg);
    trig.innerHTML = `<span class="ss-trig-left">${icoHtml}<span class="ss-trig-label">${escapeHtml(lbl)}</span></span><svg class="ss-chev" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>`;
  }

  function stormSyncAllSelects() {
    document.querySelectorAll("select.storm-select").forEach(stormSyncSelectTrigger);
  }

  function populateLanguageSelect() {
    const sel = document.getElementById("setLang");
    if (!sel) return;
    const autoBase = tr("lang_auto_os");
    const osCode = detectOsLangFromState();
    const osPack = STORM_LANGS.find((lp) => lp.code === osCode);
    const autoLabel = osPack ? `${autoBase} - ${osPack.endonym}` : autoBase;
    const opts = [`<option value="auto">${escapeHtml(autoLabel)}</option>`].concat(
      STORM_LANGS.map((lp) => `<option value="${escapeHtml(lp.code)}">${escapeHtml(lp.endonym)}</option>`)
    );
    sel.innerHTML = opts.join("");
  }

  let lastMaxBtnRectFp = "";

  function syncCompactButtonIcon(isCompact) {
    const btn = document.getElementById("btnCompact");
    const slot = document.getElementById("compactIconSlot");
    const tipKey = isCompact ? "tip_compact_exit" : "tip_compact";
    const tip = tr(tipKey);
    if (btn) {
      btn.title = tip;
      btn.setAttribute("aria-label", tip);
      btn.setAttribute("aria-pressed", isCompact ? "true" : "false");
    }
    if (slot) {
      const iconKey = isCompact ? "compact_out" : "compact_in";
      slot.setAttribute("data-prism-ico", iconKey);
      if (window.StormPrismIcons && typeof window.StormPrismIcons.render === "function") {
        const curPack = normalizeIconPackId((appState && appState.settings && appState.settings.icon_pack) || lastHydratedIconPack || "prism_crystal_3d");
        const sz = parseInt(slot.getAttribute("data-prism-size"), 10) || 20;
        slot.innerHTML = window.StormPrismIcons.render(iconKey, sz, curPack);
      }
    }
  }

  function hasAnyOpenModal() {
    const ctxEl = document.getElementById("stormCtxMenu");
    if (ctxEl && !ctxEl.hidden) return true;
    return ALL_MODAL_IDS.concat(["oauthModal", "globalDropOverlay"]).some((id) => {
      const el = document.getElementById(id);
      return el && !el.classList.contains("hidden");
    });
  }

  function syncWinMaxSnapRect(force) {
    const btn = document.getElementById("btnWinMax");
    if (!btn) return;
    const modalOpen = hasAnyOpenModal();
    document.body.setAttribute("data-modal-open", modalOpen ? "1" : "0");
    const tb = document.getElementById("titlebar");
    const tbRect = tb ? tb.getBoundingClientRect() : null;
    const ratio = tbRect && tbRect.width > 0 ? (window.innerWidth / tbRect.width) : 1;
    const effZoom = Math.abs(ratio - 1) > 0.015 ? ratio : 1;
    const dpr = window.devicePixelRatio || 1;
    const k = effZoom * dpr;
    const r = btn.getBoundingClientRect();
    const visible = !modalOpen && r.width > 4 && r.height > 4 && getComputedStyle(btn).visibility !== "hidden";
    const payload = {
      visible,
      x: Math.round(r.left * k),
      y: Math.round(r.top * k),
      w: Math.round(r.width * k),
      h: Math.round(r.height * k)
    };
    const fp = `${payload.visible ? 1 : 0}|${payload.x},${payload.y},${payload.w},${payload.h}`;
    if (!force && fp === lastMaxBtnRectFp) return;
    lastMaxBtnRectFp = fp;
    sendIpc("set_max_btn_rect", payload);
  }

  window.__stormSnapMaxState = (state) => {
    const btn = document.getElementById("btnWinMax");
    if (!btn) return;
    btn.classList.toggle("snap-hover", state === "hover" || state === "active");
    btn.classList.toggle("snap-active", state === "active");
  };

  function syncWindowMaxIcon() {
    const btn = document.getElementById("btnWinMax");
    const svg = document.getElementById("winMaxSvg");
    const tip = tr(isWindowMaximized ? "tip_restore" : "tip_max");
    if (btn) {
      btn.title = tip;
      btn.setAttribute("aria-label", tip);
    }
    if (svg) {
      svg.innerHTML = isWindowMaximized
        ? '<rect x="3" y="5" width="7.5" height="7.5" rx="1.4"/><path d="M5.5 5V3.6A1.1 1.1 0 0 1 6.6 2.5h5.8a1.1 1.1 0 0 1 1.1 1.1v5.8a1.1 1.1 0 0 1-1.1 1.1H10.5"/>'
        : '<rect x="3.5" y="3.5" width="9" height="9" rx="1.6"/>';
    }
    requestAnimationFrame(syncWinMaxSnapRect);
  }

  function syncOpenUpdateModalLanguage() {
    if (!activeUpdateInfo) return;
    const updModal = document.getElementById("updateModal");
    if (updModal && !updModal.classList.contains("hidden")) {
      const lang = effectiveLang();
      const localized = window.stormSelectLocalizedNotes
        ? window.stormSelectLocalizedNotes(activeUpdateInfo.notes, lang)
        : (activeUpdateInfo.notes || "");
      const box = document.getElementById("updNotesBox");
      if (box) box.innerHTML = renderReleaseMd(localized || activeUpdateInfo.title || "") || "-";
      applyUpdateUiState();
    }
  }

  function translateStaticUi(force) {
    const curLang = effectiveLang();
    if (!force && lastRenderedLang === curLang) return;
    lastRenderedLang = curLang;
    const brandSub = document.getElementById("brandSubtitle");
    if (brandSub) brandSub.textContent = tr("subtitle");
    const btnCmd = document.getElementById("btnCmdPalette");
    if (btnCmd) btnCmd.title = tr("cmd_palette_tip");
    document.getElementById("btnRefreshAll").title = tr("tip_refresh");
    document.getElementById("btnSettings").title = tr("tip_settings");
    document.getElementById("btnWinMin").title = tr("tip_min");
    document.getElementById("btnWinMin").setAttribute("aria-label", tr("tip_min"));
    document.getElementById("btnWinClose").title = tr("tip_close");
    document.getElementById("btnWinClose").setAttribute("aria-label", tr("tip_close"));
    const sbToggle = document.getElementById("btnToggleSidebar");
    if (sbToggle) {
      sbToggle.title = tr("tip_sidebar");
      sbToggle.setAttribute("aria-label", tr("tip_sidebar"));
    }
    const sbResizer = document.getElementById("sidebarResizer");
    if (sbResizer) {
      sbResizer.title = tr("resize_sidebar_tip");
      sbResizer.setAttribute("aria-label", tr("resize_sidebar_tip"));
    }
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = tr(key);
    });
    document.querySelectorAll("[data-i18n-title]").forEach((el) => {
      const key = el.getAttribute("data-i18n-title");
      if (key) {
        const val = tr(key);
        el.title = val;
        if (el.hasAttribute("aria-label")) el.setAttribute("aria-label", val);
      }
    });
    // Sync dynamic compact-exit and maximize/restore tooltips strictly AFTER static [data-i18n-title] loop
    syncCompactButtonIcon(Boolean(appState && appState.settings && appState.settings.compact_mode));
    syncWindowMaxIcon();
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const key = el.getAttribute("data-i18n-placeholder");
      if (key) el.setAttribute("placeholder", tr(key));
    });
    const navTipMap = { home: "nav_home", accounts: "nav_accounts", whenreset: "nav_whenreset", guide: "nav_guide" };
    document.querySelectorAll(".nav-pill[data-tab]").forEach((btn) => {
      const k = navTipMap[btn.getAttribute("data-tab")];
      if (k) {
        const label = tr(k);
        btn.setAttribute("data-tip", label);
        btn.title = label;
      }
    });
    populateLanguageSelect();
    if (appState && appState.settings) {
      const sel = document.getElementById("setLang");
      if (sel) sel.value = appState.settings.language || "auto";
    }
    stormSyncAllSelects();
    syncOpenUpdateModalLanguage();
  }

  function accountWindowSortMetrics(acc, kind) {
    const snap = acc.last_snapshot;
    const w = snap ? (kind === "five_hour" ? snap.five_hour : snap.weekly) : null;
    const other = snap ? (kind === "five_hour" ? snap.weekly : snap.five_hour) : null;
    const rem = w ? w.remaining_fraction : 1.0;
    const otherRem = other ? other.remaining_fraction : 1.0;
    const blocked = !!(w && w.blocked_by_weekly);
    let resetTs = Number.POSITIVE_INFINITY;
    if (w && w.reset_time && !blocked && (!w.not_started || w.is_override)) {
      const parsed = Date.parse(w.reset_time);
      if (Number.isFinite(parsed)) resetTs = parsed;
    } else if (blocked && snap && snap.weekly && snap.weekly.reset_time) {
      const parsed = Date.parse(snap.weekly.reset_time);
      if (Number.isFinite(parsed)) resetTs = parsed;
    }
    return { rem, otherRem, blocked, resetTs };
  }

  function getSortedAccounts() {
    const accounts = (appState && appState.accounts) || [];
    const mode = (appState && appState.settings && appState.settings.account_sort) || "default";
    if (mode === "default" || accounts.length < 2) {
      return accounts;
    }
    const is5h = mode.startsWith("five_hour");
    const is7d = mode.startsWith("weekly");
    if (!is5h && !is7d) return accounts;
    const kind = is5h ? "five_hour" : "weekly";
    const desc = !mode.endsWith("_asc");

    return accounts
      .map((acc, idx) => ({ acc, idx, m: accountWindowSortMetrics(acc, kind) }))
      .sort((a, b) => {
        const diff = desc ? b.m.rem - a.m.rem : a.m.rem - b.m.rem;
        if (Math.abs(diff) > 0.0005) return diff;
        if (a.m.blocked !== b.m.blocked) return a.m.blocked ? 1 : -1;
        if (a.m.resetTs !== b.m.resetTs) return a.m.resetTs - b.m.resetTs;
        const otherDiff = desc ? b.m.otherRem - a.m.otherRem : a.m.otherRem - b.m.otherRem;
        if (Math.abs(otherDiff) > 0.0005) return otherDiff;
        return a.idx - b.idx;
      })
      .map((x) => x.acc);
  }

  function renderSortControls() {
    const mode = (appState && appState.settings && appState.settings.account_sort) || "default";
    const arrow5h = mode === "five_hour_desc" ? " ↓" : mode === "five_hour_asc" ? " ↑" : "";
    const arrow7d = mode === "weekly_desc" ? " ↓" : mode === "weekly_asc" ? " ↑" : "";

    document.querySelectorAll("[data-sort-mode]").forEach((btn) => {
      const target = btn.getAttribute("data-sort-mode");
      if (target === "default") {
        btn.classList.toggle("active", mode === "default");
        btn.textContent = tr("sort_default");
        btn.title = tr("sort_default_tip");
      } else if (target === "five_hour") {
        btn.classList.toggle("active", mode.startsWith("five_hour"));
        btn.textContent = `${tr("five_hour_short")}${arrow5h}`;
        btn.title = tr("sort_5h_tip");
      } else if (target === "weekly") {
        btn.classList.toggle("active", mode.startsWith("weekly"));
        btn.textContent = `${tr("weekly_short")}${arrow7d}`;
        btn.title = tr("sort_7d_tip");
      }
    });
  }

  function cycleAccountSort(target) {
    if (!appState) return;
    const cur = (appState.settings && appState.settings.account_sort) || "default";
    let next = "default";
    if (target === "five_hour") {
      next = cur === "five_hour_desc" ? "five_hour_asc" : "five_hour_desc";
    } else if (target === "weekly") {
      next = cur === "weekly_desc" ? "weekly_asc" : "weekly_desc";
    }
    updateLiveSettings({ account_sort: next });
    renderSortControls();
    renderSidebarAccounts();
    renderQuickStrip();
    renderAccountsTab();
  }

  function renderSidebarAccounts() {
    const container = document.getElementById("sidebarAccounts");
    const compactBar = document.getElementById("compactAccountBar");
    const accounts = getSortedAccounts();
    document.querySelectorAll('[data-accounts-count-badge="1"]').forEach((b) => {
      b.textContent = String(accounts.length);
    });
    renderSortControls();

    if (!container) return;
    if (accounts.length === 0) {
      container.innerHTML = `<div class="card-sub" style="padding: 8px 6px;">${escapeHtml(tr("no_timer"))}</div>`;
      if (compactBar) compactBar.innerHTML = "";
      return;
    }

    container.innerHTML = accounts
      .map((acc) => {
        const active = acc.id === appState.active_account_id;
        const snap = acc.last_snapshot;
        const w5 = snap ? snap.five_hour : null;
        const ww = snap ? snap.weekly : null;
        const f5 = w5 ? w5.remaining_fraction : 1.0;
        const fw = ww ? ww.remaining_fraction : 1.0;
        const p5 = Math.round(f5 * 100);
        const pw = Math.round(fw * 100);
        const c5 = quotaColor(f5, w5 && w5.is_exhausted);
        const cw = quotaColor(fw, ww && ww.is_exhausted);
        const t5 = w5 && w5.reset_time && !w5.blocked_by_weekly && (!w5.not_started || w5.is_override) ? w5.reset_time : null;
        const tw = ww && ww.reset_time && (!ww.not_started || ww.is_override) ? ww.reset_time : null;
        const initial = escapeHtml((acc.effective_label || acc.email || "G").charAt(0).toUpperCase());
        const safeAv = safeAvatarUrl(acc.avatar_url);
        const avatarHtml = safeAv
          ? `<img src="${escapeHtml(safeAv)}" alt=""/>`
          : initial;
        const expBadge = acc.days_until_expiry != null
          ? `<span class="exp-badge ${expiryBadgeClass(acc.days_until_expiry)}">${escapeHtml(formatExpiryShort(acc.days_until_expiry))}</span>`
          : "";
        const pwRemindBadge = acc.days_until_password_remind != null && acc.days_until_password_remind <= 7
          ? `<span class="exp-badge ${expiryBadgeClass(acc.days_until_password_remind)}" title="${escapeHtml(tr("vault_pw_remind_label"))}: ${escapeHtml(formatLocalizedDate(acc.password_remind_at) || "")}">${escapeHtml(formatPwRemindShort(acc.days_until_password_remind))}</span>`
          : "";
        const badgesHtml = expBadge || pwRemindBadge
          ? `<div class="acc-tile-badges">${expBadge}${pwRemindBadge}</div>`
          : "";

        const tileTipText = acc.comment ? `${acc.effective_label} - ${acc.comment}` : acc.effective_label;
        const tileTip = ` title="${escapeHtml(tileTipText)}"`;
        return `
          <div class="acc-tile ${active ? "active" : ""}" data-select-acc="${escapeHtml(acc.id)}"${tileTip}>
            <div class="acc-tile-top">
              <div class="acc-avatar">${avatarHtml}</div>
              <div class="acc-tile-meta">
                <div class="acc-tile-name">${escapeHtml(acc.effective_label)}</div>
                <div class="acc-tile-tier">${escapeHtml(acc.tier || "Antigravity")}</div>
              </div>
              ${badgesHtml}
            </div>
            <div class="acc-tile-bars">
              <div class="mini-bar-wrap">
                <div class="mini-bar-label"><span>${escapeHtml(tr("five_hour_short"))}</span><span>${p5}%</span></div>
                <div class="mini-track"><div class="mini-fill" style="width:${p5}%;background:${c5};"></div></div>
              </div>
              <div class="mini-bar-wrap">
                <div class="mini-bar-label"><span>${escapeHtml(tr("weekly_short"))}</span><span>${pw}%</span></div>
                <div class="mini-track"><div class="mini-fill" style="width:${pw}%;background:${cw};"></div></div>
              </div>
            </div>
            <div class="acc-tile-timers">
              <span data-countdown-iso="${escapeHtml(t5 || "")}">${t5 ? escapeHtml(formatCountdown(t5)) : "--:--"}</span>
              <span style="text-align:right;" data-countdown-iso="${escapeHtml(tw || "")}">${tw ? escapeHtml(formatCountdown(tw)) : "--:--"}</span>
            </div>
          </div>`;
      })
      .join("");

    compactBar.innerHTML = accounts
      .map((acc) => {
        const active = acc.id === appState.active_account_id;
        return `<button class="compact-pill ${active ? "active" : ""}" data-select-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(acc.effective_label)}</button>`;
      })
      .join("");
  }

  function renderGlobalAlert() {
    const wr = appState.whenreset;
    const banner = document.getElementById("globalAlertBanner");
    const navDots = document.querySelectorAll('[data-wr-nav-dot="1"]');
    if (!wr) {
      if (banner) banner.classList.add("hidden");
      navDots.forEach((d) => d.classList.add("hidden"));
      return;
    }

    const showBanner = Boolean(wr.is_new_unseen);
    navDots.forEach((d) => d.classList.toggle("hidden", !showBanner));
    if (banner) banner.classList.toggle("hidden", !showBanner);

    if (showBanner) {
      const latest = (wr.events && wr.events[0]) || null;
      document.getElementById("globalAlertTitle").textContent = tr("wr_global_alert");
      const whenTxt = wr.last_reset_at ? formatLocalReset(wr.last_reset_at) : "";
      const snippet = latest && latest.description ? latest.description.split("\n")[0] : "";
      document.getElementById("globalAlertDesc").textContent = `${whenTxt}${snippet ? " - " + snippet : ""}`;
    }
  }

  function pluralDaysUnit(days) {
    const n = Math.abs(Math.trunc(Number(days) || 0));
    const lang = effectiveLang();
    if (lang === "ru" || lang === "uk" || lang === "be") {
      const m10 = n % 10;
      const m100 = n % 100;
      if (m10 === 1 && m100 !== 11) return tr("days_left_one");
      if (m10 >= 2 && m10 <= 4 && !(m100 >= 12 && m100 <= 14)) return tr("days_left_few");
      return tr("days_left_many");
    }
    if (lang === "ar") {
      if (n === 1) return tr("days_left_one");
      if (n === 2) return tr("days_left_few");
      return tr("days_left_many");
    }
    if (n === 1) return tr("days_left_one");
    return tr("days_left_many");
  }

  function formatDaysCount(days) {
    const n = Math.abs(Math.trunc(Number(days) || 0));
    if (effectiveLang() === "ar" && n === 2) return tr("days_left_few");
    return `${n} ${pluralDaysUnit(n)}`;
  }

  function formatExpiryShort(days) {
    if (days == null) return "";
    if (days < 0) {
      return `${tr("expired_ago")} (${formatDaysCount(Math.abs(days))})`;
    }
    if (days === 0) return tr("expires_today");
    return formatDaysCount(days);
  }

  function formatPwRemindShort(days) {
    if (days == null) return "";
    if (days < 0) {
      return `${tr("pw_remind_overdue")} (${formatDaysCount(Math.abs(days))})`;
    }
    if (days === 0) return tr("pw_remind_today");
    return formatDaysCount(days);
  }

  function expiryBadgeClass(days) {
    if (days == null) return "";
    if (days <= 0) return "crit";
    if (days <= 7) return "warn";
    return "";
  }

  function totpRemainingMs() {
    const rem = 30000 - (Date.now() % 30000);
    return rem <= 0 ? 30000 : rem;
  }

  function totpSecsRemaining() {
    return Math.max(1, Math.ceil(totpRemainingMs() / 1000));
  }

  function applyTotpBarFill(bar, pct, barColor) {
    if (!bar) return;
    const scaleVal = Math.max(0, Math.min(1, pct / 100));
    const prevPct = typeof bar._lastPct === "number" ? bar._lastPct : pct;
    bar._lastPct = pct;
    if (bar.style.width !== "100%") bar.style.width = "100%";
    if (pct - prevPct > 50) {
      bar.style.transition = "none";
      bar.style.transform = `scaleX(${scaleVal.toFixed(4)})`;
      bar.style.backgroundColor = barColor;
      void bar.offsetWidth;
      requestAnimationFrame(() => {
        bar.style.transition = "";
      });
      return;
    }
    bar.style.transform = `scaleX(${scaleVal.toFixed(4)})`;
    bar.style.backgroundColor = barColor;
  }

  function renderHeroVaultPanel(acc) {
    if (!acc) return "";
    const loginTxt = acc.vault_login || acc.email || "";
    const peekEntry = peekPasswords[acc.id];
    const pwDisplay = peekEntry
      ? peekEntry.value
      : acc.has_password
      ? tr("vault_saved_mask")
      : tr("vault_not_set");
    const remMs = totpRemainingMs();
    const secs = Math.max(1, Math.ceil(remMs / 1000));
    const pct = Math.max(0, Math.min(100, (remMs / 30000) * 100));
    const barColor = secs <= 5 ? "#f43f5e" : secs <= 10 ? "#f59e0b" : "#10b981";
    const timerCls = secs <= 5 ? "crit" : secs <= 10 ? "warn" : "";

    const totpHtml = acc.has_totp_secret && acc.totp_code
      ? `
        <div class="totp-box" data-totp-acc="${escapeHtml(acc.id)}" data-totp-end="${acc.totp_window_end_unix || 0}">
          <div class="totp-top">
            <button class="totp-code-btn" data-copy-totp="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("vault_totp_short"))}">${escapeHtml(acc.totp_code)}</button>
            <div class="vault-btns">
              <span class="totp-timer-badge ${timerCls}" data-totp-secs>${secs}${escapeHtml(tr("secs_short"))}</span>
              <button class="vault-mini-btn" data-copy-totp-key="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("tip_copy_totp_key"))}" aria-label="${escapeHtml(tr("tip_copy_totp_key"))}">
                <svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="7.5" cy="15.5" r="5" fill="var(--ico-amber)" fill-opacity="0.24" stroke="var(--ico-amber)"/><path d="M11.2 11.8 20.5 2.5m-3.5 3.5 3 3m-5.5-1 2.5 2.5" stroke="var(--ico-orange)"/></svg>
              </button>
            </div>
          </div>
          <div class="totp-bar-track"><div class="totp-bar-fill" data-totp-bar style="width:${pct.toFixed(2)}%;background:${barColor};"></div></div>
        </div>`
      : `
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_totp_short"))}</span>
          <span class="vault-val" style="color:var(--muted);">${escapeHtml(tr("vault_not_set"))}</span>
          <button class="vault-edit-btn" data-vault-acc="${escapeHtml(acc.id)}" type="button">+</button>
        </div>`;

    const expDate = acc.expires_at ? formatLocalizedDate(acc.expires_at) : tr("vault_not_set");
    const expBadge = acc.days_until_expiry != null
      ? `<span class="exp-badge ${expiryBadgeClass(acc.days_until_expiry)}">${escapeHtml(formatExpiryShort(acc.days_until_expiry))}</span>`
      : "";

    const pwRemindRow = acc.password_remind_at
      ? `
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_pw_remind_short"))}</span>
          <span class="vault-val tabular">${escapeHtml(formatLocalizedDate(acc.password_remind_at))}</span>
          <span class="exp-badge ${expiryBadgeClass(acc.days_until_password_remind)}">${escapeHtml(formatPwRemindShort(acc.days_until_password_remind))}</span>
        </div>`
      : "";

    const se = appState.soonest_expiry;
    const soonestHtml = se
      ? `
        <div class="soonest-exp-pill ${se.days_remaining <= 0 ? "urgent" : se.days_remaining <= 7 ? "soon" : ""}" data-select-acc="${escapeHtml(se.account_id)}">
          <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(tr("soonest_expiry_label"))}: <strong>${escapeHtml(se.account_label)}</strong></span>
          <span class="exp-badge ${expiryBadgeClass(se.days_remaining)}">${escapeHtml(formatExpiryShort(se.days_remaining))}</span>
        </div>`
      : "";

    const spr = appState.soonest_password_remind;
    const soonestPwHtml = spr
      ? `
        <div class="soonest-exp-pill ${spr.days_remaining <= 0 ? "urgent" : spr.days_remaining <= 7 ? "soon" : ""}" data-select-acc="${escapeHtml(spr.account_id)}">
          <span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${escapeHtml(tr("soonest_pw_remind_label"))}: <strong>${escapeHtml(spr.account_label)}</strong></span>
          <span class="exp-badge ${expiryBadgeClass(spr.days_remaining)}">${escapeHtml(formatPwRemindShort(spr.days_remaining))}</span>
        </div>`
      : "";

    return `
      <div class="hero-vault">
        <div class="vault-head">
          <div class="vault-head-top">
            <span class="vault-title">${escapeHtml(tr("vault_panel_title"))} - ${escapeHtml(acc.effective_label)}</span>
            <span class="vault-tier-pill">${escapeHtml(acc.tier || "Antigravity")}</span>
          </div>
          <div class="vault-head-actions hero-vault-actions">
            <button class="vault-edit-btn" data-refresh-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("refresh_btn"))}</button>
            <button class="vault-edit-btn" data-timers-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("configure_timers"))}</button>
            <button class="vault-edit-btn" data-vault-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("vault_edit_btn"))}</button>
          </div>
        </div>
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_login_label"))}</span>
          <span class="vault-val mono" title="${escapeHtml(loginTxt)}">${escapeHtml(loginTxt)}</span>
          <div class="vault-btns">
            <button class="vault-mini-btn" data-copy-login="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("tip_copy"))}" aria-label="${escapeHtml(tr("tip_copy"))}">
              <svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" stroke="var(--ico-indigo)"/></svg>
            </button>
          </div>
        </div>
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_recovery_email_label"))}</span>
          <span class="vault-val mono" style="${acc.recovery_email ? "" : "color:var(--muted);"}" title="${escapeHtml(acc.recovery_email || "")}">${escapeHtml(acc.recovery_email || tr("vault_not_set"))}</span>
          <div class="vault-btns">
            ${
              acc.recovery_email
                ? `<button class="vault-mini-btn" data-copy-recovery="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("tip_copy"))}" aria-label="${escapeHtml(tr("tip_copy"))}">
                     <svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" stroke="var(--ico-indigo)"/></svg>
                   </button>`
                : ""
            }
          </div>
        </div>
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_password_label"))}</span>
          <span class="vault-val mono" data-vault-pw-val="${escapeHtml(acc.id)}" style="${acc.has_password ? "" : "color:var(--muted);"}">${escapeHtml(pwDisplay)}</span>
          <div class="vault-btns">
            ${
              acc.has_password
                ? `<button class="vault-mini-btn" data-peek-pw="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("tip_show_secret"))}" aria-label="${escapeHtml(tr("tip_show_secret"))}">
                     <svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" fill="var(--ico-sky)" fill-opacity="0.18" stroke="var(--ico-sky)"/><circle cx="12" cy="12" r="3" fill="var(--ico-violet)" fill-opacity="0.34" stroke="var(--ico-violet)"/></svg>
                   </button>
                   <button class="vault-mini-btn" data-copy-pw="${escapeHtml(acc.id)}" type="button" title="${escapeHtml(tr("tip_copy"))}" aria-label="${escapeHtml(tr("tip_copy"))}">
                     <svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" stroke="var(--ico-indigo)"/></svg>
                   </button>`
                : ""
            }
          </div>
        </div>
        ${pwRemindRow}
        ${totpHtml}
        <div class="vault-row">
          <span class="vault-lbl">${escapeHtml(tr("vault_expiry_label"))}</span>
          <span class="vault-val tabular" style="${acc.expires_at ? "" : "color:var(--muted);"}">${escapeHtml(expDate)}</span>
          ${expBadge}
        </div>
        ${
          acc.comment
            ? `<div class="vault-comment-box">
                 <span class="vault-comment-lbl">${escapeHtml(tr("vault_comment_label"))}</span>
                 <span class="vault-comment-text">${escapeHtml(acc.comment)}</span>
               </div>`
            : ""
        }
        ${soonestHtml}
        ${soonestPwHtml}
      </div>`;
  }

  function renderHero() {
    const card = document.getElementById("heroCard");
    const accounts = appState.accounts || [];
    const nr = appState.nearest_reset;
    const activeAcc = accounts.find((a) => a.id === appState.active_account_id) || accounts[0] || null;

    if (accounts.length === 0) {
      card.innerHTML = `
        <div class="onboarding-hero">
          <div class="onboarding-copy">
            <h2>${escapeHtml(tr("onboarding_title"))}</h2>
            <p>${escapeHtml(tr("onboarding_desc"))}</p>
            <div class="onboarding-actions">
              <button class="btn-3d btn-primary" id="btnHeroGoogle" type="button">${escapeHtml(tr("add_google_account"))}</button>
              <button class="btn-3d btn-ghost" id="btnHeroManual" type="button">${escapeHtml(tr("add_manual_timer"))}</button>
            </div>
          </div>
          <div class="hero-ring-wrap">
            <svg class="hero-ring-svg chart-svg" data-ico-exempt="1" viewBox="0 0 180 180">
              <circle class="ring-track" cx="90" cy="90" r="74" stroke-width="12"/>
              <circle class="ring-progress" cx="90" cy="90" r="74" stroke-width="12" stroke="var(--accent)"
                stroke-dasharray="465" stroke-dashoffset="0"/>
            </svg>
            <div class="hero-ring-center">
              <div class="hero-ring-pct">100%</div>
              <div class="hero-ring-lbl">STORM</div>
            </div>
          </div>
        </div>`;
      return;
    }

    const vaultHtml = renderHeroVaultPanel(activeAcc);

    if (!nr) {
      card.innerHTML = `
        <div class="hero-layout">
          <div class="hero-left">
            <div class="hero-eyebrow"><span class="pulse-dot"></span>${escapeHtml(tr("nearest_reset_eyebrow"))}</div>
            <div class="hero-timer">${escapeHtml(tr("status_ready"))}</div>
            <div class="hero-meta-row">
              <span class="pill-tag pill-emerald">${escapeHtml(activeAcc.effective_label)}</span>
              <span class="pill-tag">${escapeHtml(activeAcc.tier)}</span>
              <button class="btn-3d btn-ghost btn-sm" data-timers-acc="${escapeHtml(activeAcc.id)}" type="button">${escapeHtml(tr("configure_timers"))}</button>
            </div>
            <div class="hero-subline">${escapeHtml(tr("no_timer"))}</div>
          </div>
          ${vaultHtml}
          <div class="hero-ring-wrap">
            <svg class="hero-ring-svg chart-svg" data-ico-exempt="1" viewBox="0 0 180 180">
              <circle class="ring-track" cx="90" cy="90" r="74" stroke-width="12"/>
              <circle class="ring-progress" cx="90" cy="90" r="74" stroke-width="12" stroke="#10b981"
                stroke-dasharray="465" stroke-dashoffset="0"/>
            </svg>
            <div class="hero-ring-center">
              <div class="hero-ring-pct">100%</div>
              <div class="hero-ring-lbl">${escapeHtml(tr("remaining_label"))}</div>
            </div>
          </div>
        </div>`;
      return;
    }

    const pct = Math.round(nr.remaining_fraction * 100);
    const col = quotaColor(nr.remaining_fraction, nr.is_exhausted);
    const circ = 2 * Math.PI * 74;
    const offset = circ * (1 - nr.remaining_fraction);
    const kindLabel =
      nr.window_kind === "five_hour" ? tr("five_hour_title") : tr("weekly_title");
    const statusPill = nr.is_override
      ? `<span class="pill-tag">${escapeHtml(tr("manual_override_badge"))}</span>`
      : nr.is_exhausted
      ? `<span class="pill-tag pill-rose">${escapeHtml(tr("status_exhausted"))}</span>`
      : nr.not_started
      ? `<span class="pill-tag pill-emerald">${escapeHtml(tr("status_not_started"))}</span>`
      : `<span class="pill-tag pill-emerald">${escapeHtml(tr("status_active"))}</span>`;

    card.innerHTML = `
      <div class="hero-layout">
        <div class="hero-left">
          <div class="hero-eyebrow"><span class="pulse-dot"></span>${escapeHtml(tr("nearest_reset_eyebrow"))}</div>
          <div class="hero-timer" data-countdown-iso="${escapeHtml(nr.reset_time)}">${escapeHtml(formatCountdown(nr.reset_time))}</div>
          <div class="hero-meta-row">
            <span class="pill-tag">${escapeHtml(nr.account_label)}</span>
            <span class="pill-tag">${escapeHtml(kindLabel)}</span>
            ${statusPill}
          </div>
          <div class="hero-subline">${escapeHtml(tr("reset_at_label"))}: <strong class="tabular">${escapeHtml(formatLocalReset(nr.reset_time))}</strong> (${escapeHtml(nr.email)})</div>
          <div class="hero-bar-wrap">
            <div class="progress-track-lg">
              <div class="progress-fill-lg" style="width:${pct}%;background:linear-gradient(90deg, var(--accent), ${col});"></div>
            </div>
          </div>
        </div>
        ${vaultHtml}
        <div class="hero-ring-wrap">
          <svg class="hero-ring-svg chart-svg" data-ico-exempt="1" viewBox="0 0 180 180">
            <circle class="ring-track" cx="90" cy="90" r="74" stroke-width="12"/>
            <circle class="ring-progress" cx="90" cy="90" r="74" stroke-width="12" stroke="${col}"
              style="filter:drop-shadow(0 0 8px rgba(var(--accent-rgb), 0.55));"
              stroke-dasharray="${circ.toFixed(1)}" stroke-dashoffset="${offset.toFixed(1)}"/>
          </svg>
          <div class="hero-ring-center">
            <div class="hero-ring-pct">${pct}%</div>
            <div class="hero-ring-lbl">${escapeHtml(tr("remaining_label"))}</div>
          </div>
        </div>
      </div>`;
  }

  function renderQuickStrip() {
    const strip = document.getElementById("quickStrip");
    if (!strip || !appState) return;
    const accounts = getSortedAccounts();
    const navStruct = (appState.settings && appState.settings.nav_structure) || "s1";
    const sidebarHidden = navStruct === "s2" || navStruct === "s3" || navStruct === "s5" || window.innerWidth <= 720;
    if (accounts.length < 2 || appState.settings.compact_mode || !sidebarHidden) {
      strip.classList.add("hidden");
      return;
    }
    strip.classList.remove("hidden");
    strip.innerHTML = accounts
      .map((acc) => {
        const active = acc.id === appState.active_account_id;
        const snap = acc.last_snapshot;
        const w5 = snap ? snap.five_hour : null;
        const ww = snap ? snap.weekly : null;
        const p5 = w5 ? Math.round(w5.remaining_fraction * 100) : 100;
        const pw = ww ? Math.round(ww.remaining_fraction * 100) : 100;
        const t5 = w5 && w5.reset_time && !w5.blocked_by_weekly && (!w5.not_started || w5.is_override) ? w5.reset_time : null;
        const tw = ww && ww.reset_time && (!ww.not_started || ww.is_override) ? ww.reset_time : null;
        return `
          <div class="quick-acc-card ${active ? "active" : ""}" data-select-acc="${escapeHtml(acc.id)}">
            <div class="quick-acc-head">
              <div class="quick-acc-name">${escapeHtml(acc.effective_label)}</div>
              <span class="pill-tag" style="height:22px;font-size:10.5px;">${escapeHtml(acc.tier)}</span>
            </div>
            <div class="quick-acc-stats">
              <span>${escapeHtml(tr("five_hour_short"))}: <strong>${p5}%</strong></span>
              <span data-countdown-iso="${escapeHtml(t5 || "")}">${t5 ? escapeHtml(formatCountdown(t5)) : "--:--"}</span>
            </div>
            <div class="quick-acc-stats">
              <span>${escapeHtml(tr("weekly_short"))}: <strong>${pw}%</strong></span>
              <span data-countdown-iso="${escapeHtml(tw || "")}">${tw ? escapeHtml(formatCountdown(tw)) : "--:--"}</span>
            </div>
          </div>`;
      })
      .join("");
  }

  function renderGaugeCard(title, win, isWeekly, weeklyWin) {
    const rem = win ? win.remaining_fraction : 1.0;
    const pct = Math.round(rem * 100);
    const usedPct = Math.round((1 - rem) * 100);
    const exhausted = win ? win.is_exhausted : false;
    const blocked = !!(win && win.blocked_by_weekly);
    const capped = !!(win && win.capped_by_weekly);
    const notStarted = win ? (win.not_started && !win.is_override) : true;
    const col = quotaColor(rem, exhausted);
    const circ = 2 * Math.PI * 46;
    const offset = circ * (1 - rem);
    const resetIso = win && !blocked && (!notStarted || win.is_override) ? win.reset_time : null;

    let resetLine = `${escapeHtml(tr("reset_at_label"))}: ${escapeHtml(formatLocalReset(resetIso))}`;
    if (blocked) {
      const wIso = weeklyWin && weeklyWin.reset_time ? weeklyWin.reset_time : null;
      resetLine = `${escapeHtml(tr("blocked_weekly_wait"))}${wIso ? `: ${escapeHtml(formatLocalReset(wIso))}` : ""}`;
    } else if (capped && weeklyWin) {
      const wPct = Math.round(weeklyWin.remaining_fraction * 100);
      resetLine += `<div class="gauge-reset-at" style="margin-top:3px;">${escapeHtml(tr("capped_by_weekly"))}: ${wPct}% ${escapeHtml(tr("weekly_word"))} = ${pct}%</div>`;
    }

    let badge = `<span class="pill-tag pill-emerald">${escapeHtml(tr("status_active"))}</span>`;
    if (blocked) {
      badge = `<span class="pill-tag pill-rose">${escapeHtml(tr("status_exhausted"))}</span>`;
    } else if (win && win.is_override) {
      badge = `<span class="pill-tag">${escapeHtml(tr("manual_override_badge"))}</span>`;
    } else if (exhausted) {
      badge = `<span class="pill-tag pill-rose">${escapeHtml(tr("status_exhausted"))}</span>`;
    } else if (!win || notStarted) {
      badge = `<span class="pill-tag">${escapeHtml(tr("status_not_started"))}</span>`;
    }

    let paceHtml = "";
    if (isWeekly && resetIso) {
      const remMs = Math.max(0, Date.parse(resetIso) - Date.now());
      const weekMs = 7 * 86400 * 1000;
      const elapsedPct = Math.min(100, Math.max(0, Math.round(((weekMs - remMs) / weekMs) * 100)));
      paceHtml = `
        <div class="pace-box" data-pace-reset-iso="${escapeHtml(resetIso)}">
          <div class="pace-labels">
            <span>${escapeHtml(tr("used_label"))}: <strong>${usedPct}%</strong></span>
            <span>${escapeHtml(tr("week_elapsed_label"))}: <strong data-pace-elapsed-pct>${elapsedPct}%</strong></span>
          </div>
          <div class="pace-track" title="${escapeHtml(tr("pace_label"))}">
            <div class="pace-fill" style="width:${usedPct}%;background:${col};"></div>
            <div class="pace-marker" data-pace-marker style="left:${elapsedPct}%;"></div>
          </div>
        </div>`;
    }

    return `
      <div class="card gauge-card">
        <div class="card-head" style="margin-bottom:0;">
          <h3 class="card-title">${escapeHtml(title)}</h3>
          ${badge}
        </div>
        <div class="gauge-body">
          <div class="gauge-ring-box">
            <svg class="chart-svg" data-ico-exempt="1" viewBox="0 0 112 112">
              <circle class="ring-track" cx="56" cy="56" r="46" stroke-width="10"/>
              <circle class="ring-progress" cx="56" cy="56" r="46" stroke-width="10" stroke="${col}"
                stroke-dasharray="${circ.toFixed(1)}" stroke-dashoffset="${offset.toFixed(1)}"/>
            </svg>
            <div class="gauge-ring-text">
              <div class="gauge-pct">${pct}%</div>
              <div class="gauge-sub">${escapeHtml(tr("remaining_label"))}</div>
            </div>
          </div>
          <div class="gauge-info">
            <div class="gauge-timer" data-countdown-iso="${escapeHtml(resetIso || "")}">${resetIso ? escapeHtml(formatCountdown(resetIso)) : "--:--:--"}</div>
            <div class="gauge-reset-at">${resetLine}</div>
          </div>
        </div>
        ${paceHtml}
      </div>`;
  }

  function renderActiveAccountDetails() {
    const dual = document.getElementById("dualGrid");
    const claudeStrip = document.getElementById("claudeStrip");
    const modelsCard = document.getElementById("modelsCard");
    const modelsGrid = document.getElementById("modelsGrid");
    const modelsCountPill = document.getElementById("modelsCountPill");
    const modelsSub = document.getElementById("modelsSub");

    const accounts = appState.accounts || [];
    const acc = accounts.find((a) => a.id === appState.active_account_id) || accounts[0];

    if (!acc) {
      if (dual) dual.innerHTML = "";
      if (claudeStrip) claudeStrip.classList.add("hidden");
      if (modelsCard) modelsCard.classList.add("hidden");
      return;
    }

    const snap = acc.last_snapshot;
    dual.innerHTML =
      renderGaugeCard(tr("five_hour_title"), snap ? snap.five_hour : null, false, snap ? snap.weekly : null) +
      renderGaugeCard(tr("weekly_title"), snap ? snap.weekly : null, true, null);

    const c5 = snap ? snap.claude_five_hour : null;
    const cw = snap ? snap.claude_weekly : null;
    if ((c5 || cw) && !appState.settings.compact_mode) {
      claudeStrip.classList.remove("hidden");
      const buildClaudeCard = (label, win) => {
        if (!win) return "";
        const pct = Math.round(win.remaining_fraction * 100);
        const col = quotaColor(win.remaining_fraction, win.is_exhausted);
        const rt = win.reset_time && !win.not_started && !win.blocked_by_weekly ? win.reset_time : null;
        return `
          <div class="card claude-mini-card">
            <div>
              <div class="card-title" style="font-size:13px;">${escapeHtml(tr("claude_pool_title"))} - ${escapeHtml(label)}</div>
              <div class="card-sub">${rt ? escapeHtml(formatLocalReset(rt)) : escapeHtml(tr("status_not_started"))}</div>
            </div>
            <div style="text-align:right;">
              <div class="model-pct" style="color:${col};font-size:15px;">${pct}%</div>
              <div class="card-sub tabular" data-countdown-iso="${escapeHtml(rt || "")}">${rt ? escapeHtml(formatCountdown(rt)) : "--:--"}</div>
            </div>
          </div>`;
      };
      claudeStrip.innerHTML =
        buildClaudeCard(tr("five_hour_short"), c5) +
        buildClaudeCard(tr("weekly_short"), cw);
    } else {
      claudeStrip.classList.add("hidden");
    }

    const models = (snap && snap.models) || [];
    if (models.length === 0 || appState.settings.compact_mode) {
      modelsCard.classList.add("hidden");
      return;
    }

    modelsCard.classList.remove("hidden");
    modelsSub.textContent = `${acc.effective_label} (${acc.email})`;
    const word = formatModelsCountWord(models.length);
    modelsCountPill.textContent = `${models.length} ${word}`;

    modelsGrid.innerHTML = models
      .map((m) => {
        const pct = Math.round(m.remaining_fraction * 100);
        const col = quotaColor(m.remaining_fraction, m.is_exhausted);
        const winLbl = m.window_kind === "weekly" ? tr("weekly_title") : tr("five_hour_title");
        const timerHtml = m.not_started || !m.reset_time
          ? `<span>${escapeHtml(tr("status_not_started"))}</span>`
          : `<span data-countdown-iso="${escapeHtml(m.reset_time)}">${escapeHtml(formatCountdown(m.reset_time))}</span>`;
        return `
          <div class="model-item">
            <div class="model-top">
              <span class="model-name" title="${escapeHtml(m.model_id)}">${escapeHtml(m.display_name)}</span>
              <span class="model-group-tag">${escapeHtml(m.group)}</span>
              <span class="model-pct" style="color:${col};">${pct}%</span>
            </div>
            <div class="mini-track"><div class="mini-fill" style="width:${pct}%;background:${col};"></div></div>
            <div class="model-foot">
              <span>${escapeHtml(winLbl)}</span>
              ${timerHtml}
            </div>
          </div>`;
      })
      .join("");
  }

  function renderWhenResetCards() {
    const wr = appState.whenreset;
    const compactCard = document.getElementById("wrCompactCard");
    const fullView = document.getElementById("whenResetFullView");

    if (!wr) {
      const loadingHtml = `<div class="card-sub">whenreset.dev...</div>`;
      compactCard.innerHTML = `<div class="card-head"><h2 class="card-title">${escapeHtml(tr("wr_title"))}</h2></div>${loadingHtml}`;
      fullView.innerHTML = `<div class="card">${loadingHtml}</div>`;
      return;
    }

    const statsHtml = `
      <div class="wr-stats-row">
        <div class="wr-stat-box">
          <div class="wr-stat-val">${escapeHtml(formatElapsedDays(wr.elapsed_days))}</div>
          <div class="wr-stat-lbl">${escapeHtml(tr("wr_since_last"))}</div>
        </div>
        <div class="wr-stat-box">
          <div class="wr-stat-val">${wr.resets_last_30_days || 0}</div>
          <div class="wr-stat-lbl">${escapeHtml(tr("wr_30d"))}</div>
        </div>
        <div class="wr-stat-box">
          <div class="wr-stat-val">${wr.median_gap_hours ? `${Math.round(wr.median_gap_hours)} ${tr("hours_short")}` : "--"}</div>
          <div class="wr-stat-lbl">${escapeHtml(tr("wr_median"))}</div>
        </div>
        <div class="wr-stat-box">
          <div class="wr-stat-val">${wr.estimated_next_at ? escapeHtml(formatLocalReset(wr.estimated_next_at)) : "--"}</div>
          <div class="wr-stat-lbl">${escapeHtml(tr("wr_est_next"))}</div>
        </div>
      </div>`;

    const latest = (wr.events && wr.events[0]) || null;
    const elapsedTxt = formatElapsedDays(wr.elapsed_days);
    const lastResetTxt = wr.last_reset_at ? formatLocalReset(wr.last_reset_at) : "--";
    compactCard.innerHTML = `
      <div class="wr-mini-strip">
        <div class="wr-mini-left">
          <span class="pill-tag">${escapeHtml(tr("wr_title"))}</span>
          <span class="card-sub tabular"><strong>${escapeHtml(lastResetTxt)}</strong> (${escapeHtml(tr("wr_since_last"))}: ${escapeHtml(elapsedTxt)})</span>
          ${latest && latest.author ? `<span class="card-sub">- ${escapeHtml(latest.author)}</span>` : ""}
        </div>
        <div class="hero-vault-actions">
          <button class="btn-3d btn-ghost btn-sm" data-tab="whenreset" type="button">${escapeHtml(tr("wr_open_details"))}</button>
          <button class="btn-3d btn-ghost btn-sm" data-open-url="${escapeHtml(whenResetUrl())}" type="button">whenreset.dev</button>
        </div>
      </div>`;

    const eventsHtml = (wr.events || [])
      .map(
        (ev) => `
        <div class="wr-event-item">
          <div class="wr-event-top">
            <span class="wr-event-author">${escapeHtml(ev.title || ev.author)}</span>
            <span class="wr-event-date">${escapeHtml(formatLocalReset(ev.published_at))}</span>
          </div>
          <div class="wr-event-desc">${escapeHtml(ev.description)}</div>
          <button class="wr-link-btn" data-open-url="${escapeHtml(ev.url || whenResetUrl())}" type="button">${escapeHtml(ev.url || "whenreset.dev")}</button>
        </div>`
      )
      .join("");

    fullView.innerHTML = `
      <div class="card">
        ${statsHtml}
        <div class="wr-events-list">${eventsHtml || `<div class="card-sub">${escapeHtml(wr.last_error || "")}</div>`}</div>
      </div>`;
  }

  function recVisualMeta(rec) {
    if (!rec) {
      return { pillClass: "pill-amber", badgeKey: "best_account_badge", btnClass: "btn-amber", urgencyClass: "urgency-soon" };
    }
    const reason = rec.reason || "soonest_reset_active";
    const urgency = rec.urgency || "normal";
    if (reason === "start_weekly_reset" || reason === "start_five_hour_reset") {
      return { pillClass: "pill-sky", badgeKey: "rec_badge_start", btnClass: "btn-primary", urgencyClass: "urgency-start" };
    }
    if (urgency === "critical") {
      return { pillClass: "pill-rose", badgeKey: "best_account_badge", btnClass: "btn-danger", urgencyClass: "urgency-critical" };
    }
    if (urgency === "soon") {
      return { pillClass: "pill-amber", badgeKey: "best_account_badge", btnClass: "btn-amber", urgencyClass: "urgency-soon" };
    }
    return { pillClass: "pill-emerald", badgeKey: "best_account_badge", btnClass: "btn-emerald", urgencyClass: "urgency-normal" };
  }

  function formatRecReasonParts(rec) {
    if (!rec) {
      const txt = tr("rec_reason_use_soonest");
      return { text: txt, html: escapeHtml(txt) };
    }
    const reason = rec.reason || "soonest_reset_active";
    const renderWithCountdown = (key) => {
      if (!rec.reset_at) {
        const fb = tr("rec_reason_use_soonest");
        return { text: fb, html: escapeHtml(fb) };
      }
      const cdText = formatCountdown(rec.reset_at);
      const token = "__STORM_REC_CD__";
      const templ = tr(key, { time: token });
      const text = templ.split(token).join(cdText);
      const cdSpan = `<span class="tabular" data-countdown-iso="${escapeHtml(rec.reset_at)}">${escapeHtml(cdText)}</span>`;
      const html = escapeHtml(templ).split(token).join(cdSpan);
      return { text, html };
    };

    if (reason === "expiring_critical" || reason === "expiring_soon") {
      const days = typeof rec.days_until_expiry === "number" ? rec.days_until_expiry : 0;
      const txt = days <= 0
        ? tr("rec_reason_expiring_today")
        : tr("rec_reason_expiring_days", { days: formatDaysCount(days) });
      return { text: txt, html: escapeHtml(txt) };
    }
    if (reason === "weekly_reset_soon") return renderWithCountdown("rec_reason_weekly_reset");
    if (reason === "start_weekly_reset") {
      const txt = tr("rec_reason_start_weekly");
      return { text: txt, html: escapeHtml(txt) };
    }
    if (reason === "five_hour_reset_soon") return renderWithCountdown("rec_reason_five_hour_reset");
    if (reason === "start_five_hour_reset") {
      const txt = tr("rec_reason_start_five_hour");
      return { text: txt, html: escapeHtml(txt) };
    }
    if (reason === "soonest_reset_active" && rec.reset_at) {
      return renderWithCountdown("rec_reason_soonest_reset");
    }
    const txt = tr("rec_reason_use_soonest");
    return { text: txt, html: escapeHtml(txt) };
  }

  function renderBestAccountBar() {
    const bar = document.getElementById("bestAccountBar");
    const accBtn = document.getElementById("btnSelectBestAccounts");
    const best = appState && appState.best_account;
    const accCount = (appState && appState.accounts ? appState.accounts.length : 0);
    const isActive = Boolean(best && best.account_id === appState.active_account_id);
    const actionableReasons = new Set([
      "expiring_critical",
      "weekly_reset_soon",
      "start_weekly_reset",
      "expiring_soon",
      "five_hour_reset_soon",
      "start_five_hour_reset"
    ]);
    const isActionable = Boolean(best && actionableReasons.has(best.reason || ""));
    const showAccBtn = Boolean(best && accCount >= 2 && !isActive);
    const showBar = Boolean(best && accCount >= 2 && (!isActive || isActionable));

    if (accBtn) {
      accBtn.classList.toggle("hidden", !showAccBtn);
      if (showAccBtn) {
        accBtn.title = `${best.account_label} - ${formatRecReasonParts(best).text}`;
      }
    }
    if (!bar) return;
    if ((appState.settings && appState.settings.compact_mode) || !showBar) {
      bar.classList.add("hidden");
      return;
    }

    const meta = recVisualMeta(best);
    const reasonParts = formatRecReasonParts(best);
    const fp = `${effectiveLang()}|${best.account_id}:${isActive ? 1 : 0}:${best.reason || ""}:${best.urgency || ""}:${best.days_until_expiry ?? ""}:${best.reset_at || ""}:${best.five_hour_pct}:${best.weekly_pct}`;
    bar.classList.remove("urgency-critical", "urgency-soon", "urgency-start", "urgency-normal");
    bar.classList.add(meta.urgencyClass);
    if (renderFingerprints.bestBar === fp) {
      bar.classList.remove("hidden");
      return;
    }
    renderFingerprints.bestBar = fp;
    bar.classList.remove("hidden");
    const rightHtml = isActive
      ? `<span class="pill-tag pill-emerald">${escapeHtml(tr("active_badge"))}</span>`
      : `<button class="btn-3d ${meta.btnClass} btn-sm" id="btnBestSwitchHome" type="button">${escapeHtml(tr("best_account_switch"))}</button>`;
    bar.innerHTML = `
      <div class="best-acc-left">
        <span class="pill-tag ${meta.pillClass}">${escapeHtml(tr(meta.badgeKey))}</span>
        <strong>${escapeHtml(best.account_label)}</strong>
        <span class="best-acc-reason">${reasonParts.html}</span>
        <span class="card-sub tabular">${escapeHtml(tr("five_hour_short"))}: ${best.five_hour_pct}% - ${escapeHtml(tr("weekly_short"))}: ${best.weekly_pct}%</span>
      </div>
      <div class="best-acc-actions">
        ${rightHtml}
      </div>`;
  }

  function renderEcosystemHub() {
    const grid = document.getElementById("ecosystemAppsGrid");
    const feedLine = document.getElementById("ecoFeedPathLine");
    if (feedLine && staticBoot && staticBoot.status_feed_path) {
      feedLine.innerHTML = `${escapeHtml(tr("eco_feed_label"))}: <code>${escapeHtml(staticBoot.status_feed_path)}</code>`;
    }
    if (!grid) return;
    const apps = ((appState && appState.ecosystem_apps) || []).filter(
      (a) => String((a && a.slug) || "").toUpperCase() !== "ANTIGRAVITY" && String((a && a.category) || "").toLowerCase() !== "ide"
    );
    const activeEcoPack = normalizeIconPackId(appState && appState.settings && appState.settings.icon_pack);
    const fp = `${effectiveLang()}|${activeEcoPack}|${JSON.stringify(apps)}`;
    if (renderFingerprints.eco === fp && grid.childElementCount > 0) return;
    renderFingerprints.eco = fp;

    if (apps.length === 0) {
      grid.innerHTML = `<div class="card-sub">${escapeHtml(tr("eco_no_apps"))}</div>`;
      return;
    }

    function ecoAppIconSvg(app) {
      if (window.StormPrismIcons && typeof window.StormPrismIcons.render === "function") {
        const key = window.StormPrismIcons.getProgramIconKey((app && app.name) || (app && app.slug) || "");
        return `<span class="eco-app-icon-svg">${window.StormPrismIcons.render(key, 28, activeEcoPack)}</span>`;
      }
      const slug = String((app && app.slug) || (app && app.name) || "").toUpperCase();
      if (slug.includes("CONNECT")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><path d="M3.6 9h16.8M3.6 15h16.8" stroke="var(--ico-cyan)"/><path d="M12 3a13.5 13.5 0 0 1 0 18M12 3a13.5 13.5 0 0 0 0 18" stroke="var(--ico-emerald)"/></svg>`;
      }
      if (slug.includes("ARCHIV")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 8v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8" fill="var(--ico-amber)" fill-opacity="0.22" stroke="var(--ico-amber)"/><rect x="2" y="3" width="20" height="5" rx="1.5" fill="var(--ico-orange)" fill-opacity="0.30" stroke="var(--ico-orange)"/><path d="M10 12h4" stroke="var(--ico-rose)"/></svg>`;
      }
      if (slug.includes("TORRENT")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="M12 7v8" stroke="var(--ico-cyan)"/><polyline points="8.5 12 12 15.5 15.5 12" stroke="var(--ico-sky)"/><line x1="8" y1="18" x2="16" y2="18" stroke="var(--ico-teal)"/></svg>`;
      }
      if (slug.includes("READER")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 5.5A2.5 2.5 0 0 1 4.5 3H12v17H4.5A2.5 2.5 0 0 0 2 22V5.5z" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><path d="M22 5.5A2.5 2.5 0 0 0 19.5 3H12v17h7.5a2.5 2.5 0 0 1 2.5 2V5.5z" fill="var(--ico-pink)" fill-opacity="0.24" stroke="var(--ico-pink)"/></svg>`;
      }
      if (slug.includes("OPTIMIZ")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a9 9 0 1 0 9 9" fill="var(--ico-teal)" fill-opacity="0.20" stroke="var(--ico-teal)"/><path d="M12 12l5-5" stroke="var(--ico-amber)" stroke-width="2.2"/><circle cx="12" cy="12" r="2" fill="var(--ico-orange)" stroke="var(--ico-orange)"/></svg>`;
      }
      if (slug.includes("AGGREGAT")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="8" height="8" rx="2" fill="var(--ico-indigo)" fill-opacity="0.26" stroke="var(--ico-indigo)"/><rect x="13" y="3" width="8" height="8" rx="2" fill="var(--ico-cyan)" fill-opacity="0.26" stroke="var(--ico-cyan)"/><rect x="3" y="13" width="8" height="8" rx="2" fill="var(--ico-emerald)" fill-opacity="0.26" stroke="var(--ico-emerald)"/><rect x="13" y="13" width="8" height="8" rx="2" fill="var(--ico-amber)" fill-opacity="0.26" stroke="var(--ico-amber)"/></svg>`;
      }
      if (slug.includes("ANDROID")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="2.5" width="12" height="19" rx="2.5" fill="var(--ico-emerald)" fill-opacity="0.20" stroke="var(--ico-emerald)"/><line x1="9" y1="6" x2="15" y2="6" stroke="var(--ico-lime)"/><circle cx="12" cy="18" r="1.1" fill="var(--ico-cyan)" stroke="var(--ico-cyan)"/></svg>`;
      }
      if (slug.includes("DECRYPT") || slug.includes("DS_DEC")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2" fill="var(--ico-violet)" fill-opacity="0.24" stroke="var(--ico-violet)"/><path d="M8 11V7a4 4 0 0 1 7.6-1.7" stroke="var(--ico-cyan)"/><circle cx="12" cy="16" r="1.4" fill="var(--ico-amber)" stroke="var(--ico-amber)"/></svg>`;
      }
      if (slug.includes("KEYS")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="7.5" cy="15.5" r="5" fill="var(--ico-amber)" fill-opacity="0.26" stroke="var(--ico-amber)"/><path d="M11.2 11.8 20.5 2.5" stroke="var(--ico-orange)"/><path d="M16.5 6.5l3 3m-5-1 2.5 2.5" stroke="var(--ico-rose)"/></svg>`;
      }
      if (slug.includes("PS4") || slug.includes("PKG")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 21 7 21 17 12 22 3 17 3 7" fill="var(--ico-indigo)" fill-opacity="0.24" stroke="var(--ico-indigo)"/><polyline points="3 7 12 12 21 7" stroke="var(--ico-sky)"/><line x1="12" y1="12" x2="12" y2="22" stroke="var(--ico-cyan)"/></svg>`;
      }
      if (slug.includes("RECOVERY")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" fill="var(--ico-teal)" fill-opacity="0.24" stroke="var(--ico-teal)"/><path d="M9 12a3 3 0 1 0 3-3H9" stroke="var(--ico-emerald)"/><polyline points="11 7 9 9 11 11" stroke="var(--ico-amber)"/></svg>`;
      }
      if (slug.includes("RETROARCH")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 13l3-6h10l3 6-2 4H6l-2-4z" fill="var(--ico-pink)" fill-opacity="0.22" stroke="var(--ico-pink)"/><circle cx="9" cy="12" r="1.2" fill="var(--ico-cyan)" stroke="var(--ico-cyan)"/><circle cx="15" cy="12" r="1.2" fill="var(--ico-amber)" stroke="var(--ico-amber)"/><path d="M8 17l-2 3M16 17l2 3" stroke="var(--ico-violet)"/></svg>`;
      }
      if (slug.includes("SWITCH")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6a3 3 0 0 1 3-3h3v18H7a3 3 0 0 1-3-3V6z" fill="var(--ico-sky)" fill-opacity="0.28" stroke="var(--ico-sky)"/><path d="M20 6a3 3 0 0 0-3-3h-3v18h3a3 3 0 0 0 3-3V6z" fill="var(--ico-rose)" fill-opacity="0.28" stroke="var(--ico-rose)"/><circle cx="7" cy="9" r="1.1" fill="var(--ico-cyan)" stroke="none"/><circle cx="17" cy="15" r="1.1" fill="var(--ico-amber)" stroke="none"/></svg>`;
      }
      if (slug.includes("TRANSLATE")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 8 6 6" stroke="var(--ico-sky)"/><path d="m4 14 6-6 2-3" stroke="var(--ico-cyan)"/><path d="M2 5h12" stroke="var(--ico-teal)"/><path d="m22 22-5-10-5 10" stroke="var(--ico-violet)"/><path d="M14 18h6" stroke="var(--ico-pink)"/></svg>`;
      }
      if (slug.includes("NES") || slug.includes("SNES") || slug.includes("SEGA") || slug.includes("GENESIS") || slug.includes("N64")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="7" width="19" height="10" rx="3" fill="var(--ico-rose)" fill-opacity="0.22" stroke="var(--ico-rose)"/><path d="M7.5 10v4M5.5 12h4" stroke="var(--ico-sky)"/><circle cx="15.5" cy="11" r="1.1" fill="var(--ico-amber)" stroke="var(--ico-amber)"/><circle cx="18" cy="13" r="1.1" fill="var(--ico-emerald)" stroke="var(--ico-emerald)"/></svg>`;
      }
      if (slug.includes("3DS") || slug.includes("NDS") || slug.includes("GBA") || slug.includes("PSP") || slug.includes("GB")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="3" width="16" height="8" rx="1.8" fill="var(--ico-cyan)" fill-opacity="0.24" stroke="var(--ico-cyan)"/><rect x="4" y="13" width="16" height="8" rx="1.8" fill="var(--ico-indigo)" fill-opacity="0.24" stroke="var(--ico-indigo)"/><circle cx="16.5" cy="17" r="1" fill="var(--ico-pink)" stroke="var(--ico-pink)"/></svg>`;
      }
      if (slug.includes("DRIVER")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="5" width="14" height="14" rx="2" fill="var(--ico-teal)" fill-opacity="0.22" stroke="var(--ico-teal)"/><rect x="9" y="9" width="6" height="6" fill="var(--ico-amber)" fill-opacity="0.32" stroke="var(--ico-amber)"/><path d="M9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M2 15h3M19 9h3M19 15h3" stroke="var(--ico-sky)"/></svg>`;
      }
      if (slug.includes("WINDOS")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="13" rx="2" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><polyline points="7 9 10 11.5 7 14" stroke="var(--ico-lime)"/><line x1="12" y1="14" x2="16" y2="14" stroke="var(--ico-amber)"/><line x1="8" y1="20" x2="16" y2="20" stroke="var(--ico-indigo)"/></svg>`;
      }
      if (slug.includes("PRINT")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 6 3 18 3 18 9" stroke="var(--ico-sky)"/><rect x="3" y="9" width="18" height="8" rx="2" fill="var(--ico-indigo)" fill-opacity="0.22" stroke="var(--ico-indigo)"/><rect x="7" y="14" width="10" height="7" rx="1" fill="var(--ico-emerald)" fill-opacity="0.24" stroke="var(--ico-emerald)"/></svg>`;
      }
      if (slug.includes("PS1") || slug.includes("PS2") || slug.includes("PCE") || slug.includes("MAME")) {
        return `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><circle cx="12" cy="12" r="3" fill="var(--ico-amber)" fill-opacity="0.32" stroke="var(--ico-amber)"/><path d="M12 3v3M21 12h-3" stroke="var(--ico-cyan)"/></svg>`;
      }
      let hash = 0;
      for (let i = 0; i < slug.length; i++) hash = ((hash * 31) + slug.charCodeAt(i)) >>> 0;
      const fallbacks = [
        `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 22 9 18 21 6 21 2 9" fill="var(--ico-sky)" fill-opacity="0.24" stroke="var(--ico-sky)"/><circle cx="12" cy="12" r="3" fill="var(--ico-emerald)" fill-opacity="0.34" stroke="var(--ico-emerald)"/></svg>`,
        `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="4" fill="var(--ico-violet)" fill-opacity="0.22" stroke="var(--ico-violet)"/><polygon points="12 7 17 12 12 17 7 12" fill="var(--ico-pink)" fill-opacity="0.32" stroke="var(--ico-pink)"/></svg>`,
        `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9" fill="var(--ico-amber)" fill-opacity="0.22" stroke="var(--ico-amber)"/><path d="M8 12h8M12 8v8" stroke="var(--ico-orange)" stroke-width="2.2"/></svg>`,
        `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 3 21 19 3 19" fill="var(--ico-teal)" fill-opacity="0.22" stroke="var(--ico-teal)"/><circle cx="12" cy="14" r="2.2" fill="var(--ico-cyan)" stroke="var(--ico-cyan)"/></svg>`,
        `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="3" fill="var(--ico-indigo)" fill-opacity="0.22" stroke="var(--ico-indigo)"/><path d="M8 15l3-4 2.5 3L16 10" stroke="var(--ico-rose)" stroke-width="2.1"/></svg>`
      ];
      return fallbacks[hash % fallbacks.length];
    }

    grid.innerHTML = apps
      .map((app) => {
        const ico = ecoAppIconSvg(app);
        const statusTxt = app.running ? tr("eco_running") : (app.version || tr("eco_launch"));
        return `
          <button class="hv-icon-tile eco-app-tile" data-launch-eco="${escapeHtml(app.slug)}" type="button">
            ${ico}
            <span class="hv-icon-label-slot"><span class="hv-icon-label">${escapeHtml(app.name)}</span></span>
            <span class="eco-app-meta"><span class="eco-run-dot ${app.running ? "online" : ""}"></span><span>${escapeHtml(statusTxt)}</span></span>
          </button>`;
      })
      .join("");

    if (window.StormUniformIconGrid) {
      requestAnimationFrame(() => window.StormUniformIconGrid.sync(grid));
    }
  }

  function filterAccountsForTab(accounts) {
    const q = accountSearchQuery.trim().toLowerCase();
    return accounts.filter((acc) => {
      if (q) {
        const hay = `${acc.effective_label || ""} ${acc.email || ""} ${acc.tier || ""} ${acc.comment || ""} ${acc.recovery_email || ""}`.toLowerCase();
        if (!hay.includes(q)) return false;
      }
      const snap = acc.last_snapshot;
      const w5 = snap ? snap.five_hour : null;
      const ww = snap ? snap.weekly : null;
      if (accountFilterMode === "ready") {
        const f5 = w5 ? w5.remaining_fraction : 1;
        const fw = ww ? ww.remaining_fraction : 1;
        return !acc.last_error && f5 >= 0.8 && fw >= 0.2 && !(w5 && (w5.is_exhausted || w5.blocked_by_weekly)) && !(ww && ww.is_exhausted);
      }
      if (accountFilterMode === "resetting") {
        const active5 = Boolean(w5 && w5.reset_time && !w5.not_started && !w5.blocked_by_weekly);
        const activeW = Boolean(ww && ww.reset_time && !ww.not_started);
        return active5 || activeW;
      }
      if (accountFilterMode === "expiring") {
        return (acc.days_until_expiry != null && acc.days_until_expiry <= 14) ||
               (acc.days_until_password_remind != null && acc.days_until_password_remind <= 14);
      }
      if (accountFilterMode === "errors") {
        return Boolean(acc.last_error) || Boolean(w5 && w5.is_exhausted) || Boolean(ww && ww.is_exhausted);
      }
      return true;
    });
  }

  function renderAccountsTab() {
    const grid = document.getElementById("accountsGrid");
    const sorted = getSortedAccounts();
    const accounts = filterAccountsForTab(sorted);
    const bestRec = appState && appState.best_account ? appState.best_account : null;
    const bestId = bestRec ? bestRec.account_id : "";
    const bestMeta = recVisualMeta(bestRec);
    const bestReasonText = bestRec ? formatRecReasonParts(bestRec).text : "";

    document.querySelectorAll("[data-acc-filter]").forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-acc-filter") === accountFilterMode);
    });

    if (sorted.length === 0) {
      grid.innerHTML = `<div class="card"><p class="card-sub">${escapeHtml(tr("onboarding_desc"))}</p></div>`;
      return;
    }
    if (accounts.length === 0) {
      grid.innerHTML = `<div class="card"><p class="card-sub">${escapeHtml(tr("filter_empty"))}</p></div>`;
      return;
    }

    grid.innerHTML = accounts
      .map((acc) => {
        const active = acc.id === appState.active_account_id;
        const snap = acc.last_snapshot;
        const w5 = snap ? snap.five_hour : null;
        const ww = snap ? snap.weekly : null;
        const p5 = w5 ? Math.round(w5.remaining_fraction * 100) : 100;
        const pw = ww ? Math.round(ww.remaining_fraction * 100) : 100;
        const t5 = w5 && w5.reset_time && !w5.blocked_by_weekly && (!w5.not_started || w5.is_override) ? w5.reset_time : null;
        const tw = ww && ww.reset_time && (!ww.not_started || ww.is_override) ? ww.reset_time : null;
        const initial = escapeHtml((acc.effective_label || "G").charAt(0).toUpperCase());
        const safeAv = safeAvatarUrl(acc.avatar_url);
        const avatarHtml = safeAv
          ? `<img src="${escapeHtml(safeAv)}" alt=""/>`
          : initial;

        const metaRows = [];
        if (acc.recovery_email) {
          metaRows.push(
            `<div class="acc-meta-row"><span class="acc-meta-lbl hv-field-label">${escapeHtml(tr("vault_recovery_email_label"))}</span><span class="acc-meta-val" title="${escapeHtml(acc.recovery_email)}">${escapeHtml(acc.recovery_email)}</span></div>`
          );
        }
        if (acc.password_remind_at) {
          metaRows.push(
            `<div class="acc-meta-row"><span class="acc-meta-lbl hv-field-label">${escapeHtml(tr("vault_pw_remind_short"))}</span><span class="acc-meta-val"><span class="tabular">${escapeHtml(formatLocalizedDate(acc.password_remind_at))}</span><span class="exp-badge ${expiryBadgeClass(acc.days_until_password_remind)}">${escapeHtml(formatPwRemindShort(acc.days_until_password_remind))}</span></span></div>`
          );
        }
        if (acc.expires_at) {
          metaRows.push(
            `<div class="acc-meta-row"><span class="acc-meta-lbl hv-field-label">${escapeHtml(tr("vault_expiry_label"))}</span><span class="acc-meta-val"><span class="tabular">${escapeHtml(formatLocalizedDate(acc.expires_at))}</span><span class="exp-badge ${expiryBadgeClass(acc.days_until_expiry)}">${escapeHtml(formatExpiryShort(acc.days_until_expiry))}</span></span></div>`
          );
        }
        const metaBlockHtml = metaRows.length > 0 ? `<div class="acc-meta-list">${metaRows.join("")}</div>` : "";
        const selectOrActiveBtn = active
          ? `<button class="btn-3d btn-emerald btn-sm acc-active-slot-btn" type="button" disabled>${escapeHtml(tr("active_badge"))}</button>`
          : `<button class="btn-3d btn-primary btn-sm" data-select-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("switch_account"))}</button>`;

        return `
          <div class="card acc-full-card ${active ? "active" : ""}">
            <div class="acc-full-head hv-card-header">
              <div class="hv-card-identity">
                <div class="acc-avatar" style="width:42px;height:42px;font-size:15px;">${avatarHtml}</div>
                <div class="hv-card-id-text">
                  <div class="card-title" title="${escapeHtml(acc.effective_label)}">${escapeHtml(acc.effective_label)}</div>
                  <div class="card-sub" title="${escapeHtml(acc.email)}">${escapeHtml(acc.email)}</div>
                </div>
              </div>
              <div class="hv-card-badges">
                <span class="pill-tag">${escapeHtml(acc.tier || "Antigravity")}</span>
                ${active ? `<span class="pill-tag pill-emerald">${escapeHtml(tr("active_badge"))}</span>` : ""}
                ${bestId && acc.id === bestId ? `<span class="pill-tag ${bestMeta.pillClass}" title="${escapeHtml(bestReasonText)}">${escapeHtml(tr(bestMeta.badgeKey))}</span>` : ""}
              </div>
            </div>
            <div class="acc-quota-group">
              <div class="mini-bar-wrap">
                <div class="mini-bar-label">
                  <span class="hv-field-label">${escapeHtml(tr("five_hour_title"))} (${p5}%)</span>
                  <span class="tabular" data-countdown-iso="${escapeHtml(t5 || "")}">${t5 ? escapeHtml(formatCountdown(t5)) : "--:--:--"}</span>
                </div>
                <div class="mini-track" style="height:7px;"><div class="mini-fill" style="width:${p5}%;background:${quotaColor(p5 / 100, false)};"></div></div>
              </div>
              <div class="mini-bar-wrap">
                <div class="mini-bar-label">
                  <span class="hv-field-label">${escapeHtml(tr("weekly_title"))} (${pw}%)</span>
                  <span class="tabular" data-countdown-iso="${escapeHtml(tw || "")}">${tw ? escapeHtml(formatCountdown(tw)) : "--:--:--"}</span>
                </div>
                <div class="mini-track" style="height:7px;"><div class="mini-fill" style="width:${pw}%;background:${quotaColor(pw / 100, false)};"></div></div>
              </div>
            </div>
            ${metaBlockHtml}
            ${acc.comment ? `<div class="acc-comment-note" title="${escapeHtml(acc.comment)}">${escapeHtml(acc.comment)}</div>` : ""}
            ${acc.last_error ? `<div class="acc-error-note">${escapeHtml(acc.last_error)}</div>` : ""}
            <div class="acc-full-actions">
              ${selectOrActiveBtn}
              <button class="btn-3d btn-ghost btn-sm" data-vault-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("vault_edit_btn"))}</button>
              <button class="btn-3d btn-ghost btn-sm" data-timers-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("configure_timers"))}</button>
              <button class="btn-3d btn-ghost btn-sm" data-refresh-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("refresh_btn"))}</button>
              <button class="btn-3d btn-ghost btn-sm" data-rename-acc="${escapeHtml(acc.id)}" data-alias="${escapeHtml(acc.alias || "")}" type="button">${escapeHtml(tr("rename_btn"))}</button>
              <button class="btn-3d btn-danger btn-sm" data-delete-acc="${escapeHtml(acc.id)}" type="button">${escapeHtml(tr("delete_btn"))}</button>
            </div>
          </div>`;
      })
      .join("");
  }

  function switchSettingsTab(tab) {
    const valid = ["appearance", "system", "backup", "about"];
    activeSettingsTab = valid.includes(tab) ? tab : "appearance";
    document.querySelectorAll("[data-settings-tab]").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-settings-tab") === activeSettingsTab);
    });
    const map = {
      appearance: "spAppearance",
      system: "spSystem",
      backup: "spBackup",
      about: "spAbout"
    };
    Object.entries(map).forEach(([k, id]) => {
      const pane = document.getElementById(id);
      if (pane) pane.classList.toggle("active", k === activeSettingsTab);
    });
  }

  function renderSidebarStatusCard() {
    const el = document.getElementById("sidebarStatusCard");
    if (!el || !appState) return;
    const count = (appState.accounts || []).length;
    const nr = appState.nearest_reset;
    const nearestHtml = nr && nr.reset_time
      ? `<span class="sidebar-status-val tabular" data-countdown-iso="${escapeHtml(nr.reset_time)}">${escapeHtml(formatCountdown(nr.reset_time))}</span>`
      : `<span class="sidebar-status-val">--:--:--</span>`;
    const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
    el.innerHTML = `
      <div class="sidebar-status-row">
        <span class="sidebar-status-lbl">${escapeHtml(tr("nav_accounts"))}</span>
        <span class="sidebar-status-val tabular">${count}</span>
      </div>
      <div class="sidebar-status-row">
        <span class="sidebar-status-lbl">${escapeHtml(tr("sb_nearest_label"))}</span>
        ${nearestHtml}
      </div>
      <div class="sidebar-status-row">
        <span class="sidebar-status-lbl">${escapeHtml(tr("sb_mode_label"))}</span>
        <span class="sidebar-status-val">${escapeHtml(modeLabel)}</span>
      </div>`;
  }

  function renderStatusBar() {
    if (!appState) return;
    const accounts = appState.accounts || [];
    const sbBrand = document.getElementById("sbBrand");
    const sbDot = document.getElementById("sbDot");
    const sbState = document.getElementById("sbStateText");
    const sbSum = document.getElementById("sbSummary");
    const sbTel = document.getElementById("sbTelemetry");

    if (sbBrand) sbBrand.textContent = `STORM LIMITS ${(staticBoot && staticBoot.version) || appState.version || "2.0.0"}`;
    if (sbDot) sbDot.classList.toggle("syncing", !!appState.is_refreshing);
    if (sbState) sbState.textContent = tr(appState.is_refreshing ? "syncing_status" : "live_status");

    if (sbSum) {
      const nr = appState.nearest_reset;
      const accPart = `${tr("nav_accounts")}: ${accounts.length}`;
      if (nr && nr.reset_time) {
        const kind = nr.window_kind === "five_hour" ? tr("five_hour_short") : tr("weekly_short");
        sbSum.innerHTML = `${escapeHtml(accPart)} - ${escapeHtml(nr.account_label)} (${escapeHtml(kind)}): <strong class="tabular" data-countdown-iso="${escapeHtml(nr.reset_time)}">${escapeHtml(formatCountdown(nr.reset_time))}</strong>`;
      } else {
        sbSum.textContent = `${accPart} - ${tr("no_timer")}`;
      }
    }

    if (sbTel) {
      const ram = Number(appState.ram_mb || 0);
      const threads = Number(appState.thread_count || 0);
      const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
      const mainPart = ram > 0 ? `${escapeHtml(tr("ram_label"))}: <strong>${ram} ${escapeHtml(tr("mb_unit"))}</strong>` : "";
      const extras = [];
      if (threads > 0) extras.push(`${escapeHtml(tr("threads_label"))}: <strong>${threads}</strong>`);
      extras.push(`<strong>${escapeHtml(modeLabel)}</strong>`);
      sbTel.innerHTML = mainPart
        ? `${mainPart}<span class="sb-tel-extra"> <span class="sb-sep">|</span> ${extras.join(' <span class="sb-sep">|</span> ')}</span>`
        : extras.join(' <span class="sb-sep">|</span> ');
    }
  }

  function guideAdapter() {
    return {
      t: tr,
      esc: escapeHtml,
      switchTab: (tab) => switchTab(tab),
      openSettings: () => {
        activeSettingsTab = "appearance";
        renderSettingsModal();
        openModalById("settingsModal");
      }
    };
  }

  function renderTelemetryOnly(ramMb, threadCount) {
    const sbTel = document.getElementById("sbTelemetry");
    if (!sbTel || !appState) return;
    const ram = Number(ramMb != null ? ramMb : (appState.ram_mb || 0));
    const threads = Number(threadCount != null ? threadCount : (appState.thread_count || 0));
    const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
    const mainPart = ram > 0 ? `${escapeHtml(tr("ram_label"))}: <strong>${ram} ${escapeHtml(tr("mb_unit"))}</strong>` : "";
    const extras = [];
    if (threads > 0) extras.push(`${escapeHtml(tr("threads_label"))}: <strong>${threads}</strong>`);
    extras.push(`<strong>${escapeHtml(modeLabel)}</strong>`);
    sbTel.innerHTML = mainPart
      ? `${mainPart}<span class="sb-tel-extra"> <span class="sb-sep">|</span> ${extras.join(' <span class="sb-sep">|</span> ')}</span>`
      : extras.join(' <span class="sb-sep">|</span> ');
  }

  function renderGuideTab(force) {
    if (!window.STORM_GUIDE) return;
    const root = document.getElementById("guideViewRoot");
    if (root) window.STORM_GUIDE.render(root, guideAdapter(), !!force);
  }

  function renderAboutAndSystem() {
    if (!appState) return;
    const ver = String((staticBoot && staticBoot.version) || appState.version || "3.0.0").replace(/^[vV]+(?=\d)/, "");
    const av = document.getElementById("aboutVersion");
    if (av) av.textContent = ver;
    const tvb = document.getElementById("titleVersionBadge");
    if (tvb) { tvb.textContent = ver; tvb.setAttribute("data-app-version", ver); }
    const ai = document.getElementById("aboutIcon");
    if (ai && staticBoot && staticBoot.app_icon_url) ai.src = staticBoot.app_icon_url;

    const modeLabel = appState.is_portable ? tr("portable_mode") : tr("installed_mode");
    const dataDir = appState.data_dir || "%APPDATA%\\STORM LIMITS";

    const pathLine = document.getElementById("sysDataDirLine");
    if (pathLine) {
      pathLine.innerHTML = `${escapeHtml(tr("data_folder"))}: <code>${escapeHtml(dataDir)}</code> (${escapeHtml(modeLabel)})`;
    }

    const sys = document.getElementById("aboutSysCard");
    if (sys) {
      const count = (appState.accounts || []).length;
      sys.innerHTML = `
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_version"))}</span><span class="about-sys-val tabular">${escapeHtml(ver)}</span></div>
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_os"))}</span><span class="about-sys-val" style="display:inline-flex;align-items:center;gap:6px;">${window.StormPlatformIcons ? window.StormPlatformIcons.renderPlatformIcon("windows", 16) : ""}Windows x64</span></div>
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_engine"))}</span><span class="about-sys-val">Rust + WebView2</span></div>
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_mode"))}</span><span class="about-sys-val">${escapeHtml(modeLabel)}</span></div>
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_storage"))}</span><span class="about-sys-val">Windows DPAPI + .bak2</span></div>
        <div class="about-sys-row"><span class="about-sys-lbl">${escapeHtml(tr("sys_accounts"))}</span><span class="about-sys-val tabular">${count}</span></div>
        <div class="about-sys-row span-2"><span class="about-sys-lbl">${escapeHtml(tr("sys_data_dir"))}</span><span class="about-sys-val mono">${escapeHtml(dataDir)}</span></div>`;
    }
  }

  function applyAppearancePreview() {
    const preview = document.getElementById("appearancePreview");
    if (!preview || !appState || !appState.settings) return;
    const s = appState.settings;
    const themeId = normalizeThemeId(previewHover.theme || s.theme || "midnight");
    const themeObj = THEMES.find((t) => t.id === themeId) || THEMES[0];
    const accentHex = (previewHover.accent || s.accent || "#8B5CF6").toUpperCase();
    const rawFontId = previewHover.font || s.font || "Century Gothic";
    const fontId = normalizeFontId(rawFontId);
    const fontObj = FONTS.find((f) => f.id === fontId) || FONTS[0];

    preview.setAttribute("data-preview-theme", themeObj.id);
    preview.style.setProperty("--prev-bg", themeObj.bg);
    preview.style.setProperty("--prev-bg-2", themeObj.bg2);
    preview.style.setProperty("--prev-surface", themeObj.surface);
    preview.style.setProperty("--prev-surface-2", themeObj.surface2);
    preview.style.setProperty("--prev-text", themeObj.text);
    preview.style.setProperty("--prev-muted", themeObj.muted);
    preview.style.setProperty("--prev-border", themeObj.border);
    preview.style.setProperty("--prev-accent", accentHex);
    preview.style.setProperty("--prev-accent-rgb", hexToRgbTuple(accentHex));
    const prevGrad = accentButtonGradient(accentHex);
    preview.style.setProperty("--prev-accent-fg", prevGrad.fg);
    preview.style.setProperty("--prev-btn-top", prevGrad.top);
    preview.style.setProperty("--prev-btn-bot", prevGrad.bot);
    preview.style.setProperty("--prev-font", fontObj.family);

    const fontSample = document.getElementById("previewFontSample");
    if (fontSample) fontSample.textContent = fontObj.label;

    const badge = document.getElementById("previewStateBadge");
    if (badge) {
      const isHover = !!(previewHover.theme || previewHover.accent || previewHover.font || previewHover.struct || previewHover.iconPack || previewHover.view);
      const statePrefix = tr(isHover ? "preview_hover_badge" : "preview_active_badge");
      const effPack = previewHover.iconPack || normalizeIconPackId(s.icon_pack);
      const effStruct = previewHover.struct || s.nav_structure || "s1";
      badge.classList.toggle("is-hovering", isHover);
      badge.textContent = `${statePrefix}: ${themeObj.name} - ${accentHex} - ${fontObj.label} - ${effStruct.toUpperCase()} - ${effPack}`;
    }
  }

  let lastSettingsModalFp = "";
  function renderSettingsModal(force) {
    if (!appState) return;
    const s = appState.settings;
    const normTheme = normalizeThemeId(s.theme || "midnight");
    const normPack = normalizeIconPackId(s.icon_pack);
    const settingsFp = [
      effectiveLang(), normTheme, s.accent, s.font, s.scale, s.refresh_interval_secs,
      !!s.always_on_top, s.close_to_tray !== false, s.auto_check_updates !== false,
      s.sync_ecosystem_profile !== false, !!s.reduced_motion, s.notify_on_reset !== false,
      !!s.icon_only_nav, s.nav_structure || "s1", normPack, s.layout_view || "flagship",
      activeSettingsTab, (appState.accounts || []).length, s.custom_oauth_client_id || "",
      !!s.has_custom_oauth_client_secret, appState.version || "", (appState.ecosystem_apps || []).length
    ].join("|");
    if (!force && lastSettingsModalFp === settingsFp) {
      applyAppearancePreview();
      return;
    }
    lastSettingsModalFp = settingsFp;
    populateLanguageSelect();
    document.getElementById("setLang").value = s.language || "auto";
    document.getElementById("setScale").value = s.scale || "auto";
    document.getElementById("setRefresh").value = String(s.refresh_interval_secs || 180);
    document.getElementById("setAlwaysOnTop").checked = !!s.always_on_top;
    const ctt = document.getElementById("setCloseToTray");
    if (ctt) ctt.checked = s.close_to_tray !== false;
    const acu = document.getElementById("setAutoCheckUpdates");
    if (acu) acu.checked = s.auto_check_updates !== false;
    const sep = document.getElementById("setSyncEcosystemProfile");
    if (sep) sep.checked = s.sync_ecosystem_profile !== false;
    const rm = document.getElementById("setReducedMotion");
    if (rm) rm.checked = !!s.reduced_motion;
    const nor = document.getElementById("setNotifyOnReset");
    if (nor) nor.checked = s.notify_on_reset !== false;
    const ion = document.getElementById("setIconOnlyNav");
    if (ion) ion.checked = !!s.icon_only_nav;
    document.getElementById("setClientId").value = s.custom_oauth_client_id || "";
    const secInput = document.getElementById("setClientSecret");
    if (secInput) {
      secInput.value = "";
      secInput.placeholder = s.has_custom_oauth_client_secret ? tr("vault_saved_mask") : "***";
    }

    document.getElementById("themeChips").innerHTML = THEMES.map(
      (t) => `
      <button class="theme-chip ${normTheme === t.id ? "active" : ""}" data-theme="${t.id}" type="button">
        <span class="theme-swatch" style="background:${t.swatch};"></span>
        <span>${t.name}</span>
      </button>`
    ).join("");

    document.getElementById("accentDots").innerHTML = ACCENTS.map(
      (hex) => `
      <button class="accent-dot ${(s.accent || "").toUpperCase() === hex ? "active" : ""}"
        data-accent="${hex}" style="background:${hex};" type="button" title="${hex}"></button>`
    ).join("");

    const activeFontId = normalizeFontId(s.font);
    const fp = document.getElementById("fontPills");
    if (fp) {
      fp.innerHTML = FONTS.map(
        (f) => `<button class="font-pill ${activeFontId === f.id ? "active" : ""}" data-font="${escapeHtml(f.id)}" style="font-family:${escapeHtml(f.family)};" type="button">${escapeHtml(f.label)}</button>`
      ).join("");
    }

    const curStruct = s.nav_structure || "s1";
    const nsGrid = document.getElementById("navStructureGrid");
    if (nsGrid) {
      nsGrid.innerHTML = NAV_STRUCTURES.map((st) => {
        const lbl = tr(st.labelKey);
        return `<button class="hyp-opt-btn ${curStruct === st.id ? "active" : ""}" data-nav-struct="${st.id}" type="button">${escapeHtml(lbl === st.labelKey ? st.fallback : lbl)}</button>`;
      }).join("");
    }

    const curPack = normPack;
    const ipGrid = document.getElementById("iconPackGrid");
    if (ipGrid) {
      ipGrid.innerHTML = ICON_PACKS.map((pk) => {
        const lbl = tr(pk.labelKey);
        const swatches = window.StormPrismIcons
          ? `<span class="hyp-ico-preview-row">${window.StormPrismIcons.render("home", 22, pk.id)}${window.StormPrismIcons.render("shield", 22, pk.id)}${window.StormPrismIcons.render("settings", 22, pk.id)}</span>`
          : "";
        return `<button class="hyp-opt-btn ${curPack === pk.id ? "active" : ""}" data-icon-pack="${pk.id}" type="button" style="display:flex;flex-direction:column;align-items:center;justify-content:center;gap:3px;padding:8px 6px;">${swatches}<span>${escapeHtml(lbl === pk.labelKey ? pk.fallback : lbl)}</span></button>`;
      }).join("");
    }

    const curView = s.layout_view || "flagship";
    const lvGrid = document.getElementById("layoutViewGrid");
    if (lvGrid) {
      lvGrid.innerHTML = LAYOUT_VIEWS.map((vw) => {
        const lbl = tr(vw.labelKey);
        return `<button class="hyp-opt-btn ${curView === vw.id ? "active" : ""}" data-layout-view="${vw.id}" type="button">${escapeHtml(lbl === vw.labelKey ? vw.fallback : lbl)}</button>`;
      }).join("");
    }

    applyAppearancePreview();
    renderAboutAndSystem();
    renderEcosystemHub();
    switchSettingsTab(activeSettingsTab);
    stormSyncAllSelects();
  }

  function sync5hDateFromInputs() {
    const h = parseInt(document.getElementById("t5hHours").value, 10) || 0;
    const m = parseInt(document.getElementById("t5hMins").value, 10) || 0;
    const target = new Date(Date.now() + (h * 60 + m) * 60000);
    document.getElementById("t5hDate").value = toDatetimeLocalValue(target);
  }

  function syncWeekDateFromInputs() {
    const d = parseInt(document.getElementById("tWeekDays").value, 10) || 0;
    const h = parseInt(document.getElementById("tWeekHours").value, 10) || 0;
    const target = new Date(Date.now() + (d * 24 + h) * 3600000);
    document.getElementById("tWeekDate").value = toDatetimeLocalValue(target);
  }

  function openTimersModal(accId) {
    const acc = (appState.accounts || []).find((a) => a.id === accId);
    if (!acc) return;
    document.getElementById("tAccId").value = acc.id;
    document.getElementById("timersModalTitle").textContent = `${tr("timers_modal_title")} - ${acc.effective_label}`;

    const snap = acc.last_snapshot;
    const r5Iso = acc.override_5h_reset || (snap && snap.five_hour && snap.five_hour.reset_time) || null;
    const rwIso = acc.override_weekly_reset || (snap && snap.weekly && snap.weekly.reset_time) || null;
    const rem5 = acc.override_5h_remaining != null
      ? acc.override_5h_remaining
      : snap && snap.five_hour
      ? snap.five_hour.remaining_fraction
      : 1.0;
    const remW = acc.override_weekly_remaining != null
      ? acc.override_weekly_remaining
      : snap && snap.weekly
      ? snap.weekly.remaining_fraction
      : 1.0;

    document.getElementById("t5hRem").value = String(Math.round(rem5 * 100));
    document.getElementById("tWeekRem").value = String(Math.round(remW * 100));

    if (r5Iso && Date.parse(r5Iso) > Date.now()) {
      const diffMin = Math.max(1, Math.round((Date.parse(r5Iso) - Date.now()) / 60000));
      document.getElementById("t5hHours").value = String(Math.floor(diffMin / 60));
      document.getElementById("t5hMins").value = String(diffMin % 60);
      document.getElementById("t5hDate").value = toDatetimeLocalValue(new Date(r5Iso));
    } else {
      document.getElementById("t5hHours").value = "4";
      document.getElementById("t5hMins").value = "59";
      sync5hDateFromInputs();
    }

    if (rwIso && Date.parse(rwIso) > Date.now()) {
      const diffHr = Math.max(1, Math.round((Date.parse(rwIso) - Date.now()) / 3600000));
      document.getElementById("tWeekDays").value = String(Math.floor(diffHr / 24));
      document.getElementById("tWeekHours").value = String(diffHr % 24);
      document.getElementById("tWeekDate").value = toDatetimeLocalValue(new Date(rwIso));
    } else {
      document.getElementById("tWeekDays").value = "6";
      document.getElementById("tWeekHours").value = "23";
      syncWeekDateFromInputs();
    }

    openModalById("timersModal");
  }

  const EYE_OPEN_SVG = `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" fill="var(--ico-sky)" fill-opacity="0.18" stroke="var(--ico-sky)"/><circle cx="12" cy="12" r="3" fill="var(--ico-violet)" fill-opacity="0.34" stroke="var(--ico-violet)"/></svg>`;
  const EYE_OFF_SVG = `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94" stroke="var(--ico-sky)"/><path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19" stroke="var(--ico-violet)"/><line x1="1" y1="1" x2="23" y2="23" stroke="var(--ico-rose)"/></svg>`;

  function setSecretToggleState(inputEl, btnEl, visible) {
    inputEl.type = visible ? "text" : "password";
    btnEl.classList.toggle("active", visible);
    btnEl.innerHTML = visible ? EYE_OFF_SVG : EYE_OPEN_SVG;
  }

  function openVaultModal(accId) {
    if (!appState) return;
    const acc = (appState.accounts || []).find((a) => a.id === accId);
    if (!acc) return;
    document.getElementById("vAccId").value = acc.id;
    document.getElementById("vaultModalTitle").textContent = `${tr("vault_modal_title")} - ${acc.effective_label}`;
    document.getElementById("vLogin").value = acc.vault_login || acc.email || "";
    const vTierEl = document.getElementById("vTier");
    if (vTierEl) {
      vTierEl.querySelectorAll('option[data-dynamic-tier="1"]').forEach((opt) => opt.remove());
      const desiredTier = acc.custom_tier || "";
      if (desiredTier && !Array.from(vTierEl.options).some((opt) => opt.value === desiredTier)) {
        const dynOpt = document.createElement("option");
        dynOpt.value = desiredTier;
        dynOpt.textContent = desiredTier;
        dynOpt.setAttribute("data-dynamic-tier", "1");
        vTierEl.appendChild(dynOpt);
      }
      vTierEl.value = desiredTier;
      stormSyncSelectTrigger(vTierEl);
    }
    document.getElementById("vRecoveryEmail").value = acc.recovery_email || "";
    const pwEl = document.getElementById("vPassword");
    const pwBtn = document.getElementById("btnTogglePwVis");
    pwEl.value = "";
    setSecretToggleState(pwEl, pwBtn, false);
    pwEl.placeholder = acc.has_password ? tr("vault_saved_mask") : "••••••••";
    document.getElementById("vClearPw").checked = false;
    document.getElementById("vPasswordRemind").value = acc.password_remind_at || "";
    const totpEl = document.getElementById("vTotpSecret");
    const totpBtn = document.getElementById("btnToggleTotpVis");
    totpEl.value = "";
    setSecretToggleState(totpEl, totpBtn, false);
    totpEl.placeholder = acc.has_totp_secret ? tr("vault_saved_mask") : "JBSW Y3DP EHPK 3PXP";
    document.getElementById("vClearTotp").checked = false;
    document.getElementById("vExpiresAt").value = acc.expires_at || "";
    const commentEl = document.getElementById("vComment");
    if (commentEl) {
      commentEl.value = acc.comment || "";
      commentEl.placeholder = tr("vault_comment_placeholder");
    }
    document.getElementById("vTotpPreviewBox").classList.add("hidden");
    modalTotpWindowEnd = 0;
    modalTotpRefreshRequestedAt = 0;

    openModalById("vaultModal");
    const vaultBody = document.querySelector("#vaultModal .modal-body");
    if (vaultBody) vaultBody.scrollTop = 0;
    // Privacy (P2-401): Do NOT auto-reveal plaintext secrets into DOM inputs on modal open; reveal only on click!
  }

  function patchVaultPasswordPeek(accId) {
    const valEl = document.querySelector(`[data-vault-pw-val="${CSS.escape(accId)}"]`);
    if (!valEl) return;
    const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
    const peekEntry = peekPasswords[accId];
    valEl.textContent = peekEntry
      ? peekEntry.value
      : (acc && acc.has_password ? tr("vault_saved_mask") : tr("vault_not_set"));
  }

  function buildAccountsSemanticKey() {
    const accounts = (appState && appState.accounts) || [];
    return JSON.stringify(
      accounts.map((a) => ({
        id: a.id,
        l: a.effective_label,
        al: a.alias,
        em: a.email,
        t: a.tier,
        ct: a.custom_tier,
        av: a.avatar_url,
        vl: a.vault_login,
        re: a.recovery_email,
        hp: a.has_password,
        ht: a.has_totp_secret,
        tc: a.totp_code,
        te: a.totp_window_end_unix,
        pr: a.password_remind_at,
        dpr: a.days_until_password_remind,
        ex: a.expires_at,
        dex: a.days_until_expiry,
        cm: a.comment,
        er: a.last_error,
        s: a.last_snapshot
      }))
    );
  }

  function renderActiveTabView(force) {
    if (!appState) return;
    const lang = effectiveLang();
    if (activeMainTab === "home") {
      const accSig = buildAccountsSemanticKey();
      const homeKey = `${lang}|${appState.active_account_id}|${appState.settings.compact_mode}|${appState.settings.account_sort}|${appState.settings.nav_structure || "s1"}|${accSig}|${JSON.stringify(appState.nearest_reset || null)}|${JSON.stringify(appState.best_account || null)}|${JSON.stringify(appState.soonest_expiry || null)}|${JSON.stringify(appState.soonest_password_remind || null)}|${JSON.stringify(appState.whenreset || null)}`;
      if (force || renderFingerprints.hero !== homeKey) {
        renderFingerprints.hero = homeKey;
        renderHero();
        renderBestAccountBar();
        renderQuickStrip();
        renderActiveAccountDetails();
        renderWhenResetCards();
      }
    } else if (activeMainTab === "accounts") {
      const accSig = buildAccountsSemanticKey();
      const accKey = `${lang}|${appState.active_account_id}|${appState.settings.account_sort}|${accountSearchQuery}|${accountFilterMode}|${accSig}|${JSON.stringify(appState.best_account || null)}`;
      if (force || renderFingerprints.accounts !== accKey) {
        renderFingerprints.accounts = accKey;
        renderBestAccountBar();
        renderAccountsTab();
      }
    } else if (activeMainTab === "whenreset") {
      const wrKey = `${lang}|${JSON.stringify(appState.whenreset || null)}`;
      if (force || renderFingerprints.whenreset !== wrKey) {
        renderFingerprints.whenreset = wrKey;
        renderWhenResetCards();
      }
    } else if (activeMainTab === "guide") {
      renderGuideTab(force);
    }
  }

  function renderAll(force) {
    if (!appState) return;
    const titleText = document.getElementById("titleText");
    if (titleText) titleText.textContent = "STORM LIMITS";

    const syncDot = document.getElementById("syncDot");
    if (syncDot) syncDot.classList.toggle("syncing", !!appState.is_refreshing);
    const refBtn = document.getElementById("btnRefreshAll");
    if (refBtn) refBtn.classList.toggle("is-refreshing", !!appState.is_refreshing);
    const oauthModal = document.getElementById("oauthModal");
    if (oauthModal) oauthModal.classList.toggle("hidden", !appState.oauth_in_progress);

    applyThemeAndSettings(appState.settings);
    translateStaticUi(!!force);
    renderGlobalAlert();

    if (pointerPressedInteractive && !force) {
      pendingRenderAfterPointer = true;
    } else {
      const sbKey = `${effectiveLang()}|${appState.active_account_id}|${appState.settings.account_sort}|${appState.settings.compact_mode}|${buildAccountsSemanticKey()}|${JSON.stringify(appState.nearest_reset || null)}`;
      if (force || renderFingerprints.sidebar !== sbKey) {
        renderFingerprints.sidebar = sbKey;
        renderSidebarAccounts();
        renderSidebarStatusCard();
      }
      renderActiveTabView(!!force);
    }

    // Skip rebuilding Settings modal DOM while it is closed (P0-301)
    const sm = document.getElementById("settingsModal");
    if (sm && !sm.classList.contains("hidden")) {
      renderSettingsModal(!!force);
    }
    renderStatusBar();
    invalidateTickerCache();
  }

  function updateLiveSettings(patch) {
    if (!appState) return;
    const next = Object.assign({}, appState.settings, patch);
    appState.settings = next;
    applyThemeAndSettings(next);
    translateStaticUi(Boolean(patch.language));
    renderSidebarStatusCard();
    if (patch.language) {
      renderAll(true);
    } else if (activeMainTab === "guide") {
      renderGuideTab(false);
    }
    renderStatusBar();
    sendIpc("update_settings", patch);
  }

  function switchTab(tab) {
    activeMainTab = tab || "home";
    document.querySelectorAll(".nav-pill").forEach((b) => {
      b.classList.toggle("active", b.getAttribute("data-tab") === activeMainTab);
    });
    document.getElementById("tabHome").classList.toggle("active", activeMainTab === "home");
    document.getElementById("tabAccounts").classList.toggle("active", activeMainTab === "accounts");
    document.getElementById("tabWhenReset").classList.toggle("active", activeMainTab === "whenreset");
    const tg = document.getElementById("tabGuide");
    if (tg) tg.classList.toggle("active", activeMainTab === "guide");
    renderActiveTabView(true);
  }

  const ALL_MODAL_IDS = ["cmdPaletteModal", "exitConfirmModal", "deleteConfirmModal", "updateErrorModal", "updateModal", "vaultModal", "timersModal", "renameModal", "manualModal", "settingsModal"];
  let pendingDeleteAccountId = null;
  let cmdPaletteItems = [];
  let cmdPaletteIndex = 0;

  function buildCmdPaletteItems(query) {
    const q = String(query || "").trim().toLowerCase();
    const items = [];
    const accounts = (appState && appState.accounts) || [];
    accounts.forEach((acc) => {
      items.push({
        label: acc.effective_label || acc.email,
        cat: `${tr("nav_accounts")} - ${acc.tier || "Antigravity"}`,
        search: `${acc.effective_label} ${acc.email} ${acc.tier || ""} ${acc.comment || ""}`.toLowerCase(),
        run: () => {
          sendIpc("select_account", { id: acc.id });
          switchTab("home");
        }
      });
    });

    [
      { tab: "home", key: "nav_home" },
      { tab: "accounts", key: "nav_accounts" },
      { tab: "whenreset", key: "nav_whenreset" },
      { tab: "guide", key: "nav_guide" }
    ].forEach((entry) => {
      const lbl = tr(entry.key);
      items.push({
        label: lbl,
        cat: tr("cmd_cat_nav"),
        search: `${lbl} ${entry.tab}`.toLowerCase(),
        run: () => switchTab(entry.tab)
      });
    });

    const recAcc = appState && appState.best_account;
    if (recAcc && recAcc.account_id !== appState.active_account_id) {
      const recReason = formatRecReasonParts(recAcc).text;
      const recLabel = `${tr("best_account_btn")}: ${recAcc.account_label}`;
      items.push({
        label: recLabel,
        cat: recReason,
        search: `${recLabel} ${recReason} ${recAcc.account_label} priority urgent next`.toLowerCase(),
        run: () => {
          sendIpc("select_best_account");
          switchTab("home");
        }
      });
    }

    [
      { label: tr("refresh_all"), cat: tr("cmd_cat_action"), run: () => sendIpc("refresh_all") },
      { label: tr("tip_settings"), cat: tr("cmd_cat_action"), run: () => { renderSettingsModal(); openModalById("settingsModal"); } },
      { label: tr("add_google_account"), cat: tr("cmd_cat_action"), run: () => sendIpc("oauth_start") },
      { label: tr("add_manual_timer"), cat: tr("cmd_cat_action"), run: () => { document.getElementById("manualForm").reset(); stormSyncAllSelects(); openModalById("manualModal"); } },
      { label: tr("tip_compact"), cat: tr("cmd_cat_action"), run: () => sendIpc("window_toggle_compact") },
      { label: tr("export_backup"), cat: tr("cmd_cat_action"), run: () => sendIpc("export_backup") }
    ].forEach((act) => {
      items.push({ label: act.label, cat: act.cat, search: `${act.label} ${act.cat}`.toLowerCase(), run: act.run });
    });

    THEMES.forEach((t) => {
      items.push({
        label: t.name,
        cat: tr("setting_theme"),
        search: `${t.name} ${t.id} theme`.toLowerCase(),
        run: () => updateLiveSettings({ theme: t.id })
      });
    });

    NAV_STRUCTURES.forEach((st) => {
      const lbl = tr(st.labelKey);
      const text = lbl === st.labelKey ? st.fallback : lbl;
      items.push({
        label: text,
        cat: tr("setting_nav_structure"),
        search: `${text} ${st.id}`.toLowerCase(),
        run: () => { updateLiveSettings({ nav_structure: st.id }); renderQuickStrip(); }
      });
    });

    return q ? items.filter((it) => it.search.includes(q)) : items.slice(0, 24);
  }

  function renderCmdPaletteList() {
    const list = document.getElementById("cmdPaletteList");
    if (!list) return;
    if (cmdPaletteItems.length === 0) {
      list.innerHTML = `<div class="card-sub" style="padding:10px;">${escapeHtml(tr("filter_empty"))}</div>`;
      return;
    }
    cmdPaletteIndex = Math.max(0, Math.min(cmdPaletteIndex, cmdPaletteItems.length - 1));
    list.innerHTML = cmdPaletteItems
      .map(
        (it, idx) => `
          <button class="hyp-cmd-item ${idx === cmdPaletteIndex ? "active" : ""}" data-cmd-idx="${idx}" type="button">
            <span>${escapeHtml(it.label)}</span>
            <span class="hyp-cmd-cat">${escapeHtml(it.cat)}</span>
          </button>`
      )
      .join("");
  }

  function openCmdPalette() {
    const inp = document.getElementById("cmdPaletteInput");
    if (inp) inp.value = "";
    cmdPaletteIndex = 0;
    cmdPaletteItems = buildCmdPaletteItems("");
    renderCmdPaletteList();
    openModalById("cmdPaletteModal");
    if (inp) {
      requestAnimationFrame(() => {
        inp.focus();
        inp.select();
      });
    }
  }

  const modalLifoOrder = [];
  function openModalById(id) {
    const el = document.getElementById(id);
    if (!el) return;
    ensureVisibleIfActive();
    if (!document.hidden) {
      document.body.classList.remove("app-hidden");
    }
    const pendingClose = modalCloseTimers.get(id);
    if (pendingClose) {
      clearTimeout(pendingClose);
      modalCloseTimers.delete(id);
    }
    el.classList.remove("modal-closing");
    el.classList.remove("hidden");
    const prevIdx = modalLifoOrder.indexOf(id);
    if (prevIdx >= 0) modalLifoOrder.splice(prevIdx, 1);
    modalLifoOrder.push(id);
    if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
      window.StormModalStack.push("modal:" + id, () => closeModalById(id));
    }
    syncWinMaxSnapRect();
  }

  function clearVaultSecretInputs() {
    const pwEl = document.getElementById("vPassword");
    const pwBtn = document.getElementById("btnTogglePwVis");
    const totpEl = document.getElementById("vTotpSecret");
    const totpBtn = document.getElementById("btnToggleTotpVis");
    if (pwEl) {
      pwEl.value = "";
      if (pwBtn) setSecretToggleState(pwEl, pwBtn, false);
    }
    if (totpEl) {
      totpEl.value = "";
      if (totpBtn) setSecretToggleState(totpEl, totpBtn, false);
    }
    const prevBox = document.getElementById("vTotpPreviewBox");
    if (prevBox) prevBox.classList.add("hidden");
    modalTotpWindowEnd = 0;
    modalTotpRefreshRequestedAt = 0;
  }

  function closeModalById(id, immediate) {
    const el = document.getElementById(id);
    if (!el || el.classList.contains("hidden")) return;
    if (id === "updateModal" && !immediate && isUpdateBusyStage()) return;
    const prevTimer = modalCloseTimers.get(id);
    if (prevTimer) {
      clearTimeout(prevTimer);
      modalCloseTimers.delete(id);
    }
    stormCloseSelectMenu();
    const lIdx = modalLifoOrder.indexOf(id);
    if (lIdx >= 0) modalLifoOrder.splice(lIdx, 1);
    if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
      window.StormModalStack.remove("modal:" + id);
    }
    if (id === "vaultModal") clearVaultSecretInputs();
    if (id === "deleteConfirmModal") pendingDeleteAccountId = null;
    if (immediate) {
      el.classList.remove("modal-closing");
      el.classList.add("hidden");
      syncWinMaxSnapRect();
      return;
    }
    el.classList.add("modal-closing");
    const timer = setTimeout(() => {
      modalCloseTimers.delete(id);
      if (!el.classList.contains("modal-closing")) return;
      el.classList.remove("modal-closing");
      el.classList.add("hidden");
      syncWinMaxSnapRect();
    }, 160);
    modalCloseTimers.set(id, timer);
  }

  function closeTopmostModal() {
    if (typeof closeStormContextMenu === "function" && closeStormContextMenu()) {
      return true;
    }
    if (document.getElementById("stormSelectPortal")) {
      stormCloseSelectMenu();
      return true;
    }
    for (let i = modalLifoOrder.length - 1; i >= 0; i--) {
      const id = modalLifoOrder[i];
      const el = document.getElementById(id);
      if (el && !el.classList.contains("hidden")) {
        closeModalById(id);
        return true;
      }
    }
    for (const id of ALL_MODAL_IDS) {
      const el = document.getElementById(id);
      if (el && !el.classList.contains("hidden")) {
        closeModalById(id);
        return true;
      }
    }
    const om = document.getElementById("oauthModal");
    if (om && !om.classList.contains("hidden")) {
      sendIpc("oauth_cancel");
      return true;
    }
    return false;
  }

  function formatBytes(n) {
    if (!n || n <= 0) return "";
    const mbUnit = tr("mb_unit") || "MB";
    const kbSpeed = tr("update_speed_kb_unit") || "KB/s";
    const kbUnit = kbSpeed.split("/")[0].trim() || "KB";
    if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} ${mbUnit}`;
    if (n >= 1024) return `${Math.round(n / 1024)} ${kbUnit}`;
    return `${n} B`;
  }

  function renderReleaseMd(md) {
    const lines = String(md || "").replace(/\r\n/g, "\n").split("\n");
    const out = [];
    let inList = false;
    let inTable = false;
    const inline = (txt) => {
      let outTxt = escapeHtml(txt);
      outTxt = outTxt.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
      outTxt = outTxt.replace(/\*([^*]+)\*/g, "<em>$1</em>");
      outTxt = outTxt.replace(/`([^`]+)`/g, "<code>$1</code>");
      return outTxt;
    };
    const closeBlocks = () => {
      if (inList) {
        out.push("</ul>");
        inList = false;
      }
      if (inTable) {
        out.push("</tbody></table>");
        inTable = false;
      }
    };
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i].trim();
      if (!line) {
        closeBlocks();
        continue;
      }
      if (/^---+$/.test(line)) {
        closeBlocks();
        out.push("<hr/>");
      } else if (/^#{1,4}\s+/.test(line)) {
        closeBlocks();
        out.push(`<h4>${inline(line.replace(/^#{1,4}\s+/, ""))}</h4>`);
      } else if (/^>\s?/.test(line)) {
        closeBlocks();
        out.push(`<blockquote>${inline(line.replace(/^>\s?/, ""))}</blockquote>`);
      } else if (/^[-*]\s+/.test(line)) {
        if (inTable) { out.push("</tbody></table>"); inTable = false; }
        if (!inList) {
          out.push("<ul>");
          inList = true;
        }
        out.push(`<li>${inline(line.replace(/^[-*]\s+/, ""))}</li>`);
      } else if (line.startsWith("|") && line.endsWith("|")) {
        if (inList) { out.push("</ul>"); inList = false; }
        const cells = line.slice(1, -1).split("|").map((c) => c.trim());
        if (cells.every((c) => /^:?-+:?$/.test(c))) continue;
        if (!inTable) {
          out.push(`<table><thead><tr>${cells.map((c) => `<th>${inline(c)}</th>`).join("")}</tr></thead><tbody>`);
          inTable = true;
        } else {
          out.push(`<tr>${cells.map((c) => `<td>${inline(c)}</td>`).join("")}</tr>`);
        }
      } else {
        closeBlocks();
        out.push(`<p style="margin:4px 0">${inline(line)}</p>`);
      }
    }
    closeBlocks();
    return out.join("");
  }

  function formatLocalizedDateTime(iso) {
    if (!iso) return "";
    try {
      const d = new Date(iso);
      if (isNaN(d.getTime())) return "";
      const lang = effectiveLang();
      const pad2 = (n) => String(n).padStart(2, "0");
      if (lang === "ru" || lang === "be" || lang === "uk" || lang === "de") {
        return `${pad2(d.getDate())}.${pad2(d.getMonth() + 1)}.${d.getFullYear()} ${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
      }
      return d.toLocaleString(lang, {
        day: "2-digit",
        month: "2-digit",
        year: "numeric",
        hour: "2-digit",
        minute: "2-digit"
      });
    } catch {
      return "";
    }
  }

  function formatSpeed(bps) {
    if (!bps || bps <= 0) return "";
    if (bps >= 1024 * 1024) return `${(bps / (1024 * 1024)).toFixed(1)} ${tr("update_speed_unit")}`;
    return `${Math.max(1, Math.round(bps / 1024))} ${tr("update_speed_kb_unit")}`;
  }

  function formatEta(secs) {
    if (typeof secs !== "number" || secs <= 0 || !isFinite(secs)) return "";
    const mins = Math.floor(secs / 60);
    const rem = secs % 60;
    const t = mins > 0
      ? `${mins}${tr("mins_short")} ${rem}${tr("secs_short")}`
      : `${rem}${tr("secs_short")}`;
    return tr("update_eta_label", { time: t });
  }

  const UPD_ICON_DOWNLOAD = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" fill="var(--ico-cyan)" fill-opacity="0.16"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>`;
  const UPD_ICON_SPINNER = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round"><circle cx="12" cy="12" r="9" stroke="var(--ico-cyan)" stroke-opacity="0.28"/><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>`;
  const UPD_ICON_CTA_CHECK = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9.5" fill="var(--ico-cyan)" fill-opacity="0.18" stroke-opacity="0.82"/><path d="m8.8 12.2 2.2 2.2 4.4-4.6"/></svg>`;
  const UPD_ICON_CHECK = `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="m9 12 2 2 4-4" stroke="var(--ico-emerald)"/></svg>`;
  const UPD_ICON_ERR = `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.2" stroke-linecap="round"><circle cx="12" cy="12" r="10" fill="var(--ico-rose)" fill-opacity="0.22" stroke="var(--ico-rose)"/><line x1="12" y1="8" x2="12" y2="12" stroke="var(--ico-rose)"/><line x1="12" y1="16" x2="12.01" y2="16" stroke="var(--ico-rose)"/></svg>`;
  const UPD_ICON_INFO = `<svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2.2" stroke-linecap="round"><circle cx="12" cy="12" r="10" fill="var(--ico-sky)" fill-opacity="0.22" stroke="var(--ico-sky)"/><line x1="12" y1="16" x2="12" y2="12" stroke="var(--ico-sky)"/><line x1="12" y1="8" x2="12.01" y2="8" stroke="var(--ico-sky)"/></svg>`;

  function renderUpdateModalMirror() {
    if (!activeUpdateInfo) return;
    const info = activeUpdateInfo;
    const hasSgw = !!info.sgw_download_url;
    const hasGh = !!info.github_download_url;
    const busy = isUpdateBusyStage();
    if (activeUpdateMirror === "storm" && !hasSgw && hasGh) activeUpdateMirror = "github";
    if (activeUpdateMirror === "github" && !hasGh && hasSgw) activeUpdateMirror = "storm";

    document.querySelectorAll("[data-umir]").forEach((btn) => {
      const m = btn.getAttribute("data-umir");
      btn.classList.toggle("active", m === activeUpdateMirror);
      btn.disabled = busy || (m === "storm" && !hasSgw) || (m === "github" && !hasGh);
    });

    const sz = activeUpdateMirror === "storm" ? (info.sgw_asset_size || info.asset_size) : (info.github_asset_size || info.asset_size);
    const mirName = activeUpdateMirror === "storm" ? "STORM GAMES WORLD" : "GitHub";
    const dateStr = formatLocalizedDateTime(info.published_at);
    const isPortable = !!(info.is_portable || (appState && appState.is_portable));
    const modeLabel = isPortable ? tr("portable_mode") : tr("installed_mode");

    const chips = [
      `<span class="storm-upd-chip active"><svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2"><circle cx="12" cy="12" r="10" fill="var(--ico-teal)" fill-opacity="0.22" stroke="var(--ico-teal)"/><line x1="2" y1="12" x2="22" y2="12" stroke="var(--ico-sky)"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" stroke="var(--ico-sky)"/></svg>${escapeHtml(mirName)}</span>`
    ];
    if (sz > 0) {
      chips.push(`<span class="storm-upd-chip"><svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2"><ellipse cx="12" cy="5" rx="9" ry="3" fill="var(--ico-emerald)" fill-opacity="0.28" stroke="var(--ico-emerald)"/><path d="M21 12c0 1.66-4 3-9 3s-9-1.34-9-3" stroke="var(--ico-cyan)"/><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5" stroke="var(--ico-teal)"/></svg><span class="tabular">${escapeHtml(formatBytes(sz))}</span></span>`);
    }
    if (dateStr) {
      chips.push(`<span class="storm-upd-chip"><svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2"><rect x="3" y="4" width="18" height="18" rx="2" fill="var(--ico-amber)" fill-opacity="0.20" stroke="var(--ico-amber)"/><line x1="16" y1="2" x2="16" y2="6" stroke="var(--ico-orange)"/><line x1="8" y1="2" x2="8" y2="6" stroke="var(--ico-orange)"/><line x1="3" y1="10" x2="21" y2="10" stroke="var(--ico-rose)"/></svg><span class="tabular">${escapeHtml(dateStr)}</span></span>`);
    }
    chips.push(`<span class="storm-upd-chip"><svg class="storm-ico" viewBox="0 0 24 24" fill="none" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" fill="var(--ico-emerald)" fill-opacity="0.22" stroke="var(--ico-emerald)"/><path d="m9 12 2 2 4-4" stroke="var(--ico-cyan)"/></svg>${escapeHtml(tr("update_verified_badge"))}</span>`);
    chips.push(`<span class="storm-upd-chip">${escapeHtml(modeLabel)}</span>`);
    document.getElementById("updMetaChips").innerHTML = chips.join("");
  }

  function applyUpdateUiState() {
    const st = updateState || { stage: "idle" };
    const stage = st.stage || "idle";
    const busy = isUpdateBusyStage(stage);

    const wrap = document.getElementById("updProgWrap");
    const stageEl = document.getElementById("updProgStage");
    const bytesEl = document.getElementById("updProgBytes");
    const fill = document.getElementById("updProgFill");
    const stepDl = document.getElementById("updStepDownload");
    const stepVf = document.getElementById("updStepVerify");
    const stepIn = document.getElementById("updStepInstall");
    const line1 = document.getElementById("updStepLine1");
    const line2 = document.getElementById("updStepLine2");

    const statusBox = document.getElementById("updStatusBox");
    const statusIco = document.getElementById("updStatusIco");
    const statusMsg = document.getElementById("updStatusMsg");
    const switchRetryBtn = document.getElementById("btnSwitchMirrorRetry");

    const btn = document.getElementById("btnStartUpdate");
    const btnIco = document.getElementById("btnStartUpdateIcon");
    const btnTxt = document.getElementById("btnStartUpdateText");
    const laterBtn = document.getElementById("btnLaterUpdate");
    const skipBtn = document.getElementById("btnSkipUpdate");

    const showProg = busy;
    if (wrap) wrap.classList.toggle("hidden", !showProg);

    // Stepper state
    const setStep = (el, cls) => {
      if (!el) return;
      el.classList.remove("active", "done", "error");
      if (cls) el.classList.add(cls);
    };
    if (stage === "connecting" || stage === "downloading") {
      setStep(stepDl, "active");
      setStep(stepVf, "");
      setStep(stepIn, "");
      if (line1) line1.classList.remove("done");
      if (line2) line2.classList.remove("done");
    } else if (stage === "verifying") {
      setStep(stepDl, "done");
      setStep(stepVf, "active");
      setStep(stepIn, "");
      if (line1) line1.classList.add("done");
      if (line2) line2.classList.remove("done");
    } else if (stage === "launching" || stage === "restarting") {
      setStep(stepDl, "done");
      setStep(stepVf, "done");
      setStep(stepIn, stage === "restarting" ? "done" : "active");
      if (line1) line1.classList.add("done");
      if (line2) line2.classList.add("done");
    } else {
      setStep(stepDl, "");
      setStep(stepVf, "");
      setStep(stepIn, "");
      if (line1) line1.classList.remove("done");
      if (line2) line2.classList.remove("done");
    }

    // Progress bar & telemetry text
    if (fill) {
      fill.classList.remove("is-indeterminate", "is-verifying", "is-success", "is-error");
      if (stage === "connecting" || (stage === "downloading" && (!st.total || st.total <= 0))) {
        fill.classList.add("is-indeterminate");
        fill.style.width = "38%";
      } else if (stage === "verifying") {
        fill.classList.add("is-verifying");
        fill.style.width = "100%";
      } else if (stage === "launching" || stage === "restarting") {
        fill.classList.add("is-success");
        fill.style.width = "100%";
      } else {
        fill.style.width = `${Math.max(0, Math.min(100, st.pct || 0))}%`;
      }
    }

    if (stageEl) {
      if (stage === "connecting") stageEl.textContent = tr("update_stage_connecting");
      else if (stage === "downloading") {
        stageEl.textContent = st.total > 0
          ? `${tr("update_stage_downloading")} ${st.pct || 0}%`
          : tr("update_stage_downloading");
      } else if (stage === "verifying") stageEl.textContent = tr("update_stage_verifying");
      else if (stage === "launching" || stage === "restarting") stageEl.textContent = tr("update_stage_launching");
      else stageEl.textContent = "";
    }

    if (bytesEl) {
      if (stage === "downloading") {
        const parts = [];
        if (st.total > 0) parts.push(`${formatBytes(st.downloaded)} / ${formatBytes(st.total)}`);
        else if (st.downloaded > 0) parts.push(formatBytes(st.downloaded));
        const spd = formatSpeed(st.speed_bps);
        if (spd) parts.push(spd);
        const eta = formatEta(st.eta_secs);
        if (eta) parts.push(eta);
        bytesEl.textContent = parts.join(" - ");
      } else if (stage === "verifying" || stage === "launching" || stage === "restarting") {
        bytesEl.textContent = "100%";
      } else {
        bytesEl.textContent = "";
      }
    }

    // Inline status box (errors, cancelled, restarting)
    if (statusBox && statusIco && statusMsg) {
      statusBox.classList.remove("is-error", "is-success", "is-info");
      if (switchRetryBtn) switchRetryBtn.classList.add("hidden");
      if (stage === "error") {
        statusBox.classList.remove("hidden");
        statusBox.classList.add("is-error");
        statusIco.innerHTML = UPD_ICON_ERR;
        const key = st.error_key || "update_error_default";
        const resolved = tr(key, st.error_args || {});
        statusMsg.textContent = resolved && resolved !== key ? resolved : String(key);
        if (switchRetryBtn && st.can_switch_mirror && st.alt_mirror) {
          const altLabel = st.alt_mirror === "github" ? "GitHub" : "STORM GAMES WORLD";
          switchRetryBtn.textContent = tr("update_try_other_mirror", { mirror: altLabel });
          switchRetryBtn.dataset.altMirror = st.alt_mirror;
          switchRetryBtn.classList.remove("hidden");
        }
      } else if (stage === "cancelled") {
        statusBox.classList.remove("hidden");
        statusBox.classList.add("is-info");
        statusIco.innerHTML = UPD_ICON_INFO;
        statusMsg.textContent = tr("update_stage_cancelled");
      } else if (stage === "restarting") {
        statusBox.classList.remove("hidden");
        statusBox.classList.add("is-success");
        statusIco.innerHTML = UPD_ICON_CHECK;
        statusMsg.textContent = tr("update_stage_restarting");
      } else {
        statusBox.classList.add("hidden");
        statusMsg.textContent = "";
      }
    }

    // Primary CTA button
    if (btn && btnTxt && btnIco) {
      btn.disabled = busy;
      btnIco.classList.toggle("spinning", busy && stage !== "restarting");
      btnIco.innerHTML = busy ? (stage === "restarting" ? UPD_ICON_CTA_CHECK : UPD_ICON_SPINNER) : UPD_ICON_DOWNLOAD;
      if (stage === "connecting") btnTxt.textContent = tr("update_stage_connecting");
      else if (stage === "downloading") {
        btnTxt.textContent = st.total > 0 ? `${tr("update_downloading")} ${st.pct || 0}%` : tr("update_downloading");
      } else if (stage === "verifying") btnTxt.textContent = tr("update_step_verify");
      else if (stage === "launching" || stage === "restarting") btnTxt.textContent = tr("update_stage_launching");
      else if (stage === "error") btnTxt.textContent = tr("update_retry");
      else btnTxt.textContent = tr("update_now");
    }

    // Secondary buttons: Later turns into Cancel while downloading/connecting
    if (laterBtn) {
      if (stage === "connecting" || stage === "downloading") {
        laterBtn.textContent = tr("update_cancel_download");
        laterBtn.disabled = false;
      } else if (stage === "verifying" || stage === "launching" || stage === "restarting") {
        laterBtn.textContent = tr("update_later");
        laterBtn.disabled = true;
      } else {
        laterBtn.textContent = tr("update_later");
        laterBtn.disabled = false;
      }
    }
    if (skipBtn) {
      skipBtn.disabled = busy;
    }

    // Keep titlebar update pill in sync with progress
    const pillVer = document.getElementById("updatePillVer");
    if (pillVer && activeUpdateInfo) {
      const cleanVer = String(activeUpdateInfo.latest_version || "").replace(/^[vV]/, "");
      pillVer.textContent = stage === "downloading" && st.total > 0 ? `${st.pct || 0}%` : cleanVer;
    }

    renderUpdateModalMirror();
  }

  function openUpdateModal(info) {
    activeUpdateInfo = info;
    if (!isUpdateBusyStage()) {
      activeUpdateMirror = info.source === "github" && info.github_download_url ? "github" : (info.sgw_download_url ? "storm" : "github");
      updateState = {
        stage: "idle",
        mirror: activeUpdateMirror,
        downloaded: 0,
        total: info.asset_size || 0,
        pct: 0,
        speed_bps: 0,
        eta_secs: null,
        error_key: null,
        error_args: {},
        can_switch_mirror: false,
        alt_mirror: null
      };
    }
    document.getElementById("updCurVer").textContent = String(info.current_version || (appState && appState.version) || "2.0.7").replace(/^[vV]/, "");
    document.getElementById("updNewVer").textContent = String(info.latest_version || "").replace(/^[vV]/, "");
    const lang = effectiveLang();
    const localized = window.stormSelectLocalizedNotes ? window.stormSelectLocalizedNotes(info.notes, lang) : (info.notes || "");
    document.getElementById("updNotesBox").innerHTML = renderReleaseMd(localized || info.title || "") || "-";
    applyUpdateUiState();
    openModalById("updateModal");
  }

  window.__stormOpenAbout = function () {
    activeSettingsTab = "about";
    renderSettingsModal();
    openModalById("settingsModal");
  };

  window.__stormRequestExit = function () {
    openModalById("exitConfirmModal");
  };

  window.__stormWindowState = function (st) {
    if (!st) return;
    if (typeof st.maximized === "boolean") {
      isWindowMaximized = st.maximized;
      syncWindowMaxIcon();
    }
    if (typeof st.fullscreen === "boolean") {
      isWindowFullscreen = st.fullscreen;
      document.body.classList.toggle("storm-fullscreen", isWindowFullscreen);
      document.documentElement.dataset.stormFullscreen = isWindowFullscreen ? "1" : "0";
      requestAnimationFrame(() => syncWinMaxSnapRect(true));
    }
  };

  function setCheckUpdatesBusy(busy) {
    isCheckingUpdates = !!busy;
    const aboutBtn = document.getElementById("btnCheckUpdatesAbout");
    if (aboutBtn) {
      aboutBtn.disabled = isCheckingUpdates;
      const sp = aboutBtn.querySelector("span[data-i18n]");
      if (sp) sp.textContent = isCheckingUpdates ? tr("update_checking") : tr("check_updates");
    }
  }

  window.__stormOnUpdateChecked = function (info, manual) {
    setCheckUpdatesBusy(false);
    if (!info) return;
    const pill = document.getElementById("btnUpdatePill");
    const pillVer = document.getElementById("updatePillVer");
    if (info.has_update) {
      activeUpdateInfo = info;
      if (pill) pill.classList.remove("hidden");
      if (pillVer) pillVer.textContent = String(info.latest_version || "").replace(/^[vV]/, "");
      openUpdateModal(info);
    } else {
      if (pill) pill.classList.add("hidden");
      // Law #56: zero blocking "Up-to-date" popup; manual check shows brief non-blocking toast, or error modal on network fail
      if (manual && info.source === "error") {
        const errEl = document.getElementById("updErrorText");
        const rawErr = String(info.error || "");
        const errKey = rawErr.startsWith("ERR:") ? rawErr.slice(4) : "update_error_default";
        if (errEl) errEl.textContent = tr(errKey);
        openModalById("updateErrorModal");
      } else if (manual) {
        window.__stormToast("info", tr("update_uptodate"));
      }
    }
  };

  window.__stormOnUpdateState = function (st) {
    if (!st) return;
    if (st.stage === "connecting" || st.stage === "downloading" || st.stage === "verifying" || st.stage === "launching" || st.stage === "restarting") {
      clearErrorToasts();
    }
    updateState = Object.assign({}, updateState, st);
    if (st.mirror === "github" || st.mirror === "storm") {
      activeUpdateMirror = st.mirror;
    }
    applyUpdateUiState();
    if (st.stage === "restarting") {
      setTimeout(() => {
        closeModalById("updateModal", true);
        if (updateState && updateState.stage === "restarting") {
          updateState.stage = "idle";
        }
      }, 360);
    }
  };

  window.__stormOnUpdateProgress = function (downloaded, total, pct) {
    window.__stormOnUpdateState({
      stage: "downloading",
      downloaded: downloaded || 0,
      total: total || 0,
      pct: pct || 0
    });
  };

  window.__stormUpdateDownloadError = function (msg) {
    window.__stormOnUpdateState({
      stage: "error",
      error_key: msg || "update_error_default",
      error_args: {}
    });
  };

  window.__stormVaultSaved = function (res) {
    if (res && res.ok) {
      closeModalById("vaultModal");
    }
  };

  window.__stormTotpPreview = function (info) {
    const box = document.getElementById("vTotpPreviewBox");
    if (!info || !info.ok) {
      box.classList.add("hidden");
      modalTotpWindowEnd = 0;
      modalTotpRefreshRequestedAt = 0;
      return;
    }
    box.classList.remove("hidden");
    document.getElementById("vTotpPreviewCode").textContent = info.code || "--- ---";
    modalTotpWindowEnd = info.window_end_unix || 0;
    modalTotpRefreshRequestedAt = 0;
    updateTotpPreviewBar();
  };

  function updateTotpPreviewBar() {
    const remMs = totpRemainingMs();
    const secs = Math.max(1, Math.ceil(remMs / 1000));
    const pct = Math.max(0, Math.min(100, (remMs / 30000) * 100));
    const barColor = secs <= 5 ? "#f43f5e" : secs <= 10 ? "#f59e0b" : "#10b981";
    const badge = document.getElementById("vTotpPreviewSecs");
    const bar = document.getElementById("vTotpPreviewBar");
    if (badge) {
      const badgeTxt = `${secs}${tr("secs_short")}`;
      if (badge.textContent !== badgeTxt) badge.textContent = badgeTxt;
      const cls = `totp-timer-badge tabular${secs <= 5 ? " crit" : secs <= 10 ? " warn" : ""}`;
      if (badge.className !== cls) badge.className = cls;
    }
    applyTotpBarFill(bar, pct, barColor);
  }

  window.__stormVaultRevealed = function (data) {
    if (!data || !data.id) return;
    if (data.mode === "peek" && data.password) {
      if (peekPasswords[data.id] && peekPasswords[data.id].timer) {
        clearTimeout(peekPasswords[data.id].timer);
      }
      const timer = setTimeout(() => {
        delete peekPasswords[data.id];
        patchVaultPasswordPeek(data.id);
      }, 5000);
      peekPasswords[data.id] = { value: data.password, timer };
      patchVaultPasswordPeek(data.id);
      return;
    }
    if (data.mode === "copy_password") {
      if (data.copied || data.password) window.__stormToast("success", tr("vault_copied"));
      return;
    }
    if (data.mode === "copy_totp_secret") {
      if (data.copied || data.totp_secret) window.__stormToast("success", tr("vault_copied"));
      return;
    }
    if (data.mode === "edit" && document.getElementById("vAccId").value === data.id) {
      if (data.password) {
        const pwEl = document.getElementById("vPassword");
        const pwBtn = document.getElementById("btnTogglePwVis");
        pwEl.value = data.password;
        setSecretToggleState(pwEl, pwBtn, true);
      }
      if (data.totp_secret) {
        const totpEl = document.getElementById("vTotpSecret");
        const totpBtn = document.getElementById("btnToggleTotpVis");
        totpEl.value = data.totp_secret;
        setSecretToggleState(totpEl, totpBtn, true);
        sendIpc("totp_preview", { secret: data.totp_secret });
      }
    }
  };

  window.__stormInitStatic = function (boot) {
    staticBoot = boot || null;
    if (boot && boot.app_icon_url) {
      const ti = document.getElementById("titleIcon");
      const bi = document.getElementById("bodyIcon");
      const ai = document.getElementById("aboutIcon");
      if (ti) ti.src = boot.app_icon_url;
      if (bi) bi.src = boot.app_icon_url;
      if (ai) ai.src = boot.app_icon_url;
    }
  };

  window.__stormPatchTelemetry = function (ramMb, threadCount) {
    ensureVisibleIfActive();
    if (appState) {
      appState.ram_mb = ramMb;
      appState.thread_count = threadCount;
    }
    renderTelemetryOnly(ramMb, threadCount);
  };

  window.__stormPatchTotp = function (patch) {
    if (!patch || !patch.account_id) return;
    ensureVisibleIfActive();
    if (appState && appState.accounts) {
      const acc = appState.accounts.find((a) => a.id === patch.account_id);
      if (acc) {
        acc.totp_code = patch.totp_code;
        acc.totp_next_code = patch.totp_next_code;
        acc.totp_window_end_unix = patch.totp_window_end_unix;
      }
    }
    delete totpRefreshRequestedAt[patch.account_id];
    const remMs = totpRemainingMs();
    const secs = Math.max(1, Math.ceil(remMs / 1000));
    const pct = Math.max(0, Math.min(100, (remMs / 30000) * 100));
    const barColor = secs <= 5 ? "#f43f5e" : secs <= 10 ? "#f59e0b" : "#10b981";
    const badgeTxt = `${secs}${tr("secs_short")}`;
    const badgeCls = `totp-timer-badge${secs <= 5 ? " crit" : secs <= 10 ? " warn" : ""}`;
    document.querySelectorAll(`[data-totp-acc="${CSS.escape(patch.account_id)}"]`).forEach((box) => {
      box.setAttribute("data-totp-end", String(patch.totp_window_end_unix || 0));
      const btn = box.querySelector(".totp-code-btn");
      if (btn && patch.totp_code) btn.textContent = patch.totp_code;
      const badge = box.querySelector("[data-totp-secs]");
      if (badge) {
        badge.textContent = badgeTxt;
        badge.className = badgeCls;
      }
      const bar = box.querySelector("[data-totp-bar]");
      applyTotpBarFill(bar, pct, barColor);
    });
  };

  window.__stormNavigate = function (target) {
    if (target === "settings") {
      renderSettingsModal();
      openModalById("settingsModal");
    } else if (target === "accounts" || target === "whenreset" || target === "home" || target === "guide") {
      switchTab(target);
    }
  };

  window.__stormDragState = function (active) {
    const ov = document.getElementById("globalDropOverlay");
    const dz = document.getElementById("backupDropzone");
    if (ov) ov.classList.toggle("hidden", !active);
    if (dz) dz.classList.toggle("drag-over", !!active);
    syncWinMaxSnapRect();
  };

  window.__stormReceiveState = function (payload) {
    appState = payload;
    const wasPaused = !isWindowVisible && !document.hidden;
    if (wasPaused) {
      isWindowVisible = true;
    }
    renderAll(false);
    if (wasPaused) {
      syncTickerActivity();
    } else if (isWindowVisible && !document.hidden) {
      runCountdownTick();
    }
    requestAnimationFrame(() => syncWinMaxSnapRect());
    if (!uiReadySent) {
      uiReadySent = true;
      requestAnimationFrame(() => requestAnimationFrame(() => {
        syncWinMaxSnapRect(true);
        sendIpc("ui_ready");
      }));
    }
  };

  window.__stormToast = function (kind, text) {
    const stack = document.getElementById("toastStack");
    if (!stack) return;
    // Cap visible toast stack at 4 (P2-302)
    while (stack.childElementCount >= 4) {
      stack.firstElementChild.remove();
    }
    const el = document.createElement("div");
    el.className = `toast ${kind || "info"}`;
    el.textContent = text;
    stack.appendChild(el);
    setTimeout(() => {
      el.remove();
    }, 4500);
  };

  window.__stormToastI18n = function (kind, key, args) {
    window.__stormToast(kind, tr(key, args));
  };

  function isElRendered(el) {
    return !!(el && typeof el.getClientRects === "function" && el.getClientRects().length > 0);
  }

  let tickerCacheDirty = true;
  let cachedCountdownNodes = [];
  let cachedPaceNodes = [];
  let cachedTotpNodes = [];
  let lastTickerCacheAt = 0;
  function invalidateTickerCache() {
    tickerCacheDirty = true;
  }
  function ensureTickerCache(nowMs) {
    if (!tickerCacheDirty && nowMs - lastTickerCacheAt < 2500) return;
    tickerCacheDirty = false;
    lastTickerCacheAt = nowMs;
    cachedCountdownNodes = Array.from(document.querySelectorAll("[data-countdown-iso]"));
    cachedPaceNodes = Array.from(document.querySelectorAll("[data-pace-reset-iso]"));
    cachedTotpNodes = Array.from(document.querySelectorAll("[data-totp-acc]"));
  }

  function runCountdownTick() {
    if (!isWindowVisible || document.hidden) return;
    const nowMs = Date.now();
    const nowSec = Math.floor(nowMs / 1000);
    ensureTickerCache(nowMs);
    let crossedZero = false;

    cachedCountdownNodes.forEach((el) => {
      if (!el.isConnected) { tickerCacheDirty = true; return; }
      if (!isElRendered(el)) return;
      const iso = el.getAttribute("data-countdown-iso");
      if (!iso) return;
      const targetMs = Date.parse(iso);
      if (!Number.isNaN(targetMs)) {
        const nowRem = Math.max(0, Math.floor((targetMs - nowMs) / 1000));
        const prevRem = typeof el._prevRemainingSec === "number" ? el._prevRemainingSec : nowRem;
        el._prevRemainingSec = nowRem;
        if (prevRem > 0 && nowRem === 0) {
          crossedZero = true;
        }
      }
      const txt = formatCountdown(iso);
      if (el.textContent !== txt) el.textContent = txt;
    });

    if (crossedZero && nowMs - lastAutoResetRefreshAt >= 15000) {
      lastAutoResetRefreshAt = nowMs;
      sendIpc("refresh_all");
    }

    cachedPaceNodes.forEach((box) => {
      if (!box.isConnected) { tickerCacheDirty = true; return; }
      if (!isElRendered(box)) return;
      const iso = box.getAttribute("data-pace-reset-iso");
      if (!iso) return;
      const targetMs = Date.parse(iso);
      if (Number.isNaN(targetMs)) return;
      const remMs = Math.max(0, targetMs - nowMs);
      const weekMs = 7 * 86400 * 1000;
      const elapsedPct = Math.min(100, Math.max(0, Math.round(((weekMs - remMs) / weekMs) * 100)));
      const pctEl = box.querySelector("[data-pace-elapsed-pct]");
      if (pctEl) {
        const pctTxt = `${elapsedPct}%`;
        if (pctEl.textContent !== pctTxt) pctEl.textContent = pctTxt;
      }
      const marker = box.querySelector("[data-pace-marker]");
      if (marker) {
        const leftTxt = `${elapsedPct}%`;
        if (marker.style.left !== leftTxt) marker.style.left = leftTxt;
      }
    });

    const remMs = totpRemainingMs();
    const secs = Math.max(1, Math.ceil(remMs / 1000));
    const pct = Math.max(0, Math.min(100, (remMs / 30000) * 100));
    const barColor = secs <= 5 ? "#f43f5e" : secs <= 10 ? "#f59e0b" : "#10b981";

    cachedTotpNodes.forEach((box) => {
      if (!box.isConnected) { tickerCacheDirty = true; return; }
      if (!isElRendered(box)) return;
      const accId = box.getAttribute("data-totp-acc");
      if (!accId) return;
      const endSec = parseInt(box.getAttribute("data-totp-end"), 10) || 0;
      if (endSec === 0 || nowSec >= endSec || (endSec - nowSec > 32)) {
        const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
        if (acc && acc.totp_next_code && endSec > 0 && nowSec < endSec + 30) {
          const btn = box.querySelector(".totp-code-btn");
          if (btn && btn.textContent !== acc.totp_next_code) {
            btn.textContent = acc.totp_next_code;
          }
        }
        const lastReq = totpRefreshRequestedAt[accId] || 0;
        if (nowMs - lastReq >= 1200) {
          totpRefreshRequestedAt[accId] = nowMs;
          sendIpc("totp_refresh", { id: accId });
        }
      }
      const badge = box.querySelector("[data-totp-secs]");
      const bar = box.querySelector("[data-totp-bar]");
      if (badge) {
        const badgeTxt = `${secs}${tr("secs_short")}`;
        if (badge.textContent !== badgeTxt) badge.textContent = badgeTxt;
        const cls = `totp-timer-badge${secs <= 5 ? " crit" : secs <= 10 ? " warn" : ""}`;
        if (badge.className !== cls) badge.className = cls;
      }
      applyTotpBarFill(bar, pct, barColor);
    });

    const vModal = document.getElementById("vaultModal");
    if (vModal && !vModal.classList.contains("hidden")) {
      const secVal = document.getElementById("vTotpSecret").value.trim();
      if (secVal) {
        if (modalTotpWindowEnd > 0 && (nowSec >= modalTotpWindowEnd || modalTotpWindowEnd - nowSec > 32)) {
          if (nowMs - modalTotpRefreshRequestedAt >= 1200) {
            modalTotpRefreshRequestedAt = nowMs;
            sendIpc("totp_preview", { secret: secVal });
          }
        }
        updateTotpPreviewBar();
      }
    }
  }

  function syncTickerActivity() {
    const active = isWindowVisible && !document.hidden;
    document.body.classList.toggle("app-hidden", !active);
    if (active) {
      if (!tickerIntervalId) {
        totpRefreshRequestedAt = {};
        modalTotpRefreshRequestedAt = 0;
        runCountdownTick();
        tickerIntervalId = setInterval(runCountdownTick, 200);
      }
    } else if (tickerIntervalId) {
      clearInterval(tickerIntervalId);
      tickerIntervalId = null;
    }
  }

  function ensureVisibleIfActive() {
    if (!document.hidden && !isWindowVisible) {
      isWindowVisible = true;
      syncTickerActivity();
    }
  }

  window.__stormWindowVisibility = function (visible) {
    isWindowVisible = !!visible;
    syncTickerActivity();
    if (isWindowVisible) {
      requestAnimationFrame(() => syncWinMaxSnapRect(true));
    }
  };

  document.addEventListener("visibilitychange", syncTickerActivity);
  window.addEventListener("focus", ensureVisibleIfActive);
  window.addEventListener("pageshow", ensureVisibleIfActive);
  window.addEventListener("resize", ensureVisibleIfActive);
  window.addEventListener("pointerdown", ensureVisibleIfActive, { passive: true });
  window.addEventListener("keydown", ensureVisibleIfActive, { passive: true });
  syncTickerActivity();

  document.addEventListener("mousedown", (e) => {
    if (e.button !== 0 || e.detail !== 1) return;
    if (!e.target.closest("[data-drag-region]") || e.target.closest("button")) return;
    const startX = e.screenX;
    const startY = e.screenY;
    const cleanup = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", cleanup);
    };
    const onMove = (m) => {
      if (Math.hypot(m.screenX - startX, m.screenY - startY) >= 3) {
        cleanup();
        sendIpc("window_drag");
      }
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", cleanup);
  });

  document.addEventListener("dblclick", (e) => {
    if (e.target.closest("[data-drag-region]") && !e.target.closest("button")) {
      sendIpc("window_toggle_maximize");
    }
  });

  function isTypingTarget(el) {
    if (!el || !el.tagName) return false;
    const tag = el.tagName.toLowerCase();
    return tag === "input" || tag === "textarea" || tag === "select" || !!el.isContentEditable;
  }

  function toggleFullscreenMode() {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      sendIpc("window_toggle_fullscreen");
      return;
    }
    if (!document.fullscreenElement && document.documentElement.requestFullscreen) {
      document.documentElement.requestFullscreen().catch(() => {});
      isWindowFullscreen = true;
      document.body.classList.add("storm-fullscreen");
      document.documentElement.dataset.stormFullscreen = "1";
    } else if (document.fullscreenElement && document.exitFullscreen) {
      document.exitFullscreen().catch(() => {});
      isWindowFullscreen = false;
      document.body.classList.remove("storm-fullscreen");
      document.documentElement.dataset.stormFullscreen = "0";
    } else {
      isWindowFullscreen = !isWindowFullscreen;
      document.body.classList.toggle("storm-fullscreen", isWindowFullscreen);
      document.documentElement.dataset.stormFullscreen = isWindowFullscreen ? "1" : "0";
    }
  }

  function stepUiScale(delta) {
    if (!appState || !appState.settings) return;
    const steps = ["75", "85", "100", "115", "125", "150", "175", "200"];
    if (delta === 0) {
      updateLiveSettings({ scale: "100" });
      return;
    }
    const curRaw = String(appState.settings.scale || "100");
    let idx = steps.indexOf(curRaw);
    if (idx < 0) idx = steps.indexOf("100");
    const nextIdx = Math.max(0, Math.min(steps.length - 1, idx + delta));
    updateLiveSettings({ scale: steps[nextIdx] });
  }

  document.addEventListener("keydown", (e) => {
    const inEditable = isTypingTarget(e.target);
    const anyModalOpen = ALL_MODAL_IDS.concat(["oauthModal"]).some((id) => {
      const el = document.getElementById(id);
      return el && !el.classList.contains("hidden");
    });

    // Law 77: Universal F11 fullscreen toggle / exact restore
    if (e.key === "F11" || e.code === "F11") {
      e.preventDefault();
      toggleFullscreenMode();
      return;
    }
    if (e.key === "Escape") {
      if (!closeTopmostModal() && isWindowFullscreen) {
        if (window.ipc && typeof window.ipc.postMessage === "function") {
          sendIpc("window_exit_fullscreen");
        } else {
          toggleFullscreenMode();
        }
      }
      return;
    }
    if (e.key === "F1") {
      e.preventDefault();
      closeTopmostModal();
      switchTab("guide");
      return;
    }
    if (e.key === "F5") {
      e.preventDefault();
      sendIpc("refresh_all");
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.altKey) {
      const code = e.code || "";
      const k = (e.key || "").toLowerCase();
      if (code === "KeyK" || k === "k") {
        e.preventDefault();
        closeTopmostModal();
        openCmdPalette();
        return;
      }
      if (code === "KeyF" || k === "f") {
        e.preventDefault();
        closeTopmostModal();
        switchTab("accounts");
        const sInp = document.getElementById("accountSearchInput");
        if (sInp) {
          sInp.focus();
          sInp.select();
        }
        return;
      }
      if (code === "KeyB" || k === "b") {
        e.preventDefault();
        toggleSidebarPanel();
        return;
      }
      if (code === "KeyR" || k === "r") {
        e.preventDefault();
        sendIpc("refresh_all");
        return;
      }
      if (code === "Comma" || e.key === ",") {
        e.preventDefault();
        renderSettingsModal();
        openModalById("settingsModal");
        return;
      }
      if (code === "Equal" || code === "NumpadAdd" || e.key === "+" || e.key === "=") {
        e.preventDefault();
        stepUiScale(1);
        return;
      }
      if (code === "Minus" || code === "NumpadSubtract" || e.key === "-") {
        e.preventDefault();
        stepUiScale(-1);
        return;
      }
      if (code === "Digit0" || code === "Numpad0" || e.key === "0") {
        e.preventDefault();
        stepUiScale(0);
        return;
      }
      if (!anyModalOpen) {
        if (code === "Digit1") { e.preventDefault(); switchTab("home"); return; }
        if (code === "Digit2") { e.preventDefault(); switchTab("accounts"); return; }
        if (code === "Digit3") { e.preventDefault(); switchTab("whenreset"); return; }
        if (code === "Digit4") { e.preventDefault(); switchTab("guide"); return; }
      }
    }
    if (e.altKey && !e.ctrlKey && !e.metaKey && !anyModalOpen) {
      const structMap = { Digit1: "s1", Digit2: "s2", Digit3: "s3", Digit4: "s4", Digit5: "s5" };
      if (structMap[e.code]) {
        e.preventDefault();
        updateLiveSettings({ nav_structure: structMap[e.code] });
        renderQuickStrip();
        return;
      }
    }
    if (!inEditable && !anyModalOpen && !e.ctrlKey && !e.metaKey && !e.altKey) {
      if (e.key === "/") { e.preventDefault(); openCmdPalette(); return; }
      if (e.key === "?") { e.preventDefault(); switchTab("guide"); return; }
      if (e.key === "1") { switchTab("home"); return; }
      if (e.key === "2") { switchTab("accounts"); return; }
      if (e.key === "3") { switchTab("whenreset"); return; }
      if (e.key === "4") { switchTab("guide"); return; }
    }
    if (activeMainTab === "guide" && (e.key === "ArrowRight" || e.key === "ArrowLeft") && !anyModalOpen && !inEditable && window.STORM_GUIDE) {
      e.preventDefault();
      window.STORM_GUIDE.step(e.key === "ArrowRight" ? 1 : -1, guideAdapter());
    }
  });

  // Click-outside closes modals safely (pointerdown + click on backdrop itself - Law #55)
  document.querySelectorAll(".modal-backdrop").forEach((backdrop) => {
    let startedOutside = false;
    backdrop.addEventListener("pointerdown", (e) => {
      startedOutside = e.target === backdrop;
    });
    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop && startedOutside) {
        if (backdrop.id === "oauthModal") {
          sendIpc("oauth_cancel");
        } else {
          closeModalById(backdrop.id);
        }
      }
      startedOutside = false;
    });
  });

  // Resizable Settings modal handles (Law #28, STORM READER parity)
  (function initSettingsModalResize() {
    const card = document.getElementById("settingsModalCard");
    if (!card) return;
    card.querySelectorAll(".m-resize").forEach((handle) => {
      handle.addEventListener("pointerdown", (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        const dir = handle.getAttribute("data-resize") || "se";
        const isRtl = document.documentElement.dir === "rtl";
        const startX = ev.clientX;
        const startY = ev.clientY;
        const rect = card.getBoundingClientRect();
        const startW = rect.width;
        const startH = rect.height;
        const onMove = (m) => {
          const scale = (appState && appState.settings && appState.settings.scale !== "auto")
            ? (parseInt(appState.settings.scale, 10) || 100) / 100
            : 1;
          const dx = (m.clientX - startX) / scale;
          const dy = (m.clientY - startY) / scale;
          const vw = window.innerWidth / scale;
          const vh = window.innerHeight / scale;
          const minW = Math.min(540, Math.max(320, vw - 24));
          const minH = Math.min(420, Math.max(320, vh - 24));
          const limW = Math.max(minW, vw - 32);
          const limH = Math.max(minH, vh - 32);
          let nw = startW / scale;
          let nh = startH / scale;
          if (dir === "se" && isRtl) nw = startW / scale - dx * 2;
          else if (dir.includes("e")) nw = startW / scale + dx * 2;
          else if (dir.includes("w")) nw = startW / scale - dx * 2;
          if (dir.includes("s")) nh = startH / scale + dy * 2;
          else if (dir.includes("n")) nh = startH / scale - dy * 2;
          nw = Math.round(Math.max(minW, Math.min(limW, nw)));
          nh = Math.round(Math.max(minH, Math.min(limH, nh)));
          card.style.width = `${nw}px`;
          card.style.height = `${nh}px`;
        };
        const onUp = () => {
          window.removeEventListener("pointermove", onMove);
          window.removeEventListener("pointerup", onUp);
          const finalRect = card.getBoundingClientRect();
          updateLiveSettings({
            settings_modal_w: Math.round(finalRect.width),
            settings_modal_h: Math.round(finalRect.height)
          });
        };
        window.addEventListener("pointermove", onMove);
        window.addEventListener("pointerup", onUp);
      });
    });
  })();

  // Prevent mid-click PushState innerHTML wipes from swallowing clicks on Accounts/Hero/Sidebar actions (P0-907)
  function releaseInteractivePointerGuard() {
    if (pointerPressSafetyTimer) {
      clearTimeout(pointerPressSafetyTimer);
      pointerPressSafetyTimer = null;
    }
    if (!pointerPressedInteractive) return;
    setTimeout(() => {
      pointerPressedInteractive = false;
      if (pendingRenderAfterPointer) {
        pendingRenderAfterPointer = false;
        renderAll(false);
      }
    }, 0);
  }

  document.addEventListener("pointerdown", (e) => {
    const t = e.target instanceof Element ? e.target : e.target && e.target.parentElement;
    if (t && t.closest("#accountsGrid, #heroCard, #sidebarAccounts, #quickStrip")) {
      pointerPressedInteractive = true;
      if (pointerPressSafetyTimer) clearTimeout(pointerPressSafetyTimer);
      pointerPressSafetyTimer = setTimeout(() => {
        pointerPressedInteractive = false;
        pointerPressSafetyTimer = null;
        if (pendingRenderAfterPointer) {
          pendingRenderAfterPointer = false;
          renderAll(false);
        }
      }, 2500);
    }
  }, { capture: true, passive: true });
  window.addEventListener("pointerup", releaseInteractivePointerGuard, { capture: true, passive: true });
  window.addEventListener("pointercancel", releaseInteractivePointerGuard, { capture: true, passive: true });
  window.addEventListener("blur", releaseInteractivePointerGuard);

  document.addEventListener("click", (e) => {
    const targetEl = e.target instanceof Element ? e.target : e.target && e.target.parentElement;
    if (!targetEl) return;
    const navBtn = targetEl.closest("[data-tab]");
    if (navBtn) {
      switchTab(navBtn.getAttribute("data-tab"));
      return;
    }

    const selAcc = targetEl.closest("[data-select-acc]");
    if (selAcc) {
      sendIpc("select_account", { id: selAcc.getAttribute("data-select-acc") });
      switchTab("home");
      return;
    }

    const timersBtn = targetEl.closest("[data-timers-acc]");
    if (timersBtn) {
      openTimersModal(timersBtn.getAttribute("data-timers-acc"));
      return;
    }

    const vaultBtn = targetEl.closest("[data-vault-acc]");
    if (vaultBtn) {
      openVaultModal(vaultBtn.getAttribute("data-vault-acc"));
      return;
    }

    const copyLoginBtn = targetEl.closest("[data-copy-login]");
    if (copyLoginBtn) {
      const accId = copyLoginBtn.getAttribute("data-copy-login");
      const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
      if (acc) {
        sendIpc("copy_text", { text: acc.vault_login || acc.email || "" });
        window.__stormToast("success", tr("vault_copied"));
      }
      return;
    }

    const copyRecoveryBtn = targetEl.closest("[data-copy-recovery]");
    if (copyRecoveryBtn) {
      const accId = copyRecoveryBtn.getAttribute("data-copy-recovery");
      const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
      if (acc && acc.recovery_email) {
        sendIpc("copy_text", { text: acc.recovery_email });
        window.__stormToast("success", tr("vault_copied"));
      }
      return;
    }

    const peekBtn = targetEl.closest("[data-peek-pw]");
    if (peekBtn) {
      const accId = peekBtn.getAttribute("data-peek-pw");
      if (peekPasswords[accId]) {
        clearTimeout(peekPasswords[accId].timer);
        delete peekPasswords[accId];
        patchVaultPasswordPeek(accId);
      } else {
        sendIpc("vault_reveal", { id: accId, field: "password", mode: "peek" });
      }
      return;
    }

    const copyPwBtn = targetEl.closest("[data-copy-pw]");
    if (copyPwBtn) {
      sendIpc("vault_reveal", { id: copyPwBtn.getAttribute("data-copy-pw"), field: "password", mode: "copy_password" });
      return;
    }

    const copyTotpBtn = targetEl.closest("[data-copy-totp]");
    if (copyTotpBtn) {
      const accId = copyTotpBtn.getAttribute("data-copy-totp");
      const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
      if (acc && acc.totp_code) {
        const nowSec = Math.floor(Date.now() / 1000);
        const endSec = acc.totp_window_end_unix || 0;
        const secs = totpSecsRemaining();
        if (endSec > 0 && nowSec >= endSec) {
          if (nowSec < endSec + 30 && acc.totp_next_code) {
            sendIpc("copy_text", { text: acc.totp_next_code.replace(/\s+/g, ""), sensitive: true });
            window.__stormToast("success", tr("vault_copied"));
          } else {
            sendIpc("totp_refresh", { id: accId });
          }
        } else if (secs <= 2 && acc.totp_next_code) {
          const nextRaw = acc.totp_next_code.replace(/\s+/g, "");
          setTimeout(() => {
            sendIpc("copy_text", { text: nextRaw, sensitive: true });
            window.__stormToast("success", tr("vault_smart_wait"));
          }, secs * 1000 + 150);
        } else {
          sendIpc("copy_text", { text: acc.totp_code.replace(/\s+/g, ""), sensitive: true });
          window.__stormToast("success", tr("vault_copied"));
        }
      }
      return;
    }

    const filterBtn = targetEl.closest("[data-acc-filter]");
    if (filterBtn) {
      accountFilterMode = filterBtn.getAttribute("data-acc-filter") || "all";
      renderAccountsTab();
      return;
    }

    const launchEcoBtn = targetEl.closest("[data-launch-eco]");
    if (launchEcoBtn) {
      sendIpc("launch_ecosystem_app", { slug: launchEcoBtn.getAttribute("data-launch-eco") });
      return;
    }

    if (targetEl.closest("#btnBestSwitchHome") || targetEl.closest("#btnSelectBestAccounts")) {
      sendIpc("select_best_account");
      switchTab("home");
      return;
    }

    const copyKeyBtn = targetEl.closest("[data-copy-totp-key]");
    if (copyKeyBtn) {
      sendIpc("vault_reveal", { id: copyKeyBtn.getAttribute("data-copy-totp-key"), field: "totp_secret", mode: "copy_totp_secret" });
      return;
    }

    const sortBtn = targetEl.closest("[data-sort-mode]");
    if (sortBtn) {
      cycleAccountSort(sortBtn.getAttribute("data-sort-mode"));
      return;
    }

    const expPresetBtn = targetEl.closest("[data-exp-days]");
    if (expPresetBtn) {
      const days = parseInt(expPresetBtn.getAttribute("data-exp-days"), 10) || 0;
      const d = new Date(Date.now() + days * 86400000);
      const pad = (v) => String(v).padStart(2, "0");
      document.getElementById("vExpiresAt").value = `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
      return;
    }

    const pwRemindPresetBtn = targetEl.closest("[data-pw-remind-days]");
    if (pwRemindPresetBtn) {
      const days = parseInt(pwRemindPresetBtn.getAttribute("data-pw-remind-days"), 10) || 0;
      const d = new Date(Date.now() + days * 86400000);
      const pad = (v) => String(v).padStart(2, "0");
      document.getElementById("vPasswordRemind").value = `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
      return;
    }

    const refAcc = targetEl.closest("[data-refresh-acc]");
    if (refAcc) {
      sendIpc("refresh_account", { id: refAcc.getAttribute("data-refresh-acc") });
      return;
    }

    const delAcc = targetEl.closest("[data-delete-acc]");
    if (delAcc) {
      const id = delAcc.getAttribute("data-delete-acc");
      const acc = appState && (appState.accounts || []).find((a) => a.id === id);
      pendingDeleteAccountId = id;
      const nameEl = document.getElementById("deleteConfirmName");
      if (nameEl) nameEl.textContent = (acc && acc.effective_label) || "STORM LIMITS";
      openModalById("deleteConfirmModal");
      return;
    }

    const renAcc = targetEl.closest("[data-rename-acc]");
    if (renAcc) {
      document.getElementById("renameAccId").value = renAcc.getAttribute("data-rename-acc");
      document.getElementById("renameInput").value = renAcc.getAttribute("data-alias") || "";
      openModalById("renameModal");
      document.getElementById("renameInput").focus();
      return;
    }

    const openUrlBtn = targetEl.closest("[data-open-url]");
    if (openUrlBtn) {
      sendIpc("open_url", { url: openUrlBtn.getAttribute("data-open-url") });
      return;
    }

    const closeMod = targetEl.closest("[data-close-modal]");
    if (closeMod) {
      closeModalById(closeMod.getAttribute("data-close-modal"));
      return;
    }

    const themeBtn = targetEl.closest("button[data-theme]");
    if (themeBtn) {
      previewHover.theme = null;
      updateLiveSettings({ theme: themeBtn.getAttribute("data-theme") });
      applyAppearancePreview();
      return;
    }

    const accentBtn = targetEl.closest("button[data-accent]");
    if (accentBtn) {
      previewHover.accent = null;
      updateLiveSettings({ accent: accentBtn.getAttribute("data-accent") });
      applyAppearancePreview();
      return;
    }

    const fontBtn = targetEl.closest("button[data-font]");
    if (fontBtn) {
      previewHover.font = null;
      updateLiveSettings({ font: fontBtn.getAttribute("data-font") });
      renderSettingsModal();
      return;
    }

    const navStructBtn = targetEl.closest("button[data-nav-struct]");
    if (navStructBtn) {
      updateLiveSettings({ nav_structure: navStructBtn.getAttribute("data-nav-struct") });
      renderSettingsModal();
      renderQuickStrip();
      return;
    }

    const iconPackBtn = targetEl.closest("button[data-icon-pack]");
    if (iconPackBtn) {
      updateLiveSettings({ icon_pack: iconPackBtn.getAttribute("data-icon-pack") });
      renderSettingsModal();
      return;
    }

    const layoutViewBtn = targetEl.closest("button[data-layout-view]");
    if (layoutViewBtn) {
      updateLiveSettings({ layout_view: layoutViewBtn.getAttribute("data-layout-view") });
      renderSettingsModal();
      return;
    }

    const cmdBtn = targetEl.closest("[data-cmd-idx]");
    if (cmdBtn) {
      const idx = parseInt(cmdBtn.getAttribute("data-cmd-idx"), 10);
      const item = cmdPaletteItems[idx];
      closeModalById("cmdPaletteModal", true);
      if (item && typeof item.run === "function") item.run();
      return;
    }

    const stTabBtn = targetEl.closest("[data-settings-tab]");
    if (stTabBtn) {
      switchSettingsTab(stTabBtn.getAttribute("data-settings-tab"));
      return;
    }

    const mirBtn = targetEl.closest("[data-umir]");
    if (mirBtn && !mirBtn.disabled) {
      activeUpdateMirror = mirBtn.getAttribute("data-umir") || "storm";
      renderUpdateModalMirror();
      return;
    }

    if (targetEl.id === "btnHeroGoogle" || targetEl.closest("#btnAddGoogleSidebar") || targetEl.closest("#btnAddGoogleAccounts")) {
      sendIpc("oauth_start");
      return;
    }

    if (targetEl.id === "btnHeroManual" || targetEl.closest("#btnAddManualSidebar") || targetEl.closest("#btnAddManualAccounts")) {
      document.getElementById("manualForm").reset();
      stormSyncAllSelects();
      openModalById("manualModal");
      document.getElementById("mLabel").focus();
    }
  });

  document.getElementById("t5hHours").addEventListener("input", sync5hDateFromInputs);
  document.getElementById("t5hMins").addEventListener("input", sync5hDateFromInputs);
  document.getElementById("tWeekDays").addEventListener("input", syncWeekDateFromInputs);
  document.getElementById("tWeekHours").addEventListener("input", syncWeekDateFromInputs);

  document.getElementById("timersForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const accId = document.getElementById("tAccId").value;
    const d5Val = document.getElementById("t5hDate").value;
    const dwVal = document.getElementById("tWeekDate").value;
    const r5Iso = d5Val ? new Date(d5Val).toISOString() : null;
    const rwIso = dwVal ? new Date(dwVal).toISOString() : null;
    sendIpc("set_account_timers", {
      id: accId,
      five_hour_reset_iso: r5Iso,
      five_hour_percent: parseFloat(document.getElementById("t5hRem").value) || 0,
      weekly_reset_iso: rwIso,
      weekly_percent: parseFloat(document.getElementById("tWeekRem").value) || 0
    });
    closeModalById("timersModal");
  });

  document.getElementById("btnResetTimersApi").addEventListener("click", () => {
    const accId = document.getElementById("tAccId").value;
    if (accId) {
      sendIpc("clear_account_timers", { id: accId });
    }
    closeModalById("timersModal");
  });

  document.getElementById("btnTogglePwVis").addEventListener("click", () => {
    const el = document.getElementById("vPassword");
    const btn = document.getElementById("btnTogglePwVis");
    const accId = document.getElementById("vAccId").value;
    const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
    if (el.type === "password" && !el.value && acc && acc.has_password) {
      sendIpc("vault_reveal", { id: accId, field: "password", mode: "edit" });
    } else {
      setSecretToggleState(el, btn, el.type === "password");
    }
  });

  document.getElementById("btnToggleTotpVis").addEventListener("click", () => {
    const el = document.getElementById("vTotpSecret");
    const btn = document.getElementById("btnToggleTotpVis");
    const accId = document.getElementById("vAccId").value;
    const acc = appState && (appState.accounts || []).find((a) => a.id === accId);
    if (el.type === "password" && !el.value && acc && acc.has_totp_secret) {
      sendIpc("vault_reveal", { id: accId, field: "totp_secret", mode: "edit" });
    } else {
      setSecretToggleState(el, btn, el.type === "password");
    }
  });

  document.getElementById("btnClearPwRemind").addEventListener("click", () => {
    document.getElementById("vPasswordRemind").value = "";
  });

  document.getElementById("btnClearExpDate").addEventListener("click", () => {
    document.getElementById("vExpiresAt").value = "";
  });

  document.getElementById("vTotpSecret").addEventListener("input", (e) => {
    const val = e.target.value.trim();
    if (!val) {
      document.getElementById("vTotpPreviewBox").classList.add("hidden");
      modalTotpWindowEnd = 0;
      modalTotpRefreshRequestedAt = 0;
      return;
    }
    modalTotpRefreshRequestedAt = Date.now();
    sendIpc("totp_preview", { secret: val });
  });

  document.getElementById("vaultForm").addEventListener("submit", (e) => {
    e.preventDefault();
    const vTierEl = document.getElementById("vTier");
    sendIpc("save_account_vault", {
      id: document.getElementById("vAccId").value,
      login: document.getElementById("vLogin").value,
      custom_tier: vTierEl ? vTierEl.value : "",
      recovery_email: document.getElementById("vRecoveryEmail").value,
      password: document.getElementById("vPassword").value,
      clear_password: document.getElementById("vClearPw").checked,
      password_remind_at: document.getElementById("vPasswordRemind").value,
      totp_secret: document.getElementById("vTotpSecret").value,
      clear_totp: document.getElementById("vClearTotp").checked,
      expires_at: document.getElementById("vExpiresAt").value,
      comment: document.getElementById("vComment").value
    });
  });

  document.getElementById("btnConfirmDelete").addEventListener("click", () => {
    const id = pendingDeleteAccountId;
    closeModalById("deleteConfirmModal", true);
    if (id) {
      if (peekPasswords[id] && peekPasswords[id].timer) {
        clearTimeout(peekPasswords[id].timer);
      }
      delete peekPasswords[id];
      sendIpc("delete_account", { id });
    }
  });

  document.getElementById("btnWinMin").addEventListener("click", () => sendIpc("window_minimize"));
  document.getElementById("btnWinMax").addEventListener("click", () => sendIpc("window_toggle_maximize"));
  document.getElementById("btnWinClose").addEventListener("click", () => sendIpc("window_hide_to_tray"));
  document.getElementById("btnCompact").addEventListener("click", () => sendIpc("window_toggle_compact"));

  window.addEventListener("resize", () => requestAnimationFrame(syncWinMaxSnapRect));
  if (typeof ResizeObserver === "function") {
    const snapRo = new ResizeObserver(() => requestAnimationFrame(syncWinMaxSnapRect));
    const tbEl = document.getElementById("titlebar");
    const maxEl = document.getElementById("btnWinMax");
    if (tbEl) snapRo.observe(tbEl);
    if (maxEl) snapRo.observe(maxEl);
  }
  requestAnimationFrame(syncWinMaxSnapRect);
  const btnCmdPal = document.getElementById("btnCmdPalette");
  if (btnCmdPal) btnCmdPal.addEventListener("click", () => openCmdPalette());
  const cmdPalInp = document.getElementById("cmdPaletteInput");
  if (cmdPalInp) {
    cmdPalInp.addEventListener("input", (e) => {
      cmdPaletteIndex = 0;
      cmdPaletteItems = buildCmdPaletteItems(e.target.value || "");
      renderCmdPaletteList();
    });
    cmdPalInp.addEventListener("keydown", (e) => {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        if (cmdPaletteItems.length > 0) {
          cmdPaletteIndex = (cmdPaletteIndex + 1) % cmdPaletteItems.length;
          renderCmdPaletteList();
        }
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        if (cmdPaletteItems.length > 0) {
          cmdPaletteIndex = (cmdPaletteIndex - 1 + cmdPaletteItems.length) % cmdPaletteItems.length;
          renderCmdPaletteList();
        }
      } else if (e.key === "Enter") {
        e.preventDefault();
        const item = cmdPaletteItems[cmdPaletteIndex];
        closeModalById("cmdPaletteModal", true);
        if (item && typeof item.run === "function") item.run();
      }
    });
  }
  document.getElementById("btnRefreshAll").addEventListener("click", () => sendIpc("refresh_all"));
  document.getElementById("btnSettings").addEventListener("click", () => {
    renderSettingsModal();
    openModalById("settingsModal");
  });
  document.getElementById("btnCancelOAuth").addEventListener("click", () => sendIpc("oauth_cancel"));
  document.getElementById("btnBannerRefresh").addEventListener("click", () => sendIpc("refresh_all"));
  document.getElementById("btnBannerOpenWr").addEventListener("click", () => sendIpc("open_url", { url: whenResetUrl() }));
  document.getElementById("btnBannerDismiss").addEventListener("click", () => {
    if (appState && appState.whenreset) {
      appState.whenreset.is_new_unseen = false;
      appState.whenreset.is_recent_alert = false;
    }
    const banner = document.getElementById("globalAlertBanner");
    if (banner) banner.classList.add("hidden");
    document.querySelectorAll('[data-wr-nav-dot="1"]').forEach((d) => d.classList.add("hidden"));
    sendIpc("ack_global_reset");
  });
  document.getElementById("btnWrOpenSite").addEventListener("click", () => sendIpc("open_url", { url: whenResetUrl() }));
  document.getElementById("btnWrForceRefresh").addEventListener("click", () => sendIpc("refresh_whenreset"));
  const btnRefEco = document.getElementById("btnRefreshEcosystem");
  if (btnRefEco) btnRefEco.addEventListener("click", () => sendIpc("refresh_ecosystem_apps"));
  const searchInp = document.getElementById("accountSearchInput");
  if (searchInp) {
    searchInp.addEventListener("input", (e) => {
      accountSearchQuery = e.target.value || "";
      renderAccountsTab();
    });
  }

  document.getElementById("manualForm").addEventListener("submit", (e) => {
    e.preventDefault();
    sendIpc("add_manual_account", {
      label: document.getElementById("mLabel").value,
      email: document.getElementById("mEmail").value,
      tier: document.getElementById("mTier").value,
      five_hour_minutes: parseInt(document.getElementById("m5hMins").value, 10) || 180,
      five_hour_percent: parseFloat(document.getElementById("m5hRem").value) || 0,
      weekly_hours: parseInt(document.getElementById("mWeekHours").value, 10) || 96,
      weekly_percent: parseFloat(document.getElementById("mWeekRem").value) || 0
    });
    document.getElementById("manualForm").reset();
    stormSyncAllSelects();
    closeModalById("manualModal");
  });

  document.getElementById("renameForm").addEventListener("submit", (e) => {
    e.preventDefault();
    sendIpc("rename_account", {
      id: document.getElementById("renameAccId").value,
      alias: document.getElementById("renameInput").value
    });
    closeModalById("renameModal");
  });

  function isSidebarVisuallyCollapsed(settings) {
    if (!settings) {
      return document.body.classList.contains("sidebar-collapsed") || document.body.getAttribute("data-icon-only") === "1";
    }
    const navStruct = settings.nav_structure || "s1";
    if (navStruct === "s1") {
      return Boolean(settings.sidebar_collapsed || settings.icon_only_nav);
    }
    return Boolean(settings.icon_only_nav);
  }

  function toggleSidebarPanel() {
    if (!appState || !appState.settings) {
      const collapsedNow = isSidebarVisuallyCollapsed(null);
      if (collapsedNow) {
        document.body.classList.remove("sidebar-collapsed");
        document.body.setAttribute("data-icon-only", "0");
      } else {
        document.body.classList.add("sidebar-collapsed");
        document.body.setAttribute("data-icon-only", "0");
      }
      const sbBtn = document.getElementById("btnToggleSidebar");
      if (sbBtn) {
        sbBtn.classList.toggle("active", !collapsedNow);
        sbBtn.setAttribute("aria-expanded", String(collapsedNow));
      }
      requestAnimationFrame(() => syncWinMaxSnapRect());
      return;
    }
    const navStruct = appState.settings.nav_structure || "s1";
    if (navStruct === "s1") {
      if (isSidebarVisuallyCollapsed(appState.settings)) {
        // DEF-022: Expanding MUST clear BOTH sidebar_collapsed AND icon_only_nav so sidebar is never trapped narrow!
        updateLiveSettings({ sidebar_collapsed: false, icon_only_nav: false });
      } else {
        // Collapse cleanly to 58px icon rail locally without forcing icon_only_nav across sibling apps
        updateLiveSettings({ sidebar_collapsed: true, icon_only_nav: false });
      }
    } else {
      updateLiveSettings({ icon_only_nav: !appState.settings.icon_only_nav });
    }
  }

  document.getElementById("btnToggleSidebar").addEventListener("click", toggleSidebarPanel);

  (function bindSidebarResizer() {
    const resizer = document.getElementById("sidebarResizer");
    const sidebar = document.getElementById("sidebar");
    if (!resizer || !sidebar) return;
    let dragging = false;
    let startX = 0;
    let startW = SIDEBAR_WIDTH_DEFAULT;
    let lastW = SIDEBAR_WIDTH_DEFAULT;
    let isRtl = false;

    const applyLiveW = (w) => {
      lastW = clampSidebarWidth(w);
      document.documentElement.style.setProperty("--sidebar-width", `${lastW}px`);
    };

    resizer.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      dragging = true;
      startX = e.clientX;
      startW = sidebar.getBoundingClientRect().width || SIDEBAR_WIDTH_DEFAULT;
      lastW = clampSidebarWidth(startW);
      isRtl = document.documentElement.dir === "rtl";
      document.body.classList.add("sidebar-resizing");
      resizer.classList.add("dragging");
      e.preventDefault();
    });

    window.addEventListener("mousemove", (e) => {
      if (!dragging) return;
      const dx = isRtl ? (startX - e.clientX) : (e.clientX - startX);
      applyLiveW(startW + dx);
    });

    window.addEventListener("mouseup", () => {
      if (!dragging) return;
      dragging = false;
      document.body.classList.remove("sidebar-resizing");
      resizer.classList.remove("dragging");
      if (appState) {
        updateLiveSettings({ sidebar_width: lastW });
      }
    });

    resizer.addEventListener("dblclick", () => {
      sidebar.style.transition = "none";
      applyLiveW(SIDEBAR_WIDTH_DEFAULT);
      void sidebar.offsetWidth;
      sidebar.style.transition = "";
      if (appState) {
        updateLiveSettings({ sidebar_width: SIDEBAR_WIDTH_DEFAULT });
      }
    });

    resizer.addEventListener("keydown", (e) => {
      const step = e.shiftKey ? 24 : 12;
      const rtl = document.documentElement.dir === "rtl";
      const cur = sidebar.getBoundingClientRect().width || SIDEBAR_WIDTH_DEFAULT;
      if (e.key === "ArrowRight") {
        applyLiveW(cur + (rtl ? -step : step));
        if (appState) updateLiveSettings({ sidebar_width: lastW });
        e.preventDefault();
      } else if (e.key === "ArrowLeft") {
        applyLiveW(cur + (rtl ? step : -step));
        if (appState) updateLiveSettings({ sidebar_width: lastW });
        e.preventDefault();
      } else if (e.key === "Home") {
        applyLiveW(SIDEBAR_WIDTH_DEFAULT);
        if (appState) updateLiveSettings({ sidebar_width: SIDEBAR_WIDTH_DEFAULT });
        e.preventDefault();
      }
    });
  })();
  const updPillBtn = document.getElementById("btnUpdatePill");
  if (updPillBtn) {
    updPillBtn.addEventListener("click", () => {
      if (activeUpdateInfo && activeUpdateInfo.has_update) openUpdateModal(activeUpdateInfo);
    });
  }
  const btnOpenDir = document.getElementById("btnOpenDataDir");
  if (btnOpenDir) btnOpenDir.addEventListener("click", () => sendIpc("open_data_dir"));
  const btnExpBak = document.getElementById("btnExportBackup");
  if (btnExpBak) btnExpBak.addEventListener("click", () => sendIpc("export_backup"));
  const btnImpBak = document.getElementById("btnImportBackup");
  if (btnImpBak) btnImpBak.addEventListener("click", () => sendIpc("import_backup"));
  document.getElementById("btnCheckUpdatesAbout").addEventListener("click", () => {
    if (isCheckingUpdates) return;
    setCheckUpdatesBusy(true);
    sendIpc("check_updates", { manual: true });
  });
  const btnRetryUpd = document.getElementById("btnRetryUpdateCheck");
  if (btnRetryUpd) {
    btnRetryUpd.addEventListener("click", () => {
      closeModalById("updateErrorModal", true);
      setCheckUpdatesBusy(true);
      sendIpc("check_updates", { manual: true });
    });
  }
  function clearErrorToasts() {
    const stack = document.getElementById("toastStack");
    if (!stack) return;
    stack.querySelectorAll(".toast.error").forEach((el) => el.remove());
  }

  function triggerUpdateDownload(mirrorOverride) {
    if (!activeUpdateInfo || isUpdateBusyStage()) return;
    clearErrorToasts();
    if (mirrorOverride === "github" || mirrorOverride === "storm") {
      activeUpdateMirror = mirrorOverride;
    }
    window.__stormOnUpdateState({
      stage: "connecting",
      mirror: activeUpdateMirror,
      downloaded: 0,
      total: activeUpdateMirror === "storm"
        ? (activeUpdateInfo.sgw_asset_size || activeUpdateInfo.asset_size || 0)
        : (activeUpdateInfo.github_asset_size || activeUpdateInfo.asset_size || 0),
      pct: 0,
      speed_bps: 0,
      eta_secs: null,
      error_key: null,
      error_args: {},
      can_switch_mirror: false,
      alt_mirror: null
    });
    sendIpc("download_update", { mirror: activeUpdateMirror === "github" ? "github" : "sgw" });
  }
  document.getElementById("btnStartUpdate").addEventListener("click", () => {
    triggerUpdateDownload();
  });
  const btnSwitchRetry = document.getElementById("btnSwitchMirrorRetry");
  if (btnSwitchRetry) {
    btnSwitchRetry.addEventListener("click", () => {
      const alt = btnSwitchRetry.dataset.altMirror;
      if (alt) triggerUpdateDownload(alt);
    });
  }
  const btnLaterUpd = document.getElementById("btnLaterUpdate");
  if (btnLaterUpd) {
    btnLaterUpd.addEventListener("click", () => {
      if (updateState && (updateState.stage === "connecting" || updateState.stage === "downloading")) {
        sendIpc("cancel_update");
        return;
      }
      if (!isUpdateBusyStage()) {
        closeModalById("updateModal");
      }
    });
  }
  document.getElementById("btnSkipUpdate").addEventListener("click", () => {
    if (isUpdateBusyStage()) return;
    if (activeUpdateInfo && activeUpdateInfo.latest_version) {
      sendIpc("skip_update_version", { version: activeUpdateInfo.latest_version });
    }
    const pill = document.getElementById("btnUpdatePill");
    if (pill) pill.classList.add("hidden");
    closeModalById("updateModal");
  });
  document.getElementById("btnOpenReleasePage").addEventListener("click", () => {
    if (!activeUpdateInfo) return;
    const url = activeUpdateMirror === "storm"
      ? (activeUpdateInfo.sgw_release_url || activeUpdateInfo.release_url)
      : (activeUpdateInfo.github_release_url || activeUpdateInfo.release_url);
    if (url) sendIpc("open_url", { url });
  });
  document.getElementById("btnConfirmExit").addEventListener("click", () => {
    closeModalById("exitConfirmModal", true);
    sendIpc("win_quit");
  });

  document.getElementById("setLang").addEventListener("change", (e) => {
    updateLiveSettings({ language: e.target.value });
  });
  document.getElementById("setScale").addEventListener("change", (e) => updateLiveSettings({ scale: e.target.value }));
  document.getElementById("setRefresh").addEventListener("change", (e) => updateLiveSettings({ refresh_interval_secs: parseInt(e.target.value, 10) || 180 }));
  document.getElementById("setAlwaysOnTop").addEventListener("change", (e) => updateLiveSettings({ always_on_top: e.target.checked }));
  document.getElementById("setCloseToTray").addEventListener("change", (e) => updateLiveSettings({ close_to_tray: e.target.checked }));
  document.getElementById("setAutoCheckUpdates").addEventListener("change", (e) => updateLiveSettings({ auto_check_updates: e.target.checked }));
  const sepEl = document.getElementById("setSyncEcosystemProfile");
  if (sepEl) sepEl.addEventListener("change", (e) => updateLiveSettings({ sync_ecosystem_profile: e.target.checked }));
  const rmEl = document.getElementById("setReducedMotion");
  if (rmEl) rmEl.addEventListener("change", (e) => updateLiveSettings({ reduced_motion: e.target.checked }));
  const norEl = document.getElementById("setNotifyOnReset");
  if (norEl) norEl.addEventListener("change", (e) => updateLiveSettings({ notify_on_reset: e.target.checked }));
  const ionEl = document.getElementById("setIconOnlyNav");
  if (ionEl) {
    ionEl.addEventListener("change", (e) => {
      const checked = !!e.target.checked;
      const navStruct = (appState && appState.settings && appState.settings.nav_structure) || "s1";
      if (navStruct === "s1") {
        updateLiveSettings({ icon_only_nav: checked, sidebar_collapsed: false });
      } else {
        updateLiveSettings({ icon_only_nav: checked });
      }
    });
  }
  let resizeRaf = 0;
  window.addEventListener("resize", () => {
    if (resizeRaf) return;
    resizeRaf = requestAnimationFrame(() => {
      resizeRaf = 0;
      if (appState && appState.settings) {
        const sbW = appState.settings.sidebar_width ? clampSidebarWidth(appState.settings.sidebar_width) : SIDEBAR_WIDTH_DEFAULT;
        document.documentElement.style.setProperty("--sidebar-width", `${sbW}px`);
        renderQuickStrip();
      }
    });
  });
  document.getElementById("setClientId").addEventListener("change", (e) => updateLiveSettings({ custom_oauth_client_id: e.target.value || null }));
  document.getElementById("setClientSecret").addEventListener("change", (e) => {
    const val = (e.target.value || "").trim();
    if (val) {
      updateLiveSettings({ custom_oauth_client_secret: val });
    } else {
      updateLiveSettings({ clear_custom_oauth_client_secret: true });
    }
  });

  // Law 71 End-to-End HTML5 Drag-and-Drop JSON Backup Import (File.text(), zero file.path!)
  (function bindLaw71JsonDrop() {
    let dragDepth = 0;
    const handleFiles = async (files) => {
      if (!files || !files.length) return;
      const file = files[0];
      const name = String(file.name || "").toLowerCase();
      if (!name.endsWith(".json")) {
        window.__stormToast("error", tr("toast_drop_json_only"));
        return;
      }
      if (file.size > 10 * 1024 * 1024) {
        window.__stormToast("error", tr("toast_drop_too_large"));
        return;
      }
      try {
        const text = await file.text();
        sendIpc("import_backup_json", { json: text });
      } catch (_) {
        window.__stormToast("error", tr("toast_drop_read_error"));
      }
    };

    window.addEventListener("dragenter", (e) => {
      e.preventDefault();
      dragDepth++;
      window.__stormDragState(true);
    });
    window.addEventListener("dragover", (e) => {
      e.preventDefault();
      if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
    });
    window.addEventListener("dragleave", (e) => {
      e.preventDefault();
      dragDepth = Math.max(0, dragDepth - 1);
      if (dragDepth === 0) window.__stormDragState(false);
    });
    window.addEventListener("drop", (e) => {
      e.preventDefault();
      dragDepth = 0;
      window.__stormDragState(false);
      if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
        handleFiles(e.dataTransfer.files);
      }
    });

    const dz = document.getElementById("backupDropzone");
    if (dz) {
      dz.addEventListener("click", () => sendIpc("import_backup"));
      dz.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          sendIpc("import_backup");
        }
      });
    }
  })();

  (function bindAppearanceLivePreview() {
    const groups = [
      { id: "themeChips", key: "theme", attr: "data-theme" },
      { id: "accentDots", key: "accent", attr: "data-accent" },
      { id: "fontPills", key: "font", attr: "data-font" },
      { id: "navStructureGrid", key: "struct", attr: "data-nav-struct" },
      { id: "iconPackGrid", key: "iconPack", attr: "data-icon-pack" },
      { id: "layoutViewGrid", key: "view", attr: "data-layout-view" }
    ];
    groups.forEach(({ id, key, attr }) => {
      const box = document.getElementById(id);
      if (!box) return;
      const enter = (e) => {
        const btn = e.target.closest(`[${attr}]`);
        if (!btn) return;
        previewHover[key] = btn.getAttribute(attr);
        applyAppearancePreview();
      };
      const leave = () => {
        previewHover[key] = null;
        applyAppearancePreview();
      };
      box.addEventListener("pointerover", enter);
      box.addEventListener("focusin", enter);
      box.addEventListener("pointerleave", leave);
      box.addEventListener("focusout", (e) => {
        if (!box.contains(e.relatedTarget)) leave();
      });
    });
  })();


  document.addEventListener("pointerdown", (e) => {
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const btn = e.target.closest(".btn-3d, .hv-btn");
    if (!btn || btn.disabled) return;
    const rect = btn.getBoundingClientRect();
    const size = Math.max(rect.width, rect.height);
    const rip = document.createElement("span");
    rip.className = "hv-ripple";
    rip.style.width = `${size}px`;
    rip.style.height = `${size}px`;
    rip.style.left = `${e.clientX - rect.left - size / 2}px`;
    rip.style.top = `${e.clientY - rect.top - size / 2}px`;
    btn.appendChild(rip);
    setTimeout(() => rip.remove(), 460);
  });

  if (window.StormUniformIconGrid) {
    document.querySelectorAll(".hv-icon-grid").forEach((grid) => {
      window.StormUniformIconGrid.observe(grid);
    });
  }

  // Law 82 (DEF-034): Universal 13-theme Right-Click Context Menu
  let closeStormContextMenu = () => false;
  (function initStormContextMenu() {
    const menu = document.createElement("div");
    menu.id = "stormCtxMenu";
    menu.className = "storm-ctx-menu";
    menu.setAttribute("role", "menu");
    menu.hidden = true;
    document.body.appendChild(menu);

    closeStormContextMenu = () => {
      if (menu.hidden) return false;
      menu.hidden = true;
      menu.innerHTML = "";
      if (window.StormModalStack && typeof window.StormModalStack.remove === "function") {
        window.StormModalStack.remove("ctx-menu");
      }
      requestAnimationFrame(() => syncWinMaxSnapRect(true));
      return true;
    };

    function addBtn(label, kbd, danger, onClick) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "storm-ctx-item" + (danger ? " is-danger" : "");
      b.setAttribute("role", "menuitem");
      b.innerHTML = `<span>${escapeHtml(label)}</span>${kbd ? `<span class="storm-ctx-kbd">${escapeHtml(kbd)}</span>` : ""}`;
      b.addEventListener("click", () => {
        closeStormContextMenu();
        onClick();
      });
      menu.appendChild(b);
    }
    function addSep() {
      const s = document.createElement("div");
      s.className = "storm-ctx-sep";
      menu.appendChild(s);
    }

    document.addEventListener("contextmenu", (e) => {
      if (e.defaultPrevented) return;
      const target = e.target;
      const editable = target && target.closest && target.closest("input, textarea, [contenteditable='true']");
      const accTile = target && target.closest && target.closest("[data-select-acc], [data-acc-card]");
      const accId = accTile ? (accTile.getAttribute("data-select-acc") || accTile.getAttribute("data-acc-card")) : null;

      e.preventDefault();
      menu.innerHTML = "";

      if (editable) {
        addBtn(tr("ctx_cut"), "Ctrl+X", false, () => { try { document.execCommand("cut"); } catch (err) { void err; } });
        addBtn(tr("ctx_copy"), "Ctrl+C", false, () => { try { document.execCommand("copy"); } catch (err) { void err; } });
        addBtn(tr("ctx_paste"), "Ctrl+V", false, () => { try { document.execCommand("paste"); } catch (err) { void err; } });
        addSep();
        addBtn(tr("ctx_select_all"), "Ctrl+A", false, () => { try { editable.select(); } catch (err) { void err; } });
      } else if (accId) {
        addBtn(tr("ctx_refresh_acc"), "", false, () => sendIpc("refresh_account", { id: accId }));
        addBtn(tr("ctx_copy_login"), "", false, () => sendIpc("copy_vault_field", { id: accId, field: "login" }));
        addBtn(tr("ctx_copy_totp"), "", false, () => sendIpc("copy_totp", { id: accId }));
        addSep();
        addBtn(tr("ctx_vault"), "", false, () => { if (typeof openVaultModal === "function") openVaultModal(accId); });
        addBtn(tr("ctx_timers"), "", false, () => { if (typeof openTimersModal === "function") openTimersModal(accId); });
        addSep();
        addBtn(tr("ctx_settings"), "Ctrl+,", false, () => { renderSettingsModal(true); openModalById("settingsModal"); });
      } else {
        addBtn(tr("refresh_all"), "F5", false, () => sendIpc("refresh_all"));
        addBtn(tr("ctx_compact"), "", false, () => sendIpc("window_toggle_compact"));
        addBtn(tr("ctx_fullscreen"), "F11", false, () => sendIpc("window_toggle_fullscreen"));
        addSep();
        addBtn(tr("ctx_settings"), "Ctrl+,", false, () => { renderSettingsModal(true); openModalById("settingsModal"); });
      }

      menu.hidden = false;
      const vw = window.innerWidth || 1280;
      const vh = window.innerHeight || 720;
      const mr = menu.getBoundingClientRect();
      const left = Math.max(6, Math.min(vw - mr.width - 6, e.clientX));
      const top = Math.max(6, Math.min(vh - mr.height - 6, e.clientY));
      menu.style.left = `${left}px`;
      menu.style.top = `${top}px`;
      if (window.StormModalStack && typeof window.StormModalStack.push === "function") {
        window.StormModalStack.push("ctx-menu", () => closeStormContextMenu());
      }
      requestAnimationFrame(() => syncWinMaxSnapRect(true));
    });

    document.addEventListener("pointerdown", (e) => {
      if (!menu.hidden && !menu.contains(e.target)) closeStormContextMenu();
    }, true);
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape" && !menu.hidden) {
        e.preventDefault();
        e.stopPropagation();
        closeStormContextMenu();
      }
    }, true);
    window.addEventListener("blur", () => closeStormContextMenu());
  })();

  // Law 84 (DEF-037): Anti-Copy Shield protecting UI chrome while preserving vault copy, inputs & DnD
  (function initStormSiteShield() {
    document.documentElement.setAttribute("data-storm-shield", "active");
    const allowCopySel = "input, textarea, select, [contenteditable='true'], pre, code, [data-allow-copy='1'], .vault-val, .totp-code-btn, .upd-md, a[download], [data-storm-download], input[type='file']";
    document.addEventListener("copy", (e) => {
      const t = e.target && e.target.nodeType === 1 ? e.target : (e.target && e.target.parentElement);
      if (t && t.closest && t.closest(allowCopySel)) return;
      e.preventDefault();
    });
  })();

  // Law 88 (DEF-042): CrashShield safe error boundary
  if (window.StormCrashShield && typeof window.StormCrashShield.install === "function") {
    try { window.StormCrashShield.install(); } catch (err) { void err; }
  }
  // Law 86 (DEF-040): Accessible live region
  if (window.StormLiveRegion && typeof window.StormLiveRegion.init === "function") {
    try { window.StormLiveRegion.init(); } catch (err) { void err; }
  }

  hydratePrismIcons("prism_crystal_3d", true);
  sendIpc("init");
})();
