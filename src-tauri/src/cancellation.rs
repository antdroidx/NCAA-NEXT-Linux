//! Cooperative cancellation around the upstream download engine.
use std::sync::atomic::{AtomicBool, Ordering};
static CANCELLED: AtomicBool = AtomicBool::new(false);
pub fn reset() { CANCELLED.store(false, Ordering::SeqCst); }
pub fn check() -> Result<(), String> {
    if CANCELLED.load(Ordering::SeqCst) { Err("Texture operation cancelled. Retry to resume or verify incomplete downloads.".into()) } else { Ok(()) }
}
pub async fn wait() {
    while check().is_ok() { tokio::time::sleep(std::time::Duration::from_millis(100)).await; }
}
#[tauri::command]
pub fn cancel_textures() {
    CANCELLED.store(true, Ordering::SeqCst);
    crate::commands::cleanup_processes();
}
