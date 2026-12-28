//! Frontend hot update is hard-disabled in the local self-use build.
//!
//! The official build could download signed JS/CSS bundles from the author
//! server and run them in the manager frontend. That remote-code channel is
//! removed here: check/apply never touch the network, previously downloaded
//! hot bundles are never served, and rollback simply clears any leftovers
//! from an official build.

use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FrontendHotUpdateCheck {
  pub available: bool,
  pub bundle_version: Option<String>,
  pub notes: Option<String>,
  pub changed_files: usize,
  pub total_files: usize,
  pub changed_bytes: u64,
  pub active_version: Option<String>,
}

fn hot_root_dir(app_data_dir: &Path) -> PathBuf {
  app_data_dir.join("hotdist")
}

pub fn clear_active_hot_bundle(app_data_dir: &Path) {
  let root = hot_root_dir(app_data_dir);
  if root.exists() {
    let _ = std::fs::remove_dir_all(&root);
  }
}

pub fn mark_hot_bundle_boot_ok(_app_data_dir: &Path) {}

pub fn active_hot_bundle_version(_app: &AppHandle) -> Option<String> {
  None
}

pub fn serve_hotdist_request(
  _app_data_dir: &Path,
  _raw_path: &str,
) -> tauri::http::Response<Vec<u8>> {
  tauri::http::Response::builder()
    .status(404)
    .header("Cache-Control", "no-store")
    .body(Vec::new())
    .expect("static 404 response")
}

pub async fn check_frontend_hot_update(_app: &AppHandle) -> Option<FrontendHotUpdateCheck> {
  None
}

pub async fn apply_frontend_hot_update(
  _app: &AppHandle,
) -> Result<crate::updater::InstallUpdateOutcome, String> {
  Err("本地自用版已禁用前端热更新".to_string())
}

pub fn rollback_frontend_hot_update(app: &AppHandle) -> Result<(), String> {
  let app_data_dir = app
    .path()
    .app_data_dir()
    .map_err(|e| format!("无法获取应用数据目录: {e}"))?;
  clear_active_hot_bundle(&app_data_dir);
  Ok(())
}
