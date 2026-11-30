const config = STATE.config;
if (!config.language) config.language = "auto";
if (!config.theme) config.theme = "system";
if (!config.preview_style) config.preview_style = "auto";
config.show_critical_items = Boolean(config.show_critical_items);
config.hint_dismissed = Boolean(config.hint_dismissed);

const MAX_SUBCOMMANDS = 16;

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
    scopeRecycleBin: "Корзина",
    scopeWin11: "Win 11",
    scopeTypes: "Типы",
    scopeImagesShort: "Фото",
    scopeImages: "Изображения",
    scopeVideos: "Видео",
    scopeAudio: "Аудио",
    scopeDocuments: "Документы",
    searchPlaceholder: "Поиск по названию, пути или CLSID...",
    refresh: "Обновить список",
    addCustom: "Добавить",
    win11ClassicTitle: "Классическое контекстное меню Windows 11",
    win11ClassicDesc: "Открывать полное меню сразу по ПКМ (без «Показать дополнительные параметры») · HKCU",
    win11ClassicExternalLocked: (name, hive) => `Управляется сторонней оболочкой ${name} (${hive}). Тумблер заблокирован, чтобы не нарушить её работу.`,
    win11ClassicExternalShadow: (name, hive) => `Пустая запись в HKCU сейчас перекрывает ${name} (${hive}). Отключите тумблер и перезапустите Проводник, чтобы вернуть работу ${name}.`,
    win11ClassicHklmEnforced: "Классическое меню задано системно в HKLM — переключение из HKCU недоступно.",
    win11ClassicEnabled: "Классическое меню включено · перезапустите Проводник",
    win11ClassicDisabled: "Современное меню возвращено · перезапустите Проводник",
    win11ClassicRestoredExternal: (name) => `Запись HKCU удалена · перезапустите Проводник для возврата ${name}`,
    customWin11Note: "В современном меню Windows 11 статические команды отображаются внутри «Показать дополнительные параметры». Чтобы видеть их сразу по первому ПКМ, включите классическое меню.",
    previewWin11Classic: "Win 11 · Классика",
    customBadge: "Свой",
    editCustomTitle: "Редактировать",
    deleteCustomTitle: "Удалить",
    customModalCreate: "Новый пункт контекстного меню",
    customModalEdit: "Редактирование пункта меню",
    customModeSingle: "Одиночная команда",
    customModeSubmenu: "Каскадное подменю",
    customFieldTitle: "Название в меню",
    customTitlePlaceholder: "Например: Открыть в редакторе",
    customFieldScope: "Область показа",
    customScopeExt: "Расширение (.ext)",
    customFieldIcon: "Значок (.ico / .exe / .dll, индекс через запятую)",
    customIconPlaceholder: "Например: shell32.dll,-70 или путь к .exe",
    customFieldExe: "Программа или скрипт",
    customExePlaceholder: "Например: notepad.exe или C:\\Tools\\app.exe",
    customFieldArgs: "Аргументы запуска",
    customArgsPlaceholder: "Например: \"%1\" (или оставьте пустым)",
    browse: "Обзор...",
    customSubcommands: "Подкоманды меню",
    customAddSub: "Подкоманда",
    customSubTitlePh: "Название подкоманды",
    customSubExePh: "Путь к программе или команде",
    customSubArgsPh: "Аргументы",
    customSubIconPh: "Значок (.ico/.exe/.dll, необязательно)",
    customMoveUp: "Выше",
    customMoveDown: "Ниже",
    customRemoveSub: "Удалить подкоманду",
    customFieldPosition: "Позиция в меню",
    customPosDefault: "Обычная",
    customPosTop: "Сверху",
    customPosBottom: "Снизу",
    customFieldShift: "Только по Shift",
    customFieldShiftDesc: "Флаг Extended — скрывать в обычном меню",
    save: "Сохранить",
    saving: "Сохранение...",
    deleteConfirmBtn: "Удалить",
    deleteCustomModalTitle: "Удаление пользовательского пункта",
    deleteCustomModalDesc: "Ветка реестра в HKCU будет полностью удалена. Перед удалением создаётся резервная копия (JSON + .reg), доступная для отката в 1 клик.",
    customSaved: "Пункт сохранён · бэкап создан",
    customDeleted: "Пункт удалён · бэкап создан",
    customErrTitle: "Укажите название пункта меню.",
    customErrExt: "Укажите корректное расширение файла (например, .jpg).",
    customErrExe: "Укажите исполняемый файл или команду.",
    customErrExeQuotes: "Путь к программе не должен содержать кавычек внутри — перенесите параметры в поле «Аргументы запуска».",
    customErrPng: "Классическое меню Проводника не поддерживает .png — используйте .ico, .exe или .dll.",
    customErrSubEmpty: "Добавьте хотя бы одну подкоманду.",
    customErrSubMax: "Проводник поддерживает не более 16 подкоманд в одном подменю.",
    customErrSubFields: (n) => `Заполните название и программу для подкоманды #${n}.`,
    customErrSubQuotes: (n) => `В подкоманде #${n} уберите кавычки из поля программы и перенесите ключи в «Аргументы».`,
    argHintFile: "\"%1\" — полный путь к выбранному файлу; \"%W\" — рабочий каталог процесса. Оставьте пустым, чтобы запускать программу без аргументов.",
    argHintFolder: "\"%1\" — полный путь к выбранной папке; \"%W\" — рабочий каталог процесса. Оставьте пустым, чтобы запускать программу без аргументов.",
    argHintBg: "\"%V\" — путь к открытой папке (в фоне %1 не передаётся Проводником); \"%W\" — рабочий каталог процесса.",
    argHintDrive: "\"%1\" и \"%V\" — корень диска (например, C:\\; слэш перед кавычкой может экранировать её в части программ); \"%W\" — рабочий каталог.",
    argHintRecycle: "Корзина — виртуальная папка без пути на диске, поэтому плейсхолдеры %1 / %V / %W здесь не передаются.",
    chipFile: "Путь к файлу",
    chipFolder: "Путь к папке",
    chipDrive: "Корень диска",
    chipDir: "Текущая папка",
    chipDriveCur: "Текущий диск",
    chipWorkDir: "Рабочий каталог",
    groupShell: "Классические команды (Shell)",
    groupShellEx: "Расширения оболочки (ShellEx / COM)",
    groupWin11: "Современное меню Windows 11 (MSIX)",
    riskSafe: "Безопасно",
    riskCaution: "Осторожно",
    riskCritical: "Критично",
    submenuTag: "Подменю",
    pendingTag: "Ожидает UAC",
    missingBinaryTag: "Нет файла",
    missingBinaryHint: "Файл программы или DLL не найден на диске — вероятный след удалённого приложения.",
    orphanBlockedTitle: (n) => `Осиротевшие записи в Shell Extensions\\Blocked (${n})`,
    orphanBlockedDesc: "Эти CLSID отсутствуют в реестре и в MSIX/PackagedCom — следы удалённых программ. Очистка создаёт бэкап (JSON + .reg).",
    orphanBlockedClean: "Очистить",
    orphanBlockedCleanUac: "Очистить (UAC)",
    orphanBlockedCleaning: "Очистка...",
    sharedPrefix: "Также влияет на:",
    formatsPrefix: "Форматы:",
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
    navPreviewNote: "Симуляция левой панели Проводника. Наведите на узел слева для подсветки.",
    mockMoreOptions: "Показать дополнительные параметры",
    mockClassicSection: "Классическое меню",
    mockProperties: "Свойства",
    mockRefresh: "Обновить",
    mockPinnedSample: "Закреплённые папки",
    mockDriveC: "Локальный диск (C:)",
    navReadyTitle: "Область навигации Проводника",
    navFactoryReset: "Заводской сброс",
    navHealthOk: "Всё в норме",
    navHealthIssues: (n) => `проблем: ${n}`,
    navDiagTitle: (n) => `Обнаружены проблемы навигации (${n})`,
    navDiagFixBtn: "Исправить всё",
    navBadgeBroken: "Сбой",
    navBadgeConflict: "Конфликт",
    navBadgeUac: "UAC",
    navBadgeAutoFix: "Авто-исправление",
    navBadgeManual: "Вручную",
    navGroupCore: "Основные узлы",
    navGroupCloud: "Облака и устройства",
    navGroupBehavior: "Поведение Проводника и кэш",
    navBehOpenThisPc: "Открывать Проводник в «Этот компьютер»",
    navBehOpenThisPcDesc: "Вместо «Главной / Быстрого доступа» при открытии нового окна",
    navBehRecent: "Показывать недавние файлы",
    navBehRecentDesc: "Отображение недавно открытых документов в Быстром доступе",
    navBehFrequent: "Показывать частые папки",
    navBehFrequentDesc: "Автоматически добавлять часто используемые папки",
    navBehAllFolders: "Показывать все папки в дереве",
    navBehAllFoldersDesc: "Отображать Рабочий стол, Панель управления и профиль",
    navBehExpand: "Раскрывать до открытой папки",
    navBehExpandDesc: "Автоматически раскрывать ветку дерева до текущего каталога",
    navCacheTitle: "Кэш Быстрого доступа (AutomaticDestinations)",
    navCacheMissing: "Файл кэша отсутствует (создастся автоматически при работе Проводника)",
    navCacheSize: (kb) => `Размер: ${kb} КБ · хранит список закреплённых папок`,
    navCacheWarnSize: (kb) => `Размер: ${kb} КБ (разросся) · может вызывать задержки закрепления`,
    navCacheShow: "Показать",
    navCacheReset: "Сбросить кэш",
    navResetModalTitle: "Заводской сброс области навигации",
    navResetModalDesc: "Восстановит удалённые системные ветки NameSpace под вашу сборку Windows, снимет конфликты HubMode / NonEnum / IsPinned и вернёт стандартный вид боковой панели. Перед записью создаётся полный бэкап (JSON + .reg).",
    navResetCacheTitle: "Также сбросить кэш Быстрого доступа",
    navResetCacheCap: (kb) => kb > 0 ? `Файл (${kb} КБ) сохранится в backups. Закреплённые папки нужно будет закрепить заново.` : "Файл кэша сейчас отсутствует.",
    navResetConfirm: "Выполнить сброс",
    navResetDone: "Навигация сброшена к заводским настройкам",
    navResetNothing: "Все параметры реестра уже соответствуют заводским",
    qaCacheResetDone: "Кэш Быстрого доступа сброшен (копия в backups)",
    navBrokenHint: "Сбой «Главной» · возможен призрачный разделитель",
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
    restartPrompt: "Изменения применены — перезапустите Проводник для обновления интерфейса",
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
      drive: "Диски",
      recycle_bin: "Корзина",
      images: "Изображения",
      videos: "Видео",
      audio: "Аудио",
      documents: "Документы"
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
    scopeRecycleBin: "Recycle Bin",
    scopeWin11: "Win 11",
    scopeTypes: "Types",
    scopeImagesShort: "Images",
    scopeImages: "Images",
    scopeVideos: "Videos",
    scopeAudio: "Audio",
    scopeDocuments: "Documents",
    searchPlaceholder: "Search by title, path, or CLSID...",
    refresh: "Refresh list",
    addCustom: "Add",
    win11ClassicTitle: "Windows 11 Classic Context Menu",
    win11ClassicDesc: "Open the full menu directly on right-click (skip \"Show more options\") · HKCU",
    win11ClassicExternalLocked: (name, hive) => `Managed by ${name} (${hive}). Toggle is locked to avoid breaking it.`,
    win11ClassicExternalShadow: (name, hive) => `Empty HKCU override is shadowing ${name} (${hive}). Turn this off and restart Explorer to restore ${name}.`,
    win11ClassicHklmEnforced: "Classic context menu is enforced system-wide in HKLM and cannot be toggled from HKCU.",
    win11ClassicEnabled: "Classic menu enabled · restart Explorer",
    win11ClassicDisabled: "Modern menu restored · restart Explorer",
    win11ClassicRestoredExternal: (name) => `HKCU override removed · restart Explorer to restore ${name}`,
    customWin11Note: "In Windows 11's modern menu, static commands appear under \"Show more options\". Enable the classic context menu to show them directly on right-click.",
    previewWin11Classic: "Win 11 · Classic",
    customBadge: "Custom",
    editCustomTitle: "Edit",
    deleteCustomTitle: "Delete",
    customModalCreate: "New Context Menu Item",
    customModalEdit: "Edit Custom Menu Item",
    customModeSingle: "Single Command",
    customModeSubmenu: "Cascade Submenu",
    customFieldTitle: "Menu label",
    customTitlePlaceholder: "e.g. Open in Editor",
    customFieldScope: "Target scope",
    customScopeExt: "Extension (.ext)",
    customFieldIcon: "Icon (.ico / .exe / .dll, optional ,index)",
    customIconPlaceholder: "e.g. shell32.dll,-70 or path to .exe",
    customFieldExe: "Executable or script",
    customExePlaceholder: "e.g. notepad.exe or C:\\Tools\\app.exe",
    customFieldArgs: "Arguments",
    customArgsPlaceholder: "e.g. \"%1\" (or leave empty)",
    browse: "Browse...",
    customSubcommands: "Submenu commands",
    customAddSub: "Subcommand",
    customSubTitlePh: "Subcommand title",
    customSubExePh: "Executable or command",
    customSubArgsPh: "Arguments",
    customSubIconPh: "Icon (.ico/.exe/.dll, optional)",
    customMoveUp: "Move up",
    customMoveDown: "Move down",
    customRemoveSub: "Remove subcommand",
    customFieldPosition: "Menu position",
    customPosDefault: "Default",
    customPosTop: "Top",
    customPosBottom: "Bottom",
    customFieldShift: "Shift-only",
    customFieldShiftDesc: "Extended flag — show only on Shift + Right-Click",
    save: "Save",
    saving: "Saving...",
    deleteConfirmBtn: "Delete",
    deleteCustomModalTitle: "Delete Custom Menu Item",
    deleteCustomModalDesc: "The HKCU registry key will be completely removed. A backup (JSON + .reg) is created first so you can roll back in 1 click.",
    customSaved: "Item saved · backup created",
    customDeleted: "Item deleted · backup created",
    customErrTitle: "Enter a menu label.",
    customErrExt: "Enter a valid file extension (e.g. .jpg).",
    customErrExe: "Specify an executable or command.",
    customErrExeQuotes: "Executable path must not contain inner quotes — move parameters into Arguments.",
    customErrPng: "Classic Explorer context menus do not support .png icons — use .ico, .exe, or .dll.",
    customErrSubEmpty: "Add at least one subcommand.",
    customErrSubMax: "Explorer supports at most 16 subcommands per cascade menu.",
    customErrSubFields: (n) => `Fill in title and executable for subcommand #${n}.`,
    customErrSubQuotes: (n) => `Remove inner quotes from subcommand #${n} executable and move flags into Arguments.`,
    argHintFile: "\"%1\" — full path to the selected file; \"%W\" — process working directory. Leave empty to launch without arguments.",
    argHintFolder: "\"%1\" — full path to the selected folder; \"%W\" — process working directory. Leave empty to launch without arguments.",
    argHintBg: "\"%V\" — current open folder path (%1 is not populated on background clicks); \"%W\" — process working directory.",
    argHintDrive: "\"%1\" and \"%V\" — drive root (e.g. C:\\; a trailing backslash before a quote can escape it in some apps); \"%W\" — working directory.",
    argHintRecycle: "Recycle Bin is a virtual folder with no filesystem path, so %1 / %V / %W placeholders are not passed.",
    chipFile: "File path",
    chipFolder: "Folder path",
    chipDrive: "Drive root",
    chipDir: "Current folder",
    chipDriveCur: "Current drive",
    chipWorkDir: "Working dir",
    groupShell: "Static Commands (Shell)",
    groupShellEx: "Shell Extensions (ShellEx / COM)",
    groupWin11: "Windows 11 Modern Menu (MSIX)",
    riskSafe: "Safe",
    riskCaution: "Caution",
    riskCritical: "Critical",
    submenuTag: "Submenu",
    pendingTag: "Pending UAC",
    missingBinaryTag: "Missing file",
    missingBinaryHint: "Executable or DLL is missing on disk — likely leftover from an uninstalled app.",
    orphanBlockedTitle: (n) => `Orphaned entries in Shell Extensions\\Blocked (${n})`,
    orphanBlockedDesc: "These CLSIDs are absent from both Registry and MSIX/PackagedCom — leftovers from removed apps. Cleanup creates a backup (JSON + .reg).",
    orphanBlockedClean: "Clean",
    orphanBlockedCleanUac: "Clean (UAC)",
    orphanBlockedCleaning: "Cleaning...",
    sharedPrefix: "Also affects:",
    formatsPrefix: "Formats:",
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
    navPreviewNote: "Explorer sidebar simulation. Hover a node on the left to highlight it.",
    mockMoreOptions: "Show more options",
    mockClassicSection: "Classic menu",
    mockProperties: "Properties",
    mockRefresh: "Refresh",
    mockPinnedSample: "Pinned folders",
    mockDriveC: "Local Disk (C:)",
    navReadyTitle: "Explorer Navigation Pane",
    navFactoryReset: "Factory Reset",
    navHealthOk: "Healthy",
    navHealthIssues: (n) => `issues: ${n}`,
    navDiagTitle: (n) => `Navigation issues detected (${n})`,
    navDiagFixBtn: "Fix all",
    navBadgeBroken: "Broken",
    navBadgeConflict: "Conflict",
    navBadgeUac: "UAC",
    navBadgeAutoFix: "Auto-fix",
    navBadgeManual: "Manual",
    navGroupCore: "Core Nodes",
    navGroupCloud: "Cloud & Devices",
    navGroupBehavior: "Explorer Behavior & Cache",
    navBehOpenThisPc: "Open File Explorer to This PC",
    navBehOpenThisPcDesc: "Instead of Home / Quick Access when opening a new window",
    navBehRecent: "Show recently used files",
    navBehRecentDesc: "Display recent documents inside Quick Access",
    navBehFrequent: "Show frequently used folders",
    navBehFrequentDesc: "Automatically list frequently visited folders",
    navBehAllFolders: "Show all folders in tree",
    navBehAllFoldersDesc: "Display Desktop, Control Panel, and user profile",
    navBehExpand: "Expand to open folder",
    navBehExpandDesc: "Automatically expand the tree to the current directory",
    navCacheTitle: "Quick Access Cache (AutomaticDestinations)",
    navCacheMissing: "Cache file is absent (Explorer will recreate it automatically)",
    navCacheSize: (kb) => `Size: ${kb} KB · stores pinned folders list`,
    navCacheWarnSize: (kb) => `Size: ${kb} KB (oversized) · may delay newly pinned folders`,
    navCacheShow: "Show",
    navCacheReset: "Reset cache",
    navResetModalTitle: "Navigation Pane Factory Reset",
    navResetModalDesc: "Restores deleted NameSpace system keys for your Windows build, clears HubMode / NonEnum / IsPinned conflicts, and resets sidebar defaults. Automatic backup (JSON + .reg) is created first.",
    navResetCacheTitle: "Also reset Quick Access cache",
    navResetCacheCap: (kb) => kb > 0 ? `File (${kb} KB) will be backed up first. You will need to re-pin custom folders.` : "Cache file does not exist right now.",
    navResetConfirm: "Run Factory Reset",
    navResetDone: "Navigation restored to factory defaults",
    navResetNothing: "All registry keys already match factory defaults",
    qaCacheResetDone: "Quick Access cache reset (backup saved)",
    navBrokenHint: "Home desync · phantom separator glitch possible",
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
    restartPrompt: "Changes applied — restart Explorer to refresh UI",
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
      drive: "Drives",
      recycle_bin: "Recycle Bin",
      images: "Images",
      videos: "Videos",
      audio: "Audio",
      documents: "Documents"
    }
  }
};

