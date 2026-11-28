pub mod apply;
pub mod config;
pub mod known;
pub mod scanner;

pub use apply::{
    apply_plan, build_rollback_plan, build_toggle_mutations, list_backups, plan_requires_elevation,
    read_reg_value, ApplyPlan, ApplyReport, BackupEntry, BackupSnapshot, RegMutation,
    RegValueSnapshot,
};
pub use config::{load_config, save_config, AppConfig, AppPaths};
pub use known::RiskLevel;
pub use scanner::{
    scan_context_menu, ContextMenuItem, ContextScope, DisableReason, ItemKind, RegistryHive,
};