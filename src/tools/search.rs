use crate::constants::deprecated_apis::DEPRECATED_APIS;
use crate::util;
use ignore::WalkBuilder;
use regex::Regex;
use serde_json::{json, Value};
use std::error::Error;
use std::fs;

pub fn grep_scripts(args: &Value) -> Result<String, Box<dyn Error>> {
    let pattern = args
        .get("pattern")
        .and_then(|v| v.as_str())
        .ok_or("Missing required 'pattern' argument")?;
    let path = args.get("path").and_then(|v| v.as_str());
    let max_results: usize = args
        .get("max_results")
        .and_then(|v| v.as_u64())
        .unwrap_or(50) as usize;

    let cwd = util::cwd();
    let root = match path {
        Some(p) => cwd.join(p),
        None => cwd.clone(),
    };

    let re = Regex::new(pattern)?;
    let mut matches = Vec::new();
    let mut truncated = false;

    for entry in WalkBuilder::new(&root).build().flatten() {
        let file_path = entry.path();
        if !is_luau_file(file_path) {
            continue;
        }

        let content = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for (i, line) in content.lines().enumerate() {
            if re.is_match(line) {
                let rel_path = file_path.strip_prefix(&cwd).unwrap_or(file_path);
                matches.push(json!({
                    "file": normalize_path(rel_path),
                    "line": i + 1,
                    "text": line.trim()
                }));
                if matches.len() >= max_results {
                    truncated = true;
                    break;
                }
            }
        }
        if truncated {
            break;
        }
    }

    Ok(serde_json::to_string(&json!({
        "matches": matches,
        "total": matches.len(),
        "truncated": truncated
    }))?)
}

pub fn find_deprecated_apis(args: &Value) -> Result<String, Box<dyn Error>> {
    let path = args.get("path").and_then(|v| v.as_str());
    let cwd = util::cwd();
    let root = match path {
        Some(p) => cwd.join(p),
        None => cwd.clone(),
    };

    let compiled: Vec<(Regex, Option<Regex>, &str, &str)> = DEPRECATED_APIS
        .iter()
        .filter_map(|api| {
            let re = Regex::new(api.pattern).ok()?;
            let exclude = api.exclude.and_then(|e| Regex::new(e).ok());
            Some((re, exclude, api.name, api.replacement))
        })
        .collect();

    let mut violations = Vec::new();

    for entry in WalkBuilder::new(&root).build().flatten() {
        let file_path = entry.path();
        if !is_luau_file(file_path) {
            continue;
        }

        let content = match fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let rel_path = file_path.strip_prefix(&cwd).unwrap_or(file_path);

        for (i, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("--") {
                continue;
            }

            for (re, exclude, name, replacement) in &compiled {
                if re.is_match(line) {
                    if let Some(exc) = exclude {
                        if exc.is_match(line) {
                            continue;
                        }
                    }
                    violations.push(json!({
                        "file": normalize_path(rel_path),
                        "line": i + 1,
                        "code": trimmed,
                        "deprecated": name,
                        "replacement": replacement
                    }));
                }
            }
        }
    }

    Ok(serde_json::to_string(&json!({
        "violations": violations,
        "total": violations.len()
    }))?)
}

fn is_luau_file(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map_or(false, |ext| ext == "lua" || ext == "luau")
}

fn normalize_path(path: &std::path::Path) -> String {
    path.display().to_string().replace('\\', "/")
}
