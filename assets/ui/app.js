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
    hintBody: "Изменения в HKCU применяются сразу, системные (HKLM) — одним запросом UAC. Перед каждой записью создаётся бэкап (JSON + .reg).",
    hintDismiss: "Скрыть подсказку",
    scopeAllFiles: "Файлы",
    scopeDirectory: "Папки",
    scopeDirBg: "Фон папки",
    scopeDrive: "Диски",
    scopeDesktop: "Раб. стол",
    searchPlaceholder: "Поиск по названию, пути или CLSID...",
    refresh: "Обновить список",
    groupShell: "Классические команды (Shell)",
    groupShellEx: "Расширения оболочки (ShellEx / COM)",
    riskSafe: "Безопасно",
    riskCaution: "Осторожно",
    riskCritical: "Критично",
    submenuTag: "Подменю",
    pendingTag: "Ожидает UAC",
    sharedPrefix: "Также влияет на:",
    detailReg: "Реестр",
    detailCmd: "Команда",
    detailDll: "DLL",
    detailClsid: "CLSID",
    loading: "Сканирование реестра...",
    emptyTitle: "Пункты не найдены",
    emptyDesc: "Для выбранной области или фильтра нет подходящих записей.",
    hiddenCritical: (n) => `скрыто критичных: ${n}`,
    previewMenu: "Предпросмотр меню",
    previewNav: "Предпросмотр панели",
    previewExplorer: "Проводник",
    previewDiff: "Детали снимка",
    previewEmpty: "Нет видимых пунктов для выбранной области",
    previewNote: "Наведите на пункт слева, чтобы увидеть его место в меню.",
    mockMoreOptions: "Показать дополнительные параметры",
    mockProperties: "Свойства",
    mockRefresh: "Обновить",
    mockHome: "Главная",
    mockThisPc: "Этот компьютер",
    mockNetwork: "Сеть",
    navReadyTitle: "Область навигации Проводника",
    navStageTitle: "Модуль навигации и заводского сброса",
    navStageDesc: "На Этапе 2 здесь появится управление узлами (Главная, Галерея, Этот компьютер, Облака) и восстановление сломанного Быстрого доступа.",
    bakReadyTitle: "Журнал резервных копий",
    bakStageTitle: "Снимков пока нет",
    bakStageDesc: "Первый автоматический снимок появится сразу перед любым изменением реестра.",
    bakEmptyDiff: "Выберите резервную копию слева, чтобы посмотреть изменения.",
    bakEntriesCount: (n) => `ключей: ${n}`,
    rollback: "Откатить",
    showReg: ".reg",
    openFolder: "Открыть папку",
    diffBefore: "Было",
    diffAfter: "Стало",
    valMissing: "(отсутствует)",
    valEmpty: "\"\" (пусто)",
    valDefaultName: "(По умолчанию)",
    pendingUacText: (n) => `Ожидают системные изменения HKLM (${n})`,
    applyUac: "Применить (UAC)",
    applying: "Применение...",
    cancel: "Отмена",
    restartPrompt: "Изменены COM-расширения — перезапустите Проводник для обновления меню",
    restartExplorer: "Перезапустить Проводник",
    restarting: "Перезапуск...",
    dismiss: "Скрыть",
    appliedDone: "Применено · бэкап сохранён",
    rollbackDone: "Снимок откачен",
    uacCancelled: "Запрос UAC отменён",
    applyError: "Ошибка записи в реестр",
    explorerRestarted: "Проводник перезапущен",
    criticalModalTitle: "Отключение критичного пункта",
    criticalConfirm: "Всё равно скрыть",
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
    portableTag: "Портативный режим",
    scopesMap: {
      all_files: "Файлы",
      directory: "Папки",
      directory_background: "Фон папки",
      desktop_background: "Раб. стол",
      drive: "Диски"
    }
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
    hintBody: "HKCU edits apply instantly; system (HKLM) edits batch into one UAC prompt. Automatic backup (JSON + .reg) runs before every write.",
    hintDismiss: "Hide tip",
    scopeAllFiles: "Files",
    scopeDirectory: "Folders",
    scopeDirBg: "Folder BG",
    scopeDrive: "Drives",
    scopeDesktop: "Desktop",
    searchPlaceholder: "Search by title, path, or CLSID...",
    refresh: "Refresh list",
    groupShell: "Static Commands (Shell)",
    groupShellEx: "Shell Extensions (ShellEx / COM)",
    riskSafe: "Safe",
    riskCaution: "Caution",
    riskCritical: "Critical",
    submenuTag: "Submenu",
    pendingTag: "Pending UAC",
    sharedPrefix: "Also affects:",
    detailReg: "Registry",
    detailCmd: "Command",
    detailDll: "DLL",
    detailClsid: "CLSID",
    loading: "Scanning registry...",
    emptyTitle: "No items found",
    emptyDesc: "No matching entries for the selected scope or filter.",
    hiddenCritical: (n) => `${n} critical hidden`,
    previewMenu: "Menu Preview",
    previewNav: "Pane Preview",
    previewExplorer: "Explorer",
    previewDiff: "Snapshot Details",
    previewEmpty: "No visible items for this scope",
    previewNote: "Hover an item on the left to highlight its position in the menu.",
    mockMoreOptions: "Show more options",
    mockProperties: "Properties",
    mockRefresh: "Refresh",
    mockHome: "Home",
    mockThisPc: "This PC",
    mockNetwork: "Network",
    navReadyTitle: "Explorer Navigation Pane",
    navStageTitle: "Navigation & Factory Reset Module",
    navStageDesc: "Stage 2 adds Home, Gallery, This PC, Cloud nodes control, and Quick Access repair.",
    bakReadyTitle: "Backup History",
    bakStageTitle: "No snapshots yet",
    bakStageDesc: "The first automatic snapshot will be created before your first registry change.",
    bakEmptyDiff: "Select a backup on the left to inspect changes.",
    bakEntriesCount: (n) => `entries: ${n}`,
    rollback: "Rollback",
    showReg: ".reg",
    openFolder: "Open folder",
    diffBefore: "Before",
    diffAfter: "After",
    valMissing: "(missing)",
    valEmpty: "\"\" (empty)",
    valDefaultName: "(Default)",
    pendingUacText: (n) => `Pending HKLM system changes (${n})`,
    applyUac: "Apply (UAC)",
    applying: "Applying...",
    cancel: "Cancel",
    restartPrompt: "COM extensions updated — restart Explorer to refresh menus",
    restartExplorer: "Restart Explorer",
    restarting: "Restarting...",
    dismiss: "Dismiss",
    appliedDone: "Applied · backup saved",
    rollbackDone: "Snapshot rolled back",
    uacCancelled: "UAC prompt cancelled",
    applyError: "Registry write failed",
    explorerRestarted: "Explorer restarted",
    criticalModalTitle: "Disable Critical System Item",
    criticalConfirm: "Hide anyway",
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
    portableTag: "Portable mode",
    scopesMap: {
      all_files: "Files",
      directory: "Folders",
      directory_background: "Folder BG",
      desktop_background: "Desktop",
      drive: "Drives"
    }
  }
};

