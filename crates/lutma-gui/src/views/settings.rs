use gpui::{Div, div, prelude::*, px};

use crate::{app::LutmaApp, components::dropdown::theme_dropdown, theme::Theme};

pub fn settings(app: &LutmaApp, theme: &Theme, cx: &mut Context<LutmaApp>) -> Div {
    let palette = theme.palette;
    let follow_system = app.follow_system;

    let toggle_background = if follow_system {
        palette.primary.default
    } else {
        palette.border
    };

    let thumb_color = if follow_system {
        palette.on_primary
    } else {
        palette.background.default
    };

    let toggle = div()
        .id("follow-system")
        .w(px(44.0))
        .h(px(24.0))
        .p(px(3.0))
        .rounded_full()
        .bg(toggle_background.rgb())
        .flex()
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(|this, _, window, cx| {
            this.toggle_system_theme(window);
            cx.notify();
        }))
        .child(div().size(px(18.0)).rounded_full().bg(thumb_color.rgb()));

    let toggle = if follow_system {
        toggle.justify_end()
    } else {
        toggle.justify_start()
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
                .child(div().text_3xl().child("Settings"))
                .child(
                    div()
                        .text_color(palette.foreground.muted.rgb())
                        .child("Customize your Lutma experience."),
                ),
        )
        .child(
            div()
                .h(px(1.0))
                .w_full()
                .bg(palette.border.rgb()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().text_2xl().child("Appearance"))
                .child(
                    div()
                        .text_sm()
                        .text_color(palette.foreground.muted.rgb())
                        .child("Manage the visual appearance of Lutma."),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .p_4()
                .gap_4()
                .rounded(px(8.0))
                .bg(palette.surface.muted.rgb())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_6()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child("Follow system theme")
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(
                                            palette.foreground.muted.rgb(),
                                        )
                                        .child(
                                            "Automatically switches between light and dark themes based on your system preferences.",
                                        ),
                                ),
                        )
                        .child(div().flex_shrink_0().child(toggle)),
                )
                .child(
                    div()
                        .h(px(1.0))
                        .w_full()
                        .bg(palette.border.rgb()),
                )
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_6()
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child("Theme")
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(
                                            palette.foreground.muted.rgb(),
                                        )
                                        .child(
                                            "Choose a theme to personalize Lutma's appearance.",
                                        ),
                                )
                                .when(follow_system, |element| {
                                    element.child(
                                        div()
                                            .text_sm()
                                            .text_color(
                                                palette.foreground.muted.rgb(),
                                            )
                                            .child(
                                                "Disable system theme following to select a theme.",
                                            ),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .child(theme_dropdown(app, theme, cx)),
                        ),
                ),
        )
}
