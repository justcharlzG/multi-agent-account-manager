//! Private-extension hooks are removed in the local self-use build.
//!
//! The official build injected a private Pro overlay at build time
//! (`extensions_local/mod.rs`: remote computer control, group automation,
//! Studio, local gateway, background services, extra plugins). This module
//! keeps the same call surface as inert stubs so the public-source features
//! compile unchanged, but no private code can be loaded.

pub struct InboundRemoteToolCall {
  pub call_id: String,
  pub source_device_id: String,
  pub tool: String,
  pub args: serde_json::Value,
  pub approved_by_user: bool,
}

pub fn is_remote_control_sync_allowed(_sync_url: &str) -> bool {
  false
}

pub async fn verify_remote_control_sync_access(
  _app: &tauri::AppHandle,
  _sync_url: &str,
) -> Result<(), String> {
  Err("当前同步服务暂不支持远程指令控制电脑，仅支持同步账号、Cookie、代理池与聊天记录".to_string())
}

pub fn spawn_inbound_remote_tool_call(
  _app: tauri::AppHandle,
  _webdav: crate::storage::WebDavConfig,
  _rt: std::sync::Arc<crate::self_hosted_sync::SelfHostedRealtimeRuntime>,
  _cu_settings: crate::storage::ComputerUseSettings,
  _local_dev_id: String,
  _call: InboundRemoteToolCall,
) {
}

pub async fn is_group_automation_available(_app: &tauri::AppHandle) -> bool {
  false
}

pub async fn start_pro_background_services(
  _app: tauri::AppHandle,
  _mgr: std::sync::Arc<crate::session_manager::SessionManager>,
) {
}

pub fn clean_task_card_title(_raw: &str) -> String {
  String::new()
}

pub fn extract_deliverables_from_reply(
  _content: &str,
  _media: &[crate::storage::GroupMediaAttachment],
  _owner: Option<&crate::storage::AccountKey>,
  _owner_name: &str,
  _now_ms: u64,
) -> Vec<crate::storage::TaskDeliverable> {
  Vec::new()
}

pub fn is_studio_manual_approval(_approval_id: &str, _session_id: Option<&str>) -> bool {
  false
}

pub fn register_plugins(builder: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
  builder
}

pub async fn sync_restored_local_gateway(
  _app: tauri::AppHandle,
  _mgr: std::sync::Arc<crate::session_manager::SessionManager>,
  _enabled: bool,
) {
}

pub async fn execute_studio_mcp_tool(
  _app: &tauri::AppHandle,
  _mgr: &std::sync::Arc<crate::session_manager::SessionManager>,
  _tool_name: &str,
  _args: &serde_json::Value,
) -> Result<serde_json::Value, String> {
  Err("当前版本未启用创意工作台扩展".to_string())
}

pub fn on_app_exit() {}