const SVG_FALLBACK_SHELL = '<svg viewBox="0 0 24 24"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>';
const SVG_FALLBACK_COM = '<svg viewBox="0 0 24 24"><path d="M12 2L2 7l10 5 10-5-10-5z"/><path d="M2 17l10 5 10-5"/><path d="M2 12l10 5 10-5"/></svg>';
const SVG_CHEVRON = '<svg class="mock-chevron" viewBox="0 0 24 24"><polyline points="9 18 15 12 9 6"/></svg>';
const SVG_SHIELD = '<svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>';
const SVG_REFRESH = '<svg viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>';

const shellEl = document.getElementById("window-shell");
const titlebar = document.getElementById("titlebar");
const osPill = document.getElementById("os-pill");
const adminPill = document.getElementById("admin-pill");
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
const toastIconEl = document.getElementById("toast-icon");
const toastTextEl = document.getElementById("toast-text");

const scopeButtons = [...document.querySelectorAll("#scope-bar .scope-chip")];
const extBox = document.getElementById("ext-box");
const extInput = document.getElementById("ext-input");
const extGo = document.getElementById("ext-go");
const ctxSearch = document.getElementById("ctx-search");
const ctxStats = document.getElementById("ctx-stats");
const ctxList = document.getElementById("ctx-list");
const btnRefreshCtx = document.getElementById("btn-refresh-ctx");
const btnShiftPreview = document.getElementById("btn-shift-preview");
const mockMenu = document.getElementById("mock-menu");
const previewOsBadge = document.getElementById("preview-os-badge");
const previewNote = document.getElementById("preview-note");

const bakList = document.getElementById("bak-list");
const bakCount = document.getElementById("bak-count");
const bakDiffCount = document.getElementById("bak-diff-count");
const bakDiffStage = document.getElementById("bak-diff-stage");
const btnOpenBackups = document.getElementById("btn-open-backups");
const btnRefreshBak = document.getElementById("btn-refresh-bak");

