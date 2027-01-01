use gpui::{Div, SharedString, div, prelude::*, px};

use crate::{app::LutmaApp, theme::Theme};

pub fn theme_dropdown(app: &LutmaApp, theme: &Theme, cx: &mut Context<LutmaApp>) -> Div {
    let palette = theme.palette;

    let mut dropdown = div().w(px(240.0)).flex().flex_col().gap_1();

    let trigger = div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .border_1()
        .border_color(palette.border.rgb())
        .rounded_sm()
        .bg(palette.background.muted.rgb())
        .child(theme.name.clone());

    if app.follow_system {
        return dropdown.child(
            trigger
                .text_color(palette.foreground.muted.rgb())
                .child("System"),
        );
    }

    dropdown = dropdown.child(
        trigger
            .id("theme-dropdown")
            .cursor_pointer()
            .child("v")
            .on_click(cx.listener(|this, _, _, cx| {
                this.dropdown_open = !this.dropdown_open;
                cx.notify();
            })),
    );

    if app.dropdown_open {
        let mut options = div()
            .w_full()
            .flex()
            .flex_col()
            .p_1()
            .gap_1()
            .border_1()
            .border_color(palette.border.rgb())
            .rounded_sm()
            .bg(palette.background.muted.rgb());

        for option in &app.themes.themes {
            let selected = option.name == theme.name;
            let name = option.name.clone();

            let background = if selected {
                palette.primary.default
            } else {
                palette.background.muted
            };

            let foreground = if selected {
                palette.on_primary
            } else {
                palette.foreground.default
            };

            options = options.child(
                div()
                    .id(SharedString::from(format!("theme-{name}")))
                    .px_3()
                    .py_2()
                    .rounded_sm()
                    .bg(background.rgb())
                    .text_color(foreground.rgb())
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.manual_theme = name.clone();
                        this.dropdown_open = false;
                        cx.notify();
                    }))
                    .child(format!("{} ({})", option.name, option.variant.label())),
            );
        }

        dropdown = dropdown.child(options);
    }

    dropdown
}
