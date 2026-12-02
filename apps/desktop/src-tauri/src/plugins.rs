use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use tauri::Manager;

const HOST_CONTRACT_MAJOR: u64 = 0;
const HOST_CONTRACT_MINOR: u64 = 1;

#[derive(Debug, Deserialize)]
struct ManifestFile {
    plugin: ManifestPlugin,
    #[serde(default)]
    ui: Option<ManifestUi>,
    #[serde(default)]
    limits: Option<ManifestLimits>,
}

#[derive(Debug, Deserialize)]
struct ManifestPlugin {
    id: String,
    name: String,
    version: String,
    contract_version: String,
    #[serde(default)]
    description: Option<String>,
    entry: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ManifestUi {
    #[serde(rename = "type")]
    kind: String,
    schema: String,
}

#[derive(Debug, Deserialize)]
struct ManifestLimits {
    timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginSummary {
    pub id: String,
    pub name: String,
    pub version: String,
    pub contract_version: String,
    pub description: Option<String>,
    pub entry: Vec<String>,
    pub ui_schema: Option<String>,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginError {
    pub source: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginScan {
    pub plugins: Vec<PluginSummary>,
    pub errors: Vec<PluginError>,
    pub roots: Vec<String>,
}

pub fn scan(roots: &[PathBuf]) -> PluginScan {
    let mut plugins = BTreeMap::<String, PluginSummary>::new();
    let mut errors = Vec::new();
    let mut seen_roots = Vec::new();

    for root in roots {
        seen_roots.push(root.display().to_string());
        let entries = match fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                errors.push(PluginError {
                    source: root.display().to_string(),
                    message: format!("无法读取插件目录：{error}"),
                });
                continue;
            }
        };

        let mut found = Vec::new();
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let manifest = dir.join("plugin.toml");
            if !manifest.is_file() {
                continue;
            }
            match load(&manifest, &dir) {
                Ok(plugin) => found.push(plugin),
                Err(message) => errors.push(PluginError {
                    source: manifest.display().to_string(),
                    message,
                }),
            }
        }
        found.sort_by(|left, right| left.id.cmp(&right.id));
        for plugin in found {
            plugins.entry(plugin.id.clone()).or_insert(plugin);
        }
    }

    errors.sort_by(|left, right| left.source.cmp(&right.source));
    PluginScan {
        plugins: plugins.into_values().collect(),
        errors,
        roots: seen_roots,
    }
}

fn load(manifest_path: &Path, dir: &Path) -> Result<PluginSummary, String> {
    let raw =
        fs::read_to_string(manifest_path).map_err(|error| format!("无法读取 manifest：{error}"))?;
    let file: ManifestFile =
        toml::from_str(&raw).map_err(|error| format!("manifest 解析失败：{error}"))?;

    validate_plugin(&file.plugin)?;
    if !contract_compatible(&file.plugin.contract_version) {
        return Err(format!(
            "契约版本不兼容：插件声明 {}，宿主支持 {HOST_CONTRACT_MAJOR}.{HOST_CONTRACT_MINOR}.x",
            file.plugin.contract_version
        ));
    }

    let ui_schema = match &file.ui {
        Some(ui) => {
            if ui.kind != "host-form" {
                return Err(format!(
                    "不支持的 UI 类型：{}（v0.1 仅支持 host-form）",
                    ui.kind
                ));
            }
            let schema = dir.join(&ui.schema);
            if !schema.is_file() {
                return Err(format!("UI schema 不存在：{}", schema.display()));
            }
            Some(ui.schema.clone())
        }
        None => None,
    };

    Ok(PluginSummary {
        id: file.plugin.id,
        name: file.plugin.name,
        version: file.plugin.version,
        contract_version: file.plugin.contract_version,
        description: file.plugin.description,
        entry: file.plugin.entry,
        ui_schema,
        timeout_secs: file.limits.and_then(|limits| limits.timeout_secs),
    })
}

fn validate_plugin(plugin: &ManifestPlugin) -> Result<(), String> {
    if !is_kebab_case(&plugin.id) {
        return Err(format!(
            "插件 id 必须是 kebab-case（小写字母、数字、连字符）：{}",
            plugin.id
        ));
    }
    if plugin.name.trim().is_empty() {
        return Err("插件 name 不能为空".to_string());
    }
    if plugin.version.trim().is_empty() {
        return Err("插件 version 不能为空".to_string());
    }
    if plugin.entry.is_empty() {
        return Err("entry 不能为空".to_string());
    }
    if plugin.entry.iter().any(|arg| arg.trim().is_empty()) {
        return Err("entry 不能包含空参数".to_string());
    }
    Ok(())
}

fn is_kebab_case(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())
        })
}