const actionBar = document.getElementById("action-bar");
const actionBarText = document.getElementById("action-bar-text");
const actionBarButtons = document.getElementById("action-bar-buttons");

const confirmModal = document.getElementById("confirm-modal");
const confirmItemName = document.getElementById("confirm-item-name");
const confirmItemDesc = document.getElementById("confirm-item-desc");
const btnConfirmCancel = document.getElementById("btn-confirm-cancel");
const btnConfirmOk = document.getElementById("btn-confirm-ok");

const views = {
  context: document.getElementById("view-context"),
  navigation: document.getElementById("view-navigation"),
  backups: document.getElementById("view-backups"),
  settings: document.getElementById("view-settings")
};

let activeTab = "context";
let activeScope = "all_files";
let settingsOpen = false;
let isMaximized = false;
let isScanning = false;
let shiftPreview = false;
let isApplyingBatch = false;
let isRestartingExplorer = false;
let needsExplorerRestart = false;
let toastTimer = null;

let currentItems = [];
let backupsData = [];
let selectedBackupId = null;
let expandedIds = new Set();
let pendingHklm = new Map();
let busyIds = new Set();
let pendingConfirmAction = null;

function post(msg) {
  window.ipc.postMessage(JSON.stringify(msg));
}

function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function resolvedLang() {
  const raw = config.language === "auto" ? STATE.system_language : config.language;
  return raw === "ru" ? "ru" : "en";
}

function tr() {
  return I18N[resolvedLang()];
}

function resolvedPreviewWin11() {
  if (config.preview_style === "win11") return true;
  if (config.preview_style === "win10") return false;
  return Boolean(STATE.is_win11);
}

function showToast(text, isError = false) {
  toastEl.classList.toggle("error", isError);
  toastIconEl.innerHTML = isError
    ? '<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>'
    : '<polyline points="20 6 9 17 4 12"></polyline>';
  toastTextEl.textContent = text;
  toastEl.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove("visible"), isError ? 3200 : 1900);
}

function saveConfig() {
  post({ type: "save_config", config });
  showToast(tr().saved);
}

function setSegmented(buttons, thumb, value, attr) {
  const idx = Math.max(0, buttons.findIndex(b => b.dataset[attr] === value));
  buttons.forEach((b, i) => b.setAttribute("aria-checked", i === idx ? "true" : "false"));
  thumb.style.transform = `translateX(${idx * 100}%)`;
}

function syncNavThumb() {
  const activeBtn = tabButtons.find(b => b.dataset.tab === activeTab) || tabButtons[0];
  tabButtons.forEach((b) => b.setAttribute("aria-checked", b === activeBtn ? "true" : "false"));
  if (!activeBtn) return;
  tabThumb.style.width = `${activeBtn.offsetWidth}px`;
  tabThumb.style.transform = `translateX(${activeBtn.offsetLeft}px)`;
}

function itemTitle(item) {
  const lang = resolvedLang();
  if (lang === "ru" && item.title_ru) return item.title_ru;
  if (lang === "en" && item.title_en) return item.title_en;
  return item.title;
}

function itemDescription(item) {
  return resolvedLang() === "ru" ? item.description_ru : item.description_en;
}

function effectiveEnabled(item) {
  return pendingHklm.has(item.id) ? pendingHklm.get(item.id).enable : item.enabled;
}

function iconMarkup(item) {
  const fallback = item.kind === "shell_ex_handler" ? SVG_FALLBACK_COM : SVG_FALLBACK_SHELL;
  if (!item.icon_url) return fallback;
  return `<img src="${escapeHtml(item.icon_url)}" loading="lazy" alt="" onerror="this.style.display='none';this.nextElementSibling.style.display='block';" /><span style="display:none">${fallback}</span>`;
}

function formatRegValue(val) {
  const t = tr();
  if (!val || val.type === "missing") return t.valMissing;
  if (val.type === "string" || val.type === "expand_string") {
    return val.data === "" ? t.valEmpty : `"${val.data}"`;
  }
  if (val.type === "dword") {
    return `0x${Number(val.data).toString(16).padStart(8, "0")} (${val.data})`;
  }
  if (val.type === "qword") {
    return `0x${Number(val.data).toString(16)}`;
  }
  if (val.type === "binary") {
    return `binary (${(val.data || []).length} B)`;
  }
  return JSON.stringify(val);
}

