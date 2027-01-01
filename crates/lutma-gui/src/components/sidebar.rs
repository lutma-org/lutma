use gpui::{Div, div, prelude::*, px};

use crate::{
    app::{LutmaApp, Page},
    theme::Palette,
};

pub fn sidebar(selected: Page, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .p_4()
        .gap_2()
        .child(
            div()
                .text_2xl()
                .p_2()
                .text_color(palette.accent.default.rgb())
                .child("Lutma"),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(nav_item(Page::Modules, selected, palette, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .pl(px(12.0))
                        .gap_1()
                        .child(nav_item(Page::Themes, selected, palette, cx))
                        .child(nav_item(Page::Packages, selected, palette, cx)),
                ),
        )
        .child(div().flex_1())
        .child(nav_item(Page::Settings, selected, palette, cx))
        .child(nav_item(Page::About, selected, palette, cx))
}

fn nav_item(
    page: Page,
    selected: Page,
    palette: Palette,
    cx: &mut Context<LutmaApp>,
) -> impl IntoElement + use<> {
    let active = page == selected;

    let foreground = if active {
        palette.on_primary
    } else {
        palette.foreground.default
    };

    let hover = if active {
        palette.primary.default
    } else {
        palette.primary.muted
    };

    let item = div()
        .id(page.label())
        .w_full()
        .px_4()
        .py_2()
        .rounded(px(6.0))
        .text_color(foreground.rgb())
        .cursor_pointer()
        .hover(move |style| style.bg(hover.rgb()))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.navigate(page);
            cx.notify();
        }))
        .child(page.label());

    if active {
        item.bg(palette.primary.default.rgb())
    } else {
        item
    }
}
