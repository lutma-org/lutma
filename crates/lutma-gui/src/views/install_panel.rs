use gpui::{Div, SharedString, Stateful, div, prelude::*, px};

use crate::{
    app::LutmaApp,
    components::status::{StatusKind, progress, status},
    theme::Palette,
    views::themes::{Change, Operation},
};

/// Bottom panel: the latest operation, plus the pending selection or its confirmation.
pub fn install_panel(app: &LutmaApp, palette: Palette, cx: &mut Context<LutmaApp>) -> Option<Div> {
    let notice = notice(&app.operation, palette);

    let actions = if let Some(id) = &app.pending_removal {
        Some(removal_confirmation(id, palette, cx))
    } else if app.confirming {
        Some(confirmation(app, palette, cx))
    } else if !app.operation.is_running() && !app.selected_themes.is_empty() {
        Some(selection(app, palette, cx))
    } else {
        None
    };

    if notice.is_none() && actions.is_none() {
        return None;
    }

    Some(
        div()
            .flex()
            .flex_col()
            .gap_2()
            .children(notice)
            .children(actions),
    )
}

fn notice(operation: &Operation, palette: Palette) -> Option<Div> {
    let notice = match operation {
        Operation::Idle => return None,
        Operation::Installing { ids, done, .. } => {
            progress("Installing themes", *done, ids.len(), palette)
        }
        Operation::Finished {
            installed,
            failures,
        } => result(*installed, failures, palette),
        Operation::Changing(change, id) => {
            let verb = match change {
                Change::Apply => "Applying",
                Change::Remove => "Removing",
            };

            status(StatusKind::Progress, format!("{verb} {id}..."), palette)
        }
        Operation::Changed(change, id) => {
            let verb = match change {
                Change::Apply => "Applied",
                Change::Remove => "Removed",
            };

            status(StatusKind::Success, format!("{verb} {id}."), palette)
        }
        Operation::Failed(message) => status(StatusKind::Error, message.clone(), palette),
    };

    Some(notice)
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
        .hover(move |style| {
            style
                .opacity(0.85)
                .border_color(palette.primary.bright.rgb())
        })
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
                    this.pending_removal = None;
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

    status(StatusKind::Pending, question, palette).child(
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

fn removal_confirmation(id: &str, palette: Palette, cx: &mut Context<LutmaApp>) -> Div {
    let question = format!("Remove {id}? If it is in use, the terminal falls back to Campbell.");
    let removed = id.to_owned();

    status(StatusKind::Warning, question, palette).child(
        div()
            .mt_2()
            .flex()
            .gap_2()
            .child(
                button("confirm-removal", "Remove", false, palette)
                    .text_color(palette.error.default.rgb())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_theme(Change::Remove, removed.clone(), cx);
                        cx.notify();
                    })),
            )
            .child(
                button("cancel-removal", "Cancel", false, palette).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.pending_removal = None;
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