function renderActionBar() {
  const t = tr();
  if (pendingHklm.size > 0) {
    actionBar.hidden = false;
    actionBarText.innerHTML = `${SVG_SHIELD}<span>${escapeHtml(t.pendingUacText(pendingHklm.size))}</span>`;
    actionBarButtons.innerHTML = `
      <button type="button" class="btn btn-sm" id="btn-cancel-uac" ${isApplyingBatch ? "disabled" : ""}>${escapeHtml(t.cancel)}</button>
      <button type="button" class="btn btn-sm btn-primary" id="btn-apply-uac" ${isApplyingBatch ? "disabled" : ""}>${escapeHtml(isApplyingBatch ? t.applying : t.applyUac)}</button>
    `;
    document.getElementById("btn-cancel-uac").addEventListener("click", () => {
      pendingHklm.clear();
      renderContextList();
      renderActionBar();
    });
    document.getElementById("btn-apply-uac").addEventListener("click", () => {
      if (isApplyingBatch || pendingHklm.size === 0) return;
      isApplyingBatch = true;
      const requests = [...pendingHklm.entries()].map(([item_id, v]) => ({
        item_id,
        enable: v.enable
      }));
      requests.forEach((r) => busyIds.add(r.item_id));
      renderContextList();
      renderActionBar();
      post({ type: "apply_changes", requests });
    });
    return;
  }

  if (needsExplorerRestart) {
    actionBar.hidden = false;
    actionBarText.innerHTML = `${SVG_REFRESH}<span>${escapeHtml(t.restartPrompt)}</span>`;
    actionBarButtons.innerHTML = `
      <button type="button" class="btn btn-sm" id="btn-dismiss-restart" ${isRestartingExplorer ? "disabled" : ""}>${escapeHtml(t.dismiss)}</button>
      <button type="button" class="btn btn-sm btn-primary" id="btn-restart-explorer" ${isRestartingExplorer ? "disabled" : ""}>${escapeHtml(isRestartingExplorer ? t.restarting : t.restartExplorer)}</button>
    `;
    document.getElementById("btn-dismiss-restart").addEventListener("click", () => {
      needsExplorerRestart = false;
      renderActionBar();
    });
    document.getElementById("btn-restart-explorer").addEventListener("click", () => {
      if (isRestartingExplorer) return;
      isRestartingExplorer = true;
      renderActionBar();
      post({ type: "restart_explorer" });
    });
    return;
  }

  actionBar.hidden = true;
}

