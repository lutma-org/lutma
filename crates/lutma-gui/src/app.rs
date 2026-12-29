use gpui::{
    App, Bounds, Div, QuitMode, Subscription, Task, TaskExt, Window, WindowBounds, WindowOptions,
    div, prelude::*, px, size,
};

use gpui_platform::application;

use crate::{
    components::sidebar::sidebar,
    theme::{Appearance, Palette, Theme, ThemeCollection},
    views::about::about,
    views::settings::settings,
    views::themes::{ThemeApp, ThemeList, load_theme_apps, load_themes, theme_manager},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Modules,
    Themes,
    Packages,
    Settings,
    About,
}

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::Modules => "Modules",
            Self::Themes => "Themes",
            Self::Packages => "Packages",
            Self::Settings => "Settings",
            Self::About => "About",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Modules => "Manage your Lutma modules.",
            Self::Themes => "Manage themes for external applications.",
            Self::Packages => "Manage your installed packages.",
            Self::Settings => "Manage your Lutma preferences.",
            Self::About => "Information about Lutma",
        }
    }
}

pub struct LutmaApp {
    pub page: Page,
    pub themes: ThemeCollection,
    pub follow_system: bool,
    pub manual_theme: String,
    pub dropdown_open: bool,
    pub theme_apps: Result<Vec<ThemeApp>, String>,
    pub selected_app: Option<String>,
    pub theme_list: ThemeList,
    theme_task: Option<Task<()>>,
    _appearance_subscription: Subscription,
}

impl LutmaApp {
    pub fn new(themes: ThemeCollection, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let appearance = Appearance::from_window(window);

        let manual_theme = themes
            .by_appearance(appearance)
            .unwrap_or(&themes.themes[0])
            .name
            .clone();

        let subscription = cx.observe_window_appearance(window, |this, _, cx| {
            if this.follow_system {
                cx.notify();
            }
        });

        Self {
            page: Page::Modules,
            themes,
            follow_system: true,
            manual_theme,
            dropdown_open: false,
            theme_apps: load_theme_apps(),
            selected_app: None,
            theme_list: ThemeList::Idle,
            theme_task: None,
            _appearance_subscription: subscription,
        }
    }

    pub fn active_theme(&self, window: &Window) -> &Theme {
        let theme = if self.follow_system {
            self.themes.by_appearance(Appearance::from_window(window))
        } else {
            self.themes.find(&self.manual_theme)
        };

        theme.unwrap_or(&self.themes.themes[0])
    }

    pub fn toggle_system_theme(&mut self, window: &Window) {
        if self.follow_system {
            self.manual_theme = self.active_theme(window).name.clone();
        }

        self.follow_system = !self.follow_system;
        self.dropdown_open = false;
    }

    pub fn select_app(&mut self, port: String, cx: &mut Context<Self>) {
        if self.selected_app.as_deref() == Some(port.as_str()) {
            self.selected_app = None;
            self.theme_list = ThemeList::Idle;
            self.theme_task = None;
            return;
        }

        self.selected_app = Some(port.clone());
        self.theme_list = ThemeList::Loading;

        let load = cx.background_spawn(async move { load_themes(&port) });

        // Replacing the task cancels the previous load, so stale results are never shown.
        self.theme_task = Some(cx.spawn(async move |this, cx| {
            let list = load.await;

            this.update(cx, |this, cx| {
                this.theme_list = list;
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn navigate(&mut self, page: Page) {
        self.page = page;
        self.dropdown_open = false;
    }
}

impl Render for LutmaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.active_theme(window);
        let palette = theme.palette;

        let content = match self.page {
            Page::Themes => theme_manager(self, palette, cx),
            Page::Settings => settings(self, theme, cx),
            Page::About => about(palette),
            page => placeholder(page, palette),
        };

        div()
            .size_full()
            .p(px(8.0))
            .bg(palette.background.default.rgb())
            .text_color(palette.foreground.default.rgb())
            .child(
                div()
                    .size_full()
                    .flex()
                    .flex_row()
                    .gap(px(8.0))
                    .p(px(8.0))
                    .rounded(px(16.0))
                    .bg(palette.frame.rgb())
                    .child(
                        div()
                            .w(px(220.0))
                            .h_full()
                            .flex_shrink_0()
                            .rounded(px(10.0))
                            .overflow_hidden()
                            .bg(palette.surface.default.rgb())
                            .child(sidebar(self.page, palette, cx)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .rounded(px(10.0))
                            .overflow_hidden()
                            .bg(palette.surface.default.rgb())
                            .child(content),
                    ),
            )
    }
}

fn placeholder(page: Page, palette: Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p_8()
        .gap_2()
        .child(div().text_3xl().child(page.label()))
        .child(
            div()
                .text_color(palette.foreground.muted.rgb())
                .child(page.description()),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .child(div().text_2xl().child("Under development"))
                .child(
                    div()
                        .text_color(palette.foreground.muted.rgb())
                        .child("This page is not implemented yet."),
                ),
        )
}

pub fn run() {
    let themes = ThemeCollection::load_all().expect("Failed to load themes");

    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(800.0)), cx);

            cx.open_window(
                WindowOptions {
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Lutma".into()),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| LutmaApp::new(themes, window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
