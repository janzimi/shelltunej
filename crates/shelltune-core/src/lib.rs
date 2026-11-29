pub mod apply;
pub mod config;
pub mod custom;
pub mod known;
pub mod navigation;
pub mod qa_cache;
pub mod scanner;
pub mod win11;

pub use apply::{
    apply_plan, build_clean_orphaned_blocked_plan, build_rollback_plan, build_toggle_mutations,
    build_win11_classic_menu_plan, is_win11_classic_context_menu_enabled, list_backups,
    plan_requires_elevation, read_reg_value, win11_classic_menu_status, ApplyPlan, ApplyReport,
    BackupEntry, BackupSnapshot, RegMutation, RegValueSnapshot, Win11ClassicMenuStatus,
};
pub use config::{load_config, save_config, AppConfig, AppPaths};
pub use custom::{
    build_delete_custom_item_plan, build_save_custom_item_plan, read_custom_item, CustomItemSpec,
    CustomSubcommand, MAX_CUSTOM_SUBCOMMANDS,
};
pub use known::RiskLevel;
pub use navigation::{
    build_nav_behavior_plan, build_nav_node_toggle_plan, build_navigation_factory_reset_plan,
    quick_access_cache_path, scan_navigation_pane, NavAnomaly, NavBehavior, NavHealth, NavNode,
    NavNodeGroup, NavigationState, QuickAccessCacheInfo,
};
pub use qa_cache::{reset_quick_access_cache, QuickAccessResetReport};
pub use scanner::{
    scan_context_menu, scan_orphaned_blocked_clsids, ContextMenuItem, ContextScope, DisableReason,
    ItemKind, OrphanBlockedEntry, RegistryHive,
};
pub use win11::{scan_win11_context_menus, Win11MenuEntry};