function setHighlight(itemId, scrollPreview) {
  document.querySelectorAll(".item-block.highlighted, .mock-item.highlighted").forEach((el) => {
    el.classList.remove("highlighted");
  });
  if (!itemId) return;
  const row = ctxList.querySelector(`.item-block[data-id="${CSS.escape(itemId)}"]`);
  const preview = mockMenu.querySelector(`.mock-item[data-id="${CSS.escape(itemId)}"]`);
  if (row) row.classList.add("highlighted");
  if (preview) {
    preview.classList.add("highlighted");
    if (scrollPreview) preview.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
}

function renderPreview() {
  const t = tr();
  const win11 = resolvedPreviewWin11();
  mockMenu.classList.toggle("win10", !win11);
  previewOsBadge.textContent = win11 ? "Windows 11" : "Windows 10";
  previewNote.textContent = t.previewNote;
  btnShiftPreview.classList.toggle("active", shiftPreview);

  const visibleItems = currentItems.filter((item) => {
    if (!effectiveEnabled(item)) return false;
    if (item.is_extended && !shiftPreview) return false;
    return true;
  });

  const parts = [];
  const isObjectScope = !activeScope.includes("background");

  if (win11 && isObjectScope) {
    parts.push(`
      <div class="mock-toolbar">
        <span title="Cut"><svg viewBox="0 0 24 24"><circle cx="6" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><line x1="20" y1="4" x2="8.12" y2="15.88"/><line x1="14.47" y1="14.48" x2="20" y2="20"/></svg></span>
        <span title="Copy"><svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></span>
        <span title="Rename"><svg viewBox="0 0 24 24"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg></span>
        <span title="Delete"><svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg></span>
      </div>
    `);
  }

  if (visibleItems.length === 0) {
    parts.push(`<div class="mock-item muted"><span class="mock-item-label">${escapeHtml(t.previewEmpty)}</span></div>`);
  } else {
    visibleItems.forEach((item) => {
      const title = itemTitle(item);
      const chevron = item.has_submenu || item.kind === "shell_ex_handler" ? SVG_CHEVRON : "";
      parts.push(`
        <div class="mock-item interactive" data-id="${escapeHtml(item.id)}">
          <span class="mock-item-icon">${iconMarkup(item)}</span>
          <span class="mock-item-label">${escapeHtml(title)}</span>
          ${chevron}
        </div>
      `);
    });
  }

  parts.push('<div class="mock-sep"></div>');
  if (win11) {
    parts.push(`
      <div class="mock-item muted">
        <span class="mock-item-icon"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg></span>
        <span class="mock-item-label">${escapeHtml(t.mockMoreOptions)}</span>
      </div>
    `);
  } else {
    const tail = isObjectScope ? t.mockProperties : t.mockRefresh;
    parts.push(`
      <div class="mock-item muted">
        <span class="mock-item-icon"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/></svg></span>
        <span class="mock-item-label">${escapeHtml(tail)}</span>
      </div>
    `);
  }

  mockMenu.innerHTML = parts.join("");
}

function renderItemBlock(item) {
  const t = tr();
  const title = itemTitle(item);
  const desc = itemDescription(item);
  const enabled = effectiveEnabled(item);
  const isPending = pendingHklm.has(item.id);
  const isBusy = busyIds.has(item.id);
  const expanded = expandedIds.has(item.id);

  const riskClass = item.risk === "critical"
    ? "badge-critical"
    : item.risk === "caution"
      ? "badge-caution"
      : "badge-safe";
  const riskLabel = item.risk === "critical"
    ? t.riskCritical
    : item.risk === "caution"
      ? t.riskCaution
      : t.riskSafe;

  const hiveLabel = item.hive === "hklm" ? "HKLM" : "HKCU";
  const sharedOther = (item.shared_scopes || []).filter((s) => s !== activeScope);
  const sharedHtml = sharedOther.length > 0
    ? `<div class="item-shared">${escapeHtml(t.sharedPrefix)} ${escapeHtml(sharedOther.map(s => t.scopesMap[s] || s).join(", "))}</div>`
    : "";

  const detailLines = [
    `<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailReg)}:</span><span class="detail-v">${escapeHtml(hiveLabel)}\\${escapeHtml(item.registry_path)}</span></div>`
  ];
  if (item.command) {
    detailLines.push(`<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailCmd)}:</span><span class="detail-v">${escapeHtml(item.command)}</span></div>`);
  }
  if (item.clsid) {
    detailLines.push(`<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailClsid)}:</span><span class="detail-v">${escapeHtml(item.clsid)}</span></div>`);
  }
  if (item.dll_path) {
    detailLines.push(`<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailDll)}:</span><span class="detail-v">${escapeHtml(item.dll_path)}</span></div>`);
  }

  return `
    <div class="item-block ${enabled ? "" : "disabled-item"} ${expanded ? "expanded" : ""} ${isBusy ? "busy-item" : ""}" data-id="${escapeHtml(item.id)}">
      <div class="item-main">
        <div class="item-icon">${iconMarkup(item)}</div>
        <div class="item-body">
          <div class="item-top">
            <span class="item-title" title="${escapeHtml(title)}">${escapeHtml(title)}</span>
            <span class="badge ${riskClass}">${escapeHtml(riskLabel)}</span>
            <span class="badge badge-meta">${hiveLabel}</span>
            ${item.is_extended ? '<span class="badge badge-meta">Shift</span>' : ""}
            ${item.has_submenu ? `<span class="badge badge-meta">${escapeHtml(t.submenuTag)}</span>` : ""}
            ${isPending ? `<span class="badge badge-pending">${escapeHtml(t.pendingTag)}</span>` : ""}
          </div>
          <div class="item-desc">${escapeHtml(desc)}</div>
          ${sharedHtml}
        </div>
        <label class="switch" data-switch="1">
          <input type="checkbox" ${enabled ? "checked" : ""} ${isBusy ? "disabled" : ""} data-toggle-id="${escapeHtml(item.id)}" />
          <span class="track"><span class="thumb"></span></span>
        </label>
      </div>
      <div class="item-details">${detailLines.join("")}</div>
    </div>
  `;
}

function renderContextList() {
  const t = tr();
  if (isScanning) {
    ctxList.innerHTML = `<div class="card"><div class="empty-state"><div class="empty-desc">${escapeHtml(t.loading)}</div></div></div>`;
    return;
  }

  const query = ctxSearch.value.trim().toLowerCase();
  let hiddenCritical = 0;

  const filtered = currentItems.filter((item) => {
    if (!config.show_critical_items && item.risk === "critical") {
      hiddenCritical += 1;
      return false;
    }
    if (!query) return true;
    const hay = [
      itemTitle(item),
      item.key_name,
      item.description_ru,
      item.description_en,
      item.command || "",
      item.clsid || "",
      item.dll_path || ""
    ].join(" ").toLowerCase();
    return hay.includes(query);
  });

  ctxStats.textContent = hiddenCritical > 0
    ? `${filtered.length} · ${t.hiddenCritical(hiddenCritical)}`
    : String(filtered.length);

  if (filtered.length === 0) {
    ctxList.innerHTML = `
      <div class="card">
        <div class="empty-state">
          <div class="empty-title">${escapeHtml(t.emptyTitle)}</div>
          <div class="empty-desc">${escapeHtml(t.emptyDesc)}</div>
        </div>
      </div>
    `;
    renderPreview();
    return;
  }

  const shellItems = filtered.filter((i) => i.kind === "shell_verb");
  const comItems = filtered.filter((i) => i.kind === "shell_ex_handler");
  const groups = [];

  if (shellItems.length > 0) {
    groups.push(`
      <div>
        <div class="group-head">
          <h2 class="group-title">${escapeHtml(t.groupShell)}</h2>
          <span class="group-count">${shellItems.length}</span>
        </div>
        <div class="card">${shellItems.map(renderItemBlock).join("")}</div>
      </div>
    `);
  }

  if (comItems.length > 0) {
    groups.push(`
      <div>
        <div class="group-head">
          <h2 class="group-title">${escapeHtml(t.groupShellEx)}</h2>
          <span class="group-count">${comItems.length}</span>
        </div>
        <div class="card">${comItems.map(renderItemBlock).join("")}</div>
      </div>
    `);
  }

  ctxList.innerHTML = groups.join("");
  renderPreview();
}

function renderBackupDiff() {
  const t = tr();
  const snap = backupsData.find((b) => b.id === selectedBackupId);
  if (!snap) {
    bakDiffCount.textContent = "";
    bakDiffStage.innerHTML = `<div class="empty-desc" style="margin:auto; text-align:center;">${escapeHtml(t.bakEmptyDiff)}</div>`;
    return;
  }

  bakDiffCount.textContent = t.bakEntriesCount(snap.entries.length);
  bakDiffStage.innerHTML = snap.entries.map((e) => {
    const hive = e.hive === "hklm" ? "HKLM" : "HKCU";
    const valName = e.value_name === "" ? t.valDefaultName : e.value_name;
    return `
      <div class="diff-card">
        <div class="diff-head">
          <span class="diff-label">${escapeHtml(e.label)}</span>
          <span class="badge badge-meta">${hive}</span>
        </div>
        <div class="diff-path">${escapeHtml(e.subkey)}\\<strong>${escapeHtml(valName)}</strong></div>
        <div class="diff-vals">
          <div class="diff-before">${escapeHtml(t.diffBefore)}: ${escapeHtml(formatRegValue(e.before))}</div>
          <div class="diff-after">${escapeHtml(t.diffAfter)}: ${escapeHtml(formatRegValue(e.after))}</div>
        </div>
      </div>
    `;
  }).join("");
}

function renderBackups() {
  const t = tr();
  const lang = resolvedLang();
  bakCount.textContent = String(backupsData.length);

  if (backupsData.length === 0) {
    selectedBackupId = null;
    bakList.innerHTML = `
      <div class="card">
        <div class="empty-state">
          <div class="empty-title">${escapeHtml(t.bakStageTitle)}</div>
          <div class="empty-desc">${escapeHtml(t.bakStageDesc)}</div>
        </div>
      </div>
    `;
    renderBackupDiff();
    return;
  }

  if (!selectedBackupId || !backupsData.some((b) => b.id === selectedBackupId)) {
    selectedBackupId = backupsData[0].id;
  }

  const rows = backupsData.map((snap) => {
    const summary = lang === "ru" ? snap.summary_ru : snap.summary_en;
    const isSel = snap.id === selectedBackupId;
    return `
      <div class="bak-row ${isSel ? "selected" : ""}" data-bak-id="${escapeHtml(snap.id)}">
        <div class="bak-meta">
          <div class="bak-title" title="${escapeHtml(summary)}">${escapeHtml(summary)}</div>
          <div class="bak-sub">${escapeHtml(snap.created_at)} · ${escapeHtml(t.bakEntriesCount(snap.entries.length))}</div>
        </div>
        <div class="bak-actions">
          <button type="button" class="btn btn-sm" data-bak-reg="${escapeHtml(snap.reg_file)}">${escapeHtml(t.showReg)}</button>
          <button type="button" class="btn btn-sm btn-primary" data-bak-rollback="${escapeHtml(snap.id)}" ${isApplyingBatch ? "disabled" : ""}>${escapeHtml(t.rollback)}</button>
        </div>
      </div>
    `;
  }).join("");

  bakList.innerHTML = `<div class="card">${rows}</div>`;
  renderBackupDiff();
}

function requestScan(scope, silent = false) {
  activeScope = scope;
  const isExt = scope.startsWith("ext:");
  scopeButtons.forEach((btn) => btn.classList.toggle("active", !isExt && btn.dataset.scope === scope));
  extBox.classList.toggle("active", isExt);
  if (!silent) {
    isScanning = true;
    expandedIds.clear();
    renderContextList();
  }
  post({ type: "scan_context", scope });
}

function commitToggle(item, nextEnabled) {
  const needsUac = !STATE.is_elevated && item.requires_elevation;
  if (needsUac) {
    if (nextEnabled === item.enabled) {
      pendingHklm.delete(item.id);
    } else {
      pendingHklm.set(item.id, { item, enable: nextEnabled });
    }
    renderContextList();
    renderActionBar();
    return;
  }

  busyIds.add(item.id);
  renderContextList();
  post({
    type: "apply_changes",
    requests: [{ item_id: item.id, enable: nextEnabled }]
  });
}

function openCriticalConfirm(item, onConfirm) {
  confirmItemName.textContent = itemTitle(item);
  confirmItemDesc.textContent = itemDescription(item);
  pendingConfirmAction = onConfirm;
  confirmModal.hidden = false;
}

function closeCriticalConfirm() {
  confirmModal.hidden = true;
  pendingConfirmAction = null;
}

window.__onContextItems = (payload) => {
  if (payload.scope !== activeScope) return;
  isScanning = false;
  currentItems = Array.isArray(payload.items) ? payload.items : [];
  renderContextList();
};

window.__onBackups = (list) => {
  backupsData = Array.isArray(list) ? list : [];
  renderBackups();
};

window.__onApplyFinished = (res) => {
  const t = tr();
  isApplyingBatch = false;
  (res.applied_ids || []).forEach((id) => busyIds.delete(id));

  if (res.cancelled) {
    showToast(t.uacCancelled, true);
    renderContextList();
    renderBackups();
    renderActionBar();
    return;
  }

  if (!res.ok) {
    showToast(res.error || t.applyError, true);
    renderContextList();
    renderBackups();
    renderActionBar();
    return;
  }

  (res.applied_ids || []).forEach((id) => pendingHklm.delete(id));
  if (res.is_rollback) {
    pendingHklm.clear();
  }
  if (res.needs_explorer_restart) {
    needsExplorerRestart = true;
  }

  if (res.applied_count > 0) {
    showToast(res.is_rollback ? t.rollbackDone : t.appliedDone);
  }

  renderActionBar();
  requestScan(activeScope, true);
  post({ type: "list_backups" });
};

window.__onExplorerRestarted = (res) => {
  const t = tr();
  isRestartingExplorer = false;
  if (res.ok) {
    needsExplorerRestart = false;
    showToast(t.explorerRestarted);
  } else {
    showToast(res.error || t.applyError, true);
  }
  renderActionBar();
};

function applyTranslations() {
  const lang = resolvedLang();
  const t = I18N[lang];
  document.documentElement.lang = lang;

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (key in t && typeof t[key] === "string") el.textContent = t[key];
  });
  document.querySelectorAll("[data-i18n-title]").forEach((el) => {
    const key = el.dataset.i18nTitle;
    if (key in t && typeof t[key] === "string") el.title = t[key];
  });

  ctxSearch.placeholder = t.searchPlaceholder;
  btnMax.title = isMaximized ? t.restore : t.maximize;
  const suffix = STATE.is_portable ? ` · ${t.portableTag}` : "";
  configPathEl.textContent = STATE.config_path + suffix;
  configPathEl.title = STATE.config_path;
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
  adminPill.hidden = !STATE.is_elevated;

  hintBanner.hidden = config.hint_dismissed;

  setSegmented(langButtons, langThumb, config.language, "val");
  setSegmented(themeButtons, themeThumb, config.theme, "val");
  setSegmented(previewButtons, previewThumb, config.preview_style, "val");

  if (config.theme === "system") {
    document.documentElement.removeAttribute("data-theme");
  } else {
    document.documentElement.dataset.theme = config.theme;
  }

  showCritical.checked = config.show_critical_items;
  renderContextList();
  renderBackups();
  renderActionBar();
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
  if (activeTab === "backups") {
    post({ type: "list_backups" });
  }
}));

