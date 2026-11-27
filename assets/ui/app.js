const config = STATE.config;
if (!config.language) config.language = "auto";
if (!config.theme) config.theme = "system";
if (!config.preview_style) config.preview_style = "auto";
config.show_critical_items = Boolean(config.show_critical_items);
config.hint_dismissed = Boolean(config.hint_dismissed);

const I18N = {
  ru: {
    tabContext: "Контекстное меню",
    tabNavigation: "Навигация",
    tabBackups: "Бэкапы",
    settings: "Настройки",
    minimize: "Свернуть",
    maximize: "Развернуть",
    restore: "Восстановить",
    close: "Закрыть",
    hintTitle: "Безопасное управление Проводником",
    hintBody: "Все изменения автоматически сохраняются в резервную копию (JSON + .reg). Критичные системные пункты скрыты по умолчанию.",
    hintDismiss: "Скрыть подсказку",
    ctxReadyTitle: "Пункты контекстного меню",
    ctxStageTitle: "Каркас готов к Этапу 1",
    ctxStageDesc: "На следующем шаге здесь появятся пункты реестра (Shell и ShellEx), описания, индикаторы риска и мгновенное переключение.",
    navReadyTitle: "Область навигации Проводника",
    navStageTitle: "Модуль навигации и заводского сброса",
    navStageDesc: "На Этапе 2 здесь появится управление узлами (Главная, Галерея, Этот компьютер, Облака) и восстановление сломанного Быстрого доступа.",
    bakReadyTitle: "Журнал резервных копий",
    bakStageTitle: "Снимков пока нет",
    bakStageDesc: "Первый автоматический снимок появится сразу перед любым изменением реестра.",
    previewMenu: "Предпросмотр меню",
    previewNav: "Предпросмотр панели",
    previewExplorer: "Проводник",
    previewDiff: "Детали снимка",
    bakEmptyDiff: "Выберите резервную копию слева, чтобы посмотреть изменения.",
    mockOpen: "Открыть",
    mockTerminal: "Открыть в терминале",
    mockProperties: "Свойства",
    mockHome: "Главная",
    mockThisPc: "Этот компьютер",
    mockNetwork: "Сеть",
    groupInterface: "Интерфейс",
    languageTitle: "Язык интерфейса",
    themeTitle: "Тема оформления",
    previewStyleTitle: "Стиль предпросмотра",
    groupSafety: "Безопасность",
    criticalTitle: "Показывать критичные пункты",
    criticalCaption: "Экспертный режим: системные глаголы open, explore, runas",
    auto: "Авто",
    themeLight: "Светлая",
    themeDark: "Тёмная",
    saved: "Сохранено",
    portableTag: "Портативный режим"
  },
  en: {
    tabContext: "Context Menu",
    tabNavigation: "Navigation",
    tabBackups: "Backups",
    settings: "Settings",
    minimize: "Minimize",
    maximize: "Maximize",
    restore: "Restore",
    close: "Close",
    hintTitle: "Safe Explorer Customization",
    hintBody: "Every change is backed up automatically (JSON + .reg). Critical system verbs are hidden by default.",
    hintDismiss: "Hide tip",
    ctxReadyTitle: "Context Menu Items",
    ctxStageTitle: "Shell Ready for Stage 1",
    ctxStageDesc: "Next stage populates Shell & ShellEx entries with descriptions, risk badges, and live preview.",
    navReadyTitle: "Explorer Navigation Pane",
    navStageTitle: "Navigation & Factory Reset Module",
    navStageDesc: "Stage 2 adds Home, Gallery, This PC, Cloud nodes control, and Quick Access repair.",
    bakReadyTitle: "Backup History",
    bakStageTitle: "No snapshots yet",
    bakStageDesc: "The first automatic snapshot will be created before your first registry change.",
    previewMenu: "Menu Preview",
    previewNav: "Pane Preview",
    previewExplorer: "Explorer",
    previewDiff: "Snapshot Details",
    bakEmptyDiff: "Select a backup on the left to inspect changes.",
    mockOpen: "Open",
    mockTerminal: "Open in Terminal",
    mockProperties: "Properties",
    mockHome: "Home",
    mockThisPc: "This PC",
    mockNetwork: "Network",
    groupInterface: "Interface",
    languageTitle: "Language",
    themeTitle: "Appearance",
    previewStyleTitle: "Preview style",
    groupSafety: "Safety",
    criticalTitle: "Show critical system items",
    criticalCaption: "Expert mode: system verbs like open, explore, runas",
    auto: "Auto",
    themeLight: "Light",
    themeDark: "Dark",
    saved: "Saved",
    portableTag: "Portable mode"
  }
};

