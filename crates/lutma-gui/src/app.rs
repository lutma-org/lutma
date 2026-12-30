use std::collections::BTreeSet;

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
    views::themes::{
        Change, Operation, ThemeApp, ThemeList, add_theme, load_theme_apps, load_themes,
        theme_manager, theme_path,
    },
};

// Same limit as `lutma theme add`.
const MAX_PARALLEL_INSTALLS: usize = 4;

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
    pub operation: Operation,
    pub selected_themes: BTreeSet<String>,
    pub confirming: bool,
    pub pending_removal: Option<String>,
    operation_task: Option<Task<()>>,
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
            operation: Operation::Idle,
            selected_themes: BTreeSet::new(),
            confirming: false,
            pending_removal: None,
            operation_task: None,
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
        // A finished result belongs to the previous selection; a running one stays visible.
        if !self.operation.is_running() {
            self.operation = Operation::Idle;
        }

        self.selected_themes.clear();
        self.confirming = false;
        self.pending_removal = None;

        if self.selected_app.as_deref() == Some(port.as_str()) {
            self.selected_app = None;
            self.theme_list = ThemeList::Idle;
            self.theme_task = None;
            return;
        }

        self.selected_app = Some(port.clone());
        self.theme_list = ThemeList::Loading;
        self.reload_themes(port, cx);
    }

    fn reload_themes(&mut self, port: String, cx: &mut Context<Self>) {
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

    pub fn toggle_theme(&mut self, id: String) {
        if self.operation.is_running() {
            return;
        }

        if !self.selected_themes.remove(&id) {
            self.selected_themes.insert(id);
        }

        self.operation = Operation::Idle;
        self.confirming = false;
        self.pending_removal = None;
    }

    pub fn request_removal(&mut self, id: String) {
        if self.operation.is_running() {
            return;
        }

        self.operation = Operation::Idle;
        self.confirming = false;
        self.pending_removal = Some(id);
    }

    pub fn install_selected(&mut self, cx: &mut Context<Self>) {
        if self.operation.is_running() || self.selected_themes.is_empty() {
            return;
        }

        let Some(port) = self.selected_app.clone() else {
            return;
        };

        let ids: Vec<String> = std::mem::take(&mut self.selected_themes)
            .into_iter()
            .collect();

        self.confirming = false;
        self.operation = Operation::Installing {
            port: port.clone(),
            ids: ids.clone(),
            done: 0,
        };

        self.operation_task = Some(cx.spawn(async move |this, cx| {
            let mut failures = Vec::new();

            for batch in ids.chunks(MAX_PARALLEL_INSTALLS) {
                let workers: Vec<_> = batch
                    .iter()
                    .map(|id| {
                        let (port, id) = (port.clone(), id.clone());

                        cx.background_spawn(async move {
                            add_theme(&port, &id).map_err(|error| format!("{id}: {error}"))
                        })
                    })
                    .collect();

                for worker in workers {
                    if let Err(error) = worker.await {
                        failures.push(error);
                    }

                    this.update(cx, |this, cx| {
                        this.operation.advance();
                        cx.notify();
                    })
                    .ok();
                }
            }

            this.update(cx, |this, cx| {
                this.operation = Operation::Finished {
                    installed: ids.len() - failures.len(),
                    failures,
                };

                // Refresh after failures too: the backend may have changed something.
                if this.selected_app.as_deref() == Some(port.as_str()) {
                    this.reload_themes(port, cx);
                }

                cx.notify();
            })
            .ok();
        }));
    }

    /// Applies or removes one installed theme in the background.
    pub fn change_theme(&mut self, change: Change, id: String, cx: &mut Context<Self>) {
        if self.operation.is_running() {
            return;
        }

        let Some(port) = self.selected_app.clone() else {
            return;
        };

        self.confirming = false;
        self.pending_removal = None;
        self.operation = Operation::Changing(change, id.clone());

        let (worker_port, worker_id) = (port.clone(), id.clone());
        let work = cx.background_spawn(async move { change.run(&worker_port, &worker_id) });

        self.operation_task = Some(cx.spawn(async move |this, cx| {
            let result = work.await;

            this.update(cx, |this, cx| {
                this.operation = match result {
                    Ok(()) => Operation::Changed(change, id),
                    Err(error) => {
                        Operation::Failed(format!("Failed to {} {id}: {error}", change.verb()))
                    }
                };

                // The backend or another tool may have changed what is installed.
                if this.selected_app.as_deref() == Some(port.as_str()) {
                    this.reload_themes(port, cx);
                }

                cx.notify();
            })
            .ok();
        }));
    }

    pub fn show_theme(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(port) = self.selected_app.clone() else {
            return;
        };

        match theme_path(&port, id) {
            Ok(path) => cx.reveal_path(&path),
            Err(error) => {
                // A running installation must keep its status, or it could be started twice.
                if !self.operation.is_running() {
                    self.operation = Operation::Failed(format!("Cannot show {id}: {error}"));
                }

                self.reload_themes(port, cx);
            }
        }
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
