use gpui::{Div, SharedString, div, prelude::*, px};
use lutma_theme::ThemeRegistry;

use crate::{
    app::{LutmaApp, Page},
    components::status::{StatusKind, status},
    theme::Palette,
};

/// Application that has themes available on this platform.
pub struct ThemeApp {
    pub port: String,
    pub name: String,
}

/// Lists each supported application once, in registry order.
pub fn load_theme_apps() -> Result<Vec<ThemeApp>, String> {
    let registry = ThemeRegistry::load().map_err(|error| error.to_string())?;
    let mut apps: Vec<ThemeApp> = Vec::new();

    for theme in registry.supported_themes() {
        if !apps.iter().any(|app| app.port == theme.app_port()) {
            apps.push(ThemeApp {
                port: theme.app_port().to_owned(),
                name: theme.app_name().to_owned(),
            });
        }
    }

    Ok(apps)
}

pub fn theme_manager(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    let content = match &app.theme_apps {
        Err(error) => status(
            StatusKind::Error,
            format!("Failed to load themes: {error}"),
            palette,
        ),
        Ok(apps) if apps.is_empty() => status(
            StatusKind::Info,
            "No supported applications on this platform.",
            palette,
        ),
        Ok(apps) => app_list(apps, app.selected_app.as_deref(), palette, cx),
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .p_8()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_3xl().child(Page::Themes.label()))
                .child(
                    div()
                        .text_color(palette.foreground.muted.rgb())
                        .child(Page::Themes.description()),
                ),
        )
        .child(div().h(px(1.0)).w_full().bg(palette.border.rgb()))
        .child(div().text_2xl().child("Applications"))
        .child(content)
}

fn app_list(
    apps: &[ThemeApp],
    selected: Option<&str>,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> Div {
    let mut list = div().flex().flex_col().gap_1();

    for app in apps {
        let active = selected == Some(app.port.as_str());
        let port = app.port.clone();

        let (background, foreground, hover) = if active {
            (
                palette.primary.default,
                palette.on_primary,
                palette.primary.default,
            )
        } else {
            (
                palette.surface.muted,
                palette.foreground.default,
                palette.primary.muted,
            )
        };

        list = list.child(
            div()
                .id(SharedString::from(format!("theme-app-{}", app.port)))
                .w_full()
                .px_4()
                .py_2()
                .rounded(px(6.0))
                .bg(background.rgb())
                .text_color(foreground.rgb())
                .cursor_pointer()
                .hover(move |style| style.bg(hover.rgb()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_app(port.clone());
                    cx.notify();
                }))
                .child(app.name.clone()),
        );
    }

    list
}
