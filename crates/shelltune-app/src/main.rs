#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use shelltune_core::{
    apply_plan, build_clean_orphaned_blocked_plan, build_delete_custom_item_plan,
    build_nav_behavior_plan, build_nav_node_toggle_plan, build_navigation_factory_reset_plan,
    build_rollback_plan, build_save_custom_item_plan, build_toggle_mutations,
    build_win11_classic_menu_plan, list_backups, load_config, plan_requires_elevation,
    read_custom_item, reset_quick_access_cache, save_config, scan_context_menu,
    scan_navigation_pane, scan_orphaned_blocked_clsids, win11_classic_menu_status, AppConfig,
    AppPaths, ApplyPlan, ApplyReport, BackupSnapshot, ContextMenuItem, ContextScope,
    CustomItemSpec, NavigationState, OrphanBlockedEntry, RegMutation, Win11ClassicMenuStatus,
};
use shelltune_interop::{
    enable_window_controls, extract_icon_png, force_redraw, install_taskbar_restart_guard,
    is_elevated, local_timestamp, open_folder, pick_file_dialog, restart_explorer,
    reveal_in_explorer, run_elevated_and_wait, system_language, windows_version, ElevationOutcome,
    FilePickerKind,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{Icon, ResizeDirection, Window, WindowBuilder};
use wry::http::{Response, StatusCode};
use wry::{WebContext, WebView, WebViewBuilder};

const HTML_TEMPLATE: &str = include_str!("../../../assets/ui/index.html");
const CSS_SOURCE: &str = include_str!("../../../assets/ui/styles.css");
const JS_SOURCE: &str = include_str!("../../../assets/ui/app.js");
const APP_ICON_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_48.rgba"));
const MAX_ICON_CACHE_ENTRIES: usize = 2048;

static ELEVATION_SEQ: AtomicU64 = AtomicU64::new(1);

struct UiState {
    // Drop order is critical: WebView must drop before Window and WebContext.
    webview: WebView,
    window: Window,
    _web_context: WebContext,
}

struct AtomicFlagGuard(Arc<AtomicBool>);

impl Drop for AtomicFlagGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Default)]
struct IconStore {
    sources: HashMap<String, String>,
    cache: HashMap<String, Option<Vec<u8>>>,
}

impl IconStore {
    fn register(&mut self, source: &str) -> String {
        let key = format!("{:016x}", fnv1a64(source.as_bytes()));
        self.sources
            .entry(key.clone())
            .or_insert_with(|| source.to_string());
        key
    }

    fn register_with_png(&mut self, source: &str, png: Vec<u8>) -> String {
        let key = self.register(source);
        self.store_cached(key.clone(), Some(png));
        key
    }

    fn lookup_cached_or_source(&self, key: &str) -> Result<Option<Vec<u8>>, Option<String>> {
        if let Some(cached) = self.cache.get(key) {
            return Ok(cached.clone());
        }
        Err(self.sources.get(key).cloned())
    }

    fn store_cached(&mut self, key: String, png: Option<Vec<u8>>) {
        if self.cache.len() >= MAX_ICON_CACHE_ENTRIES {
            self.cache.clear();
        }
        self.cache.insert(key, png);
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn is_png_icon_source(raw: &str) -> bool {
    let mut path_part = raw.trim();
    if let Some(rest) = path_part.strip_prefix('@') {
        path_part = rest.trim();
    }
    if path_part.starts_with('"') && path_part.ends_with('"') && path_part.len() >= 2 {
        path_part = &path_part[1..path_part.len() - 1];
    }
    if let Some((left, right)) = path_part.rsplit_once(',') {
        if right.trim().parse::<i32>().is_ok() {
            path_part = left.trim();
        }
    }
    let clean = path_part.trim_matches('"');
    matches!(
        Path::new(clean).extension().and_then(|s| s.to_str()),
        Some(ext) if ext.eq_ignore_ascii_case("png")
    )
}

fn current_win11_classic_status(is_win11: bool) -> Win11ClassicMenuStatus {
    if is_win11 {
        win11_classic_menu_status()
    } else {
        Win11ClassicMenuStatus {
            enabled: false,
            blocked_by_external: false,
            external_handler_name: None,
            external_handler_path: None,
            external_handler_hive: None,
        }
    }
}

fn strip_verbatim_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        path.to_string()
    }
}

