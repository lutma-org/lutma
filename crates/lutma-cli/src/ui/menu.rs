use inquire::{
    MultiSelect, Select,
    ui::{RenderConfig, Styled},
};
use std::fmt::{self, Display};

fn render_config() -> RenderConfig<'static> {
    // Change the symbols only, preserving the terminal palette and NO_COLOR.
    let mut config = RenderConfig {
        new_line_prefix: Some(Styled::new("  ")),
        prompt_prefix: Styled::new(" "),
        answered_prompt_prefix: Styled::new(" "),
        ..RenderConfig::default()
    };
    config.highlighted_option_prefix.content = "›";
    config.unselected_checkbox.content = "○";
    config.selected_checkbox.content = "●";
    config
}

pub fn select<'a, T: Display>(message: &'a str, options: Vec<T>) -> Select<'a, T> {
    Select::new(message, options)
        .with_render_config(render_config())
        .with_vim_mode(true)
        .with_help_message(" ↓↑/jk · Type to filter (use J/K) · Enter OK ")
}

pub fn multi_select<'a, T: Display>(message: &'a str, options: Vec<T>) -> MultiSelect<'a, T> {
    MultiSelect::new(message, options)
        .with_render_config(render_config())
        .with_vim_mode(true)
        .with_help_message(" ↓↑/jk · Space toggle · h/l none/all · HJKL to filter · Enter OK ")
}

/// Capitalize the display label without changing the registry value.
pub struct Label<'a>(pub &'a str);

impl Display for Label<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut chars = self.0.chars();
        if let Some(first) = chars.next() {
            write!(f, "{}{}", first.to_uppercase(), chars.as_str())?;
        }
        Ok(())
    }
}
