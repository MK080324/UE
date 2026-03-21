/// Placeholder greet command for Phase 0 verification.
#[tauri::command]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Ultimate Editor.", name)
}
