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

- [mise](https://mise.jdx.dev/) — manages the required development tools.

### Getting started

Clone the repository and install the required tools:

```bash
mise install
```

### Development tasks

| Command | Description |
| --- | --- |
| `just` | List available recipes |
| `just check` | Check the entire workspace |
| `just build` | Build the entire workspace |
| `just fmt` | Format Rust and TOML files |
| `just lint` | Lint Rust and TOML files |
| `just clean` | Clean build artifacts |

### Running the CLI

```bash
cargo run -p lutma-cli -- <arguments>
```

To display the available commands and arguments:

```bash
cargo run -p lutma-cli -- --help
```

### Running the GUI

To launch Lutma's graphical interface:

​```bash
cargo run -p lutma-gui
​```