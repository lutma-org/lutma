use lutma_core::theme::{ThemeRegistry, ThemeResult, resolve_backend};
use std::collections::HashSet;

mod add;
mod apply;
pub mod list;
mod remove;
mod selection;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Apply,
    Remove,
}

pub fn run(operation: Operation, app: Option<String>, selectors: Vec<String>) -> ThemeResult<()> {
    let registry = ThemeRegistry::load()?;
    if let Some(port) = &app {
        resolve_backend(port)?;
    }

    crate::ui::status::show_status(match operation {
        Operation::Add => "Adding themes",
        Operation::Apply => "Applying themes",
        Operation::Remove => "Removing themes",
    });

    let Some((app, selectors)) = selection::resolve(operation, &registry, app, selectors)? else {
        return Ok(());
    };
    let backend = resolve_backend(&app)?;

    // Validate the entire request and remove duplicates before starting any writes.
    let mut selected = Vec::new();
    let mut seen = HashSet::new();
    for selector in selectors {
        let theme = registry
            .find(&app, &selector)
            .ok_or_else(|| format!("Theme '{selector}' is not available for {app}"))?;
        let name = theme.id();
        if seen.insert(name.clone()) {
            selected.push((name, theme));
        }
    }

    match operation {
        Operation::Add => add::add(backend, selected),
        Operation::Apply => apply::apply(backend, selected),
        Operation::Remove => remove::remove(backend, selected),
    }
}
