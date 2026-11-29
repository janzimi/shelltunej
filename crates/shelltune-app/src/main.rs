#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use shelltune_core::{
    apply_plan, build_clean_orphaned_blocked_plan, build_delete_custom_item_plan,
    build_nav_behavior_plan, build_nav_node_toggle_plan, build_navigation_factory_reset_plan,
    build_rollback_plan, build_save_custom_item_plan, build_toggle_mutations,
    build_win11_classic_menu_plan, is_win11_classic_context_menu_enabled, list_backups,
    load_config, plan_requires_elevation, read_custom_item, reset_quick_access_cache, save_config,
    scan_context_menu, scan_navigation_pane, scan_orphaned_blocked_clsids, AppConfig, AppPaths,
    ApplyPlan, ApplyReport, BackupSnapshot, ContextMenuItem, ContextScope, CustomItemSpec,
    NavigationState, OrphanBlockedEntry, RegMutation,
};
use shelltune_interop::{
    enable_window_controls, extract_icon_png, force_redraw, is_elevated, local_timestamp,
    open_folder, pick_file_dialog, restart_explorer, reveal_in_explorer, run_elevated_and_wait,
    system_language, windows_version, ElevationOutcome, FilePickerKind,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{WindowBuilderExtWindows, WindowExtWindows};
use tao::window::{ResizeDirection, Window, WindowBuilder};
use wry::http::{Response, StatusCode};
use wry::{WebContext, WebView, WebViewBuilder};

const HTML_TEMPLATE: &str = include_str!("../../../assets/ui/index.html");
const CSS_SOURCE: &str = include_str!("../../../assets/ui/styles.css");
const JS_SOURCE: &str = include_str!("../../../assets/ui/app.js");

struct UiState {
    // Drop order is critical: WebView must drop before Window and WebContext.
    webview: WebView,
    window: Window,
    _web_context: WebContext,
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
        self.cache.insert(key.clone(), Some(png));
        key
    }

    fn resolve_png(&mut self, key: &str) -> Option<Vec<u8>> {
        if let Some(cached) = self.cache.get(key) {
            return cached.clone();
        }
        let source = self.sources.get(key)?.clone();
        let png = extract_icon_png(&source);
        self.cache.insert(key.to_string(), png.clone());
        png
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

fn run_elevated_worker(plan_path: &PathBuf, report_path: &PathBuf) -> i32 {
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

fn execute_plan(plan: ApplyPlan, elevated: bool) -> (ApplyReport, bool) {
    if !plan_requires_elevation(&plan.mutations) || elevated {
        return (apply_plan(&plan), false);
    }

    let (ts_id, _) = local_timestamp();
    let pid = std::process::id();
    let temp_dir = std::env::temp_dir();
    let plan_path = temp_dir.join(format!("shelltunej_plan_{ts_id}_{pid}.json"));
    let report_path = temp_dir.join(format!("shelltunej_report_{ts_id}_{pid}.json"));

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
        Ok(p) => p.to_string_lossy().into_owned(),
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

    let params = format!(
        "--elevated-apply \"{}\" \"{}\"",
        plan_path.display(),
        report_path.display()
    );
    let outcome = run_elevated_and_wait(&exe_path, &params);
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
    let args: Vec<String> = std::env::args().collect();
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

    let initial_state = InitialState {
        config,
        system_language: system_language(),
        config_path: paths.config_file.to_string_lossy().into_owned(),
        backups_dir: paths.backups_dir.to_string_lossy().into_owned(),
        is_portable: paths.is_portable,
        is_win11,
        os_build: win_info.build,
        is_elevated: elevated,
        win11_classic_menu: is_win11 && is_win11_classic_context_menu_enabled(),
    };

    let html = build_html(&initial_state);
    let icon_store = Arc::new(Mutex::new(IconStore::default()));
    let item_cache: Arc<Mutex<HashMap<String, ContextMenuItem>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let picker_open = Arc::new(AtomicBool::new(false));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("ShellTuneJ")
        .with_inner_size(LogicalSize::new(980.0, 640.0))
        .with_min_inner_size(LogicalSize::new(840.0, 540.0))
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

            let png = protocol_store
                .lock()
                .ok()
                .and_then(|mut store| store.resolve_png(key));

            match png {
                Some(bytes) => Response::builder()
                    .status(StatusCode::OK)
                    .header("Content-Type", "image/png")
                    .header("Cache-Control", "public, max-age=3600")
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Cow::Owned(bytes))
                    .unwrap(),
                None => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .header("Access-Control-Allow-Origin", "*")
                    .body(Cow::Borrowed(&[][..]))
                    .unwrap(),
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
            Event::UserEvent(AppEvent::Ipc(msg)) => match msg {
                IpcMessage::Ready => {
                    if !shown {
                        state.window.set_visible(true);
                        force_redraw(state.window.hwnd());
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
                        let win11_classic_menu =
                            is_win11 && is_win11_classic_context_menu_enabled();
                        {
                            let mut cache = scan_cache.lock().unwrap();
                            for item in &scanned {
                                cache.insert(item.id.clone(), item.clone());
                            }
                        }
                        let items = {
                            let mut store = scan_store.lock().unwrap();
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
                                win11_classic_menu,
                            },
                        ));
                    });
                }
                IpcMessage::ApplyChanges { requests } => {
                    let apply_proxy = proxy.clone();
                    let apply_cache = Arc::clone(&item_cache);
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
                        let mut mutations: Vec<RegMutation> = Vec::new();
                        let mut needs_restart = false;
                        let mut applied_ids: Vec<String> = Vec::new();
                        let mut labels: Vec<(String, bool)> = Vec::new();

                        {
                            let cache = apply_cache.lock().unwrap();
                            for req in requests {
                                if let Some(item) = cache.get(&req.item_id) {
                                    let (mut m, restart) = build_toggle_mutations(item, req.enable);
                                    if !m.is_empty() {
                                        mutations.append(&mut m);
                                        needs_restart |= restart;
                                        applied_ids.push(req.item_id);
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
                                    applied_ids,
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

                        let (report, cancelled) = execute_plan(plan, elevated);
                        let _ = apply_proxy.send_event(AppEvent::ApplyFinished(
                            ApplyFinishedPayload {
                                ok: report.ok,
                                cancelled,
                                applied_count: report.applied_count,
                                backup_id: report.backup_id,
                                needs_explorer_restart: report.needs_explorer_restart,
                                error: report.error,
                                is_rollback: false,
                                applied_ids,
                            },
                        ));
                    });
                }
                IpcMessage::ToggleWin11ClassicMenu { enable } => {
                    let win11_proxy = proxy.clone();
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
                        let plan = build_win11_classic_menu_plan(&backups_dir, enable);
                        let (report, _) = execute_plan(plan, elevated);
                        let actual_enabled = is_win11 && is_win11_classic_context_menu_enabled();
                        let _ = win11_proxy.send_event(AppEvent::Win11ClassicMenuToggled(
                            Win11ClassicMenuPayload {
                                ok: report.ok,
                                enabled: actual_enabled,
                                applied_count: report.applied_count,
                                backup_id: report.backup_id,
                                needs_explorer_restart: report.needs_explorer_restart,
                                error: report.error,
                            },
                        ));
                    });
                }
                IpcMessage::CleanOrphanedBlocked => {
                    let clean_proxy = proxy.clone();
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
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
                        let (report, cancelled) = execute_plan(plan, elevated);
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
                            let picked =
                                pick_file_dialog(picker_kind, &lang, initial_path.as_deref());
                            pick_flag.store(false, Ordering::SeqCst);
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
                                let mut store = preview_store.lock().unwrap();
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
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
                        let payload = match build_save_custom_item_plan(&backups_dir, &spec) {
                            Ok((plan, target_path)) => {
                                let (report, _) = execute_plan(plan, elevated);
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
                        let _ = save_proxy.send_event(AppEvent::CustomActionFinished(payload));
                    });
                }
                IpcMessage::DeleteCustomItem { registry_path } => {
                    let del_proxy = proxy.clone();
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
                        let payload =
                            match build_delete_custom_item_plan(&backups_dir, &registry_path) {
                                Ok(plan) => {
                                    let (report, _) = execute_plan(plan, elevated);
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
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || match build_nav_node_toggle_plan(
                        &backups_dir,
                        &node_id,
                        enable,
                    ) {
                        Ok(plan) => {
                            let (report, cancelled) = execute_plan(plan, elevated);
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
                    });
                }
                IpcMessage::ToggleNavBehavior { key, enabled } => {
                    let nav_proxy = proxy.clone();
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || match build_nav_behavior_plan(
                        &backups_dir,
                        &key,
                        enabled,
                    ) {
                        Ok(plan) => {
                            let (report, cancelled) = execute_plan(plan, elevated);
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
                    });
                }
                IpcMessage::FactoryResetNavigation { reset_qa_cache } => {
                    let nav_proxy = proxy.clone();
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || {
                        let plan = build_navigation_factory_reset_plan(&backups_dir);
                        let (report, cancelled) = execute_plan(plan, elevated);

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
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || match reset_quick_access_cache(&backups_dir) {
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
                    let backups_dir = paths.backups_dir.clone();
                    std::thread::spawn(move || match build_rollback_plan(&backups_dir, &backup_id) {
                        Ok(plan) => {
                            let (report, cancelled) = execute_plan(plan, elevated);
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
                    });
                }
                IpcMessage::RevealFile { path } => {
                    reveal_in_explorer(&path);
                }
                IpcMessage::OpenBackupsFolder => {
                    open_folder(&paths.backups_dir.to_string_lossy());
                }
                IpcMessage::RestartExplorer => {
                    let exp_proxy = proxy.clone();
                    std::thread::spawn(move || {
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
            },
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
                    let _ = state
                        .webview
                        .evaluate_script(&format!("window.__setMaximized({is_max})"));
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