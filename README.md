<h1 align="center">Lutma - environment manager of the future</h1>

<p align="center">
  <img src="assets/gui-showcase.png" alt="Lutma GUI" width="900">
  <br>
  <em>Current graphical interface powered by GPUI.</em>
</p>

> [!NOTE]
> Lutma's GUI is under active development and is not yet feature-complete.
> Themes currently have one functional port (Windows Terminal). Other ports are planned.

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

## Theme management

The theme module currently supports theme installation, application,
removal and listing for selected applications, from both the CLI and the GUI.

### Supported applications

| Application | Identifier | Platform |
| --- | --- | --- |
| Windows Terminal | `wt` | Windows |

Additional applications and themes will be introduced as the module evolves.

For information about listing available themes, run:

```bash
pixi run run-cli theme list --help
```

## Development

### Requirements

- [Pixi](https://prefix.dev/tools/pixi) - manages the development environment, tool versions and tasks.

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
| `pixi run build-release` | Build the workspace in release mode |
| `pixi run run-gui` | Run the GUI |
| `pixi run run-cli <arguments>` | Run the CLI |
| `pixi run fmt` | Format Rust and TOML files |
| `pixi run fmt-check` | Check formatting without modifying files |
| `pixi run lint` | Lint Rust and TOML files |
| `pixi run lint-strict` | Treat lint warnings as errors |
| `pixi run test` | Run workspace tests |
| `pixi run doc` | Generate workspace documentation |
| `pixi run deps-tree` | Display the dependency tree |
| `pixi run deps-duplicates` | Identify duplicate dependencies |
| `pixi run ci` | Run format, strict lint and test checks |
| `pixi run clean` | Clean build artifacts |

### Running tests

```bash
pixi run test
```

### Running the CLI

```bash
pixi run run-cli <arguments>
```

To display the available commands and arguments:

```bash
pixi run run-cli --help
```

### Running the GUI

To launch Lutma's graphical interface:

```bash
pixi run run-gui
```

### Release builds

Build the entire workspace using Cargo's release profile:

```bash
pixi run build-release
```

## License

Lutma is licensed under [GPL-3.0-or-later](LICENSE).