btnHintClose.addEventListener("click", () => {
  config.hint_dismissed = true;
  hintBanner.hidden = true;
  saveConfig();
});

scopeButtons.forEach((btn) => btn.addEventListener("click", () => {
  requestScan(btn.dataset.scope);
}));

function triggerExtScan() {
  const raw = extInput.value.trim().toLowerCase();
  if (!raw) return;
  const norm = raw.startsWith(".") ? raw : `.${raw}`;
  extInput.value = norm;
  requestScan(`ext:${norm}`);
}

extGo.addEventListener("click", triggerExtScan);
extInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") triggerExtScan();
});

ctxSearch.addEventListener("input", renderContextList);
btnRefreshCtx.addEventListener("click", () => requestScan(activeScope));

btnShiftPreview.addEventListener("click", () => {
  shiftPreview = !shiftPreview;
  renderPreview();
});

ctxList.addEventListener("change", (e) => {
  const input = e.target.closest("input[data-toggle-id]");
  if (!input) return;
  const id = input.dataset.toggleId;
  const item = currentItems.find((x) => x.id === id);
  if (!item) return;

  const nextEnabled = input.checked;
  if (!nextEnabled && item.risk === "critical") {
    input.checked = true;
    openCriticalConfirm(item, () => commitToggle(item, false));
    return;
  }

  commitToggle(item, nextEnabled);
});

