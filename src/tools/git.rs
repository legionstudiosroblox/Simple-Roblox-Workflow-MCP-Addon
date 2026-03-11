use crate::util;
use serde_json::{json, Value};
use std::error::Error;

pub fn git_status() -> Result<String, Box<dyn Error>> {
    let cwd = util::cwd();
    let output = util::run_command("git", &["status", "--porcelain=v1"], &cwd)?;

    let mut staged = Vec::new();
    let mut modified = Vec::new();
    let mut untracked = Vec::new();

    for line in output.lines() {
        if line.len() < 3 {
            continue;
        }
        let index = line.as_bytes()[0] as char;
        let worktree = line.as_bytes()[1] as char;
        let path = &line[3..];

        if index == '?' && worktree == '?' {
            untracked.push(json!(path));
        } else {
            if index != ' ' && index != '?' {
                staged.push(json!({
                    "path": path,
                    "status": index_status(index)
                }));
            }
            if worktree != ' ' && worktree != '?' {
                modified.push(json!({
                    "path": path,
                    "status": worktree_status(worktree)
                }));
            }
        }
    }

    Ok(serde_json::to_string(&json!({
        "staged": staged,
        "modified": modified,
        "untracked": untracked
    }))?)
}

fn index_status(c: char) -> &'static str {
    match c {
        'A' => "added",
        'M' => "modified",
        'D' => "deleted",
        'R' => "renamed",
        'C' => "copied",
        _ => "unknown",
    }
}

fn worktree_status(c: char) -> &'static str {
    match c {
        'M' => "modified",
        'D' => "deleted",
        _ => "unknown",
    }
}

pub fn git_diff(args: &Value) -> Result<String, Box<dyn Error>> {
    let cwd = util::cwd();
    let staged = args.get("staged").and_then(|v| v.as_bool()).unwrap_or(false);
    let path = args.get("path").and_then(|v| v.as_str());
    let max_lines: usize = args
        .get("max_lines")
        .and_then(|v| v.as_u64())
        .unwrap_or(500) as usize;

    let mut cmd_args: Vec<&str> = vec!["diff"];
    if staged {
        cmd_args.push("--staged");
    }
    if let Some(p) = path {
        cmd_args.push("--");
        cmd_args.push(p);
    }

    let output = util::run_command("git", &cmd_args, &cwd)?;

    let lines: Vec<&str> = output.lines().collect();
    let total = lines.len();
    let truncated = total > max_lines;
    let display_lines = if truncated {
        &lines[..max_lines]
    } else {
        &lines[..]
    };

    let mut result = display_lines.join("\n");
    if truncated {
        result.push_str(&format!(
            "\n\n... truncated ({} more lines)",
            total - max_lines
        ));
    }

    Ok(serde_json::to_string(&json!({
        "diff": result,
        "total_lines": total,
        "truncated": truncated
    }))?)
}

pub fn git_log(args: &Value) -> Result<String, Box<dyn Error>> {
    let cwd = util::cwd();
    let count = args
        .get("count")
        .and_then(|v| v.as_u64())
        .unwrap_or(15)
        .min(50);
    let path = args.get("path").and_then(|v| v.as_str());

    let count_str = count.to_string();
    let mut cmd_args = vec![
        "log",
        "--oneline",
        "--no-decorate",
        "-n",
        &count_str,
        "--format=%H|%s|%ai",
    ];
    if let Some(p) = path {
        cmd_args.push("--");
        cmd_args.push(p);
    }

    let output = util::run_command("git", &cmd_args, &cwd)?;

    let commits: Vec<Value> = output
        .lines()
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(3, '|').collect();
            if parts.len() == 3 {
                Some(json!({
                    "hash": &parts[0][..8.min(parts[0].len())],
                    "message": parts[1],
                    "date": parts[2]
                }))
            } else {
                None
            }
        })
        .collect();

    Ok(serde_json::to_string(&json!({
        "commits": commits
    }))?)
}