fn quote_win_arg(arg: &str) -> String {
    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => backslashes += 1,
            '"' => {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                backslashes = 0;
            }
            other => {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                backslashes = 0;
                out.push(other);
            }
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

#[derive(Serialize)]
struct InitialState {
    config: AppConfig,
    system_language: &'static str,
    config_path: String,
    backups_dir: String,
    is_portable: bool,
    is_win11: bool,
    os_build: u32,
    is_elevated: bool,
    win11_classic_menu: bool,
    win11_classic_status: Win11ClassicMenuStatus,
}

#[derive(Serialize)]
struct ContextItemDto {
    #[serde(flatten)]
    item: ContextMenuItem,
    icon_url: Option<String>,
}

#[derive(Serialize)]
struct ContextScanPayload {
    scope: String,
    items: Vec<ContextItemDto>,
    orphaned_blocked: Vec<OrphanBlockedEntry>,
    win11_classic_menu: bool,
    win11_classic_status: Win11ClassicMenuStatus,
}

#[derive(Deserialize)]
struct ToggleRequest {
    item_id: String,
    enable: bool,
}

#[derive(Serialize)]
struct ApplyFinishedPayload {
    ok: bool,
    cancelled: bool,
    applied_count: usize,
    backup_id: Option<String>,
    needs_explorer_restart: bool,
    error: Option<String>,
    is_rollback: bool,
    applied_ids: Vec<String>,
}

#[derive(Serialize)]
struct Win11ClassicMenuPayload {
    ok: bool,
    enabled: bool,
    status: Win11ClassicMenuStatus,
    applied_count: usize,
    backup_id: Option<String>,
    needs_explorer_restart: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct NavApplyFinishedPayload {
    ok: bool,
    cancelled: bool,
    applied_count: usize,
    backup_id: Option<String>,
    cache_backup_path: Option<String>,
    cache_reset: bool,
    needs_explorer_restart: bool,
    error: Option<String>,
    action: String,
    target_id: Option<String>,
}

#[derive(Serialize)]
struct RestartExplorerPayload {
    ok: bool,
    error: Option<String>,
}

#[derive(Serialize)]
struct FilePickedPayload {
    request_id: String,
    path: Option<String>,
}

#[derive(Serialize)]
struct IconPreviewPayload {
    request_id: String,
    source: String,
    icon_url: Option<String>,
}

#[derive(Serialize)]
struct CustomItemLoadedPayload {
    ok: bool,
    spec: Option<CustomItemSpec>,
    error: Option<String>,
}

#[derive(Serialize)]
struct CustomActionFinishedPayload {
    ok: bool,
    action: String,
    scope: Option<String>,
    registry_path: Option<String>,
    applied_count: usize,
    backup_id: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Ready,
    Drag,
    ResizeStart { dir: String },
    Minimize,
    ToggleMaximize,
    Close,
    SaveConfig { config: AppConfig },
    ScanContext { scope: String },
    ApplyChanges { requests: Vec<ToggleRequest> },
    ToggleWin11ClassicMenu { enable: bool },
    CleanOrphanedBlocked,
    PickFile {
        request_id: String,
        kind: String,
        lang: String,
        #[serde(default)]
        initial_path: Option<String>,
    },
    PreviewIcon {
        request_id: String,
        source: String,
    },
    GetCustomItem {
        registry_path: String,
    },
    SaveCustomItem {
        spec: CustomItemSpec,
    },
    DeleteCustomItem {
        registry_path: String,
    },
    ScanNavigation,
    ToggleNavNode { node_id: String, enable: bool },
    ToggleNavBehavior { key: String, enabled: bool },
    FactoryResetNavigation { reset_qa_cache: bool },
    ResetQuickAccessCache,
    ListBackups,
    RollbackBackup { backup_id: String },
    RevealFile { path: String },
    OpenBackupsFolder,
    RestartExplorer,
}

enum AppEvent {
    Ipc(IpcMessage),
    ShowFallback,
    ContextScanned(ContextScanPayload),
    ApplyFinished(ApplyFinishedPayload),
    Win11ClassicMenuToggled(Win11ClassicMenuPayload),
    FilePicked(FilePickedPayload),
    IconPreviewed(IconPreviewPayload),
    CustomItemLoaded(CustomItemLoadedPayload),
    CustomActionFinished(CustomActionFinishedPayload),
    NavigationScanned(NavigationState),
    NavApplyFinished(NavApplyFinishedPayload),
    BackupsLoaded(Vec<BackupSnapshot>),
    ExplorerRestarted(RestartExplorerPayload),
}

fn parse_resize_dir(dir: &str) -> Option<ResizeDirection> {
    match dir {
        "n" => Some(ResizeDirection::North),
        "s" => Some(ResizeDirection::South),
        "e" => Some(ResizeDirection::East),
        "w" => Some(ResizeDirection::West),
        "ne" => Some(ResizeDirection::NorthEast),
        "nw" => Some(ResizeDirection::NorthWest),
        "se" => Some(ResizeDirection::SouthEast),
        "sw" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn json_for_js<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

fn build_html(state: &InitialState) -> String {
    let json = json_for_js(state);
    HTML_TEMPLATE
        .replace("/*__CSS__*/", CSS_SOURCE)
        .replace("/*__JS__*/", JS_SOURCE)
        .replace("__INITIAL_STATE__", &json)
}

fn run_elevated_worker(plan_path: &Path, report_path: &Path) -> i32 {
    let report = match fs::read_to_string(plan_path) {
        Ok(raw) => match serde_json::from_str::<ApplyPlan>(&raw) {
            Ok(plan) => apply_plan(&plan),
            Err(e) => ApplyReport {
                ok: false,
                backup_id: None,
                reg_path: None,
                applied_count: 0,
                needs_explorer_restart: false,
                error: Some(format!("Failed to parse elevation plan: {e}")),
            },
        },
        Err(e) => ApplyReport {
            ok: false,
            backup_id: None,
            reg_path: None,
            applied_count: 0,
            needs_explorer_restart: false,
            error: Some(format!("Failed to read elevation plan: {e}")),
        },
    };
    if let Ok(json) = serde_json::to_string(&report) {
        let _ = fs::write(report_path, json);
    }
    if report.ok {
        0
    } else {
        1
    }
}

fn execute_plan(plan: ApplyPlan, elevated: bool, owner_hwnd: isize) -> (ApplyReport, bool) {
    if !plan_requires_elevation(&plan.mutations) || elevated {
        return (apply_plan(&plan), false);
    }

    let (ts_id, _) = local_timestamp();
    let pid = std::process::id();
    let seq = ELEVATION_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp_dir = std::env::temp_dir();
    let plan_path = temp_dir.join(format!("shelltunej_plan_{ts_id}_{pid}_{seq}.json"));
    let report_path = temp_dir.join(format!("shelltunej_report_{ts_id}_{pid}_{seq}.json"));

    let plan_json = match serde_json::to_string(&plan) {
        Ok(s) => s,
        Err(e) => {
            return (
                ApplyReport {
                    ok: false,
                    backup_id: None,
                    reg_path: None,
                    applied_count: 0,
                    needs_explorer_restart: false,
                    error: Some(format!("Failed to serialize plan: {e}")),
                },
                false,
            );
        }
    };

    if let Err(e) = fs::write(&plan_path, plan_json) {
        return (
            ApplyReport {
                ok: false,
                backup_id: None,
                reg_path: None,
                applied_count: 0,
                needs_explorer_restart: false,
                error: Some(format!("Failed to write temp plan: {e}")),
            },
            false,
        );
    }

    let exe_path = match std::env::current_exe() {
        Ok(p) => strip_verbatim_prefix(&p.to_string_lossy()),
        Err(e) => {
            let _ = fs::remove_file(&plan_path);
            return (
                ApplyReport {
                    ok: false,
                    backup_id: None,
                    reg_path: None,
                    applied_count: 0,
                    needs_explorer_restart: false,
                    error: Some(format!("Failed to locate executable: {e}")),
                },
                false,
            );
        }
    };

    let plan_arg = quote_win_arg(&strip_verbatim_prefix(&plan_path.to_string_lossy()));
    let report_arg = quote_win_arg(&strip_verbatim_prefix(&report_path.to_string_lossy()));
    let params = format!("--elevated-apply {plan_arg} {report_arg}");
    let outcome = run_elevated_and_wait(&exe_path, &params, owner_hwnd);
    let _ = fs::remove_file(&plan_path);

    let result = match outcome {
        ElevationOutcome::Cancelled => (
            ApplyReport {
                ok: false,
                backup_id: None,
                reg_path: None,
                applied_count: 0,
                needs_explorer_restart: false,
                error: None,
            },
            true,
        ),
        ElevationOutcome::Failed(err) => (
            ApplyReport {
                ok: false,
                backup_id: None,
                reg_path: None,
                applied_count: 0,
                needs_explorer_restart: false,
                error: Some(err),
            },
            false,
        ),
        ElevationOutcome::Success(_) => match fs::read_to_string(&report_path) {
            Ok(raw) => match serde_json::from_str::<ApplyReport>(&raw) {
                Ok(report) => (report, false),
                Err(e) => (
                    ApplyReport {
                        ok: false,
                        backup_id: None,
                        reg_path: None,
                        applied_count: 0,
                        needs_explorer_restart: false,
                        error: Some(format!("Failed to parse worker report: {e}")),
                    },
                    false,
                ),
            },
            Err(e) => (
                ApplyReport {
                    ok: false,
                    backup_id: None,
                    reg_path: None,
                    applied_count: 0,
                    needs_explorer_restart: false,
                    error: Some(format!("Elevated worker produced no report: {e}")),
                },
                false,
            ),
        },
    };

    let _ = fs::remove_file(&report_path);
    result
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().collect();
    if args.len() >= 4 && args[1] == "--elevated-apply" {
        let plan_path = PathBuf::from(&args[2]);
        let report_path = PathBuf::from(&args[3]);
        std::process::exit(run_elevated_worker(&plan_path, &report_path));
    }

    let paths = AppPaths::resolve();
    let config = load_config(&paths);
    let win_info = windows_version();
    let is_win11 = win_info.is_win11;
    let elevated = is_elevated();
    let classic_status = current_win11_classic_status(is_win11);

    let initial_state = InitialState {
        config,
        system_language: system_language(),
        config_path: paths.config_file.to_string_lossy().into_owned(),
        backups_dir: paths.backups_dir.to_string_lossy().into_owned(),
        is_portable: paths.is_portable,
        is_win11,
        os_build: win_info.build,
        is_elevated: elevated,
        win11_classic_menu: classic_status.enabled,
        win11_classic_status: classic_status,
    };

    let html = build_html(&initial_state);
    let icon_store = Arc::new(Mutex::new(IconStore::default()));
    let item_cache: Arc<Mutex<HashMap<String, ContextMenuItem>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let write_lock: Arc<Mutex<()>> = Arc::new(Mutex::new(()));
    let picker_open = Arc::new(AtomicBool::new(false));
    let explorer_restarting = Arc::new(AtomicBool::new(false));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let app_icon = Icon::from_rgba(APP_ICON_RGBA.to_vec(), 48, 48).ok();
    let window = WindowBuilder::new()
        .with_title("ShellTuneJ")
        .with_window_icon(app_icon)
        .with_inner_size(LogicalSize::new(895.0, 640.0))
        .with_min_inner_size(LogicalSize::new(895.0, 540.0))
        .with_decorations(false)
        .with_transparent(true)
        .with_undecorated_shadow(false)
        .with_resizable(true)
        .with_visible(false)
        .build(&event_loop)
        .expect("failed to create window");

    enable_window_controls(window.hwnd());

    let mut web_context = WebContext::new(Some(paths.webview_dir.clone()));

    let protocol_store = Arc::clone(&icon_store);
    let ipc_proxy = proxy.clone();
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_custom_protocol("shelltune-icon".into(), move |_webview_id, request| {
            let key = request
                .uri()
                .path()
                .trim_start_matches('/')
                .trim_end_matches(".png");

            let cached_or_source = {
                let store = lock_unpoisoned(&protocol_store);
                store.lookup_cached_or_source(key)
            };

            let png = match cached_or_source {
                Ok(cached) => cached,
                Err(Some(source)) => {
                    let extracted = extract_icon_png(&source);
                    let mut store = lock_unpoisoned(&protocol_store);
                    store.store_cached(key.to_string(), extracted.clone());
                    extracted
                }
                Err(None) => None,
            };

            match png {
                Some(bytes) => Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", "image/png")
                    .header("Cache-Control", "public, max-age=3600")
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Cow::Owned(bytes))
                    .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[][..]))),
                None => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Cow::Borrowed(&[][..]))
                    .unwrap_or_else(|_| Response::new(Cow::Borrowed(&[][..]))),
            }
        })
        .with_html(html)
        .with_transparent(true)
        .with_ipc_handler(move |req| {
            if let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) {
                let _ = ipc_proxy.send_event(AppEvent::Ipc(msg));
            }
        })
        .build(&window)
        .expect("failed to create webview");

    install_taskbar_restart_guard(window.hwnd());

    let fallback_proxy = proxy.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(4000));
        let _ = fallback_proxy.send_event(AppEvent::ShowFallback);
    });

    let mut ui = Some(UiState {
        webview,
        window,
        _web_context: web_context,
    });
    let mut shown = false;
    let mut last_maximized: Option<bool> = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        let Some(state) = ui.as_ref() else {
            return;
        };

        match event {
            Event::UserEvent(AppEvent::ShowFallback) => {
                if !shown {
                    state.window.set_visible(true);
                    force_redraw(state.window.hwnd());
                    shown = true;
                }
            }
            Event::UserEvent(AppEvent::ContextScanned(payload)) => {
                let js = format!("window.__onContextItems({})", json_for_js(&payload));
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::ApplyFinished(payload)) => {
                let js = format!("window.__onApplyFinished({})", json_for_js(&payload));
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::Win11ClassicMenuToggled(payload)) => {
                let js = format!(
                    "window.__onWin11ClassicMenuToggled && window.__onWin11ClassicMenuToggled({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::FilePicked(payload)) => {
                let js = format!(
                    "window.__onFilePicked && window.__onFilePicked({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::IconPreviewed(payload)) => {
                let js = format!(
                    "window.__onIconPreview && window.__onIconPreview({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::CustomItemLoaded(payload)) => {
                let js = format!(
                    "window.__onCustomItemLoaded && window.__onCustomItemLoaded({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::CustomActionFinished(payload)) => {
                let js = format!(
                    "window.__onCustomActionFinished && window.__onCustomActionFinished({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::NavigationScanned(nav_state)) => {
                let js = format!(
                    "window.__onNavigationState && window.__onNavigationState({})",
                    json_for_js(&nav_state)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::NavApplyFinished(payload)) => {
                let js = format!(
                    "window.__onNavApplyFinished && window.__onNavApplyFinished({})",
                    json_for_js(&payload)
                );
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::BackupsLoaded(backups)) => {
                let js = format!("window.__onBackups({})", json_for_js(&backups));
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::ExplorerRestarted(payload)) => {
                let js = format!("window.__onExplorerRestarted({})", json_for_js(&payload));
                let _ = state.webview.evaluate_script(&js);
            }
            Event::UserEvent(AppEvent::Ipc(msg)) => {
                let owner_hwnd = state.window.hwnd();
                match msg {
                    IpcMessage::Ready => {
                        if !shown {
                            state.window.set_visible(true);
                            force_redraw(owner_hwnd);
                            shown = true;
                        }
                    }
                    IpcMessage::Drag => {
                        let _ = state.window.drag_window();
                    }
                    IpcMessage::ResizeStart { dir } => {
                        if let Some(direction) = parse_resize_dir(&dir) {
                            let _ = state.window.drag_resize_window(direction);
                        }
                    }
                    IpcMessage::Minimize => {
                        state.window.set_minimized(true);
                    }
                    IpcMessage::ToggleMaximize => {
                        let next = !state.window.is_maximized();
                        state.window.set_maximized(next);
                        last_maximized = Some(next);
                        let _ = state
                            .webview
                            .evaluate_script(&format!("window.__setMaximized({next})"));
                    }
                    IpcMessage::Close => {
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcMessage::SaveConfig { config } => {
                        let _ = save_config(&paths, &config);
                    }
                    IpcMessage::ScanContext { scope } => {
                        let scan_proxy = proxy.clone();
                        let scan_store = Arc::clone(&icon_store);
                        let scan_cache = Arc::clone(&item_cache);
                        std::thread::spawn(move || {
                            let parsed = ContextScope::parse(&scope);
                            let scope_id = parsed.id();
                            let scanned = scan_context_menu(&parsed);
                            let orphaned_blocked = scan_orphaned_blocked_clsids();
                            let win11_classic_status = current_win11_classic_status(is_win11);
                            {
                                let mut cache = lock_unpoisoned(&scan_cache);
                                for item in &scanned {
                                    cache.insert(item.id.clone(), item.clone());
                                }
                            }
                            let items = {
                                let mut store = lock_unpoisoned(&scan_store);
                                scanned
                                    .into_iter()
                                    .map(|item| {
                                        let icon_url = item.icon_source.as_deref().map(|src| {
                                            let key = store.register(src);
                                            format!("http://shelltune-icon.localhost/{key}.png")
                                        });
                                        ContextItemDto { item, icon_url }
                                    })
                                    .collect()
                            };
                            let _ = scan_proxy.send_event(AppEvent::ContextScanned(
                                ContextScanPayload {
                                    scope: scope_id,
                                    items,
                                    orphaned_blocked,
                                    win11_classic_menu: win11_classic_status.enabled,
                                    win11_classic_status,
                                },
                            ));
                        });
                    }
                    IpcMessage::ApplyChanges { requests } => {
                        let apply_proxy = proxy.clone();
                        let apply_cache = Arc::clone(&item_cache);
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let mut mutations: Vec<RegMutation> = Vec::new();
                            let mut needs_restart = false;
                            let mut requested_ids: Vec<String> = Vec::with_capacity(requests.len());
                            let mut labels: Vec<(String, bool)> = Vec::new();

                            {
                                let cache = lock_unpoisoned(&apply_cache);
                                for req in requests {
                                    requested_ids.push(req.item_id.clone());
                                    if let Some(item) = cache.get(&req.item_id) {
                                        let (mut m, restart) =
                                            build_toggle_mutations(item, req.enable);
                                        if !m.is_empty() {
                                            mutations.append(&mut m);
                                            needs_restart |= restart;
                                            labels.push((item.title.clone(), req.enable));
                                        }
                                    }
                                }
                            }

                            if mutations.is_empty() {
                                let _ = apply_proxy.send_event(AppEvent::ApplyFinished(
                                    ApplyFinishedPayload {
                                        ok: true,
                                        cancelled: false,
                                        applied_count: 0,
                                        backup_id: None,
                                        needs_explorer_restart: false,
                                        error: None,
                                        is_rollback: false,
                                        applied_ids: requested_ids,
                                    },
                                ));
                                return;
                            }

                            let (summary_ru, summary_en) = if labels.len() == 1 {
                                let (title, enable) = &labels[0];
                                if *enable {
                                    (format!("Включение: {title}"), format!("Enable: {title}"))
                                } else {
                                    (format!("Скрытие: {title}"), format!("Hide: {title}"))
                                }
                            } else {
                                let count = labels.len();
                                (
                                    format!("Изменение пунктов меню ({count})"),
                                    format!("Update menu items ({count})"),
                                )
                            };

                            let plan = ApplyPlan {
                                summary_ru,
                                summary_en,
                                backups_dir,
                                mutations,
                                needs_explorer_restart: needs_restart,
                            };

                            let (report, cancelled) = execute_plan(plan, elevated, owner_hwnd);
                            let _ = apply_proxy.send_event(AppEvent::ApplyFinished(
                                ApplyFinishedPayload {
                                    ok: report.ok,
                                    cancelled,
                                    applied_count: report.applied_count,
                                    backup_id: report.backup_id,
                                    needs_explorer_restart: report.needs_explorer_restart,
                                    error: report.error,
                                    is_rollback: false,
                                    applied_ids: requested_ids,
                                },
                            ));
                        });
                    }
                    IpcMessage::ToggleWin11ClassicMenu { enable } => {
                        let win11_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let payload = match build_win11_classic_menu_plan(&backups_dir, enable)
                            {
                                Ok(plan) => {
                                    let (report, _) = execute_plan(plan, elevated, owner_hwnd);
                                    let status = current_win11_classic_status(is_win11);
                                    Win11ClassicMenuPayload {
                                        ok: report.ok,
                                        enabled: status.enabled,
                                        status,
                                        applied_count: report.applied_count,
                                        backup_id: report.backup_id,
                                        needs_explorer_restart: report.needs_explorer_restart,
                                        error: report.error,
                                    }
                                }
                                Err(err) => {
                                    let status = current_win11_classic_status(is_win11);
                                    Win11ClassicMenuPayload {
                                        ok: false,
                                        enabled: status.enabled,
                                        status,
                                        applied_count: 0,
                                        backup_id: None,
                                        needs_explorer_restart: false,
                                        error: Some(err),
                                    }
                                }
                            };
                            let _ =
                                win11_proxy.send_event(AppEvent::Win11ClassicMenuToggled(payload));
                        });
                    }
                    IpcMessage::CleanOrphanedBlocked => {
                        let clean_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let orphans = scan_orphaned_blocked_clsids();
                            if orphans.is_empty() {
                                let _ = clean_proxy.send_event(AppEvent::ApplyFinished(
                                    ApplyFinishedPayload {
                                        ok: true,
                                        cancelled: false,
                                        applied_count: 0,
                                        backup_id: None,
                                        needs_explorer_restart: false,
                                        error: None,
                                        is_rollback: false,
                                        applied_ids: Vec::new(),
                                    },
                                ));
                                return;
                            }
                            let plan = build_clean_orphaned_blocked_plan(&backups_dir, &orphans);
                            let (report, cancelled) = execute_plan(plan, elevated, owner_hwnd);
                            let _ = clean_proxy.send_event(AppEvent::ApplyFinished(
                                ApplyFinishedPayload {
                                    ok: report.ok,
                                    cancelled,
                                    applied_count: report.applied_count,
                                    backup_id: report.backup_id,
                                    needs_explorer_restart: report.needs_explorer_restart,
                                    error: report.error,
                                    is_rollback: false,
                                    applied_ids: Vec::new(),
                                },
                            ));
                        });
                    }
                    IpcMessage::PickFile {
                        request_id,
                        kind,
                        lang,
                        initial_path,
                    } => {
                        if picker_open
                            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                            .is_err()
                        {
                            let _ = proxy.send_event(AppEvent::FilePicked(FilePickedPayload {
                                request_id,
                                path: None,
                            }));
                        } else {
                            let pick_proxy = proxy.clone();
                            let pick_flag = Arc::clone(&picker_open);
                            let picker_kind = if kind.eq_ignore_ascii_case("icon") {
                                FilePickerKind::Icon
                            } else {
                                FilePickerKind::Executable
                            };
                            std::thread::spawn(move || {
                                let _flag_guard = AtomicFlagGuard(pick_flag);
                                let picked = pick_file_dialog(
                                    picker_kind,
                                    &lang,
                                    initial_path.as_deref(),
                                    owner_hwnd,
                                );
                                let _ = pick_proxy.send_event(AppEvent::FilePicked(
                                    FilePickedPayload {
                                        request_id,
                                        path: picked,
                                    },
                                ));
                            });
                        }
                    }
                    IpcMessage::PreviewIcon { request_id, source } => {
                        let preview_proxy = proxy.clone();
                        let preview_store = Arc::clone(&icon_store);
                        std::thread::spawn(move || {
                            let trimmed = source.trim();
                            let icon_url = if trimmed.is_empty() || is_png_icon_source(trimmed) {
                                None
                            } else {
                                extract_icon_png(trimmed).map(|png| {
                                    let mut store = lock_unpoisoned(&preview_store);
                                    let key = store.register_with_png(trimmed, png);
                                    format!("http://shelltune-icon.localhost/{key}.png")
                                })
                            };
                            let _ = preview_proxy.send_event(AppEvent::IconPreviewed(
                                IconPreviewPayload {
                                    request_id,
                                    source,
                                    icon_url,
                                },
                            ));
                        });
                    }
                    IpcMessage::GetCustomItem { registry_path } => {
                        let get_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let payload = match read_custom_item(&registry_path) {
                                Ok(spec) => CustomItemLoadedPayload {
                                    ok: true,
                                    spec: Some(spec),
                                    error: None,
                                },
                                Err(err) => CustomItemLoadedPayload {
                                    ok: false,
                                    spec: None,
                                    error: Some(err),
                                },
                            };
                            let _ = get_proxy.send_event(AppEvent::CustomItemLoaded(payload));
                        });
                    }
                    IpcMessage::SaveCustomItem { spec } => {
                        let save_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let payload = match build_save_custom_item_plan(&backups_dir, &spec) {
                                Ok((plan, target_path)) => {
                                    let (report, _) = execute_plan(plan, elevated, owner_hwnd);
                                    CustomActionFinishedPayload {
                                        ok: report.ok,
                                        action: "save".to_string(),
                                        scope: Some(spec.scope),
                                        registry_path: Some(target_path),
                                        applied_count: report.applied_count,
                                        backup_id: report.backup_id,
                                        error: report.error,
                                    }
                                }
                                Err(err) => CustomActionFinishedPayload {
                                    ok: false,
                                    action: "save".to_string(),
                                    scope: Some(spec.scope),
                                    registry_path: spec.original_registry_path,
                                    applied_count: 0,
                                    backup_id: None,
                                    error: Some(err),
                                },
                            };
                            let _ =
                                save_proxy.send_event(AppEvent::CustomActionFinished(payload));
                        });
                    }
                    IpcMessage::DeleteCustomItem { registry_path } => {
                        let del_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let payload =
                                match build_delete_custom_item_plan(&backups_dir, &registry_path) {
                                    Ok(plan) => {
                                        let (report, _) =
                                            execute_plan(plan, elevated, owner_hwnd);
                                        CustomActionFinishedPayload {
                                            ok: report.ok,
                                            action: "delete".to_string(),
                                            scope: None,
                                            registry_path: Some(registry_path),
                                            applied_count: report.applied_count,
                                            backup_id: report.backup_id,
                                            error: report.error,
                                        }
                                    }
                                    Err(err) => CustomActionFinishedPayload {
                                        ok: false,
                                        action: "delete".to_string(),
                                        scope: None,
                                        registry_path: Some(registry_path),
                                        applied_count: 0,
                                        backup_id: None,
                                        error: Some(err),
                                    },
                                };
                            let _ = del_proxy.send_event(AppEvent::CustomActionFinished(payload));
                        });
                    }
                    IpcMessage::ScanNavigation => {
                        let nav_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let nav_state = scan_navigation_pane();
                            let _ = nav_proxy.send_event(AppEvent::NavigationScanned(nav_state));
                        });
                    }
                    IpcMessage::ToggleNavNode { node_id, enable } => {
                        let nav_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            match build_nav_node_toggle_plan(&backups_dir, &node_id, enable) {
                                Ok(plan) => {
                                    let (report, cancelled) =
                                        execute_plan(plan, elevated, owner_hwnd);
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: report.ok,
                                            cancelled,
                                            applied_count: report.applied_count,
                                            backup_id: report.backup_id,
                                            cache_backup_path: None,
                                            cache_reset: false,
                                            needs_explorer_restart: report.needs_explorer_restart,
                                            error: report.error,
                                            action: "toggle_node".to_string(),
                                            target_id: Some(node_id),
                                        },
                                    ));
                                }
                                Err(err) => {
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: false,
                                            cancelled: false,
                                            applied_count: 0,
                                            backup_id: None,
                                            cache_backup_path: None,
                                            cache_reset: false,
                                            needs_explorer_restart: false,
                                            error: Some(err),
                                            action: "toggle_node".to_string(),
                                            target_id: Some(node_id),
                                        },
                                    ));
                                }
                            }
                        });
                    }
                    IpcMessage::ToggleNavBehavior { key, enabled } => {
                        let nav_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            match build_nav_behavior_plan(&backups_dir, &key, enabled) {
                                Ok(plan) => {
                                    let (report, cancelled) =
                                        execute_plan(plan, elevated, owner_hwnd);
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: report.ok,
                                            cancelled,
                                            applied_count: report.applied_count,
                                            backup_id: report.backup_id,
                                            cache_backup_path: None,
                                            cache_reset: false,
                                            needs_explorer_restart: report.needs_explorer_restart,
                                            error: report.error,
                                            action: "toggle_behavior".to_string(),
                                            target_id: Some(key),
                                        },
                                    ));
                                }
                                Err(err) => {
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: false,
                                            cancelled: false,
                                            applied_count: 0,
                                            backup_id: None,
                                            cache_backup_path: None,
                                            cache_reset: false,
                                            needs_explorer_restart: false,
                                            error: Some(err),
                                            action: "toggle_behavior".to_string(),
                                            target_id: Some(key),
                                        },
                                    ));
                                }
                            }
                        });
                    }
                    IpcMessage::FactoryResetNavigation { reset_qa_cache } => {
                        let nav_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            let plan = build_navigation_factory_reset_plan(&backups_dir);
                            let (report, cancelled) = execute_plan(plan, elevated, owner_hwnd);

                            if cancelled || !report.ok {
                                let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                    NavApplyFinishedPayload {
                                        ok: report.ok,
                                        cancelled,
                                        applied_count: report.applied_count,
                                        backup_id: report.backup_id,
                                        cache_backup_path: None,
                                        cache_reset: false,
                                        needs_explorer_restart: report.needs_explorer_restart,
                                        error: report.error,
                                        action: "factory_reset".to_string(),
                                        target_id: None,
                                    },
                                ));
                                return;
                            }

                            let mut cache_backup_path = None;
                            let mut cache_reset = false;
                            let mut needs_restart =
                                report.needs_explorer_restart || report.applied_count > 0;
                            let mut final_ok = true;
                            let mut final_error = None;

                            if reset_qa_cache {
                                match reset_quick_access_cache(&backups_dir) {
                                    Ok(cache_rep) => {
                                        cache_backup_path = cache_rep.backed_up_path;
                                        cache_reset = cache_rep.removed;
                                        if cache_rep.explorer_restarted {
                                            needs_restart = false;
                                        } else if cache_rep.removed {
                                            needs_restart = true;
                                        }
                                    }
                                    Err(e) => {
                                        final_ok = false;
                                        final_error = Some(e);
                                    }
                                }
                            }

                            let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                NavApplyFinishedPayload {
                                    ok: final_ok,
                                    cancelled: false,
                                    applied_count: report.applied_count,
                                    backup_id: report.backup_id,
                                    cache_backup_path,
                                    cache_reset,
                                    needs_explorer_restart: needs_restart,
                                    error: final_error,
                                    action: "factory_reset".to_string(),
                                    target_id: None,
                                },
                            ));
                        });
                    }
                    IpcMessage::ResetQuickAccessCache => {
                        let nav_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            match reset_quick_access_cache(&backups_dir) {
                                Ok(cache_rep) => {
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: true,
                                            cancelled: false,
                                            applied_count: 0,
                                            backup_id: None,
                                            cache_backup_path: cache_rep.backed_up_path,
                                            cache_reset: cache_rep.removed,
                                            needs_explorer_restart: cache_rep.removed
                                                && !cache_rep.explorer_restarted,
                                            error: None,
                                            action: "reset_qa_cache".to_string(),
                                            target_id: None,
                                        },
                                    ));
                                }
                                Err(err) => {
                                    let _ = nav_proxy.send_event(AppEvent::NavApplyFinished(
                                        NavApplyFinishedPayload {
                                            ok: false,
                                            cancelled: false,
                                            applied_count: 0,
                                            backup_id: None,
                                            cache_backup_path: None,
                                            cache_reset: false,
                                            needs_explorer_restart: false,
                                            error: Some(err),
                                            action: "reset_qa_cache".to_string(),
                                            target_id: None,
                                        },
                                    ));
                                }
                            }
                        });
                    }
                    IpcMessage::ListBackups => {
                        let bak_proxy = proxy.clone();
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let list = list_backups(&backups_dir);
                            let _ = bak_proxy.send_event(AppEvent::BackupsLoaded(list));
                        });
                    }
                    IpcMessage::RollbackBackup { backup_id } => {
                        let rb_proxy = proxy.clone();
                        let lock = Arc::clone(&write_lock);
                        let backups_dir = paths.backups_dir.clone();
                        std::thread::spawn(move || {
                            let _guard = lock_unpoisoned(&lock);
                            match build_rollback_plan(&backups_dir, &backup_id) {
                                Ok(plan) => {
                                    let (report, cancelled) =
                                        execute_plan(plan, elevated, owner_hwnd);
                                    let _ = rb_proxy.send_event(AppEvent::ApplyFinished(
                                        ApplyFinishedPayload {
                                            ok: report.ok,
                                            cancelled,
                                            applied_count: report.applied_count,
                                            backup_id: report.backup_id,
                                            needs_explorer_restart: report.needs_explorer_restart,
                                            error: report.error,
                                            is_rollback: true,
                                            applied_ids: Vec::new(),
                                        },
                                    ));
                                }
                                Err(err) => {
                                    let _ = rb_proxy.send_event(AppEvent::ApplyFinished(
                                        ApplyFinishedPayload {
                                            ok: false,
                                            cancelled: false,
                                            applied_count: 0,
                                            backup_id: None,
                                            needs_explorer_restart: false,
                                            error: Some(err),
                                            is_rollback: true,
                                            applied_ids: Vec::new(),
                                        },
                                    ));
                                }
                            }
                        });
                    }
                    IpcMessage::RevealFile { path } => {
                        reveal_in_explorer(&path);
                    }
                    IpcMessage::OpenBackupsFolder => {
                        open_folder(&paths.backups_dir.to_string_lossy());
                    }
                    IpcMessage::RestartExplorer => {
                        if explorer_restarting
                            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                            .is_ok()
                        {
                            let exp_proxy = proxy.clone();
                            let exp_flag = Arc::clone(&explorer_restarting);
                            std::thread::spawn(move || {
                                let _flag_guard = AtomicFlagGuard(exp_flag);
                                let payload = match restart_explorer() {
                                    Ok(()) => RestartExplorerPayload {
                                        ok: true,
                                        error: None,
                                    },
                                    Err(e) => RestartExplorerPayload {
                                        ok: false,
                                        error: Some(e),
                                    },
                                };
                                let _ = exp_proxy.send_event(AppEvent::ExplorerRestarted(payload));
                            });
                        }
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                if size.width > 0 && size.height > 0 {
                    let is_max = state.window.is_maximized();
                    if last_maximized != Some(is_max) {
                        last_maximized = Some(is_max);
                        let _ = state
                            .webview
                            .evaluate_script(&format!("window.__setMaximized({is_max})"));
                    }
                    let _ = state.webview.set_visible(true);
                    force_redraw(state.window.hwnd());
                }
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                if !state.window.is_minimized() {
                    let _ = state.webview.set_visible(true);
                    force_redraw(state.window.hwnd());
                }
            }
            Event::LoopDestroyed => {
                ui = None;
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_windows_args_with_spaces_cyrillic_and_trailing_slash() {
        assert_eq!(
            quote_win_arg(r"C:\Users\Владимир\AppData\Local\Temp\plan.json"),
            r#""C:\Users\Владимир\AppData\Local\Temp\plan.json""#
        );
        assert_eq!(quote_win_arg(r"C:\Temp Dir\"), r#""C:\Temp Dir\\""#);
        assert_eq!(quote_win_arg(r#"a\"b"#), r#""a\\\"b""#);
    }

    #[test]
    fn strips_verbatim_prefixes_and_detects_quoted_png() {
        assert_eq!(
            strip_verbatim_prefix(r"\\?\C:\Projects\ShellTuneJ.exe"),
            r"C:\Projects\ShellTuneJ.exe"
        );
        assert_eq!(
            strip_verbatim_prefix(r"\\?\UNC\server\share\app.exe"),
            r"\\server\share\app.exe"
        );
        assert!(is_png_icon_source(r#""C:\icons\pic.png,0""#));
        assert!(!is_png_icon_source(r"shell32.dll,-70"));
    }
}