const SVG_FALLBACK_SHELL = '<svg viewBox="0 0 24 24"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>';
const SVG_FALLBACK_COM = '<svg viewBox="0 0 24 24"><path d="M12 2L2 7l10 5 10-5-10-5z"/><path d="M2 17l10 5 10-5"/><path d="M2 12l10 5 10-5"/></svg>';
const SVG_FALLBACK_WIN11 = '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="8" height="8" rx="1.5"/><rect x="13" y="3" width="8" height="8" rx="1.5"/><rect x="3" y="13" width="8" height="8" rx="1.5"/><rect x="13" y="13" width="8" height="8" rx="1.5"/></svg>';
const SVG_CHEVRON = '<svg class="mock-chevron" viewBox="0 0 24 24"><polyline points="9 18 15 12 9 6"/></svg>';
const SVG_SHIELD = '<svg viewBox="0 0 24 24"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>';
const SVG_REFRESH = '<svg viewBox="0 0 24 24"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>';
const SVG_WARN = '<svg viewBox="0 0 24 24"><path d="M12 9v4"/><path d="M12 17h.01"/><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/></svg>';
const SVG_EDIT = '<svg viewBox="0 0 24 24"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg>';
const SVG_TRASH = '<svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/></svg>';
const SVG_UP = '<svg viewBox="0 0 24 24"><polyline points="18 15 12 9 6 15"/></svg>';
const SVG_DOWN = '<svg viewBox="0 0 24 24"><polyline points="6 9 12 15 18 9"/></svg>';

const NAV_ICONS = {
  home: '<svg viewBox="0 0 24 24"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>',
  gallery: '<svg viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>',
  this_pc: '<svg viewBox="0 0 24 24"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>',
  libraries: '<svg viewBox="0 0 24 24"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>',
  network: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>',
  recycle_bin: '<svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/></svg>',
  linux_wsl: '<svg viewBox="0 0 24 24"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>',
  cloud: '<svg viewBox="0 0 24 24"><path d="M18 10h-1.26A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10z"/></svg>',
  folder: '<svg viewBox="0 0 24 24"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>',
  drive: '<svg viewBox="0 0 24 24"><line x1="22" y1="12" x2="2" y2="12"/><path d="M5.45 5.11L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>'
};

const QA_CACHE_WARN_BYTES = 262144;

const shellEl = document.getElementById("window-shell");
const titlebar = document.getElementById("titlebar");
const osPill = document.getElementById("os-pill");
const adminPill = document.getElementById("admin-pill");
const navAnomalyDot = document.getElementById("nav-anomaly-dot");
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

const CATEGORY_SCOPES = new Set(["images", "videos", "audio", "documents"]);
const scopeButtons = [...document.querySelectorAll("#scope-bar .scope-chip")];
const scopeWin11Btn = document.getElementById("scope-win11");
const catDropdown = document.getElementById("cat-dropdown");
const catBtn = document.getElementById("cat-btn");
const catBtnLabel = document.getElementById("cat-btn-label");
const catMenu = document.getElementById("cat-menu");
const catItems = [...document.querySelectorAll("#cat-menu .cat-item")];
const extBox = document.getElementById("ext-box");
const extInput = document.getElementById("ext-input");
const extGo = document.getElementById("ext-go");
const ctxSearch = document.getElementById("ctx-search");
const ctxStats = document.getElementById("ctx-stats");
const ctxList = document.getElementById("ctx-list");
const btnAddCustom = document.getElementById("btn-add-custom");
const btnRefreshCtx = document.getElementById("btn-refresh-ctx");
const win11ClassicBar = document.getElementById("win11-classic-bar");
const win11ClassicBadge = document.getElementById("win11-classic-badge");
const win11ClassicDesc = document.getElementById("win11-classic-desc");
const win11ClassicToggle = document.getElementById("win11-classic-toggle");
const btnShiftPreview = document.getElementById("btn-shift-preview");
const mockMenu = document.getElementById("mock-menu");
const previewOsBadge = document.getElementById("preview-os-badge");
const previewNote = document.getElementById("preview-note");

