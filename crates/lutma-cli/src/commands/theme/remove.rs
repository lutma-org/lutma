use lutma_core::theme::{ThemeRegistry, ThemeResult, resolve_backend};
use std::collections::HashSet;
use std::time::Instant;

pub fn remove(app: Option<&str>, selectors: &[String]) -> ThemeResult<()> {
    let start = Instant::now();

    let app = app.ok_or("Specify an application using --app")?;
    let backend = resolve_backend(app)?;

    let registry = ThemeRegistry::load()?;

    let mut selected = Vec::new();
    let mut seen = HashSet::new();

    // Resolve all themes before removal.
    for selector in selectors {
        let theme = registry
            .find(app, selector)
            .ok_or_else(|| format!("Theme '{selector}' is not available for {app}"))?;

        let name = theme.id();

        // Prevent duplicate removals.
        if seen.insert(name.clone()) {
            selected.push((name, theme));
        }
    }

    crate::ui::status::show_status("Removing themes");

    let mut failed = 0;

    // Remove themes sequentially.
    for (name, theme) in selected {
        match backend.remove_theme(std::slice::from_ref(theme)) {
            Ok(()) => {
                println!("Successfully removed {name}");
            }

            Err(error) => {
                eprintln!("Failed to remove {name}: {error}");
                failed += 1;
            }
        }
    }

    crate::ui::execution::show_execution_time(start);

    if failed > 0 {
        return Err(format!("{failed} theme removals failed").into());
    }

    Ok(())
}
