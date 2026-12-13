use gpui::{Div, div, prelude::*};

use crate::theme::Palette;

pub fn about(palette: Palette) -> Div {
    div()
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        .text_color(palette.foreground.default.rgb())
        .child("Lutma is a specialized environment manager of the future.")
        .child("Made with <3 in Bosnia")
}
