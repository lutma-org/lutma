use indicatif::MultiProgress;
use lutma_core::theme::{Theme, ThemeManager, ThemeResult};
use std::time::{Duration, Instant};

pub(super) fn apply(
    backend: &(dyn ThemeManager + Sync),
    selected: Vec<(String, &Theme)>,
) -> ThemeResult<()> {
    let start = Instant::now();

    let progress = MultiProgress::new();

    let total = progress.add(crate::ui::progress::show_progress(selected.len() as u64));

    total.enable_steady_tick(Duration::from_millis(80));
    total.force_draw();

    let mut results = Vec::new();

    // Apply themes sequentially to avoid concurrent settings modifications.
    for (name, theme) in selected {
        let result = backend.apply_theme(std::slice::from_ref(theme));

        total.inc(1);
        total.force_draw();

        results.push((name, result));
    }

    // Preserve the completed progress bar.
    total.disable_steady_tick();
    total.finish();
    total.force_draw();

    let mut failed = 0;

    // Display application results.
    for (name, result) in results {
        match result {
            Ok(()) => {
                println!("Successfully applied {name}");
            }

            Err(error) => {
                eprintln!("Failed to apply {name}: {error}");
                failed += 1;
            }
        }
    }

    crate::ui::execution::show_execution_time(start);

    if failed > 0 {
        return Err(format!("{failed} theme applications failed").into());
    }

    Ok(())
}
