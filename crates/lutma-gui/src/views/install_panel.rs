use gpui::{Div, SharedString, Stateful, div, prelude::*, px};

use crate::{
    app::LutmaApp,
    components::status::{StatusKind, progress, status},
    theme::Palette,
    views::themes::Operation,
};

/// Bottom panel: selection, confirmation, progress and result of an installation.
pub fn install_panel(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Option<Div> {
    match &app.operation {
        Operation::Installing { ids, done, .. } => {
            Some(progress("Installing themes", *done, ids.len(), palette))
        }
        _ if app.confirming => Some(confirmation(app, palette, cx)),
        Operation::Finished {
            installed,
            failures,
        } => Some(result(*installed, failures, palette)),
        Operation::Failed(message) => Some(status(StatusKind::Error, message.clone(), palette)),
        Operation::Idle if app.selected_themes.is_empty() => None,
        Operation::Idle => Some(selection(app, palette, cx)),
    }
}

pub fn button(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    highlighted: bool,
    palette: Palette,
) -> Stateful<Div> {
    let (background, foreground) = if highlighted {
        (palette.primary.default, palette.on_primary)
    } else {
        (palette.surface.muted, palette.foreground.default)
    };

    div()
        .id(id.into())
        .px_3()
        .py_1()
        .rounded(px(6.0))
        .border_1()
        .border_color(palette.border.rgb())
        .bg(background.rgb())
        .text_color(foreground.rgb())
        .cursor_pointer()
        .hover(|style| style.opacity(0.85))
        .active(|style| style.opacity(0.7))
        .child(label.into())
}

fn selection(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    let label = format!("Install selected ({})", app.selected_themes.len());

    div()
        .flex()
        .gap_2()
        .child(
            button("install-selected", label, true, palette).on_click(cx.listener(
                |this, _, _, cx| {
                    this.confirming = true;
                    cx.notify();
                },
            )),
        )
        .child(
            button("clear-selection", "Clear", false, palette).on_click(cx.listener(
                |this, _, _, cx| {
                    this.selected_themes.clear();
                    cx.notify();
                },
            )),
        )
}

fn confirmation(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    let names: Vec<&str> = app.selected_themes.iter().map(String::as_str).collect();
    let question = format!("Install {} theme(s): {}?", names.len(), names.join(", "));

    status(StatusKind::Info, question, palette).child(
        div()
            .mt_2()
            .flex()
            .gap_2()
            .child(
                button("confirm-install", "Install", true, palette).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.install_selected(cx);
                        cx.notify();
                    },
                )),
            )
            .child(
                button("cancel-install", "Cancel", false, palette).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.confirming = false;
                        cx.notify();
                    },
                )),
            ),
    )
}

fn result(installed: usize, failures: &[String], palette: Palette) -> Div {
    if failures.is_empty() {
        let message = format!("Installed {installed} theme(s).");

        return status(StatusKind::Success, message, palette);
    }

    let message = format!(
        "Installed {installed}, failed {}: {}",
        failures.len(),
        failures.join("; ")
    );

    status(StatusKind::Error, message, palette)
}
