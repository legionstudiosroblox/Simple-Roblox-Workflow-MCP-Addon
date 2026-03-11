use std::io::{self, BufReader};
use std::fs;

mod constants;
mod prompts;
mod protocol;
mod tools;
mod util;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--init") {
        run_init();
        return;
    }

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();

    while let Some(request) = protocol::read_message(&mut reader) {
        let id = match &request.id {
            Some(id) => id.clone(),
            None => continue,
        };

        let result = match request.method.as_str() {
            "initialize" => handle_initialize(&request.params),
            "ping" => Ok(serde_json::json!({})),
            "tools/list" => Ok(tools::list_tools()),
            "tools/call" => tools::call_tool(request.params.as_ref()),
            "prompts/list" => Ok(prompts::list_prompts()),
            "prompts/get" => prompts::get_prompt(request.params.as_ref()),
            _ => {
                protocol::write_error(&mut writer, id, -32601, "Method not found");
                continue;
            }
        };

        match result {
            Ok(value) => protocol::write_response(&mut writer, id, value),
            Err(e) => protocol::write_error(&mut writer, id, -32603, &e.to_string()),
        }
    }
}

fn handle_initialize(
    _params: &Option<serde_json::Value>,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    Ok(serde_json::json!({
        "protocolVersion": "2024-11-05",
        "capabilities": {
            "tools": {},
            "prompts": {}
        },
        "serverInfo": {
            "name": "roblox-dev-mcp",
            "version": "0.1.0"
        }
    }))
}

fn run_init() {
    use constants::templates;
    let cwd = util::cwd();
    let files: &[(&std::path::Path, &str)] = &[
        (
            std::path::Path::new(".github/copilot-instructions.md"),
            templates::COPILOT_INSTRUCTIONS,
        ),
        (
            std::path::Path::new(".vscode/mcp.json"),
            templates::MCP_JSON_TEMPLATE,
        ),
    ];
    for (rel, content) in files {
        let path = cwd.join(rel);
        if path.exists() {
            println!("skipped (exists): {}", rel.display());
            continue;
        }
        if let Some(parent) = path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("error: could not create {}: {}", parent.display(), e);
                continue;
            }
        }
        match fs::write(&path, content) {
            Ok(_) => println!("created: {}", rel.display()),
            Err(e) => eprintln!("error: could not write {}: {}", rel.display(), e),
        }
    }
}
