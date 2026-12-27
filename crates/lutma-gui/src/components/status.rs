use gpui::{Div, SharedString, div, prelude::*, px};

use crate::theme::Palette;

/// Kind of status shown to the user.
#[derive(Clone, Copy)]
pub enum StatusKind {
    Info,
    Error,
}

pub fn status(kind: StatusKind, message: impl Into<SharedString>, palette: Palette) -> Div {
    let accent = match kind {
        StatusKind::Info => palette.info.default,
        StatusKind::Error => palette.error.default,
    };

    div()
        .w_full()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(accent.rgb())
        .bg(palette.surface.muted.rgb())
        .child(message.into())
}
