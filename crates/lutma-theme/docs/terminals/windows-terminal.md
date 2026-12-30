# Windows Terminal

Windows Terminal is the first implementation of the `ThemeManager` trait and is restricted to Windows through conditional compilation.

Its implementation is located in `lutma-theme/src/ports/terminals/windows_terminal.rs`.

## Theme addition

Themes are stored in a dedicated fragments folder to simplify theme management and keep `settings.json` as clean as possible.

The fragments folder is located at:

```text
%LOCALAPPDATA%/Microsoft/Windows Terminal/Fragments/Lutma/
```

Before adding a theme, its availability is checked against the embedded theme registry.

If the theme is available, `fetch_theme()` downloads the corresponding theme data and checks whether it is a JSON object. The theme data is then placed inside a fragment using the `<theme_name>-<theme_variant>.json` naming convention.

Otherwise, an error is returned indicating that the requested theme is not available for the specified application.

The CLI and GUI allow multiple theme installations to run concurrently, in batches of up to four themes, since each theme is stored in a separate fragment.

## Theme application

A theme must be added before it can be applied.

The `apply_theme()` method reads the installed fragment and retrieves the actual color scheme name. This avoids assuming that the registry identifier and the color scheme name used by Windows Terminal are identical.

The scheme name is then assigned to `profiles.defaults.colorScheme` within `settings.json`.

Before replacing the configuration, Lutma creates a backup and writes the updated configuration to a temporary file. The original configuration is replaced after the new content has been written and synchronised.

Applying an installed theme does not require an internet connection.

## Theme removal

Removing a theme deletes its corresponding fragment, leaving other installed themes intact.

If the theme being removed is currently selected in `profiles.defaults.colorScheme`, Lutma explicitly switches the color scheme to `Campbell` before removing the fragment.

This is a deliberate architectural decision to prevent Windows Terminal from referencing a color scheme that no longer exists. Rather than relying on Windows Terminal to determine a fallback color scheme, Lutma handles this behaviour itself.

When the theme is not selected in the profile defaults, `settings.json` is not modified.

Removing an installed theme does not require an internet connection.

## Configuration management

Windows Terminal configuration is currently resolved from:

```text
%LOCALAPPDATA%/Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json
```

The following private helper functions are used within the Windows Terminal implementation:

| Function | What does it do? |
| --- | --- |
| `resolve_settings_path()` | Resolve the path to the configuration file. |
| `resolve_fragment_path()` | Resolve the path to a theme fragment. |
| `resolve_scheme_name()` | Read and validate the color scheme name. |
| `resolve_profile_defaults()` | Access and validate the default profile settings. |
| `write_settings()` | Back up and replace the configuration file. |

The backup is stored as `settings.json.bak` and is replaced whenever Lutma performs another configuration modification.

Configuration replacement is handled using `NamedTempFile` instead of directly overwriting the original file.

Theme application and removal are performed sequentially within a CLI invocation, and the GUI runs one theme operation at a time, to avoid conflicting writes to the same configuration file.

## Current limitations

- Only the currently configured Windows Terminal settings location is supported.
- Configuration files are parsed as standard JSON.
- Theme application and fallback handling operate on `profiles.defaults.colorScheme`, without modifying individual profile overrides.
- Installation status is determined by the existence of the corresponding theme fragment.
- Theme removal and application operate on themes known to the embedded registry.