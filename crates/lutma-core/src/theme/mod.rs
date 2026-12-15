use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::error::Error;
const REGISTRY: &str = include_str!("ports.toml");

// Restrict Windows Terminal support to Windows.
#[cfg(target_os = "windows")]
pub mod windows_terminal;
#[derive(Serialize, Deserialize)]
pub struct Theme {
    theme_name: String,
    theme_variant: String,
    app_port: String,
    app_name: String,
    app_type: String,
    port_url: String,
}

#[derive(Deserialize)]
pub struct ThemeRegistry {
    themes: Vec<Theme>,
}
impl ThemeRegistry {
    pub fn load() -> ThemeResult<Self> {
        Ok(toml::from_str(REGISTRY)?)
    }

    pub fn supported_themes(&self) -> impl Iterator<Item = &Theme> {
        self.themes
            .iter()
            .filter(|theme| resolve_backend(theme.app_port()).is_ok())
    }

    pub fn find(&self, app: &str, selector: &str) -> Option<&Theme> {
        let selector = selector.replace(':', "-");

        self.themes
            .iter()
            .find(|theme| theme.app_port == app && theme.id() == selector)
    }
}
impl Theme {
    pub fn new(
        theme_name: String,
        theme_variant: String,
        app_port: String,
        app_name: String,
        app_type: String,
        port_url: String,
    ) -> Self {
        Self {
            theme_name,
            theme_variant,
            app_port,
            app_name,
            app_type,
            port_url,
        }
    }
    pub fn id(&self) -> String {
        format!("{}-{}", self.theme_name, self.theme_variant)
    }

    pub fn name(&self) -> &str {
        &self.theme_name
    }

    pub fn variant(&self) -> &str {
        &self.theme_variant
    }

    /// Returns the theme name and variant as a display name.
    pub fn display_name(&self) -> String {
        format!("{} {}", self.theme_name, self.theme_variant)
    }

    pub fn app_name(&self) -> &str {
        &self.app_name
    }

    pub fn app_port(&self) -> &str {
        &self.app_port
    }
}

pub type ThemeResult<T> = Result<T, Box<dyn Error>>;

pub trait ThemeManager {
    fn add_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn apply_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn remove_theme(&self, themes: &[Theme]) -> ThemeResult<()>;
    fn fetch_theme(&self, theme: &Theme) -> ThemeResult<serde_json::Value>;
    fn list_themes(&self, installed_only: bool) -> ThemeResult<Vec<(Theme, bool)>>;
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
