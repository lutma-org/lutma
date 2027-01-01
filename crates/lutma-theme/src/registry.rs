use crate::manifest::{ApplicationManifest, ThemeManifest};
use crate::{Theme, ThemeResult, resolve_backend};
use jsonc_parser::parse_to_serde_value;

/// Application manifests, each paired with its theme manifests.
const MANIFESTS: &[(&str, &[&str])] = &[(
    include_str!("port-fragments/wt/application.jsonc"),
    &[
        include_str!("port-fragments/wt/themes/catppuccin.jsonc"),
        include_str!("port-fragments/wt/themes/yorumi.jsonc"),
    ],
)];

pub struct ThemeRegistry {
    themes: Vec<Theme>,
}

impl ThemeRegistry {
    pub fn load() -> ThemeResult<Self> {
        let mut themes = Vec::new();

        for &(app_text, theme_texts) in MANIFESTS {
            let app: ApplicationManifest = parse_to_serde_value(app_text, &Default::default())?;

            if app.schema_version != 1 {
                return Err(format!("Unsupported manifest version: {}", app.id).into());
            }

            for &theme_text in theme_texts {
                let theme: ThemeManifest = parse_to_serde_value(theme_text, &Default::default())?;

                if theme.schema_version != 1 || theme.source.source_type != "github" {
                    return Err(format!("Unsupported theme manifest: {}", theme.id).into());
                }

                for (variant, path) in &theme.variants {
                    let url = format!(
                        "https://raw.githubusercontent.com/{}/{}/{}",
                        theme.source.repository, theme.source.git_ref, path
                    );

                    themes.push(Theme::new(
                        theme.id.clone(),
                        theme.name.clone(),
                        variant.clone(),
                        app.id.clone(),
                        app.name.clone(),
                        app.category.clone(),
                        url,
                    ));
                }
            }
        }

        Ok(Self { themes })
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

    #[cfg(target_os = "windows")]
    pub(crate) fn into_themes(self) -> Vec<Theme> {
        self.themes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_all_manifests() {
        let registry = ThemeRegistry::load().expect("failed to load registry");

        assert_eq!(registry.themes.len(), 11);

        let mocha = registry
            .find("wt", "catppuccin:mocha")
            .expect("catppuccin mocha is missing");
        // Catppuccin Mocha should keep its legacy ID and resolve to the upstream URL.
        assert_eq!(mocha.id(), "catppuccin-mocha");
        assert_eq!(
            mocha.port_url(),
            "https://raw.githubusercontent.com/catppuccin/windows-terminal/main/mocha.json"
        );
    }
}
