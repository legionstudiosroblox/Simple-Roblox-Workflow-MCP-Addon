// This module is not compiled. Init logic lives in main.rs (--init CLI flag).
// Run `roblox-dev-mcp --init` from your project root to generate
// .github/copilot-instructions.md and .vscode/mcp.json.

use serde_json::{json, Value};
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn get_project_info() -> Result<String, Box<dyn Error>> {
    let cwd = util::cwd();

    let wally = read_toml(&cwd.join("wally.toml"));
    let aftman = read_toml(&cwd.join("aftman.toml"));
    let rojo = read_json(&cwd.join("default.project.json"));
    let src_structure = list_dir_shallow(&cwd.join("src"), 2);

    Ok(serde_json::to_string(&json!({
        "wally": wally,
        "aftman": aftman,
        "rojo_project": rojo,
        "src_structure": src_structure
    }))?)
}

pub fn init_roblox_project(args: &Value) -> Result<String, Box<dyn Error>> {
    let force = args
        .get("force")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let cwd = util::cwd();

    let mut created = Vec::new();
    let mut skipped = Vec::new();

    let instructions_path = cwd.join(".github").join("copilot-instructions.md");
    write_template(
        &instructions_path,
        templates::COPILOT_INSTRUCTIONS,
        force,
        &mut created,
        &mut skipped,
    )?;

    let mcp_path = cwd.join(".vscode").join("mcp.json");
    write_template(
        &mcp_path,
        templates::MCP_JSON_TEMPLATE,
        force,
        &mut created,
        &mut skipped,
    )?;

    Ok(serde_json::to_string(&json!({
        "created": created,
        "skipped": skipped
    }))?)
}

fn read_toml(path: &Path) -> Value {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| content.parse::<toml::Table>().ok())
        .and_then(|table| serde_json::to_value(table).ok())
        .unwrap_or(Value::Null)
}

fn read_json(path: &Path) -> Value {
    fs::read_to_string(path)
        .ok()
        .and_then(|content| serde_json::from_str(&content).ok())
        .unwrap_or(Value::Null)
}

fn list_dir_shallow(path: &Path, max_depth: usize) -> Vec<String> {
    let mut entries = Vec::new();
    collect_entries(path, path, 0, max_depth, &mut entries);
    entries
}

fn collect_entries(
    base: &Path,
    current: &Path,
    depth: usize,
    max_depth: usize,
    entries: &mut Vec<String>,
) {
    if depth >= max_depth {
        return;
    }
    let read_dir = match fs::read_dir(current) {
        Ok(rd) => rd,
        Err(_) => return,
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path);
        let display = rel.display().to_string().replace('\\', "/");
        if path.is_dir() {
            entries.push(format!("{}/", display));
            collect_entries(base, &path, depth + 1, max_depth, entries);
        } else {
            entries.push(display);
        }
    }
}

fn write_template(
    path: &Path,
    content: &str,
    force: bool,
    created: &mut Vec<String>,
    skipped: &mut Vec<String>,
) -> Result<(), Box<dyn Error>> {
    if path.exists() && !force {
        skipped.push(path.display().to_string());
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    created.push(path.display().to_string());
    Ok(())
}
