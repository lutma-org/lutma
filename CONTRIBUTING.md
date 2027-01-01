# Contributing to Lutma

## Getting started

Install [Pixi](https://prefix.dev/tools/pixi), then set up the environment and list the available tasks:

```bash
pixi install --locked
pixi task list
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for the project structure and design decisions.

## Adding a new feature

How to contribute a change depends on how much it affects the project:

| Path | When it applies | What to do |
| --- | --- | --- |
| **Straight to a pull request** | A bug fix, a documentation update, or a new theme or variant for a supported application | Open the pull request directly. |
| **Discuss first** | Changing functionality in `lutma-core`, wiring modules together, supporting a new application, or adding a community module | Open an issue and agree on the approach before submitting a pull request. |

If you are unsure, open an issue first. The architecture for community modules is not defined yet.

> [!IMPORTANT]
> Contributions go through pull requests. Take particular care with shared code, such as `lutma-core`, because a change there can affect other crates.
> Maintainers may commit small documentation and maintenance changes directly to `master`. Changes to shared code go through a pull request, including those by maintainers.

### Adding a theme

1. Add or update the manifest in `crates/lutma-theme/src/port-fragments/<app>/themes/`.
2. Register a new manifest in `crates/lutma-theme/src/registry.rs`.
3. Update the expected theme count in the registry test in the same file.

For a new application, follow [Adding support for new applications](ARCHITECTURE.md#adding-support-for-new-applications).

## Before opening a pull request

- Keep the pull request focused on one change.
- Make sure `pixi run ci` passes locally. It checks formatting, lints with warnings treated as errors, and runs the tests. Use `pixi run fmt` to fix formatting.
- CI runs lint and tests on both Linux and Windows. A local run covers only your system, so mention which one you used.
- Update the documentation if behaviour, tasks or project structure changed.

## Using AI tools

AI tools are welcome as an aid, in moderation. AI-assisted contributions follow the same rules as any other, and you remain responsible for them:

- Use AI on small, well-defined tasks. Do not submit large generated changes that are hard to review.
- Understand every change before submitting it. You should be able to explain what it does and why without the AI.
- Review and verify the output yourself.

Point your agent to [AGENTS.md](AGENTS.md).

## Commit conventions

Commits follow [Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<scope>): <description>
```

Common scopes in this repository:

- `core` — shared infrastructure (`lutma-core`)
- `theme` — theme management and ports (`lutma-theme`)
- `cli` — command-line interface (`lutma-cli`)
- `gui` — desktop interface (`lutma-gui`)
- `docs` — documentation
- `ci` — workflows and repository checks

Use a more precise scope when needed, such as `pixi` or `deps`. Omit the scope if it only repeats the type (`docs: ...`, not `docs(docs): ...`).

Examples:

```text
feat(theme): add a theme variant
fix(cli): handle an empty selection
ci: add a Windows job
```