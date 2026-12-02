mod plugins;

use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HostInfo {
    name: &'static str,
    version: &'static str,
    platform: String,
    offline: bool,
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("你好，{name}！这条消息来自 Rust 核心。")
}

#[tauri::command]
fn host_info() -> HostInfo {
    HostInfo {
        name: "TangramBox",
        version: env!("CARGO_PKG_VERSION"),
        platform: std::env::consts::OS.to_string(),
        offline: true,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            host_info,
            plugins::list_plugins
        ])
        .run(tauri::generate_context!())
        .expect("error while running TangramBox");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_mentions_name() {
        assert!(greet("七巧盒").contains("七巧盒"));
    }

    #[test]
    fn host_is_offline_by_default() {
        let info = host_info();
        assert_eq!(info.name, "TangramBox");
        assert!(info.offline);
    }
}
