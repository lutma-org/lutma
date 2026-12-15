use lutma_core::theme::{Theme, ThemeManager, ThemeResult};
use std::time::Instant;

pub(super) fn remove(
    backend: &(dyn ThemeManager + Sync),
    selected: Vec<(String, &Theme)>,
) -> ThemeResult<()> {
    let start = Instant::now();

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
