use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, SharedString, div, prelude::*, pulsating_between, px, relative,
};

use crate::theme::Palette;

/// Kind of status shown to the user.
#[derive(Clone, Copy)]
pub enum StatusKind {
    Info,
    Progress,
    Pending,
    Success,
    Warning,
    Error,
}

pub fn status(kind: StatusKind, message: impl Into<SharedString>, palette: Palette) -> Div {
    let accent = match kind {
        StatusKind::Info => palette.info.default,
        StatusKind::Progress => palette.progress.default,
        StatusKind::Pending => palette.pending.default,
        StatusKind::Warning => palette.warn.default,
        StatusKind::Success => palette.success.default,
        StatusKind::Error => palette.error.default,
    };

    let message = div().child(message.into());

    let container = div()
        .w_full()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(accent.rgb())
        .bg(palette.surface.muted.rgb());

    match kind {
        StatusKind::Progress => container.child(
            message.with_animation(
                "status-progress",
                Animation::new(Duration::from_millis(1200))
                    .repeat()
                    .with_easing(pulsating_between(0.5, 1.0)),
                |message, opacity| message.opacity(opacity),
            ),
        ),
        _ => container.child(message),
    }
}

/// Status with a bar that counts finished items.
pub fn progress(label: &str, done: usize, total: usize, palette: Palette) -> Div {
    let fraction = done as f32 / total.max(1) as f32;

    status(
        StatusKind::Progress,
        format!("{label}: {done}/{total}"),
        palette,
    )
    .child(
        div()
            .mt_2()
            .w_full()
            .h(px(6.0))
            .rounded(px(3.0))
            .bg(palette.border.rgb())
            .child(
                div()
                    .h_full()
                    .w(relative(fraction))
                    .rounded(px(3.0))
                    .bg(palette.progress.default.rgb()),
            ),
    )
}
