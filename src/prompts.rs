use serde_json::{json, Value};
use std::error::Error;

pub fn list_prompts() -> Value {
    json!({
        "prompts": [
            {
                "name": "roblox-plan",
                "description": "Plan a Roblox feature. Analyzes codebase structure, dependencies, and DataModel before writing any code."
            },
            {
                "name": "roblox-build",
                "description": "Build/implement a Roblox feature. Writes code following all Roblox conventions and validates against deprecated APIs."
            },
            {
                "name": "roblox-test",
                "description": "Test a Roblox feature. Creates TestEZ tests, runs playtests, and checks console output."
            },
            {
                "name": "roblox-fix",
                "description": "Debug and fix Roblox code issues. Analyzes errors, recent changes, and deprecated API violations."
            }
        ]
    })
}

pub fn get_prompt(params: Option<&Value>) -> Result<Value, Box<dyn Error>> {
    let params = params.ok_or("Missing params")?;
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or("Missing prompt name")?;

    let (description, text) = match name {
        "roblox-plan" => (
            "Plan a Roblox feature implementation",
            "You are planning a Roblox feature implementation. Follow these steps:\n\n\
             1. Use `get_project_info` to understand the project structure, Wally dependencies, and Rojo layout.\n\
             2. Use `grep_scripts` to find related code patterns and existing implementations.\n\
             3. Use `search_game_tree` (Studio MCP) to explore the DataModel hierarchy.\n\
             4. Use `git_status` and `git_log` to understand recent changes and current state.\n\
             5. Use `find_deprecated_apis` to check existing code for deprecated patterns.\n\n\
             Create a detailed, step-by-step implementation plan. Identify:\n\
             - Which scripts need to be created or modified (with full paths)\n\
             - Which services and Wally packages to use\n\
             - Data flow between client and server (if applicable)\n\
             - Potential edge cases and error handling needs\n\n\
             Do NOT write implementation code yet. Plan only.",
        ),
        "roblox-build" => (
            "Build a Roblox feature",
            "You are implementing a Roblox feature. Follow these rules strictly:\n\n\
             1. Use `multi_edit` (Studio MCP) to create or modify scripts.\n\
             2. After writing ALL code, run `find_deprecated_apis` to validate ZERO violations.\n\
             3. Follow ALL rules from copilot-instructions.md:\n\
                - Use task.wait/spawn/delay — NEVER bare wait/spawn/delay\n\
                - Use :Connect/:Disconnect (uppercase) — NEVER lowercase\n\
                - Use Instance.new(class) then set .Parent LAST\n\
                - Use Promise for async, Janitor for cleanup, BridgeNet2 for networking\n\
                - Use workspace global — NEVER game.Workspace\n\
                - Use modern constraints (LinearVelocity, AlignPosition, AlignOrientation, etc.)\n\
             4. Use game:GetService() for all service access.\n\
             5. Use typed Luau where possible.\n\n\
             Implement the feature now.",
        ),
        "roblox-test" => (
            "Test a Roblox feature",
            "You are testing a Roblox feature. Follow these steps:\n\n\
             1. Write TestEZ test scripts under the appropriate test directory.\n\
             2. Use `execute_luau` (Studio MCP) to run the test suite.\n\
             3. Use `start_stop_play` (Studio MCP) to start a playtest for integration testing.\n\
             4. Use `console_output` (Studio MCP) to read test results and error logs.\n\
             5. Use `find_deprecated_apis` to confirm no deprecated APIs were introduced.\n\n\
             Report test results clearly: which tests passed, which failed, and why.",
        ),
        "roblox-fix" => (
            "Fix issues in Roblox code",
            "You are debugging and fixing a Roblox issue. Follow these steps:\n\n\
             1. Use `console_output` (Studio MCP) to get error logs and stack traces.\n\
             2. Use `git_diff` to see recent changes that may have introduced the bug.\n\
             3. Use `grep_scripts` to find related code and usage patterns.\n\
             4. Use `script_read` (Studio MCP) to read the relevant scripts in full.\n\
             5. Use `find_deprecated_apis` to check for deprecated API violations.\n\n\
             Apply the fix using `multi_edit` (Studio MCP), then verify with testing.",
        ),
        _ => return Err(format!("Unknown prompt: {}", name).into()),
    };

    Ok(json!({
        "description": description,
        "messages": [
            {
                "role": "user",
                "content": {
                    "type": "text",
                    "text": text
                }
            }
        ]
    }))
}
