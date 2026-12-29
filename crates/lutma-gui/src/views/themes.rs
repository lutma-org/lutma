use std::path::PathBuf;

use gpui::{Div, SharedString, div, prelude::*, px};
use lutma_theme::{Theme, ThemeRegistry};

use crate::{
    app::{LutmaApp, Page},
    components::status::{StatusKind, status},
    theme::Palette,
    views::install_panel::{button, install_panel},
};

/// Application that has themes available on this platform.
pub struct ThemeApp {
    pub port: String,
    pub name: String,
}

/// Themes of the selected application.
pub enum ThemeList {
    Idle,
    Loading,
    Loaded(Vec<(Theme, bool)>),
    Failed(String),
}

/// The latest theme operation; only one runs at a time.
pub enum Operation {
    Idle,
    Installing {
        port: String,
        ids: Vec<String>,
        done: usize,
    },
    Finished {
        installed: usize,
        failures: Vec<String>,
    },
    Failed(String),
}

impl Operation {
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Installing { .. })
    }

    /// Counts one more finished theme of a running installation.
    pub fn advance(&mut self) {
        if let Self::Installing { done, .. } = self {
            *done += 1;
        }
    }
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

/// Loads themes and their installation status. Reads the filesystem.
pub fn load_themes(port: &str) -> ThemeList {
    match lutma_theme::list_themes(Some(port), false) {
        Ok(themes) => ThemeList::Loaded(themes),
        Err(error) => ThemeList::Failed(error.to_string()),
    }
}

/// Downloads and installs one theme. Blocks on network and filesystem.
pub fn add_theme(port: &str, id: &str) -> Result<(), String> {
    let registry = ThemeRegistry::load().map_err(|error| error.to_string())?;
    let theme = find_theme(&registry, port, id)?;
    let backend = lutma_theme::resolve_backend(port).map_err(|error| error.to_string())?;

    backend
        .add_theme(std::slice::from_ref(theme))
        .map_err(|error| error.to_string())
}

pub fn theme_path(port: &str, id: &str) -> Result<PathBuf, String> {
    let registry = ThemeRegistry::load().map_err(|error| error.to_string())?;
    let theme = find_theme(&registry, port, id)?;
    let backend = lutma_theme::resolve_backend(port).map_err(|error| error.to_string())?;

    backend.theme_path(theme).map_err(|error| error.to_string())
}

fn find_theme<'a>(registry: &'a ThemeRegistry, port: &str, id: &str) -> Result<&'a Theme, String> {
    registry
        .find(port, id)
        .ok_or_else(|| format!("Unknown theme: {id}"))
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
        .child(div().text_2xl().child("Available themes"))
        .child(
            div()
                .id("theme-list")
                .flex_1()
                .min_h(px(0.0))
                .overflow_y_scroll()
                .child(theme_section(app, palette, cx)),
        )
        .children(install_panel(app, palette, cx))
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
                    this.select_app(port.clone(), cx);
                    cx.notify();
                }))
                .child(app.name.clone()),
        );
    }

    list
}

fn theme_section(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    match &app.theme_list {
        ThemeList::Idle => status(
            StatusKind::Info,
            "Select an application to see its themes.",
            palette,
        ),
        ThemeList::Loading => status(StatusKind::Info, "Loading themes...", palette),
        ThemeList::Failed(error) => status(
            StatusKind::Error,
            format!("Failed to load themes: {error}"),
            palette,
        ),
        ThemeList::Loaded(themes) if themes.is_empty() => status(
            StatusKind::Info,
            "No themes available for this application.",
            palette,
        ),
        ThemeList::Loaded(themes) => theme_grid(themes, app, palette, cx),
    }
}

/// Cards grouped by theme name; the backend returns variants of a theme together.
fn theme_grid(
    themes: &[(Theme, bool)],
    app: &LutmaApp,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> Div {
    let mut list = div().flex().flex_col().gap_4();

    for group in themes.chunk_by(|a, b| a.0.name() == b.0.name()) {
        let mut cards = div().flex().flex_wrap().gap_2();

        for (theme, installed) in group {
            cards = cards.child(theme_card(theme, *installed, app, palette, cx));
        }

        list = list.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_xl().child(group[0].0.name().to_owned()))
                .child(cards),
        );
    }

    list
}

fn theme_card(
    theme: &Theme,
    installed: bool,
    app: &LutmaApp,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> Div {
    let (label, color) = if installed {
        ("Installed", palette.success.default)
    } else {
        ("Not installed", palette.error.default)
    };

    let card = div()
        .w(px(200.0))
        .flex()
        .flex_col()
        .gap_1()
        .p_4()
        .rounded(px(8.0))
        .bg(palette.surface.muted.rgb())
        .child(theme.variant().to_owned())
        .child(div().text_color(color.rgb()).child(label));

    let id = theme.id();

    if installed {
        let button_id = SharedString::from(format!("show-{id}"));

        return card.child(
            button(button_id, "Show in folder", false, palette).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.show_theme(&id, cx);
                    cx.notify();
                },
            )),
        );
    }

    if let Operation::Installing { port, ids, .. } = &app.operation {
        let installing = port == theme.app_port() && ids.contains(&id);
        let label = if installing {
            "Installing..."
        } else {
            "Select"
        };

        return card.child(div().px_3().py_1().opacity(0.5).child(label));
    }

    let selected = app.selected_themes.contains(&id);
    let label = if selected { "Selected" } else { "Select" };
    let button_id = SharedString::from(format!("select-{id}"));

    card.child(
        button(button_id, label, selected, palette).on_click(cx.listener(move |this, _, _, cx| {
            this.toggle_theme(id.clone());
            cx.notify();
        })),
    )
}
