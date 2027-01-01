//! Rust core for 小水滴·个人版 (WaterWidget personal edition).
//!
//! Stage 1 migrates the pure cryptographic/protocol signing logic that used to
//! live in `OctSignature.kt`, `ProtocolSign.kt` and `Signer.java`.

pub mod account_planner;
pub mod account;
pub mod app_updates;
pub mod auto_tasks;
pub mod water_control;
pub mod auth_redactor;
pub mod crypto;
pub mod daily_sign_in;
pub mod dashboard_ui;
pub mod device_detail;
pub mod device_id;
pub mod diag_rotation;
pub mod device_status;
pub mod jni_bridge;
pub mod ilife_request;
pub mod login_ui;
pub mod mission;
pub mod oct;
pub mod protocol;
pub mod rate_limiter;
pub mod signer;
pub mod score_ui;
pub mod task_protocol;
pub mod task_pass;
pub mod task_notification;
pub mod task_log;
pub mod task_done;
pub mod task_lease;
pub mod task_ui;
pub mod task_run;
pub mod token_validity;
pub mod token_import;
pub mod usage_ledger;
pub mod use_score;
pub mod water_consumption;
pub mod water_service;
pub mod diag_repeat;
pub mod water_bill_log;
pub mod water_estimate;
pub mod widget_palette;
pub mod widget_text;
pub mod wallet;
