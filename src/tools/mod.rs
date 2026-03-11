pub mod git;
pub mod project;
pub mod search;

use serde_json::{json, Value};
use std::error::Error;

const KNOWN_TOOLS: &[&str] = &[
    "git_status",
    "git_diff",
    "git_log",
    "grep_scripts",
    "find_deprecated_apis",
    "get_project_info",
    "init_roblox_project",
];

pub fn list_tools() -> Value {
    json!({
        "tools": [
            {
                "name": "git_status",
                "description": "Returns current git status as structured JSON with staged, modified, and untracked files. Use this to understand what has changed before planning or after building.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "git_diff",
                "description": "Returns git diff output. Use to review exact code changes. Supports staged-only, path filtering, and line limits to control token cost.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "staged": {
                            "type": "boolean",
                            "description": "Show only staged (--cached) changes. Default: false"
                        },
                        "path": {
                            "type": "string",
                            "description": "Limit diff to a specific file or directory"
                        },
                        "max_lines": {
                            "type": "integer",
                            "description": "Maximum diff lines to return. Default: 500"
                        }
                    }
                }
            },
            {
                "name": "git_log",
                "description": "Returns recent git commits as structured JSON (hash, message, date). Use to understand project history and recent changes.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "count": {
                            "type": "integer",
                            "description": "Number of commits to return (1-50). Default: 15"
                        },
                        "path": {
                            "type": "string",
                            "description": "Limit log to commits affecting this file or directory"
                        }
                    }
                }
            },
            {
                "name": "grep_scripts",
                "description": "Regex search across all Luau/Lua scripts in the project. Returns matching lines with file paths and line numbers. Respects .gitignore.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "pattern": {
                            "type": "string",
                            "description": "Regex pattern to search for"
                        },
                        "path": {
                            "type": "string",
                            "description": "Subdirectory to search within. Default: project root"
                        },
                        "max_results": {
                            "type": "integer",
                            "description": "Maximum results to return. Default: 50"
                        }
                    },
                    "required": ["pattern"]
                }
            },
            {
                "name": "find_deprecated_apis",
                "description": "Scans all Luau/Lua scripts for deprecated Roblox API usage (wait, spawn, BodyVelocity, game.Workspace, etc.). Returns violations with exact line, deprecated API name, and correct replacement.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "Subdirectory to scan. Default: project root"
                        }
                    }
                }
            },
            {
                "name": "get_project_info",
                "description": "Returns project structure: Wally dependencies (wally.toml), Rojo config (default.project.json), aftman tools, and src/ directory layout.",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "init_roblox_project",
                "description": "Generates .github/copilot-instructions.md (Roblox coding rules auto-loaded by VS Code) and .vscode/mcp.json (MCP server config). Run once per new project.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "force": {
                            "type": "boolean",
                            "description": "Overwrite existing files. Default: false"
                        }
                    }
                }
            }
        ]
    })
}

pub fn call_tool(params: Option<&Value>) -> Result<Value, Box<dyn Error>> {
    let params = params.ok_or("Missing params")?;
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("Missing tool name")?;
    let args = params.get("arguments").cloned().unwrap_or(json!({}));

    if !KNOWN_TOOLS.contains(&name) {
        return Err(format!("Unknown tool: {}", name).into());
    }

    let (text, is_error) = match dispatch(name, &args) {
        Ok(text) => (text, false),
        Err(e) => (format!("Error: {}", e), true),
    };

    Ok(json!({
        "content": [{"type": "text", "text": text}],
        "isError": is_error
    }))
}

fn dispatch(name: &str, args: &Value) -> Result<String, Box<dyn Error>> {
    match name {
        "git_status" => git::git_status(),
        "git_diff" => git::git_diff(args),
        "git_log" => git::git_log(args),
        "grep_scripts" => search::grep_scripts(args),
        "find_deprecated_apis" => search::find_deprecated_apis(args),
        "get_project_info" => project::get_project_info(),
        "init_roblox_project" => project::init_roblox_project(args),
        _ => Err(format!("Unknown tool: {}", name).into()),
    }
}