ctxList.addEventListener("click", (e) => {
  if (e.target.closest("[data-switch]")) return;
  const main = e.target.closest(".item-main");
  if (!main) return;
  const block = main.closest(".item-block");
  if (!block) return;
  const id = block.dataset.id;
  if (expandedIds.has(id)) {
    expandedIds.delete(id);
    block.classList.remove("expanded");
  } else {
    expandedIds.add(id);
    block.classList.add("expanded");
  }
});

ctxList.addEventListener("mouseover", (e) => {
  const block = e.target.closest(".item-block");
  if (block) setHighlight(block.dataset.id, true);
});
ctxList.addEventListener("mouseleave", () => setHighlight(null, false));

mockMenu.addEventListener("mouseover", (e) => {
  const item = e.target.closest(".mock-item[data-id]");
  if (item) setHighlight(item.dataset.id, false);
});
mockMenu.addEventListener("mouseleave", () => setHighlight(null, false));
mockMenu.addEventListener("click", (e) => {
  const item = e.target.closest(".mock-item[data-id]");
  if (!item) return;
  const row = ctxList.querySelector(`.item-block[data-id="${CSS.escape(item.dataset.id)}"]`);
  if (row) row.scrollIntoView({ block: "center", behavior: "smooth" });
});

bakList.addEventListener("click", (e) => {
  const regBtn = e.target.closest("[data-bak-reg]");
  if (regBtn) {
    post({ type: "reveal_file", path: regBtn.dataset.bakReg });
    return;
  }
  const rbBtn = e.target.closest("[data-bak-rollback]");
  if (rbBtn) {
    if (isApplyingBatch) return;
    isApplyingBatch = true;
    renderBackups();
    post({ type: "rollback_backup", backup_id: rbBtn.dataset.bakRollback });
    return;
  }
  const row = e.target.closest(".bak-row[data-bak-id]");
  if (row) {
    selectedBackupId = row.dataset.bakId;
    renderBackups();
  }
});

btnOpenBackups.addEventListener("click", () => post({ type: "open_backups_folder" }));
btnRefreshBak.addEventListener("click", () => post({ type: "list_backups" }));

btnConfirmCancel.addEventListener("click", closeCriticalConfirm);
btnConfirmOk.addEventListener("click", () => {
  const fn = pendingConfirmAction;
  closeCriticalConfirm();
  if (fn) fn();
});
confirmModal.addEventListener("click", (e) => {
  if (e.target === confirmModal) closeCriticalConfirm();
});

langButtons.forEach((btn) => btn.addEventListener("click", () => {
  config.language = btn.dataset.val;
  applyUI();
  requestAnimationFrame(syncNavThumb);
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
  renderContextList();
  saveConfig();
});

window.addEventListener("resize", syncNavThumb);
applyUI();
requestAnimationFrame(syncNavThumb);
requestScan(activeScope);
post({ type: "list_backups" });
setTimeout(() => post({ type: "ready" }), 0);