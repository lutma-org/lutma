# AGENTS.md

Instructions for AI agents and LLM assistants working on Lutma. They apply to any model and any tool. Commit and pull request rules are in [CONTRIBUTING.md](CONTRIBUTING.md); project structure and design decisions are in [ARCHITECTURE.md](ARCHITECTURE.md).

## Table of contents

- [Core rules](#core-rules)
- [Project bootstrap](#project-bootstrap)
- [Workflow with agents](#workflow-with-agents)

## Core rules

1. Check what you can do before you plan. Do not assume it from your model name.
2. Work in small steps and verify each one before starting the next.
3. The files in the repository are the source of truth. If documentation disagrees with the code, report it.
4. Never claim that you read, ran, tested or changed something unless you did.
5. Stay within the task. Do not add unrequested features, refactors, crates or dependencies.

## Project bootstrap

### 1. Check your environment

Find out which of these you can do, using only harmless actions:

| Capability | If you have it | If you do not |
| --- | --- | --- |
| Read repository files | Read the relevant files before proposing changes. | Ask the user to paste them. Do not guess their contents. |
| Run commands | Run the checks yourself and report the results. | Give the user the exact command and wait for the output. |
| Edit files | Make focused edits and review the diff. | Provide the changes as clearly located snippets or a patch. |
| Access the network | Use it only when the task needs it. | Say what you could not look up. |

If you are unsure whether you have a capability, treat it as unavailable. Tell the user about any limitation that affects the task.

### 2. Understand the project

Lutma is a Rust environment, package and theme manager for Linux and Windows.

| Crate | Purpose | Current state |
| --- | --- | --- |
| `lutma-core` | Shared infrastructure | Placeholder with no functionality yet |
| `lutma-theme` | Theme management | One backend: Windows Terminal (`wt`), Windows only |
| `lutma-cli` | Command-line interface (`lutma`) | Theme commands |
| `lutma-gui` | Native GPUI interface | Theme management and basic views |
| `lutma-pm` | Package management | Prototype with a fixed archive URL |

Check this table against the code before relying on it.

- The CLI and GUI call the library crates. They do not duplicate their logic, and the GUI does not run the CLI as a subprocess.
- Read only what the task needs: start with the affected crate, then follow its references.

### 3. Set up the tooling

The project uses [Pixi](https://prefix.dev/tools/pixi) for tool versions and tasks.

```bash
pixi install --locked
pixi task list
```

Always list the tasks before running checks, tests or builds, then use `pixi run <task>`. Tasks are defined in `pixi.toml`.

## Workflow with agents

### Work in small steps

This matters for every model, and most of all for free or small models with limited context. Do not try to complete a large task in one response.

1. **Define the goal.** State what should change and how to tell that it works. Ask if this is unclear.
2. **Split the task.** List small units that can each be checked on their own. If the change needs discussion, agree on the approach first (see [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-new-feature)).
3. **Do one unit.** Read the relevant files, make the change and nothing else.
4. **Verify it.** Run the narrowest useful check. If it fails, fix it before moving on.
5. **Report.** Say what changed, what was verified and what remains. If you cannot run commands or edit files, stop here and wait for the user.

A unit is too large if you cannot describe it in one sentence or cannot keep the relevant code in context. Split it further.

### Verify changes

| When | Command |
| --- | --- |
| After a Rust change | `pixi run check` |
| After a behaviour change | `pixi run test` |
| After editing Rust or TOML | `pixi run fmt` |
| Before a pull request | `pixi run ci` |

For documentation-only changes, check links, paths and command names against the repository.

- Code behind `cfg(target_os = "windows")` is not compiled on Linux. A passing check on one system says nothing about platform-specific code for the other, so state which system you used.
- Tasks use `--locked`. If you intentionally change Rust dependencies, update the lockfile with `pixi run cargo check --workspace` and include `Cargo.lock` in the change.
- Fix warnings instead of silencing them with `#[allow]`.

### Ask before risky actions

Get the user's permission before you:

- run `theme add`, `theme apply` or `theme remove`, or use the same actions in the GUI, because they change the user's Windows Terminal files;
- run `lutma-pm`, because it downloads an archive and extracts it into the current directory;
- delete files, add dependencies, commit, push or open issues or pull requests.

### When you are stuck

If the same problem remains after two attempts, stop. Report the command, the error and what you tried. Do not disable tests or weaken checks to make them pass.

### Hand over unfinished work

When a session ends or the context is nearly full, leave a short note that another model or person can continue from:

```text
Goal:
Done:
Verified (command, system, result):
Remaining:
Open questions:
```