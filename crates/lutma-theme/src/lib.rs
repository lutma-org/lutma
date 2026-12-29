use std::collections::HashSet;
use std::error::Error;
use std::path::PathBuf;

mod manifest;
mod registry;
mod theme;

pub mod ports;

pub use registry::ThemeRegistry;
pub use theme::Theme;

#[cfg(target_os = "windows")]
pub use ports::terminals::windows_terminal;

pub type ThemeResult<T> = Result<T, Box<dyn Error>>;

pub trait ThemeManager {
    fn add_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn apply_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn remove_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn fetch_theme(&self, theme: &Theme) -> ThemeResult<serde_json::Value>;
    fn list_themes(&self, installed_only: bool) -> ThemeResult<Vec<(Theme, bool)>>;

    /// Location of an installed theme; fails if the theme is not installed.
    fn theme_path(&self, theme: &Theme) -> ThemeResult<PathBuf>;
}

/// List each registered application's themes once, in registry order.
pub fn list_themes(app: Option<&str>, installed_only: bool) -> ThemeResult<Vec<(Theme, bool)>> {
    if let Some(app) = app {
        return resolve_backend(app)?.list_themes(installed_only);
    }

    let registry = ThemeRegistry::load()?;
    let mut seen = HashSet::new();
    let mut themes = Vec::new();

    for theme in registry.supported_themes() {
        let port = theme.app_port();

        if seen.insert(port) {
            themes.extend(resolve_backend(port)?.list_themes(installed_only)?);
        }
    }

    Ok(themes)
}

/// Returns the backend for an application, shared across installation threads.
pub fn resolve_backend(app: &str) -> ThemeResult<&'static (dyn ThemeManager + Sync)> {
    match app {
        #[cfg(target_os = "windows")]
        "wt" => Ok(&windows_terminal::WindowsTerminal),

        #[cfg(target_os = "windows")]
        _ => Err(format!("Unsupported application: {app}").into()),

        #[cfg(not(target_os = "windows"))]
        _ => Err("No supported theme applications on this platform".into()),
    }
}