const shellEl = document.getElementById("window-shell");
const titlebar = document.getElementById("titlebar");
const osPill = document.getElementById("os-pill");
const hintBanner = document.getElementById("hint-banner");
const btnHintClose = document.getElementById("btn-hint-close");
const btnSettings = document.getElementById("btn-settings");
const btnMax = document.getElementById("btn-max");
const iconMax = document.getElementById("icon-max");
const tabButtons = [...document.querySelectorAll("#tab-seg button")];
const tabThumb = document.getElementById("tab-thumb");
const langButtons = [...document.querySelectorAll("#lang-seg button")];
const langThumb = document.getElementById("lang-thumb");
const themeButtons = [...document.querySelectorAll("#theme-seg button")];
const themeThumb = document.getElementById("theme-thumb");
const previewButtons = [...document.querySelectorAll("#preview-seg button")];
const previewThumb = document.getElementById("preview-thumb");
const showCritical = document.getElementById("show-critical");
const configPathEl = document.getElementById("config-path");
const toastEl = document.getElementById("toast");
const mockMenu = document.getElementById("mock-menu");
const mockToolbar = document.getElementById("mock-toolbar");
const previewOsBadge = document.getElementById("preview-os-badge");

const views = {
  context: document.getElementById("view-context"),
  navigation: document.getElementById("view-navigation"),
  backups: document.getElementById("view-backups"),
  settings: document.getElementById("view-settings")
};

let activeTab = "context";
let settingsOpen = false;
let isMaximized = false;
let toastTimer = null;

function post(msg) {
  window.ipc.postMessage(JSON.stringify(msg));
}

function resolvedLang() {
  const raw = config.language === "auto" ? STATE.system_language : config.language;
  return raw === "ru" ? "ru" : "en";
}

function resolvedPreviewWin11() {
  if (config.preview_style === "win11") return true;
  if (config.preview_style === "win10") return false;
  return Boolean(STATE.is_win11);
}

function showSaved() {
  toastEl.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove("visible"), 1300);
}

function saveConfig() {
  post({ type: "save_config", config });
  showSaved();
}

function setSegmented(buttons, thumb, value, attr) {
  const idx = Math.max(0, buttons.findIndex(b => b.dataset[attr] === value));
  buttons.forEach((b, i) => b.setAttribute("aria-checked", i === idx ? "true" : "false"));
  thumb.style.transform = `translateX(${idx * 100}%)`;
}

function applyTranslations() {
  const lang = resolvedLang();
  const t = I18N[lang];
  document.documentElement.lang = lang;

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (key in t) el.textContent = t[key];
  });
  document.querySelectorAll("[data-i18n-title]").forEach((el) => {
    const key = el.dataset.i18nTitle;
    if (key in t) el.title = t[key];
  });

  btnMax.title = isMaximized ? t.restore : t.maximize;
  const suffix = STATE.is_portable ? ` · ${t.portableTag}` : "";
  configPathEl.textContent = STATE.config_path + suffix;
  configPathEl.title = STATE.config_path;
}

function syncNavThumb() {
  const activeBtn = tabButtons.find(b => b.dataset.tab === activeTab) || tabButtons[0];
  tabButtons.forEach((b) => b.setAttribute("aria-checked", b === activeBtn ? "true" : "false"));
  if (!activeBtn) return;
  tabThumb.style.width = `${activeBtn.offsetWidth}px`;
  tabThumb.style.transform = `translateX(${activeBtn.offsetLeft}px)`;
}

