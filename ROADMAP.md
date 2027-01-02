# Roadmap

Where Lutma stands and where it is heading. This is a direction, not a promise: there are no dates, and plans may change.

For implementation details see [ARCHITECTURE.md](ARCHITECTURE.md); to help out see [CONTRIBUTING.md](CONTRIBUTING.md).

## Status legend

| Status | Meaning |
| --- | --- |
| **Ready** | Usable today from a source build, within the noted limitations |
| **Prototype** | Experimental code, not meant for use |
| **Planned** | Intended for a coming milestone |
| **Deferred** | Intentionally postponed |

## What you can use today

There is no packaged release yet. See [README.md](README.md) to build from source.

| Feature | Windows | Linux |
| --- | --- | --- |
| Windows Terminal themes (CLI and GUI): add, apply, remove, list | **Ready** | Not applicable |
| Other applications | Planned | Planned |
| Package and tool management | **Prototype** | **Prototype** |

> [!WARNING]
> Lutma currently keeps a single `settings.json.bak`, which is overwritten on every change. Copy your Windows Terminal `settings.json` somewhere safe before using it.

Current limitations:

- Only the Microsoft Store installation of Windows Terminal is supported.
- A `settings.json` that contains comments or trailing commas cannot be read.
- The GUI does not install or remove modules.

## Next: `0.1.0-alpha.1` (Windows only)

- [x] CI on Linux and Windows
- [x] GUI no longer depends on the source folder for its theme
- [x] No console window behind the GUI in release builds
- [ ] Timestamped backups that are never overwritten
- [ ] Better handling of comments in `settings.json`, or a documented limitation
- [ ] Downloadable `lutma` and `lutma-gui` with SHA-256 checksums
- [ ] Installation and usage instructions

## After `0.1.0-alpha.1`

All items are **Planned**, in order of priority.

1. **Shared foundation:** consistent status and error messages in the CLI and GUI.
2. **Lutma directory:** `~/.lutma` for data and backups, and a configuration file.
3. **Theme commands:** `--variants` and `lutma theme rollback`.
4. **Editor themes:** RSCode and VSCode.
5. **Tool management:** `lutma tool add` and `remove` for small command-line tools, with verified downloads.
6. **Download cache:** reinstall and roll back tools without downloading them again.

## Later

| Item | Status |
| --- | --- |
| Windows installer script | Planned |
| Themes for Zed and Helix | Planned |
| Community modules | Planned |
| Managing graphical applications (`lutma app`) | **Deferred** |
| Linux and macOS install script | **Deferred** until there is a non-Windows port |
| Plugins in any language, communicating with Lutma over JSON | Idea, not committed |

Neovim themes are **not planned**, because Neovim has its own plugin managers.