const navHealthPill = document.getElementById("nav-health-pill");
const btnNavFactoryReset = document.getElementById("btn-nav-factory-reset");
const btnRefreshNav = document.getElementById("btn-refresh-nav");
const navList = document.getElementById("nav-list");
const mockNav = document.getElementById("mock-nav");
const navPreviewNote = document.getElementById("nav-preview-note");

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
const confirmModalTitle = document.getElementById("confirm-modal-title");
const confirmItemName = document.getElementById("confirm-item-name");
const confirmItemDesc = document.getElementById("confirm-item-desc");
const btnConfirmCancel = document.getElementById("btn-confirm-cancel");
const btnConfirmOk = document.getElementById("btn-confirm-ok");

const navResetModal = document.getElementById("nav-reset-modal");
const navResetCacheCaption = document.getElementById("nav-reset-cache-caption");
const navResetCacheCheck = document.getElementById("nav-reset-cache-check");
const btnNavResetCancel = document.getElementById("btn-nav-reset-cancel");
const btnNavResetOk = document.getElementById("btn-nav-reset-ok");

const customModal = document.getElementById("custom-modal");
const customModalTitle = document.getElementById("custom-modal-title");
const customModeButtons = [...document.querySelectorAll("#custom-mode-seg button")];
const customModeThumb = document.getElementById("custom-mode-thumb");
const customTitleInput = document.getElementById("custom-title");
const customScopeSelect = document.getElementById("custom-scope");
const customExtInput = document.getElementById("custom-ext");
const customIconInput = document.getElementById("custom-icon");
const customIconPreview = document.getElementById("custom-icon-preview");
const btnPickCustomIcon = document.getElementById("btn-pick-custom-icon");
const customSingleSection = document.getElementById("custom-single-section");
const customExeInput = document.getElementById("custom-exe");
const btnPickCustomExe = document.getElementById("btn-pick-custom-exe");
const customArgsInput = document.getElementById("custom-args");
const customArgChips = document.getElementById("custom-arg-chips");
const customArgHint = document.getElementById("custom-arg-hint");
const customSubmenuSection = document.getElementById("custom-submenu-section");
const customSubCount = document.getElementById("custom-sub-count");
const btnAddSubcommand = document.getElementById("btn-add-subcommand");
const customSubArgHint = document.getElementById("custom-sub-arg-hint");
const customSubList = document.getElementById("custom-sub-list");
const customPosButtons = [...document.querySelectorAll("#custom-pos-seg button")];
const customPosThumb = document.getElementById("custom-pos-thumb");
const customExtendedCheck = document.getElementById("custom-extended");
const customWin11Note = document.getElementById("custom-win11-note");
const customFormError = document.getElementById("custom-form-error");
const btnCustomCancel = document.getElementById("btn-custom-cancel");
const btnCustomSave = document.getElementById("btn-custom-save");

const views = {
  context: document.getElementById("view-context"),
  navigation: document.getElementById("view-navigation"),
  backups: document.getElementById("view-backups"),
  settings: document.getElementById("view-settings")
};

function normalizeClassicStatus(raw, fallbackEnabled) {
  if (raw && typeof raw === "object") {
    return {
      enabled: Boolean(raw.enabled),
      blocked_by_external: Boolean(raw.blocked_by_external),
      external_handler_name: raw.external_handler_name || null,
      external_handler_path: raw.external_handler_path || null,
      external_handler_hive: raw.external_handler_hive || null
    };
  }
  return {
    enabled: Boolean(fallbackEnabled),
    blocked_by_external: false,
    external_handler_name: null,
    external_handler_path: null,
    external_handler_hive: null
  };
}

let activeTab = "context";
let activeScope = "all_files";
let settingsOpen = false;
let isMaximized = false;
let isScanning = false;
let isScanningNav = false;
let shiftPreview = false;
let isApplyingBatch = false;
let isCleaningOrphans = false;
let isNavBusy = false;
let isRestartingExplorer = false;
let needsExplorerRestart = false;
let win11ClassicStatus = normalizeClassicStatus(STATE.win11_classic_status, STATE.win11_classic_menu);
let win11ClassicMenu = win11ClassicStatus.enabled;
let isTogglingWin11Classic = false;
let toastTimer = null;

let currentItems = [];
let orphanedBlocked = [];
let navState = null;
let backupsData = [];
let selectedBackupId = null;
let expandedIds = new Set();
let expandedNavIds = new Set();
let pendingHklm = new Map();
let busyIds = new Set();
let busyDeleteByPath = new Map();
let busyNavIds = new Set();
let pendingConfirmAction = null;

let customDraft = null;
let isCustomSaving = false;
let isCustomLoading = false;
let seqCounter = 1;
let pendingPick = null;
const pendingIconRequests = new Map();
const iconDebounceTimers = new Map();

function nextSeq(prefix) {
  seqCounter += 1;
  return `${prefix}_${seqCounter}`;
}

function post(msg) {
  window.ipc.postMessage(JSON.stringify(msg));
}

function escapeHtml(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function resolvedLang() {
  const raw = config.language === "auto" ? STATE.system_language : config.language;
  return raw === "ru" ? "ru" : "en";
}

function tr() {
  return I18N[resolvedLang()];
}

function formatHiveLabel(hive) {
  return hive === "hklm" ? "HKLM" : "HKCU";
}

function resolvedPreviewWin11() {
  if (config.preview_style === "win11") return true;
  if (config.preview_style === "win10") return false;
  return Boolean(STATE.is_win11) && !win11ClassicMenu;
}

function renderWin11ClassicBar() {
  if (!win11ClassicBar || !win11ClassicToggle) return;
  const t = tr();
  const st = win11ClassicStatus;
  win11ClassicBar.hidden = !STATE.is_win11;
  win11ClassicBar.classList.toggle("busy-item", isTogglingWin11Classic);

  const hasExternal = Boolean(st.external_handler_name);
  const hive = formatHiveLabel(st.external_handler_hive);
  const locked = Boolean(st.blocked_by_external);
  const shadowing = !locked && st.enabled && hasExternal;

  win11ClassicBar.classList.toggle("external-locked", locked || shadowing);
  win11ClassicToggle.checked = st.enabled;
  win11ClassicToggle.disabled = isTogglingWin11Classic || locked;

  if (win11ClassicBadge) {
    if (hasExternal) {
      win11ClassicBadge.hidden = false;
      win11ClassicBadge.textContent = `${st.external_handler_name} (${hive})`;
      win11ClassicBadge.title = st.external_handler_path || "";
    } else if (locked) {
      win11ClassicBadge.hidden = false;
      win11ClassicBadge.textContent = hive;
      win11ClassicBadge.title = "";
    } else {
      win11ClassicBadge.hidden = true;
      win11ClassicBadge.textContent = "";
      win11ClassicBadge.title = "";
    }
  }

  if (win11ClassicDesc) {
    if (locked && hasExternal) {
      win11ClassicDesc.textContent = t.win11ClassicExternalLocked(st.external_handler_name, hive);
      win11ClassicDesc.title = st.external_handler_path || "";
    } else if (locked) {
      win11ClassicDesc.textContent = t.win11ClassicHklmEnforced;
      win11ClassicDesc.title = "";
    } else if (shadowing) {
      win11ClassicDesc.textContent = t.win11ClassicExternalShadow(st.external_handler_name, hive);
      win11ClassicDesc.title = st.external_handler_path || "";
    } else {
      win11ClassicDesc.textContent = t.win11ClassicDesc;
      win11ClassicDesc.title = "";
    }
  }

  if (customWin11Note) {
    customWin11Note.hidden = !(STATE.is_win11 && !st.enabled && !hasExternal);
  }
}

function showToast(text, isError = false) {
  toastEl.classList.toggle("error", isError);
  toastIconEl.innerHTML = isError
    ? '<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>'
    : '<polyline points="20 6 9 17 4 12"></polyline>';
  toastTextEl.textContent = text;
  toastEl.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toastEl.classList.remove("visible"), isError ? 3400 : 2100);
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
  const fallback = item.kind === "win11_command" ? SVG_FALLBACK_WIN11 : item.kind === "shell_ex_handler" ? SVG_FALLBACK_COM : SVG_FALLBACK_SHELL;
  if (!item.icon_url) return fallback;
  return `<img src="${escapeHtml(item.icon_url)}" loading="lazy" alt="" onerror="this.style.display='none';this.nextElementSibling.style.display='block';" /><span style="display:none">${fallback}</span>`;
}

function previewBoxMarkup(iconUrl) {
  if (!iconUrl) return SVG_FALLBACK_SHELL;
  return `<img src="${escapeHtml(iconUrl)}" alt="" onerror="this.style.display='none';this.nextElementSibling.style.display='block';" /><span style="display:none">${SVG_FALLBACK_SHELL}</span>`;
}

