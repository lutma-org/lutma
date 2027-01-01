use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Theme {
    theme_name: String,
    theme_title: String,
    theme_variant: String,
    app_port: String,
    app_name: String,
    app_type: String,
    port_url: String,
}

impl Theme {
    pub fn new(
        theme_name: String,
        theme_title: String,
        theme_variant: String,
        app_port: String,
        app_name: String,
        app_type: String,
        port_url: String,
    ) -> Self {
        Self {
            theme_name,
            theme_title,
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

    /// Human-readable name from the theme manifest.
    pub fn title(&self) -> &str {
        &self.theme_title
    }

    pub fn variant(&self) -> &str {
        &self.theme_variant
    }

    pub fn display_name(&self) -> String {
        format!("{} {}", self.theme_title, self.theme_variant)
    }

    pub fn app_name(&self) -> &str {
        &self.app_name
    }

    pub fn app_port(&self) -> &str {
        &self.app_port
    }

    #[cfg(any(target_os = "windows", test))]
    pub(crate) fn port_url(&self) -> &str {
        &self.port_url
    }
}
