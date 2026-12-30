# Project structure

```text
crates/
├── lutma-cli/
│   └── src/
│       ├── commands/
│       │   └── theme/
│       └── ui/
├── lutma-core/
│   └── src/
├── lutma-gui/
│   ├── assets/
│   │   └── themes/
│   └── src/
│       ├── components/
│       └── views/
├── lutma-pm/
│   └── src/
└── lutma-theme/
    ├── docs/
    │   └── terminals/
    └── src/
        ├── manifest/
        ├── port-fragments/
        │   └── wt/
        │       └── themes/
        └── ports/
            └── terminals/
```

## Workspace architecture

All crates are placed within the `crates/` directory, where each crate has its own responsibilities.

- `lutma-core` is reserved for shared infrastructure.
- `lutma-theme` manages external application themes. It contains the theme model, embedded registry, backend resolver and application ports.
- `lutma-cli` parses commands, handles interactive selection and calls `lutma-theme`.
- `lutma-gui` is a native GPUI application with its own styling and colour palettes.
- `lutma-pm` is a prototype that uses fixed archive URL to download and extract RSCode.

The CLI commands and terminal UI components are separated. Progress bars, status messages and execution time reporting are handled within `lutma-cli/src/ui/`, keeping terminal-specific presentation outside the core application logic.

## Currently implemented

### Theme management

Windows Terminal is the first supported application, with the following functionality:

- Theme addition - install one or more themes of your choice.
- Theme application - apply an already installed theme.
- Theme removal - remove one or more installed themes.
- Theme listing - display available themes or filter installed ones.

Each supported application implements the shared `ThemeManager` trait, making it easier to introduce support for additional applications in the future.

### Graphical interface

A minimal native GUI with Lutma branding, reusable components, a sidebar and a basic settings view.

Theming is available as its first working module.
Removal, application, listing and installing work the same as CLI by using `lutma-theme` crate and its core logic.

## Project scope

| Planned | Not planned |
| --- | --- |
| Support for additional applications | Support for every existing application |
| Support for community modules | Complex modules that do not fit within the scope of the project |
| Independently installable and removable modules | Duplicating application logic across the CLI and GUI |
| Package management | |
| GUI integration with package management | |

## Architectural decisions

### Theme management

#### General principles

Theme management differs across applications, as each application has its own configuration format, directory structure and way of handling themes. Lutma does not enforce a single implementation for all supported applications.

Instead, the theme module defines a shared `ThemeManager` trait.

| Method | What does it do? |
| --- | --- |
| `add_theme()` | Install one or more themes. |
| `apply_theme()` | Apply an installed theme. |
| `remove_theme()` | Remove one or more installed themes. |
| `fetch_theme()` | Retrieve theme data from its registered source. |
| `list_themes()` | Retrieve available themes and their installation status. |
| `theme_path()` | Return the location of an installed theme. |

This approach allows each application to have its own theme management logic while maintaining a consistent interface across Lutma.

The CLI and GUI pass the application identifier to `lutma_theme::resolve_backend`. The resolver selects a backend available on the current platform and returns a shared reference to it. Concurrent installations can share this reference because the backend implements `Sync`.

#### Theme registry

Theme metadata is stored in the `port-fragments` folder. It contains manifests with metadata and source locations, not the theme data itself.

The `ThemeRegistry` structure is responsible for loading the registry and finding themes based on their target application, name and variant.

Each registry entry contains the following information:

| Field | Description |
| --- | --- |
| `theme_name` | Name of the theme. |
| `theme_variant` | Variant of the theme. |
| `app_port` | Identifier of the target application. |
| `app_name` | Display name of the target application. |
| `app_type` | Category of the target application. |
| `port_url` | URL pointing to the corresponding theme port. |

Adding a new theme requires a manifest under `port-fragments/<app>/themes/` and registering it in `registry.rs`. A new variant only needs an entry in the existing manifest.

A separate Rust implementation is not required for every individual theme.

#### Theme listing

Theme listing follows a common principle across supported applications. Available themes are retrieved from the registry and filtered according to the selected application.

However, the way Lutma determines whether a theme is installed depends on the application-specific implementation.

The `list_themes()` method returns registered themes together with their installation status. The `installed_only` parameter allows the results to be restricted to installed themes.

With the current embedded registry, listing themes does not require an internet connection.

#### Adding support for new applications

To introduce official support for a new application:

1. Create an application-specific `<app>.rs` file within the appropriate category under `lutma-theme/src/ports/`.
2. Implement the methods defined by the `ThemeManager` trait.
3. Register the module and map its application identifier in `resolve_backend`.
4. Apply platform-specific compilation restrictions to the module and resolver where necessary.
5. Add the application and theme manifests under `port-fragments/` and register them in `registry.rs`.

Application-specific logic should remain within the corresponding backend rather than being duplicated across the CLI and GUI.

#### Official application support

Officially supported applications have their implementations maintained within `lutma-theme`. Their application-specific architectural decisions are documented separately:

- [Windows Terminal](crates/lutma-theme/docs/terminals/windows-terminal.md)

#### Community support

Support for community modules is planned for a later stage of development.

Community-provided themes for existing applications and community-provided implementations for new applications are separate concepts.

The architecture for distributing, installing and loading community modules has not yet been defined.