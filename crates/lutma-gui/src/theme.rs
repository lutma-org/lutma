use gpui::{Rgba, Window, WindowAppearance, rgb};
use serde::Deserialize;
use std::error::Error;

const BUILTIN_THEMES: &[&str] = &[include_str!("../assets/themes/lutma.json")];

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn from_window(window: &Window) -> Self {
        match window.appearance() {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
            _ => Self::Light,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "String")]
pub struct Color(u32);

impl TryFrom<String> for Color {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let hex = value
            .strip_prefix('#')
            .ok_or_else(|| format!("Invalid color: {value}"))?;

        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("Invalid color: {value}"));
        }

        u32::from_str_radix(hex, 16)
            .map(Self)
            .map_err(|error| error.to_string())
    }
}

impl Color {
    pub fn rgb(self) -> Rgba {
        rgb(self.0)
    }
}

#[derive(Clone, Copy, Deserialize)]
pub struct Background {
    pub default: Color,
    pub muted: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub struct ColorGroup {
    pub default: Color,
    pub muted: Color,
    pub bright: Color,
}

#[derive(Clone, Copy, Deserialize)]
pub struct Palette {
    pub background: Background,
    pub foreground: ColorGroup,
    pub surface: ColorGroup,
    pub primary: ColorGroup,
    pub accent: ColorGroup,
    pub warn: ColorGroup,
    pub error: ColorGroup,
    pub info: ColorGroup,
    pub success: ColorGroup,
    pub neutral: ColorGroup,
    pub pending: ColorGroup,
    pub progress: ColorGroup,
    pub frame: Color,
    pub on_primary: Color,
    pub border: Color,
}

#[derive(Deserialize)]
pub struct Theme {
    pub name: String,
    pub variant: Appearance,

    #[serde(flatten)]
    pub palette: Palette,
}

#[derive(Deserialize)]
pub struct ThemeCollection {
    pub themes: Vec<Theme>,
}

impl ThemeCollection {
    pub fn load_all() -> Result<Self, Box<dyn Error>> {
        let mut themes = Vec::new();

        for &content in BUILTIN_THEMES {
            let collection: Self = serde_json::from_str(content)?;
            themes.extend(collection.themes);
        }

        if themes.is_empty() {
            return Err("No themes available".into());
        }

        Ok(Self { themes })
    }

    pub fn find(&self, name: &str) -> Option<&Theme> {
        self.themes.iter().find(|theme| theme.name == name)
    }

    pub fn by_appearance(&self, appearance: Appearance) -> Option<&Theme> {
        self.themes.iter().find(|theme| theme.variant == appearance)
    }
}