function applyViews() {
  Object.entries(views).forEach(([key, el]) => {
    el.hidden = settingsOpen ? key !== "settings" : key !== activeTab;
  });
  btnSettings.classList.toggle("active", settingsOpen);
  syncNavThumb();
}

function applyUI() {
  applyTranslations();
  applyViews();

  osPill.textContent = STATE.is_win11
    ? `Win 11 · ${STATE.os_build}`
    : `Win 10 · ${STATE.os_build}`;

  hintBanner.hidden = config.hint_dismissed;

  setSegmented(langButtons, langThumb, config.language, "val");
  setSegmented(themeButtons, themeThumb, config.theme, "val");
  setSegmented(previewButtons, previewThumb, config.preview_style, "val");

  if (config.theme === "system") {
    document.documentElement.removeAttribute("data-theme");
  } else {
    document.documentElement.dataset.theme = config.theme;
  }

  const win11Preview = resolvedPreviewWin11();
  mockMenu.classList.toggle("win10", !win11Preview);
  mockToolbar.hidden = !win11Preview;
  previewOsBadge.textContent = win11Preview ? "Windows 11" : "Windows 10";

  showCritical.checked = config.show_critical_items;
}

window.__setMaximized = (max) => {
  isMaximized = Boolean(max);
  shellEl.classList.toggle("maximized", isMaximized);
  iconMax.innerHTML = isMaximized
    ? '<rect x="5" y="8" width="11" height="11" rx="1.8" /><path d="M8 8V6.5A1.5 1.5 0 0 1 9.5 5H17.5A1.5 1.5 0 0 1 19 6.5V14.5A1.5 1.5 0 0 1 17.5 16H16" />'
    : '<rect x="5" y="5" width="14" height="14" rx="2" />';
  applyTranslations();
};

titlebar.addEventListener("mousedown", (e) => {
  if (e.button === 0 && !e.target.closest("button, .segmented")) {
    post({ type: "drag" });
  }
});

titlebar.addEventListener("dblclick", (e) => {
  if (!e.target.closest("button, .segmented")) {
    post({ type: "toggle_maximize" });
  }
});

document.querySelectorAll("[data-resize]").forEach((handle) => {
  handle.addEventListener("mousedown", (e) => {
    if (e.button === 0) {
      e.preventDefault();
      post({ type: "resize_start", dir: handle.dataset.resize });
    }
  });
});

document.getElementById("btn-min").addEventListener("click", () => post({ type: "minimize" }));
btnMax.addEventListener("click", () => post({ type: "toggle_maximize" }));
document.getElementById("btn-close").addEventListener("click", () => post({ type: "close" }));

btnSettings.addEventListener("click", () => {
  settingsOpen = !settingsOpen;
  applyViews();
});

tabButtons.forEach((btn) => btn.addEventListener("click", () => {
  activeTab = btn.dataset.tab;
  settingsOpen = false;
  applyViews();
}));

btnHintClose.addEventListener("click", () => {
  config.hint_dismissed = true;
  hintBanner.hidden = true;
  saveConfig();
});

langButtons.forEach((btn) => btn.addEventListener("click", () => {
  config.language = btn.dataset.val;
  applyUI();
  saveConfig();
}));

themeButtons.forEach((btn) => btn.addEventListener("click", () => {
  config.theme = btn.dataset.val;
  applyUI();
  saveConfig();
}));

previewButtons.forEach((btn) => btn.addEventListener("click", () => {
  config.preview_style = btn.dataset.val;
  applyUI();
  saveConfig();
}));

showCritical.addEventListener("change", () => {
  config.show_critical_items = showCritical.checked;
  saveConfig();
});

window.addEventListener("resize", syncNavThumb);
applyUI();
requestAnimationFrame(syncNavThumb);
setTimeout(() => post({ type: "ready" }), 0);