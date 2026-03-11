# roblox-dev-mcp

A lean MCP server for Roblox game development. Gives your AI assistant git context and deprecated API scanning — the two things Roblox Studio's built-in MCP can't see.

Works alongside the [Roblox Studio MCP](https://create.roblox.com/docs/studio/mcp) server. No overlap.

## What it does

**4 tools exposed to the AI:**

| Tool | What it gives the AI |
|---|---|
| `git_status` | Staged / modified / untracked files as structured JSON |
| `git_diff` | Diff output with line limits (default 500 lines, truncates cleanly) |
| `git_log` | Recent commits (default 15) as structured JSON |
| `find_deprecated_apis` | Scans all `.lua`/`.luau` files for hard-blocked deprecated APIs with exact replacements |

**4 slash-command prompts:**

| Prompt | Purpose |
|---|---|
| `roblox-plan` | Guides the AI to explore the codebase before writing any code |
| `roblox-build` | Guides implementation with all Roblox conventions enforced |
| `roblox-test` | Guides TestEZ test writing and playtest verification |
| `roblox-fix` | Guides debugging using console output, diffs, and violation scanning |

**Per-project setup generates:**
- `.github/copilot-instructions.md` — coding rules auto-loaded by VS Code/Cursor into every conversation (zero token cost)
- `.vscode/mcp.json` — wires both Roblox Studio MCP and this server

---

## Prerequisites

- [Rust](https://rustup.rs/) (stable toolchain)
- [Roblox Studio](https://www.roblox.com/create) with MCP server enabled (see [setup guide](https://create.roblox.com/docs/studio/mcp))
- VS Code with GitHub Copilot, or Cursor

---

## Install

```powershell
git clone https://github.com/YOUR_USERNAME/roblox-dev-mcp
cd roblox-dev-mcp
cargo install --path .
```

This builds a release binary and puts `roblox-dev-mcp.exe` on your PATH via `~/.cargo/bin/`. You only do this once.

---

## Per-project setup

From the root of any Roblox project:

```powershell
roblox-dev-mcp --init
```

This creates two files:

```
your-project/
├── .github/
│   └── copilot-instructions.md   ← Roblox rules, auto-loaded by VS Code
└── .vscode/
    └── mcp.json                  ← Connects both MCP servers
```

If either file already exists it is skipped (won't overwrite). Use `--init --force` ... just re-run manually and delete the files first if you want a fresh copy.

---

## VS Code setup (one time, global)

To have both servers available in **every** workspace without per-project config, add them to your user-level MCP config:

1. Open the Command Palette (`Ctrl+Shift+P`)
2. Run **MCP: Open User Configuration**
3. Add:

```json
{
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
```

If you prefer per-project config, `roblox-dev-mcp --init` generates `.vscode/mcp.json` for you automatically.

---

## Enabling Roblox Studio MCP

1. Open Roblox Studio
2. Open the Assistant panel → click **…** → **Assistant Settings**
3. Select the **MCP Servers** tab
4. Toggle **Enable Studio as MCP Server**

Once connected you'll see a green indicator in Studio.

---

## Workflow

Open Copilot in Agent Mode, select the prompt for your current phase:

- **`/roblox-plan`** before touching any code
- **`/roblox-build`** when implementing
- **`/roblox-test`** after implementing
- **`/roblox-fix`** when debugging

The AI will call `find_deprecated_apis` after building and `git_diff`/`git_log` when fixing — no manual prompting needed.

---

## Deprecated APIs detected

The `find_deprecated_apis` tool hard-blocks all of these:

| Deprecated | Replacement |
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
| `Instance.new("X", parent)` | `Instance.new("X")` then set `.Parent` last |
| `Humanoid.Jump` (property) | `Humanoid.JumpRequest` or `Humanoid:ChangeState()` |

---

## Why not subagents for Plan/Build/Test/Fix?

Single agent wins for Roblox dev:

- **Context continuity** — Plan, Build, Test, Fix all share the same understanding of the codebase. Splitting into subagents means lossy serialization overhead.
- **Studio MCP is sequential** — all script edits and playtests go through one Studio instance. Nothing to parallelize.
- **Orchestrator tax is real** — 2-5K tokens per agent handoff × 4 phases = 8-20K tokens of pure overhead with no quality gain.

The right optimization is what context the model gets, not how many agents process it.

---

## Building from source (manual)

```powershell
cargo build --release
# Binary at: target/release/roblox-dev-mcp.exe
```