function navNodeIcon(node) {
  return NAV_ICONS[node.id] || NAV_ICONS.cloud;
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

function isPngIconPath(raw) {
  let s = String(raw || "").trim();
  if (s.startsWith("@")) s = s.slice(1).trim();
  if (s.startsWith('"') && s.endsWith('"') && s.length >= 2) {
    s = s.slice(1, -1).trim();
  }
  const commaIdx = s.lastIndexOf(",");
  if (commaIdx > 0 && /^-?\d+$/.test(s.slice(commaIdx + 1).trim())) {
    s = s.slice(0, commaIdx).trim();
  }
  s = s.replace(/^"+|"+$/g, "");
  return /\.png$/i.test(s);
}

function hasInnerQuotes(raw) {
  let s = String(raw || "").trim();
  if (s.startsWith('"') && s.endsWith('"') && s.length >= 2) {
    s = s.slice(1, -1);
  }
  return s.includes('"');
}

function defaultArgForScope(scopeVal) {
  if (scopeVal === "directory_background" || scopeVal === "desktop_background") return "\"%V\"";
  if (scopeVal === "recycle_bin") return "";
  return "\"%1\"";
}

function scopeArgChips(scopeVal) {
  const t = tr();
  if (scopeVal === "recycle_bin") return [];
  if (scopeVal === "directory_background" || scopeVal === "desktop_background") {
    return [
      { token: "\"%V\"", label: t.chipDir },
      { token: "\"%W\"", label: t.chipWorkDir }
    ];
  }
  if (scopeVal === "drive") {
    return [
      { token: "\"%1\"", label: t.chipDrive },
      { token: "\"%V\"", label: t.chipDriveCur },
      { token: "\"%W\"", label: t.chipWorkDir }
    ];
  }
  if (scopeVal === "directory") {
    return [
      { token: "\"%1\"", label: t.chipFolder },
      { token: "\"%W\"", label: t.chipWorkDir }
    ];
  }
  return [
    { token: "\"%1\"", label: t.chipFile },
    { token: "\"%W\"", label: t.chipWorkDir }
  ];
}

function scopeArgHintText(scopeVal) {
  const t = tr();
  if (scopeVal === "directory_background" || scopeVal === "desktop_background") return t.argHintBg;
  if (scopeVal === "drive") return t.argHintDrive;
  if (scopeVal === "recycle_bin") return t.argHintRecycle;
  if (scopeVal === "directory") return t.argHintFolder;
  return t.argHintFile;
}

function insertTokenAtCursor(input, token) {
  const start = input.selectionStart ?? input.value.length;
  const end = input.selectionEnd ?? input.value.length;
  const before = input.value.slice(0, start);
  const after = input.value.slice(end);
  const padLeft = before.length > 0 && !/\s$/.test(before) ? " " : "";
  const padRight = after.length > 0 && !/^\s/.test(after) ? " " : "";
  const inserted = `${padLeft}${token}${padRight}`;
  input.value = `${before}${inserted}${after}`;
  const cursor = start + inserted.length;
  input.focus();
  input.setSelectionRange(cursor, cursor);
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

function scheduleIconPreview(targetKey, source, immediate = false) {
  const prevTimer = iconDebounceTimers.get(targetKey);
  if (prevTimer) {
    clearTimeout(prevTimer);
    iconDebounceTimers.delete(targetKey);
  }
  const clean = String(source || "").trim();
  const applyUrl = (url) => {
    if (!customDraft) return;
    if (targetKey === "main") {
      customDraft._iconUrl = url;
      customIconPreview.innerHTML = previewBoxMarkup(url);
    } else if (targetKey.startsWith("sub:")) {
      const uid = targetKey.slice(4);
      const sub = customDraft.subcommands.find((s) => s._uid === uid);
      if (sub) {
        sub._iconUrl = url;
        const box = customSubList.querySelector(`[data-sub-preview="${CSS.escape(uid)}"]`);
        if (box) box.innerHTML = previewBoxMarkup(url);
      }
    }
  };

  if (!clean || isPngIconPath(clean)) {
    pendingIconRequests.delete(targetKey);
    applyUrl(null);
    return;
  }

  const send = () => {
    const reqId = nextSeq("ico");
    pendingIconRequests.set(targetKey, { reqId, source: clean });
    post({ type: "preview_icon", request_id: reqId, source: clean });
  };

  if (immediate) {
    send();
  } else {
    iconDebounceTimers.set(targetKey, setTimeout(() => {
      iconDebounceTimers.delete(targetKey);
      send();
    }, 180));
  }
}

function showCustomError(msg) {
  if (!msg) {
    customFormError.hidden = true;
    customFormError.textContent = "";
    return;
  }
  customFormError.textContent = msg;
  customFormError.hidden = false;
}

function renderCustomArgHelpers() {
  if (!customDraft) return;
  const scopeVal = customScopeSelect.value;
  const chips = scopeArgChips(scopeVal);
  const hint = scopeArgHintText(scopeVal);
  customArgChips.innerHTML = chips.map((c) => `
    <button type="button" class="arg-chip" data-arg-token="${escapeHtml(c.token)}" title="${escapeHtml(c.token)} — ${escapeHtml(c.label)}"><code>${escapeHtml(c.token)}</code><span>${escapeHtml(c.label)}</span></button>
  `).join("");
  customArgHint.textContent = hint;
  if (customSubArgHint) {
    customSubArgHint.textContent = hint;
  }
}

function renderCustomSubcommands() {
  if (!customDraft) return;
  const t = tr();
  const list = customDraft.subcommands;
  customSubCount.textContent = `${list.length} / ${MAX_SUBCOMMANDS}`;
  btnAddSubcommand.disabled = isCustomSaving || list.length >= MAX_SUBCOMMANDS;
  const chips = scopeArgChips(customScopeSelect.value);
  const primaryChip = chips[0] || null;

  customSubList.innerHTML = list.map((sub, idx) => {
    const num = String(idx + 1).padStart(2, "0");
    const uid = escapeHtml(sub._uid);
    return `
      <div class="subcmd-card" data-sub-uid="${uid}">
        <div class="subcmd-top">
          <span class="subcmd-idx">${num}</span>
          <input type="text" class="field-input" data-sub-field="title" value="${escapeHtml(sub.title)}" placeholder="${escapeHtml(t.customSubTitlePh)}" maxlength="120" />
          <div class="subcmd-btns">
            <button type="button" class="item-action-btn" data-sub-move="-1" title="${escapeHtml(t.customMoveUp)}" ${idx === 0 ? "disabled" : ""}>${SVG_UP}</button>
            <button type="button" class="item-action-btn" data-sub-move="1" title="${escapeHtml(t.customMoveDown)}" ${idx === list.length - 1 ? "disabled" : ""}>${SVG_DOWN}</button>
            <button type="button" class="item-action-btn danger" data-sub-remove="1" title="${escapeHtml(t.customRemoveSub)}">${SVG_TRASH}</button>
          </div>
        </div>
        <div class="subcmd-grid">
          <div class="input-group">
            <input type="text" class="field-input" data-sub-field="executable" value="${escapeHtml(sub.executable)}" placeholder="${escapeHtml(t.customSubExePh)}" />
            <button type="button" class="btn btn-sm" data-sub-pick="executable">${escapeHtml(t.browse)}</button>
          </div>
          <div class="input-group">
            <input type="text" class="field-input field-mono" data-sub-field="arguments" value="${escapeHtml(sub.arguments)}" placeholder="${escapeHtml(t.customSubArgsPh)}" />
            ${primaryChip ? `<button type="button" class="arg-chip" data-sub-arg="${escapeHtml(primaryChip.token)}" title="${escapeHtml(primaryChip.token)} — ${escapeHtml(primaryChip.label)}"><code>${escapeHtml(primaryChip.token)}</code></button>` : ""}
          </div>
        </div>
        <div class="input-group">
          <div class="icon-preview-box sm" data-sub-preview="${uid}">${previewBoxMarkup(sub._iconUrl)}</div>
          <input type="text" class="field-input" data-sub-field="icon" value="${escapeHtml(sub.icon)}" placeholder="${escapeHtml(t.customSubIconPh)}" />
          <button type="button" class="btn btn-sm" data-sub-pick="icon">${escapeHtml(t.browse)}</button>
        </div>
      </div>
    `;
  }).join("");
}

function syncCustomModeUI() {
  if (!customDraft) return;
  const mode = customDraft.is_submenu ? "submenu" : "single";
  setSegmented(customModeButtons, customModeThumb, mode, "mode");
  customSingleSection.hidden = customDraft.is_submenu;
  customSubmenuSection.hidden = !customDraft.is_submenu;
  if (customDraft.is_submenu && customDraft.subcommands.length === 0) {
    customDraft.subcommands.push({
      _uid: nextSeq("sub"),
      title: "",
      executable: "",
      arguments: defaultArgForScope(customScopeSelect.value),
      icon: "",
      _iconUrl: null
    });
  }
  if (customDraft.is_submenu) {
    renderCustomSubcommands();
  }
}

function openCustomModal(spec) {
  const t = tr();
  isCustomSaving = false;
  pendingPick = null;
  pendingIconRequests.clear();
  iconDebounceTimers.forEach((timer) => clearTimeout(timer));
  iconDebounceTimers.clear();

  let scopeVal = spec.scope || activeScope;
  let extVal = "";
  if (scopeVal === "win11_all" || CATEGORY_SCOPES.has(scopeVal)) {
    scopeVal = "all_files";
  } else if (scopeVal.startsWith("ext:")) {
    extVal = scopeVal.slice(4);
    scopeVal = "ext";
  }

  customDraft = {
    original_registry_path: spec.original_registry_path || null,
    scope: scopeVal,
    ext: extVal,
    title: spec.title || "",
    executable: spec.executable || "",
    arguments: spec.arguments ?? (spec.original_registry_path ? "" : defaultArgForScope(scopeVal)),
    icon: spec.icon || "",
    extended: Boolean(spec.extended),
    position: spec.position || "",
    is_submenu: Boolean(spec.is_submenu),
    subcommands: Array.isArray(spec.subcommands)
      ? spec.subcommands.map((s) => ({
          _uid: nextSeq("sub"),
          title: s.title || "",
          executable: s.executable || "",
          arguments: s.arguments || "",
          icon: s.icon || "",
          _iconUrl: null
        }))
      : [],
    _iconUrl: null
  };

  customModalTitle.textContent = customDraft.original_registry_path
    ? t.customModalEdit
    : t.customModalCreate;
  customTitleInput.value = customDraft.title;
  customTitleInput.placeholder = t.customTitlePlaceholder;
  customScopeSelect.value = customDraft.scope;
  customExtInput.hidden = customDraft.scope !== "ext";
  customExtInput.value = customDraft.ext;
  customIconInput.value = customDraft.icon;
  customIconInput.placeholder = t.customIconPlaceholder;
  customIconPreview.innerHTML = previewBoxMarkup(null);
  customExeInput.value = customDraft.executable;
  customExeInput.placeholder = t.customExePlaceholder;
  customArgsInput.value = customDraft.arguments;
  customArgsInput.placeholder = t.customArgsPlaceholder;
  customExtendedCheck.checked = customDraft.extended;
  if (customWin11Note) {
    customWin11Note.hidden = !(
      STATE.is_win11 && !win11ClassicStatus.enabled && !win11ClassicStatus.external_handler_name
    );
  }
  setSegmented(customPosButtons, customPosThumb, customDraft.position, "pos");
  btnCustomSave.disabled = false;
  btnCustomSave.textContent = t.save;
  showCustomError("");

  renderCustomArgHelpers();
  syncCustomModeUI();
  customModal.hidden = false;

  if (customDraft.icon.trim()) {
    scheduleIconPreview("main", customDraft.icon, true);
  }
  for (const sub of customDraft.subcommands) {
    if (sub.icon.trim()) {
      scheduleIconPreview(`sub:${sub._uid}`, sub.icon, true);
    }
  }
  requestAnimationFrame(() => customTitleInput.focus());
}

function closeCustomModal() {
  if (isCustomSaving) return;
  customModal.hidden = true;
  customDraft = null;
  pendingPick = null;
  pendingIconRequests.clear();
  iconDebounceTimers.forEach((timer) => clearTimeout(timer));
  iconDebounceTimers.clear();
}

function buildValidatedCustomSpec() {
  const t = tr();
  if (!customDraft) return null;

  const title = customTitleInput.value.trim();
  if (!title) {
    showCustomError(t.customErrTitle);
    customTitleInput.focus();
    return null;
  }

  let scope = customScopeSelect.value;
  if (scope === "ext") {
    const rawExt = customExtInput.value.trim().toLowerCase().replace(/^\.+/, "");
    if (!rawExt || rawExt.length > 32 || !/^[a-z0-9_+-]+$/.test(rawExt)) {
      showCustomError(t.customErrExt);
      customExtInput.focus();
      return null;
    }
    scope = `ext:.${rawExt}`;
  }

  const icon = customIconInput.value.trim();
  if (icon && isPngIconPath(icon)) {
    showCustomError(t.customErrPng);
    customIconInput.focus();
    return null;
  }

  const isSubmenu = Boolean(customDraft.is_submenu);
  let executable = "";
  let args = "";
  let subcommands = [];

  if (isSubmenu) {
    if (customDraft.subcommands.length === 0) {
      showCustomError(t.customErrSubEmpty);
      return null;
    }
    if (customDraft.subcommands.length > MAX_SUBCOMMANDS) {
      showCustomError(t.customErrSubMax);
      return null;
    }
    for (let i = 0; i < customDraft.subcommands.length; i += 1) {
      const sub = customDraft.subcommands[i];
      const subTitle = sub.title.trim();
      const subExe = sub.executable.trim();
      const subIcon = sub.icon.trim();
      if (!subTitle || !subExe) {
        showCustomError(t.customErrSubFields(i + 1));
        return null;
      }
      if (hasInnerQuotes(subExe)) {
        showCustomError(t.customErrSubQuotes(i + 1));
        return null;
      }
      if (subIcon && isPngIconPath(subIcon)) {
        showCustomError(t.customErrPng);
        return null;
      }
      subcommands.push({
        title: subTitle,
        executable: subExe,
        arguments: sub.arguments.trim(),
        icon: subIcon
      });
    }
  } else {
    executable = customExeInput.value.trim();
    if (!executable) {
      showCustomError(t.customErrExe);
      customExeInput.focus();
      return null;
    }
    if (hasInnerQuotes(executable)) {
      showCustomError(t.customErrExeQuotes);
      customExeInput.focus();
      return null;
    }
    args = customArgsInput.value.trim();
  }

  showCustomError("");
  return {
    original_registry_path: customDraft.original_registry_path,
    scope,
    title,
    executable,
    arguments: args,
    icon,
    extended: Boolean(customExtendedCheck.checked),
    position: customDraft.position || null,
    is_submenu: isSubmenu,
    subcommands
  };
}

function requestFilePicker(target, kind, initialPath) {
  const reqId = nextSeq("pick");
  pendingPick = { reqId, target };
  post({
    type: "pick_file",
    request_id: reqId,
    kind,
    lang: resolvedLang(),
    initial_path: initialPath ? String(initialPath).trim() || null : null
  });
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
  ctxList.querySelectorAll(".item-block.highlighted").forEach((el) => el.classList.remove("highlighted"));
  mockMenu.querySelectorAll(".mock-item.highlighted").forEach((el) => el.classList.remove("highlighted"));
  if (!itemId) return;
  const row = ctxList.querySelector(`.item-block[data-id="${CSS.escape(itemId)}"]`);
  const preview = mockMenu.querySelector(`.mock-item[data-id="${CSS.escape(itemId)}"]`);
  if (row) row.classList.add("highlighted");
  if (preview) {
    preview.classList.add("highlighted");
    if (scrollPreview) preview.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
}

function setNavHighlight(nodeId, scrollPreview) {
  navList.querySelectorAll(".item-block.highlighted").forEach((el) => el.classList.remove("highlighted"));
  mockNav.querySelectorAll(".mock-nav-item.highlighted").forEach((el) => el.classList.remove("highlighted"));
  if (!nodeId) return;
  const row = navList.querySelector(`.item-block[data-nav-id="${CSS.escape(nodeId)}"]`);
  const preview = mockNav.querySelector(`.mock-nav-item[data-nav-id="${CSS.escape(nodeId)}"]`);
  if (row) row.classList.add("highlighted");
  if (preview) {
    preview.classList.add("highlighted");
    if (scrollPreview) preview.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
}

function sortPreviewByPosition(items) {
  const rank = (item) => {
    const pos = String(item.position || "").toLowerCase();
    if (pos === "top") return 0;
    if (pos === "bottom") return 2;
    return 1;
  };
  return items
    .map((item, idx) => ({ item, idx }))
    .sort((a, b) => rank(a.item) - rank(b.item) || a.idx - b.idx)
    .map((x) => x.item);
}

function renderPreview() {
  const t = tr();
  const win11 = resolvedPreviewWin11();
  mockMenu.classList.toggle("win10", !win11);
  previewOsBadge.textContent = win11
    ? "Windows 11"
    : (config.preview_style === "auto" && STATE.is_win11 && win11ClassicMenu)
      ? t.previewWin11Classic
      : "Windows 10";
  previewNote.textContent = t.previewNote;
  btnShiftPreview.classList.toggle("active", shiftPreview);

  const visibleItems = currentItems.filter((item) => {
    if (!effectiveEnabled(item)) return false;
    if (item.is_extended && !shiftPreview) return false;
    return true;
  });

  const parts = [];
  const isObjectScope = !activeScope.includes("background");
  const showWin11Toolbar = isObjectScope && activeScope !== "recycle_bin";

  if (win11 && showWin11Toolbar) {
    parts.push(`
      <div class="mock-toolbar">
        <span title="Cut"><svg viewBox="0 0 24 24"><circle cx="6" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><line x1="20" y1="4" x2="8.12" y2="15.88"/><line x1="14.47" y1="14.48" x2="20" y2="20"/></svg></span>
        <span title="Copy"><svg viewBox="0 0 24 24"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></span>
        <span title="Rename"><svg viewBox="0 0 24 24"><path d="M12 20h9"/><path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z"/></svg></span>
        <span title="Delete"><svg viewBox="0 0 24 24"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/></svg></span>
      </div>
    `);
  }

  const pushMenuItem = (item) => {
    const title = itemTitle(item);
    const chevron = item.has_submenu || item.kind === "shell_ex_handler" ? SVG_CHEVRON : "";
    parts.push(`
      <div class="mock-item interactive" data-id="${escapeHtml(item.id)}">
        <span class="mock-item-icon">${iconMarkup(item)}</span>
        <span class="mock-item-label">${escapeHtml(title)}</span>
        ${chevron}
      </div>
    `);
  };

  if (visibleItems.length === 0) {
    parts.push(`<div class="mock-item muted"><span class="mock-item-label">${escapeHtml(t.previewEmpty)}</span></div>`);
  } else if (win11) {
    const modernItems = visibleItems.filter((i) => i.kind === "win11_command");
    const classicItems = sortPreviewByPosition(visibleItems.filter((i) => i.kind !== "win11_command"));

    modernItems.forEach(pushMenuItem);
    if (modernItems.length > 0) parts.push('<div class="mock-sep"></div>');

    parts.push(`
      <div class="mock-item muted">
        <span class="mock-item-icon"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg></span>
        <span class="mock-item-label">${escapeHtml(t.mockMoreOptions)}</span>
      </div>
    `);

    if (classicItems.length > 0) {
      parts.push('<div class="mock-sep"></div>');
      parts.push(`<div class="mock-sublabel">${escapeHtml(t.mockClassicSection)}</div>`);
      classicItems.forEach(pushMenuItem);
    }
  } else {
    const previewItems = activeScope === "win11_all"
      ? visibleItems
      : visibleItems.filter((i) => i.kind !== "win11_command");
    if (previewItems.length === 0) {
      parts.push(`<div class="mock-item muted"><span class="mock-item-label">${escapeHtml(t.previewEmpty)}</span></div>`);
    } else {
      sortPreviewByPosition(previewItems).forEach(pushMenuItem);
      parts.push('<div class="mock-sep"></div>');
      const tail = isObjectScope ? t.mockProperties : t.mockRefresh;
      parts.push(`
        <div class="mock-item muted">
          <span class="mock-item-icon"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/></svg></span>
          <span class="mock-item-label">${escapeHtml(tail)}</span>
        </div>
      `);
    }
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

  const hiveLabel = formatHiveLabel(item.hive);
  const sharedOther = (item.shared_scopes || []).filter((s) => s !== activeScope);
  const onlyExtTags = sharedOther.length > 0 && sharedOther.every((s) => s.startsWith("."));
  const sharedPrefix = onlyExtTags ? t.formatsPrefix : t.sharedPrefix;
  const sharedHtml = sharedOther.length > 0
    ? `<div class="item-shared">${escapeHtml(sharedPrefix)} ${escapeHtml(sharedOther.map(s => t.scopesMap[s] || s).join(", "))}</div>`
    : "";

  const posLower = String(item.position || "").toLowerCase();
  const posBadge = posLower === "top"
    ? `<span class="badge badge-meta">${escapeHtml(t.customPosTop)}</span>`
    : posLower === "bottom"
      ? `<span class="badge badge-meta">${escapeHtml(t.customPosBottom)}</span>`
      : "";

  const customActions = item.is_custom
    ? `
      <div class="item-actions" data-no-expand="1">
        <button type="button" class="item-action-btn" data-edit-custom="${escapeHtml(item.registry_path)}" title="${escapeHtml(t.editCustomTitle)}" ${isBusy ? "disabled" : ""}>${SVG_EDIT}</button>
        <button type="button" class="item-action-btn danger" data-delete-custom="${escapeHtml(item.id)}" title="${escapeHtml(t.deleteCustomTitle)}" ${isBusy ? "disabled" : ""}>${SVG_TRASH}</button>
      </div>
    `
    : "";

  const detailLines = [
    `<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailReg)}:</span><span class="detail-v">${escapeHtml(hiveLabel)}\\${escapeHtml(item.registry_path)}</span></div>`
  ];
  if (Array.isArray(item.extra_registry_paths) && item.extra_registry_paths.length > 0) {
    for (const extraPath of item.extra_registry_paths) {
      detailLines.push(`<div class="detail-line"><span class="detail-k">${escapeHtml(t.detailReg)}:</span><span class="detail-v">${escapeHtml(hiveLabel)}\\${escapeHtml(extraPath)}</span></div>`);
    }
  }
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
            ${item.is_custom ? `<span class="badge badge-custom">${escapeHtml(t.customBadge)}</span>` : ""}
            <span class="badge ${riskClass}">${escapeHtml(riskLabel)}</span>
            ${item.kind === "win11_command" ? '<span class="badge badge-win11">Win 11</span>' : ""}
            ${item.is_extended ? '<span class="badge badge-meta">Shift</span>' : ""}
            ${item.has_submenu ? `<span class="badge badge-meta">${escapeHtml(t.submenuTag)}</span>` : ""}
            ${posBadge}
            ${item.is_missing_binary ? `<span class="badge badge-missing">${escapeHtml(t.missingBinaryTag)}</span>` : ""}
            ${isPending ? `<span class="badge badge-pending">${escapeHtml(t.pendingTag)}</span>` : ""}
          </div>
          <div class="item-desc">${escapeHtml(desc)}</div>
          ${item.is_missing_binary ? `<div class="item-issue-broken">${escapeHtml(t.missingBinaryHint)}</div>` : ""}
          ${sharedHtml}
        </div>
        ${customActions}
        <label class="switch" data-switch="1">
          <input type="checkbox" ${enabled ? "checked" : ""} ${isBusy ? "disabled" : ""} data-toggle-id="${escapeHtml(item.id)}" />
          <span class="track"><span class="thumb"></span></span>
        </label>
      </div>
      <div class="item-details">${detailLines.join("")}</div>
    </div>
  `;
}

function renderOrphanBlockedCard() {
  if (!orphanedBlocked || orphanedBlocked.length === 0) return "";
  const t = tr();
  const needsUac = !STATE.is_elevated && orphanedBlocked.some((e) => e.requires_elevation);
  const btnText = isCleaningOrphans
    ? t.orphanBlockedCleaning
    : needsUac
      ? t.orphanBlockedCleanUac
      : t.orphanBlockedClean;

  const rows = orphanedBlocked.map((e) => {
    const hive = formatHiveLabel(e.hive);
    const note = e.value_data ? `<div class="diag-item-detail">${escapeHtml(e.value_data)}</div>` : "";
    return `
      <div class="diag-item">
        <div class="diag-item-top">
          <span class="detail-v">${escapeHtml(e.clsid)}</span>
          <span class="badge badge-meta">${hive}</span>
        </div>
        ${note}
      </div>
    `;
  }).join("");

  return `
    <div class="diag-card">
      <div class="diag-head">
        <div class="diag-head-left">${SVG_WARN}<span>${escapeHtml(t.orphanBlockedTitle(orphanedBlocked.length))}</span></div>
        <button type="button" class="btn btn-sm btn-primary" id="btn-clean-orphaned-blocked" ${isCleaningOrphans ? "disabled" : ""}>${escapeHtml(btnText)}</button>
      </div>
      <div class="diag-item-detail">${escapeHtml(t.orphanBlockedDesc)}</div>
      <div class="diag-list">${rows}</div>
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

  const statsLabel = hiddenCritical > 0
    ? `${filtered.length} · ${t.hiddenCritical(hiddenCritical)}`
    : String(filtered.length);
  ctxStats.textContent = statsLabel;
  ctxStats.title = statsLabel;

  const orphanBanner = !query ? renderOrphanBlockedCard() : "";

  if (filtered.length === 0) {
    ctxList.innerHTML = `
      ${orphanBanner}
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

  const win11Items = filtered.filter((i) => i.kind === "win11_command");
  const shellItems = filtered.filter((i) => i.kind === "shell_verb");
  const comItems = filtered.filter((i) => i.kind === "shell_ex_handler");
  const groups = [];

  if (win11Items.length > 0) {
    groups.push(`
      <div>
        <div class="group-head">
          <h2 class="group-title">${escapeHtml(t.groupWin11)}</h2>
          <span class="group-count">${win11Items.length}</span>
        </div>
        <div class="card">${win11Items.map(renderItemBlock).join("")}</div>
      </div>
    `);
  }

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

  ctxList.innerHTML = orphanBanner + groups.join("");
  renderPreview();
}

function renderNavPreview() {
  const t = tr();
  const lang = resolvedLang();
  navPreviewNote.textContent = t.navPreviewNote;
  if (!navState) {
    mockNav.innerHTML = `<div class="mock-nav-item muted"><span class="mock-nav-label">${escapeHtml(t.loading)}</span></div>`;
    return;
  }

  const byId = new Map(navState.nodes.map((n) => [n.id, n]));
  const nodeLabel = (n) => (lang === "ru" ? n.title_ru : n.title_en);
  const win11Grouped = Boolean(navState.is_win11 && navState.os_build >= 22621);
  const hasHubMode = (navState.anomalies || []).some((a) => a.code === "hub_mode_enabled");
  const sections = [];

  const topGroup = [];
  const home = byId.get("home");
  if (home) {
    if (home.visible) {
      topGroup.push(`
        <div class="mock-nav-item interactive" data-nav-id="home">
          ${NAV_ICONS.home}
          <span class="mock-nav-label">${escapeHtml(nodeLabel(home))}</span>
        </div>
      `);
      if (!win11Grouped) {
        topGroup.push(`
          <div class="mock-nav-item sub">
            ${NAV_ICONS.folder}
            <span class="mock-nav-label">${escapeHtml(t.mockPinnedSample)}</span>
          </div>
        `);
      }
    } else if (home.health === "broken") {
      topGroup.push(`
        <div class="mock-nav-item interactive broken-hint" data-nav-id="home">
          ${SVG_WARN}
          <span class="mock-nav-label">${escapeHtml(t.navBrokenHint)}</span>
        </div>
      `);
    }
  }

  const gallery = byId.get("gallery");
  if (gallery && gallery.visible) {
    topGroup.push(`
      <div class="mock-nav-item interactive" data-nav-id="gallery">
        ${NAV_ICONS.gallery}
        <span class="mock-nav-label">${escapeHtml(nodeLabel(gallery))}</span>
      </div>
    `);
  }
  if (topGroup.length > 0) sections.push(topGroup.join(""));

  if (win11Grouped && !hasHubMode) {
    sections.push(`
      <div class="mock-nav-item muted">
        ${NAV_ICONS.folder}
        <span class="mock-nav-label">${escapeHtml(t.mockPinnedSample)}</span>
      </div>
    `);
  }

  const cloudNodes = navState.nodes.filter((n) => n.group === "cloud" && n.id !== "linux_wsl" && n.visible);
  if (cloudNodes.length > 0) {
    sections.push(cloudNodes.map((n) => `
      <div class="mock-nav-item interactive" data-nav-id="${escapeHtml(n.id)}">
        ${navNodeIcon(n)}
        <span class="mock-nav-label">${escapeHtml(nodeLabel(n))}</span>
      </div>
    `).join(""));
  }

  const mainGroup = [];
  const thisPc = byId.get("this_pc");
  if (thisPc && thisPc.visible) {
    mainGroup.push(`
      <div class="mock-nav-item interactive" data-nav-id="this_pc">
        ${NAV_ICONS.this_pc}
        <span class="mock-nav-label">${escapeHtml(nodeLabel(thisPc))}</span>
      </div>
      <div class="mock-nav-item sub">
        ${NAV_ICONS.drive}
        <span class="mock-nav-label">${escapeHtml(t.mockDriveC)}</span>
      </div>
    `);
  }

  for (const id of ["libraries", "network", "recycle_bin", "linux_wsl"]) {
    const node = byId.get(id);
    if (node && node.visible) {
      mainGroup.push(`
        <div class="mock-nav-item interactive" data-nav-id="${escapeHtml(node.id)}">
          ${navNodeIcon(node)}
          <span class="mock-nav-label">${escapeHtml(nodeLabel(node))}</span>
        </div>
      `);
    }
  }
  if (mainGroup.length > 0) sections.push(mainGroup.join(""));

  mockNav.innerHTML = sections.length > 0
    ? sections.join('<div class="mock-sep"></div>')
    : `<div class="mock-nav-item muted"><span class="mock-nav-label">${escapeHtml(t.previewEmpty)}</span></div>`;
}

function renderNavNodeBlock(node) {
  const t = tr();
  const lang = resolvedLang();
  const title = lang === "ru" ? node.title_ru : node.title_en;
  const desc = lang === "ru" ? node.desc_ru : node.desc_en;
  const issues = lang === "ru" ? node.issues_ru : node.issues_en;
  const isBusy = isNavBusy || busyNavIds.has(node.id);
  const expanded = expandedNavIds.has(node.id);

  let healthBadge = "";
  if (node.health === "broken") {
    healthBadge = `<span class="badge badge-critical">${escapeHtml(t.navBadgeBroken)}</span>`;
  } else if (node.health === "conflict") {
    healthBadge = `<span class="badge badge-caution">${escapeHtml(t.navBadgeConflict)}</span>`;
  }

  const uacBadge = !STATE.is_elevated && node.requires_elevation_to_toggle
    ? `<span class="badge badge-meta">${escapeHtml(t.navBadgeUac)}</span>`
    : "";

  const issuesHtml = issues.length > 0
    ? `<div class="${node.health === "broken" ? "item-issue-broken" : "item-shared"}">${escapeHtml(issues[0])}</div>`
    : "";

  return `
    <div class="item-block ${node.visible ? "" : "disabled-item"} ${expanded ? "expanded" : ""} ${isBusy ? "busy-item" : ""}" data-nav-id="${escapeHtml(node.id)}">
      <div class="item-main">
        <div class="item-icon">${navNodeIcon(node)}</div>
        <div class="item-body">
          <div class="item-top">
            <span class="item-title" title="${escapeHtml(title)}">${escapeHtml(title)}</span>
            ${healthBadge}
            ${uacBadge}
          </div>
          <div class="item-desc">${escapeHtml(desc)}</div>
          ${issuesHtml}
        </div>
        <label class="switch" data-switch="1">
          <input type="checkbox" ${node.visible ? "checked" : ""} ${isBusy ? "disabled" : ""} data-nav-toggle="${escapeHtml(node.id)}" />
          <span class="track"><span class="thumb"></span></span>
        </label>
      </div>
      <div class="item-details">
        <div class="detail-line"><span class="detail-k">${escapeHtml(t.detailClsid)}:</span><span class="detail-v">${escapeHtml(node.clsid)}</span></div>
        ${issues.slice(1).map((line) => `<div class="detail-line"><span class="detail-v">${escapeHtml(line)}</span></div>`).join("")}
      </div>
    </div>
  `;
}

function renderNavigation() {
  const t = tr();
  const lang = resolvedLang();

  if (isScanningNav || !navState) {
    navHealthPill.className = "stats-pill";
    navHealthPill.textContent = "...";
    navList.innerHTML = `<div class="card"><div class="empty-state"><div class="empty-desc">${escapeHtml(t.loading)}</div></div></div>`;
    renderNavPreview();
    return;
  }

  const anomalies = navState.anomalies || [];
  const hasBroken = anomalies.some((a) => a.severity === "broken");
  const hasIssues = anomalies.length > 0;

  navAnomalyDot.hidden = !hasIssues;
  navAnomalyDot.classList.toggle("broken", hasBroken);
  requestAnimationFrame(syncNavThumb);

  navHealthPill.className = `stats-pill ${hasBroken ? "danger" : hasIssues ? "warn" : "ok"}`;
  navHealthPill.textContent = hasIssues ? t.navHealthIssues(anomalies.length) : t.navHealthOk;
  btnNavFactoryReset.disabled = isNavBusy;

  const blocks = [];

  if (hasIssues) {
    const diagRows = anomalies.map((a) => {
      const aTitle = lang === "ru" ? a.title_ru : a.title_en;
      const aDetail = lang === "ru" ? a.detail_ru : a.detail_en;
      const fixBadge = a.auto_fixable
        ? `<span class="badge badge-safe">${escapeHtml(t.navBadgeAutoFix)}</span>`
        : `<span class="badge badge-critical">${escapeHtml(t.navBadgeManual)}</span>`;
      return `
        <div class="diag-item">
          <div class="diag-item-top">
            <span class="diag-item-title">${escapeHtml(aTitle)}</span>
            ${fixBadge}
          </div>
          <div class="diag-item-detail">${escapeHtml(aDetail)}</div>
        </div>
      `;
    }).join("");

    blocks.push(`
      <div class="diag-card ${hasBroken ? "broken" : ""}">
        <div class="diag-head">
          <div class="diag-head-left">${SVG_WARN}<span>${escapeHtml(t.navDiagTitle(anomalies.length))}</span></div>
          <button type="button" class="btn btn-sm btn-primary" id="btn-diag-fix-all" ${isNavBusy ? "disabled" : ""}>${escapeHtml(t.navDiagFixBtn)}</button>
        </div>
        <div class="diag-list">${diagRows}</div>
      </div>
    `);
  }

  const coreNodes = navState.nodes.filter((n) => n.group === "core");
  const cloudNodes = navState.nodes.filter((n) => n.group === "cloud");

  if (coreNodes.length > 0) {
    blocks.push(`
      <div>
        <div class="group-head">
          <h2 class="group-title">${escapeHtml(t.navGroupCore)}</h2>
          <span class="group-count">${coreNodes.length}</span>
        </div>
        <div class="card">${coreNodes.map(renderNavNodeBlock).join("")}</div>
      </div>
    `);
  }

  if (cloudNodes.length > 0) {
    blocks.push(`
      <div>
        <div class="group-head">
          <h2 class="group-title">${escapeHtml(t.navGroupCloud)}</h2>
          <span class="group-count">${cloudNodes.length}</span>
        </div>
        <div class="card">${cloudNodes.map(renderNavNodeBlock).join("")}</div>
      </div>
    `);
  }

  const beh = navState.behavior;
  const behRows = [
    { key: "open_to_this_pc", title: t.navBehOpenThisPc, desc: t.navBehOpenThisPcDesc, val: beh.open_to_this_pc },
    { key: "show_recent_files", title: t.navBehRecent, desc: t.navBehRecentDesc, val: beh.show_recent_files },
    { key: "show_frequent_folders", title: t.navBehFrequent, desc: t.navBehFrequentDesc, val: beh.show_frequent_folders },
    { key: "show_all_folders", title: t.navBehAllFolders, desc: t.navBehAllFoldersDesc, val: beh.show_all_folders },
    { key: "expand_to_current", title: t.navBehExpand, desc: t.navBehExpandDesc, val: beh.expand_to_current }
  ].map((b) => {
    const busy = isNavBusy || busyNavIds.has(`beh:${b.key}`);
    return `
      <div class="row ${busy ? "busy-item" : ""}">
        <div class="row-text">
          <span class="row-title">${escapeHtml(b.title)}</span>
          <span class="row-caption">${escapeHtml(b.desc)}</span>
        </div>
        <label class="switch" data-switch="1">
          <input type="checkbox" ${b.val ? "checked" : ""} ${busy ? "disabled" : ""} data-nav-beh="${escapeHtml(b.key)}" />
          <span class="track"><span class="thumb"></span></span>
        </label>
      </div>
    `;
  }).join("");

  const cache = navState.qa_cache;
  const cacheKb = cache.exists ? Math.max(1, Math.round(cache.size_bytes / 1024)) : 0;
  const cacheWarn = cache.exists && cache.size_bytes >= QA_CACHE_WARN_BYTES;
  const cacheDesc = !cache.exists
    ? t.navCacheMissing
    : cacheWarn
      ? t.navCacheWarnSize(cacheKb)
      : t.navCacheSize(cacheKb);

  const cacheRow = `
    <div class="row ${isNavBusy ? "busy-item" : ""}">
      <div class="row-text">
        <span class="row-title">${escapeHtml(t.navCacheTitle)}</span>
        <span class="row-caption" style="${cacheWarn ? "color: var(--warn);" : ""}">${escapeHtml(cacheDesc)}</span>
      </div>
      <div class="row-actions">
        ${cache.exists ? `<button type="button" class="btn btn-sm" data-reveal-path="${escapeHtml(cache.path)}">${escapeHtml(t.navCacheShow)}</button>` : ""}
        <button type="button" class="btn btn-sm ${cacheWarn ? "btn-warn" : ""}" id="btn-reset-qa-cache" ${!cache.exists || isNavBusy ? "disabled" : ""}>${escapeHtml(t.navCacheReset)}</button>
      </div>
    </div>
  `;

  blocks.push(`
    <div>
      <div class="group-head">
        <h2 class="group-title">${escapeHtml(t.navGroupBehavior)}</h2>
      </div>
      <div class="card">${behRows}${cacheRow}</div>
    </div>
  `);

  navList.innerHTML = blocks.join("");
  renderNavPreview();
}

function openNavResetModal() {
  const t = tr();
  const cache = navState && navState.qa_cache;
  const kb = cache && cache.exists ? Math.max(1, Math.round(cache.size_bytes / 1024)) : 0;
  navResetCacheCaption.textContent = t.navResetCacheCap(kb);
  navResetCacheCheck.disabled = !cache || !cache.exists;
  navResetCacheCheck.checked = Boolean(cache && cache.exists && cache.size_bytes >= QA_CACHE_WARN_BYTES);
  navResetModal.hidden = false;
}

function closeNavResetModal() {
  navResetModal.hidden = true;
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
    const hive = formatHiveLabel(e.hive);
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

function categoryShortLabel(scope) {
  const t = tr();
  if (scope === "images") return t.scopeImagesShort;
  if (scope === "videos") return t.scopeVideos;
  if (scope === "audio") return t.scopeAudio;
  if (scope === "documents") return t.scopeDocuments;
  return t.scopeTypes;
}

function closeCatMenu() {
  if (!catMenu || !catDropdown || !catBtn) return;
  catMenu.hidden = true;
  catDropdown.classList.remove("open");
  catBtn.setAttribute("aria-expanded", "false");
}

function syncCatDropdown() {
  if (!catBtn || !catBtnLabel) return;
  const t = tr();
  const isCat = CATEGORY_SCOPES.has(activeScope);
  catBtn.classList.toggle("active", isCat);
  catBtnLabel.textContent = isCat ? categoryShortLabel(activeScope) : t.scopeTypes;
  catBtn.title = isCat ? (t.scopesMap[activeScope] || "") : t.scopeTypes;
  catItems.forEach((btn) => btn.classList.toggle("active", btn.dataset.catScope === activeScope));
}

function requestScan(scope, silent = false) {
  activeScope = scope;
  closeCatMenu();
  const isExt = scope.startsWith("ext:");
  const isCat = CATEGORY_SCOPES.has(scope);
  if (isExt) {
    extInput.value = scope.slice(4);
  }
  scopeButtons.forEach((btn) => btn.classList.toggle("active", !isExt && !isCat && btn.dataset.scope === scope));
  extBox.classList.toggle("active", isExt);
  syncCatDropdown();
  if (!silent) {
    isScanning = true;
    expandedIds.clear();
    renderContextList();
  }
  post({ type: "scan_context", scope });
}

function requestNavScan(silent = false) {
  if (!silent) {
    isScanningNav = true;
    renderNavigation();
  }
  post({ type: "scan_navigation" });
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

function openConfirmModal(title, okText, itemName, itemDesc, onConfirm) {
  confirmModalTitle.textContent = title;
  btnConfirmOk.textContent = okText;
  confirmItemName.textContent = itemName;
  confirmItemDesc.textContent = itemDesc;
  pendingConfirmAction = onConfirm;
  confirmModal.hidden = false;
}

function openCriticalConfirm(item, onConfirm) {
  const t = tr();
  openConfirmModal(
    t.criticalModalTitle,
    t.criticalConfirm,
    itemTitle(item),
    itemDescription(item),
    onConfirm
  );
}

function openDeleteCustomConfirm(item) {
  const t = tr();
  openConfirmModal(
    t.deleteCustomModalTitle,
    t.deleteConfirmBtn,
    itemTitle(item),
    t.deleteCustomModalDesc,
    () => {
      busyIds.add(item.id);
      busyDeleteByPath.set(item.registry_path, item.id);
      renderContextList();
      post({ type: "delete_custom_item", registry_path: item.registry_path });
    }
  );
}

function closeConfirmModal() {
  confirmModal.hidden = true;
  pendingConfirmAction = null;
}

window.__onContextItems = (payload) => {
  if (payload.scope !== activeScope) return;
  isScanning = false;
  currentItems = Array.isArray(payload.items) ? payload.items : [];
  orphanedBlocked = Array.isArray(payload.orphaned_blocked) ? payload.orphaned_blocked : [];
  if (!isTogglingWin11Classic) {
    win11ClassicStatus = normalizeClassicStatus(
      payload.win11_classic_status,
      typeof payload.win11_classic_menu === "boolean" ? payload.win11_classic_menu : win11ClassicMenu
    );
    win11ClassicMenu = win11ClassicStatus.enabled;
    renderWin11ClassicBar();
  }
  renderContextList();
};

window.__onWin11ClassicMenuToggled = (res) => {
  const t = tr();
  isTogglingWin11Classic = false;
  win11ClassicStatus = normalizeClassicStatus(
    res.status,
    typeof res.enabled === "boolean" ? res.enabled : win11ClassicMenu
  );
  win11ClassicMenu = win11ClassicStatus.enabled;
  renderWin11ClassicBar();
  renderPreview();

  if (!res.ok) {
    showToast(res.error || t.applyError, true);
    return;
  }

  if (res.needs_explorer_restart) {
    needsExplorerRestart = true;
    renderActionBar();
  }

  if (res.applied_count > 0) {
    if (!win11ClassicMenu && win11ClassicStatus.external_handler_name) {
      showToast(t.win11ClassicRestoredExternal(win11ClassicStatus.external_handler_name));
    } else {
      showToast(win11ClassicMenu ? t.win11ClassicEnabled : t.win11ClassicDisabled);
    }
  }
  post({ type: "list_backups" });
};

window.__onFilePicked = (payload) => {
  if (!pendingPick || payload.request_id !== pendingPick.reqId) return;
  const target = pendingPick.target;
  pendingPick = null;
  if (!payload.path || !customDraft) return;

  if (target.type === "main_exe") {
    customExeInput.value = payload.path;
    customDraft.executable = payload.path;
    if (!customIconInput.value.trim()) {
      customIconInput.value = payload.path;
      customDraft.icon = payload.path;
      scheduleIconPreview("main", payload.path, true);
    }
  } else if (target.type === "main_icon") {
    customIconInput.value = payload.path;
    customDraft.icon = payload.path;
    scheduleIconPreview("main", payload.path, true);
  } else if (target.type === "sub_exe" || target.type === "sub_icon") {
    const sub = customDraft.subcommands.find((s) => s._uid === target.uid);
    if (!sub) return;
    const card = customSubList.querySelector(`.subcmd-card[data-sub-uid="${CSS.escape(target.uid)}"]`);
    if (target.type === "sub_exe") {
      sub.executable = payload.path;
      const exeInput = card && card.querySelector('[data-sub-field="executable"]');
      if (exeInput) exeInput.value = payload.path;
      if (!sub.icon.trim()) {
        sub.icon = payload.path;
        const icoInput = card && card.querySelector('[data-sub-field="icon"]');
        if (icoInput) icoInput.value = payload.path;
        scheduleIconPreview(`sub:${sub._uid}`, payload.path, true);
      }
    } else {
      sub.icon = payload.path;
      const icoInput = card && card.querySelector('[data-sub-field="icon"]');
      if (icoInput) icoInput.value = payload.path;
      scheduleIconPreview(`sub:${sub._uid}`, payload.path, true);
    }
  }
};

window.__onIconPreview = (payload) => {
  if (!customDraft) return;
  for (const [targetKey, expected] of pendingIconRequests.entries()) {
    if (expected.reqId !== payload.request_id) continue;
    pendingIconRequests.delete(targetKey);
    const url = payload.icon_url || null;
    if (targetKey === "main") {
      customDraft._iconUrl = url;
      customIconPreview.innerHTML = previewBoxMarkup(url);
    } else if (targetKey.startsWith("sub:")) {
      const uid = targetKey.slice(4);
      const sub = customDraft.subcommands.find((s) => s._uid === uid);
      if (sub) {
        sub._iconUrl = url;
        const box = customSubList.querySelector(`[data-sub-preview="${CSS.escape(uid)}"]`);
        if (box) box.innerHTML = previewBoxMarkup(url);
      }
    }
    break;
  }
};

window.__onCustomItemLoaded = (payload) => {
  isCustomLoading = false;
  if (!payload.ok || !payload.spec) {
    showToast(payload.error || tr().applyError, true);
    return;
  }
  openCustomModal(payload.spec);
};

window.__onCustomActionFinished = (res) => {
  const t = tr();
  isCustomSaving = false;
  btnCustomSave.disabled = false;
  btnCustomSave.textContent = t.save;

  if (res.action === "delete") {
    if (res.registry_path && busyDeleteByPath.has(res.registry_path)) {
      busyIds.delete(busyDeleteByPath.get(res.registry_path));
      busyDeleteByPath.delete(res.registry_path);
    } else {
      busyDeleteByPath.forEach((id) => busyIds.delete(id));
      busyDeleteByPath.clear();
    }
  }

  if (!res.ok) {
    if (res.action === "save" && !customModal.hidden) {
      showCustomError(res.error || t.applyError);
    } else {
      showToast(res.error || t.applyError, true);
      renderContextList();
    }
    return;
  }

  if (res.action === "save") {
    closeCustomModal();
    showToast(t.customSaved);
    const targetScope = res.scope || activeScope;
    requestScan(targetScope, targetScope === activeScope);
  } else {
    showToast(t.customDeleted);
    requestScan(activeScope, true);
  }
  post({ type: "list_backups" });
};

window.__onNavigationState = (state) => {
  isScanningNav = false;
  navState = state;
  renderNavigation();
};

window.__onNavApplyFinished = (res) => {
  const t = tr();
  isNavBusy = false;
  if (res.target_id) {
    busyNavIds.delete(res.target_id);
    busyNavIds.delete(`beh:${res.target_id}`);
  } else {
    busyNavIds.clear();
  }

  if (res.cancelled) {
    showToast(t.uacCancelled, true);
    renderNavigation();
    return;
  }

  if (!res.ok) {
    showToast(res.error || t.applyError, true);
    renderNavigation();
    return;
  }

  if (res.needs_explorer_restart) {
    needsExplorerRestart = true;
    renderActionBar();
  }

  if (res.action === "factory_reset") {
    if (res.applied_count > 0 || res.cache_reset) {
      showToast(t.navResetDone);
    } else {
      showToast(t.navResetNothing);
    }
  } else if (res.action === "reset_qa_cache") {
    showToast(t.qaCacheResetDone);
  } else if (res.applied_count > 0) {
    showToast(t.appliedDone);
  }

  requestNavScan(true);
  post({ type: "list_backups" });
};

window.__onBackups = (list) => {
  backupsData = Array.isArray(list) ? list : [];
  renderBackups();
};

window.__onApplyFinished = (res) => {
  const t = tr();
  isApplyingBatch = false;
  isCleaningOrphans = false;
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
  if (res.is_rollback) {
    requestNavScan(true);
  }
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
  syncCatDropdown();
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
  if (scopeWin11Btn) scopeWin11Btn.hidden = !STATE.is_win11;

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
  renderWin11ClassicBar();
  renderContextList();
  renderNavigation();
  renderBackups();
  renderActionBar();
}

window.__setMaximized = (max) => {
  isMaximized = Boolean(max);
  shellEl.classList.toggle("maximized", isMaximized);
  iconMax.innerHTML = isMaximized
    ? '<rect x="5" y="8" width="11" height="11" rx="1.8" /><path d="M8 8V6.5A1.5 1.5 0 0 1 9.5 5H17.5A1.5 1.5 0 0 1 19 6.5V14.5A1.5 1.5 0 0 1 17.5 16H16" />'
    : '<rect x="5" y="5" width="14" height="14" rx="2" />';
  const t = tr();
  btnMax.title = isMaximized ? t.restore : t.maximize;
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
  if (activeTab === "navigation") {
    requestNavScan(Boolean(navState));
  } else if (activeTab === "backups") {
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

if (catBtn && catMenu) {
  catBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    const nextOpen = catMenu.hidden;
    catMenu.hidden = !nextOpen;
    catDropdown.classList.toggle("open", nextOpen);
    catBtn.setAttribute("aria-expanded", nextOpen ? "true" : "false");
  });

  catMenu.addEventListener("click", (e) => {
    const item = e.target.closest("[data-cat-scope]");
    if (!item) return;
    requestScan(item.dataset.catScope);
  });

  document.addEventListener("click", (e) => {
    if (!catMenu.hidden && catDropdown && !catDropdown.contains(e.target)) {
      closeCatMenu();
    }
  });
}

function triggerExtScan() {
  const raw = extInput.value.trim().toLowerCase().replace(/^\.+/, "");
  if (!raw) return;
  if (raw.length > 32 || !/^[a-z0-9_+-]+$/.test(raw)) {
    showToast(tr().customErrExt, true);
    extInput.focus();
    return;
  }
  const norm = `.${raw}`;
  extInput.value = norm;
  requestScan(`ext:${norm}`);
}

extGo.addEventListener("click", triggerExtScan);
extInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") triggerExtScan();
});

ctxSearch.addEventListener("input", renderContextList);
btnRefreshCtx.addEventListener("click", () => requestScan(activeScope));
btnAddCustom.addEventListener("click", () => openCustomModal({ scope: activeScope }));

if (win11ClassicToggle) {
  win11ClassicToggle.addEventListener("change", () => {
    if (isTogglingWin11Classic || win11ClassicStatus.blocked_by_external) {
      win11ClassicToggle.checked = win11ClassicStatus.enabled;
      return;
    }
    const nextEnable = win11ClassicToggle.checked;
    isTogglingWin11Classic = true;
    win11ClassicBar.classList.add("busy-item");
    win11ClassicToggle.disabled = true;
    post({ type: "toggle_win11_classic_menu", enable: nextEnable });
  });
}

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
  if (e.target.closest("#btn-clean-orphaned-blocked")) {
    if (isCleaningOrphans || orphanedBlocked.length === 0) return;
    isCleaningOrphans = true;
    renderContextList();
    post({ type: "clean_orphaned_blocked" });
    return;
  }
  const editBtn = e.target.closest("[data-edit-custom]");
  if (editBtn) {
    if (isCustomLoading) return;
    isCustomLoading = true;
    post({ type: "get_custom_item", registry_path: editBtn.dataset.editCustom });
    return;
  }
  const delBtn = e.target.closest("[data-delete-custom]");
  if (delBtn) {
    const item = currentItems.find((x) => x.id === delBtn.dataset.deleteCustom);
    if (item) openDeleteCustomConfirm(item);
    return;
  }
  if (e.target.closest("[data-switch], [data-no-expand]")) return;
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

customModeButtons.forEach((btn) => btn.addEventListener("click", () => {
  if (!customDraft || isCustomSaving) return;
  customDraft.is_submenu = btn.dataset.mode === "submenu";
  showCustomError("");
  syncCustomModeUI();
}));

customPosButtons.forEach((btn) => btn.addEventListener("click", () => {
  if (!customDraft || isCustomSaving) return;
  customDraft.position = btn.dataset.pos;
  setSegmented(customPosButtons, customPosThumb, customDraft.position, "pos");
}));

customScopeSelect.addEventListener("change", () => {
  if (!customDraft) return;
  const prevDefault = defaultArgForScope(customDraft.scope);
  customDraft.scope = customScopeSelect.value;
  customExtInput.hidden = customDraft.scope !== "ext";
  const nextDefault = defaultArgForScope(customDraft.scope);
  if (customArgsInput.value.trim() === prevDefault) {
    customArgsInput.value = nextDefault;
    customDraft.arguments = nextDefault;
  }
  renderCustomArgHelpers();
  if (customDraft.is_submenu) {
    renderCustomSubcommands();
  }
});

customIconInput.addEventListener("input", () => {
  if (!customDraft) return;
  customDraft.icon = customIconInput.value;
  scheduleIconPreview("main", customIconInput.value, false);
});

customExeInput.addEventListener("input", () => {
  if (customDraft) customDraft.executable = customExeInput.value;
});

customArgsInput.addEventListener("input", () => {
  if (customDraft) customDraft.arguments = customArgsInput.value;
});

btnPickCustomExe.addEventListener("click", () => {
  requestFilePicker({ type: "main_exe" }, "executable", customExeInput.value);
});

btnPickCustomIcon.addEventListener("click", () => {
  requestFilePicker(
    { type: "main_icon" },
    "icon",
    customIconInput.value || customExeInput.value
  );
});

customArgChips.addEventListener("click", (e) => {
  const chip = e.target.closest("[data-arg-token]");
  if (!chip) return;
  insertTokenAtCursor(customArgsInput, chip.dataset.argToken);
});

btnAddSubcommand.addEventListener("click", () => {
  if (!customDraft || isCustomSaving || customDraft.subcommands.length >= MAX_SUBCOMMANDS) return;
  customDraft.subcommands.push({
    _uid: nextSeq("sub"),
    title: "",
    executable: "",
    arguments: defaultArgForScope(customScopeSelect.value),
    icon: "",
    _iconUrl: null
  });
  showCustomError("");
  renderCustomSubcommands();
  const lastTitle = customSubList.querySelector('.subcmd-card:last-child [data-sub-field="title"]');
  if (lastTitle) lastTitle.focus();
});

customSubList.addEventListener("input", (e) => {
  if (!customDraft) return;
  const input = e.target.closest("[data-sub-field]");
  if (!input) return;
  const card = input.closest(".subcmd-card");
  if (!card) return;
  const sub = customDraft.subcommands.find((s) => s._uid === card.dataset.subUid);
  if (!sub) return;
  const field = input.dataset.subField;
  sub[field] = input.value;
  if (field === "icon") {
    scheduleIconPreview(`sub:${sub._uid}`, input.value, false);
  }
});

customSubList.addEventListener("click", (e) => {
  if (!customDraft || isCustomSaving) return;
  const card = e.target.closest(".subcmd-card");
  if (!card) return;
  const uid = card.dataset.subUid;
  const idx = customDraft.subcommands.findIndex((s) => s._uid === uid);
  if (idx < 0) return;

  const moveBtn = e.target.closest("[data-sub-move]");
  if (moveBtn) {
    const delta = Number(moveBtn.dataset.subMove);
    const nextIdx = idx + delta;
    if (nextIdx >= 0 && nextIdx < customDraft.subcommands.length) {
      const [moved] = customDraft.subcommands.splice(idx, 1);
      customDraft.subcommands.splice(nextIdx, 0, moved);
      renderCustomSubcommands();
    }
    return;
  }

  if (e.target.closest("[data-sub-remove]")) {
    customDraft.subcommands.splice(idx, 1);
    renderCustomSubcommands();
    return;
  }

  const pickBtn = e.target.closest("[data-sub-pick]");
  if (pickBtn) {
    const sub = customDraft.subcommands[idx];
    const kind = pickBtn.dataset.subPick;
    requestFilePicker(
      { type: kind === "icon" ? "sub_icon" : "sub_exe", uid },
      kind,
      kind === "icon" ? (sub.icon || sub.executable) : sub.executable
    );
    return;
  }

  const argBtn = e.target.closest("[data-sub-arg]");
  if (argBtn) {
    const argsInput = card.querySelector('[data-sub-field="arguments"]');
    if (argsInput) insertTokenAtCursor(argsInput, argBtn.dataset.subArg);
  }
});

btnCustomCancel.addEventListener("click", closeCustomModal);
customModal.addEventListener("click", (e) => {
  if (e.target === customModal) closeCustomModal();
});
btnCustomSave.addEventListener("click", () => {
  if (isCustomSaving) return;
  const spec = buildValidatedCustomSpec();
  if (!spec) return;
  isCustomSaving = true;
  btnCustomSave.disabled = true;
  btnCustomSave.textContent = tr().saving;
  post({ type: "save_custom_item", spec });
});

btnRefreshNav.addEventListener("click", () => requestNavScan(false));
btnNavFactoryReset.addEventListener("click", openNavResetModal);

navList.addEventListener("change", (e) => {
  const nodeInput = e.target.closest("input[data-nav-toggle]");
  if (nodeInput) {
    const nodeId = nodeInput.dataset.navToggle;
    busyNavIds.add(nodeId);
    renderNavigation();
    post({ type: "toggle_nav_node", node_id: nodeId, enable: nodeInput.checked });
    return;
  }
  const behInput = e.target.closest("input[data-nav-beh]");
  if (behInput) {
    const key = behInput.dataset.navBeh;
    busyNavIds.add(`beh:${key}`);
    renderNavigation();
    post({ type: "toggle_nav_behavior", key, enabled: behInput.checked });
  }
});

navList.addEventListener("click", (e) => {
  if (e.target.closest("#btn-diag-fix-all")) {
    openNavResetModal();
    return;
  }
  const revealBtn = e.target.closest("[data-reveal-path]");
  if (revealBtn) {
    post({ type: "reveal_file", path: revealBtn.dataset.revealPath });
    return;
  }
  if (e.target.closest("#btn-reset-qa-cache")) {
    if (isNavBusy) return;
    isNavBusy = true;
    renderNavigation();
    post({ type: "reset_quick_access_cache" });
    return;
  }
  if (e.target.closest("[data-switch]")) return;
  const main = e.target.closest(".item-main");
  if (!main) return;
  const block = main.closest(".item-block[data-nav-id]");
  if (!block) return;
  const id = block.dataset.navId;
  if (expandedNavIds.has(id)) {
    expandedNavIds.delete(id);
    block.classList.remove("expanded");
  } else {
    expandedNavIds.add(id);
    block.classList.add("expanded");
  }
});

navList.addEventListener("mouseover", (e) => {
  const block = e.target.closest(".item-block[data-nav-id]");
  if (block) setNavHighlight(block.dataset.navId, true);
});
navList.addEventListener("mouseleave", () => setNavHighlight(null, false));

mockNav.addEventListener("mouseover", (e) => {
  const item = e.target.closest(".mock-nav-item[data-nav-id]");
  if (item) setNavHighlight(item.dataset.navId, false);
});
mockNav.addEventListener("mouseleave", () => setNavHighlight(null, false));
mockNav.addEventListener("click", (e) => {
  const item = e.target.closest(".mock-nav-item[data-nav-id]");
  if (!item) return;
  const row = navList.querySelector(`.item-block[data-nav-id="${CSS.escape(item.dataset.navId)}"]`);
  if (row) row.scrollIntoView({ block: "center", behavior: "smooth" });
});

btnNavResetCancel.addEventListener("click", closeNavResetModal);
navResetModal.addEventListener("click", (e) => {
  if (e.target === navResetModal) closeNavResetModal();
});
btnNavResetOk.addEventListener("click", () => {
  const resetCache = Boolean(navResetCacheCheck.checked && !navResetCacheCheck.disabled);
  closeNavResetModal();
  if (isNavBusy) return;
  isNavBusy = true;
  renderNavigation();
  post({ type: "factory_reset_navigation", reset_qa_cache: resetCache });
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

btnConfirmCancel.addEventListener("click", closeConfirmModal);
btnConfirmOk.addEventListener("click", () => {
  const fn = pendingConfirmAction;
  closeConfirmModal();
  if (fn) fn();
});
confirmModal.addEventListener("click", (e) => {
  if (e.target === confirmModal) closeConfirmModal();
});

window.addEventListener("keydown", (e) => {
  if (e.key !== "Escape") return;
  if (catMenu && !catMenu.hidden) {
    closeCatMenu();
  } else if (!confirmModal.hidden) {
    closeConfirmModal();
  } else if (!navResetModal.hidden) {
    closeNavResetModal();
  } else if (!customModal.hidden) {
    closeCustomModal();
  }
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
requestNavScan(true);
post({ type: "list_backups" });
setTimeout(() => post({ type: "ready" }), 0);