fn contract_compatible(value: &str) -> bool {
    let mut parts = value.split('.');
    let major = parts.next().and_then(|part| part.parse::<u64>().ok());
    let minor = parts.next().and_then(|part| part.parse::<u64>().ok());
    matches!(
        (major, minor),
        (Some(HOST_CONTRACT_MAJOR), Some(HOST_CONTRACT_MINOR))
    )
}

pub fn plugin_roots(app: &tauri::AppHandle) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(debug_assertions)]
    {
        if let Some(repo) = dev_repo_dir() {
            roots.push(repo.join("plugins"));
            roots.push(repo.join("examples"));
        }
    }
    if let Ok(data_dir) = app.path().app_data_dir() {
        roots.push(data_dir.join("plugins"));
    }
    roots
}

#[cfg(debug_assertions)]
fn dev_repo_dir() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
}

#[tauri::command]
pub fn list_plugins(app: tauri::AppHandle) -> PluginScan {
    scan(&plugin_roots(&app))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn write_plugin(root: &Path, id: &str, contract_version: &str, name: &str) -> PathBuf {
        let dir = root.join(id);
        fs::create_dir_all(dir.join("ui")).unwrap();
        fs::write(dir.join("ui/form.json"), "{}").unwrap();
        fs::write(
            dir.join("plugin.toml"),
            format!(
                r#"
[plugin]
id = "{id}"
name = "{name}"
version = "0.1.0"
contract_version = "{contract_version}"
description = "demo"
entry = ["bin/demo", "--stdio"]

[ui]
type = "host-form"
schema = "ui/form.json"

[limits]
timeout_secs = 10
"#
            ),
        )
        .unwrap();
        dir
    }

    #[test]
    fn discovers_valid_plugin() {
        let workspace = TempDir::new().unwrap();
        write_plugin(workspace.path(), "pdf-merge", "0.1", "PDF 合并");

        let result = scan(&[workspace.path().to_path_buf()]);

        assert_eq!(result.plugins.len(), 1);
        assert!(result.errors.is_empty());
        let plugin = &result.plugins[0];
        assert_eq!(plugin.id, "pdf-merge");
        assert_eq!(plugin.name, "PDF 合并");
        assert_eq!(plugin.ui_schema.as_deref(), Some("ui/form.json"));
        assert_eq!(plugin.timeout_secs, Some(10));
    }

    #[test]
    fn rejects_incompatible_contract_and_bad_id() {
        let workspace = TempDir::new().unwrap();
        write_plugin(workspace.path(), "future-plugin", "0.2", "Future");
        write_plugin(workspace.path(), "Bad_ID", "0.1", "Bad");

        let result = scan(&[workspace.path().to_path_buf()]);

        assert!(result.plugins.is_empty());
        assert_eq!(result.errors.len(), 2);
        assert!(result
            .errors
            .iter()
            .any(|error| error.message.contains("契约版本不兼容")));
        assert!(result
            .errors
            .iter()
            .any(|error| error.message.contains("kebab-case")));
    }

    #[test]
    fn first_root_wins_on_duplicate_id() {
        let dev = TempDir::new().unwrap();
        let packaged = TempDir::new().unwrap();
        write_plugin(dev.path(), "hello-world", "0.1", "开发版");
        write_plugin(packaged.path(), "hello-world", "0.1", "打包版");

        let result = scan(&[dev.path().to_path_buf(), packaged.path().to_path_buf()]);

        assert_eq!(result.plugins.len(), 1);
        assert_eq!(result.plugins[0].name, "开发版");
    }

    #[test]
    fn missing_root_is_ignored() {
        let workspace = TempDir::new().unwrap();
        let missing = workspace.path().join("does-not-exist");

        let result = scan(&[missing]);

        assert!(result.plugins.is_empty());
        assert!(result.errors.is_empty());
        assert_eq!(result.roots.len(), 1);
    }
}
