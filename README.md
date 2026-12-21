# Lutma - environment manager of the future

| Lutma GUI |
| :---: |
| ![Lutma GUI](assets/gui-showcase.png) |
| Current graphical interface powered by GPUI. |

> [!NOTE]
> Lutma's GUI is under active development and is not yet feature-complete.
> The screenshot showcases the current UI design.

## What is Lutma?

Lutma is not your typical single-purpose tool. It aims to install apps (locally or globally) and manage themes for your apps (select apps only, not every app is supported).

## Why Lutma?

There are tools that can do the same things as Lutma, but separately. You need to install a package manager first to add apps and development tools. Then, if you want to apply a theme, you either have to install it manually or use a specialised theme manager, which requires additional effort.

## Project philosophy
**It is just that simple:**
Extend `Lutma` your way - no need to install separate tools when the same functionality can be provided through Lutma's modules.

## Installation and usage

Lutma is currently under active development. Installation and usage
instructions will be provided once the core functionality is ready
for public distribution.

## Development

### Requirements

- [Pixi](https://prefix.dev/tools/pixi) — manages the development environment, tool versions and tasks.

### Getting started

Clone the repository and install the required development tools:

```bash
pixi install --locked
```

### Development tasks

| Command | Description |
| --- | --- |
| `pixi task list` | List available tasks |
| `pixi run check` | Check the entire workspace |
| `pixi run build` | Build the entire workspace |
| `pixi run fmt` | Format Rust and TOML files |
| `pixi run lint` | Lint Rust and TOML files |
| `pixi run clean` | Clean build artifacts |

### Running tests

```bash
pixi run cargo test --workspace
```

### Running the CLI

```bash
pixi run cargo run -p lutma-cli -- <arguments>
```

To display the available commands and arguments:

```bash
pixi run cargo run -p lutma-cli -- --help
```

### Running the GUI

To launch Lutma's graphical interface:

```bash
pixi run cargo run -p lutma-gui
```