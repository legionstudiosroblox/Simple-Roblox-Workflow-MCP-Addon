pub const COPILOT_INSTRUCTIONS: &str = r#"# Roblox Development Rules

## Workflow
For every feature request, follow this cycle:
1. **Plan**: Use tools to understand the codebase before writing any code
2. **Build**: Implement the feature, then validate with `find_deprecated_apis`
3. **Test**: Write TestEZ tests, playtest, check console output
4. **Fix**: Debug issues and iterate until working

## Service Patterns
Always use `game:GetService()` for these services — never index `game` directly:
- Players, Workspace, ReplicatedStorage, ServerScriptService
- RunService, UserInputService, TweenService
- CollectionService, DataStoreService

## Wally Packages (always prefer these over manual implementations)
- **evaera/promise@4.0.0** — Use for ALL async patterns. Never use coroutine.wrap/resume hacks.
- **mattschrubb/zoneplus@3.2.0** — Spatial zones, use for region detection.
- **evaera/cmdr@1.10.0** — Admin commands only.
- **ffrostflame/bridgenet2@1.0.0** — Client-server networking. Use instead of raw RemoteEvents.
- **howmanysmall/janitor@1.18.3** — Cleanup/destruction management. Use instead of manual :Destroy() chains.
- **roblox/testez@0.4.1** — Testing framework. All tests use TestEZ.

## Deprecated API Rules — HARD BLOCK
NEVER generate code with these deprecated APIs. No exceptions.

| Deprecated | Use Instead |
|---|---|
| `wait()` | `task.wait()` |
| `spawn()` | `task.spawn()` |
| `delay()` | `task.delay()` |
| `ypcall()` | `pcall()` |
| `:connect()` | `:Connect()` |
| `:disconnect()` | `:Disconnect()` |
| `LoadLibrary()` | Wally packages |
| `BodyVelocity` | `LinearVelocity` |
| `BodyPosition` | `AlignPosition` |
| `BodyGyro` | `AlignOrientation` |
| `BodyAngularVelocity` | `AngularVelocity` |
| `BodyForce` | `VectorForce` |
| `game.Workspace` | `workspace` (global) |
| `Lighting.TimeOfDay` | `Lighting.ClockTime` |
| `:remove()` | `:Destroy()` |
| `Instance.new("X", parent)` | `Instance.new("X")` then set `.Parent` after all properties |
| `Humanoid.Jump` (property) | `Humanoid.JumpRequest` event or `Humanoid:ChangeState()` |

## Code Conventions
- Always use `local` for variable declarations
- Use typed Luau where possible (function parameters, return types)
- `Instance.new`: ALWAYS set `.Parent` as the LAST property assignment
- Use Promise (from Wally) for async — NEVER use coroutine.wrap/resume patterns
- Use Janitor for cleanup — NEVER use manual `:Destroy()` chains
- Use BridgeNet2 for client-server communication — NEVER use raw RemoteEvents/Functions
- Require services at the top of every script via `game:GetService()`
"#;

pub const MCP_JSON_TEMPLATE: &str = r#"{
  "servers": {
    "Roblox_Studio": {
      "command": "cmd.exe",
      "args": ["/c", "%LOCALAPPDATA%\\Roblox\\mcp.bat"]
    },
    "roblox_dev": {
      "command": "roblox-dev-mcp"
    }
  }
}
"#;
