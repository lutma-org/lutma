use crate::{Theme, ThemeResult, resolve_backend};
use serde::Deserialize;

const REGISTRY: &str = include_str!("ports.toml");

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
            .find(|theme| theme.app_port() == app && theme.id() == selector)
    }

    pub(crate) fn into_themes(self) -> Vec<Theme> {
        self.themes
    }
}
