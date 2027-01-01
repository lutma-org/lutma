use super::Operation;
use crate::ui::menu::{self, Label};
use inquire::validator::MinLengthValidator;
use lutma_theme::{Theme, ThemeRegistry, ThemeResult, list_themes};
use std::collections::HashSet;
use std::io::{self, IsTerminal};

pub(super) fn resolve(
    operation: Operation,
    registry: &ThemeRegistry,
    app: Option<String>,
    selectors: Vec<String>,
) -> ThemeResult<Option<(String, Vec<String>)>> {
    let registered: Vec<_> = registry
        .supported_themes()
        .filter(|theme| app.as_deref().is_none_or(|port| theme.app_port() == port))
        .collect();
    if registered.is_empty() {
        return Err("No themes available on this platform.".into());
    }

    let (mut ids, mut names) = split_selectors(&registered, &selectors, app.as_deref())?;
    if let Some(port) = &app
        && !ids.is_empty()
        && names.is_empty()
    {
        return Ok(Some((port.clone(), ids)));
    }

    let state = list_themes(app.as_deref(), false)?;
    let mut themes = menu_themes(operation, &state);
    if operation == Operation::Add && themes.is_empty() {
        println!("All available themes are already installed.");
        return Ok(None);
    }

    if !io::stdin().is_terminal() || !io::stdout().is_terminal() || !io::stderr().is_terminal() {
        let missing = match (app.is_none(), selectors.is_empty() || !names.is_empty()) {
            (true, true) => "a theme with a variant and --app",
            (true, false) => "--app",
            (false, _) => "a theme with a variant",
        };
        return Err(
            format!("Interactive selection requires a terminal. Specify {missing}.").into(),
        );
    }

    if themes.is_empty() {
        return Err("No installed themes found. Run 'lutma theme add' first.".into());
    }

    eprintln!();
    if selectors.is_empty() {
        let choices = labels(themes.iter().map(|theme| theme.name()));
        names.push(menu::select("Theme:", choices).prompt()?.0);
    }

    for name in names {
        // Mixed requests can already contain IDs that constrain the target app.
        if !ids.is_empty() {
            let apps = common_apps(&themes, &ids);
            themes.retain(|theme| apps.iter().any(|app| app.app_port() == theme.app_port()));
        }
        ids.extend(choose_variants(operation, &themes, name)?);
    }

    let app = match app {
        Some(port) => port,
        None => choose_app(&themes, &ids)?,
    };
    Ok(Some((app, ids)))
}

// Filter each application port before grouping names and variants for display.
fn menu_themes(operation: Operation, state: &[(Theme, bool)]) -> Vec<&Theme> {
    let want_installed = operation != Operation::Add;
    state
        .iter()
        .filter_map(|(theme, installed)| (*installed == want_installed).then_some(theme))
        .collect()
}

// Match full IDs before bare names. Names and variants can themselves contain hyphens.
fn split_selectors<'a>(
    registered: &[&Theme],
    selectors: &'a [String],
    app: Option<&str>,
) -> ThemeResult<(Vec<String>, Vec<&'a str>)> {
    let mut ids = Vec::new();
    let mut names = Vec::new();
    for selector in selectors {
        let id = selector.replace(':', "-");
        if registered.iter().any(|theme| theme.id() == id) {
            ids.push(id);
        } else if registered.iter().any(|theme| theme.name() == selector) {
            if !names.contains(&selector.as_str()) {
                names.push(selector.as_str());
            }
        } else {
            let target = app.unwrap_or("any supported application");
            return Err(format!("Theme '{selector}' is not available for {target}").into());
        }
    }
    Ok((ids, names))
}

fn choose_variants(
    operation: Operation,
    themes: &[&Theme],
    name: &str,
) -> ThemeResult<Vec<String>> {
    let variants = labels(
        themes
            .iter()
            .filter(|theme| theme.name() == name)
            .map(|theme| theme.variant()),
    );
    if variants.is_empty() {
        if operation == Operation::Add {
            return Err(format!("No compatible variants of '{name}' left to install.").into());
        }
        return Err(format!("No installed variants found for '{name}'.").into());
    }
    let chosen = if operation == Operation::Apply {
        vec![menu::select(&format!("Variant of {}:", Label(name)), variants).prompt()?]
    } else {
        menu::multi_select(&format!("Variants of {}:", Label(name)), variants)
            .with_validator(MinLengthValidator::new(1).with_message("Select at least one variant."))
            .prompt()?
    };
    Ok(chosen
        .into_iter()
        .map(|Label(variant)| format!("{name}-{variant}"))
        .collect())
}

fn choose_app(themes: &[&Theme], ids: &[String]) -> ThemeResult<String> {
    let apps = common_apps(themes, ids);
    if apps.is_empty() {
        return Err("No application has all selected variants available.".into());
    }
    let labels = apps
        .iter()
        .map(|theme| format!("{} ({})", theme.app_name(), theme.app_port()))
        .collect();
    let choice = menu::select("Application:", labels).raw_prompt()?;
    Ok(apps[choice.index].app_port().to_owned())
}

// Keep the registry order in menus.
fn labels<'a>(items: impl Iterator<Item = &'a str>) -> Vec<Label<'a>> {
    let mut seen = HashSet::new();
    items.filter(|item| seen.insert(*item)).map(Label).collect()
}

fn common_apps<'a>(themes: &[&'a Theme], ids: &[String]) -> Vec<&'a Theme> {
    let mut seen = HashSet::new();
    themes
        .iter()
        .copied()
        .filter(|theme| seen.insert(theme.app_port()))
        .filter(|app| {
            ids.iter().all(|id| {
                themes
                    .iter()
                    .any(|theme| theme.app_port() == app.app_port() && theme.id() == *id)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(port: &str, variant: &str) -> Theme {
        named_theme("night-sky", port, variant)
    }

    fn named_theme(name: &str, port: &str, variant: &str) -> Theme {
        Theme::new(
            name.into(),
            name.into(),
            variant.into(),
            port.into(),
            port.into(),
            String::new(),
            String::new(),
        )
    }

    #[test]
    fn only_bare_names_need_variant_prompts() {
        let dark = theme("a", "deep-blue");
        let input = [
            "night-sky:deep-blue".into(),
            "night-sky-deep-blue".into(),
            "night-sky".into(),
            "night-sky".into(),
        ];
        let (ids, names) = split_selectors(&[&dark], &input, None).unwrap();
        assert_eq!(ids, [dark.id(), dark.id()]);
        assert_eq!(names, ["night-sky"]);
        assert!(split_selectors(&[&dark], &["night-sky:unknown".into()], None).is_err());
    }

    #[test]
    fn application_must_have_every_selected_variant() {
        let blue = theme("a", "blue");
        let yellow = theme("b", "yellow");
        let other_blue = theme("b", "blue");
        let ids = [blue.id(), yellow.id()];
        assert!(common_apps(&[&blue, &yellow], &ids).is_empty());
        let apps = common_apps(&[&blue, &yellow, &other_blue], &ids);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].app_port(), "b");
    }

    #[test]
    fn add_only_offers_missing_variants_and_apps_missing_the_entire_selection() {
        let state = [
            (theme("a", "blue"), true),
            (theme("a", "yellow"), false),
            (theme("b", "blue"), false),
            (theme("b", "yellow"), false),
            (theme("a", "green"), true),
            (theme("b", "green"), true),
        ];
        let available = menu_themes(Operation::Add, &state);
        let variants = labels(available.iter().map(|theme| theme.variant()));
        assert_eq!(
            variants.iter().map(|v| v.0).collect::<Vec<_>>(),
            ["yellow", "blue"]
        );

        let ids = ["night-sky-blue".into(), "night-sky-yellow".into()];
        let apps = common_apps(&available, &ids);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].app_port(), "b");
    }

    #[test]
    fn installed_variants_are_specific_to_the_theme_and_application() {
        let state = [
            (named_theme("ocean", "a", "blue"), false),
            (theme("a", "blue"), true),
            (theme("b", "blue"), false),
            (theme("a", "yellow"), false),
        ];
        for operation in [Operation::Apply, Operation::Remove] {
            let installed = menu_themes(operation, &state);
            assert_eq!(installed.len(), 1);
            assert_eq!(installed[0].id(), "night-sky-blue");
            assert_eq!(installed[0].app_port(), "a");
        }
        let available = menu_themes(Operation::Add, &state);
        assert!(available.iter().any(|theme| theme.name() == "ocean"));
    }

    #[test]
    fn add_has_no_choices_when_every_port_is_installed() {
        let state = [(theme("a", "blue"), true), (theme("b", "blue"), true)];
        assert!(menu_themes(Operation::Add, &state).is_empty());
    }

    #[test]
    fn missing_variants_on_different_apps_cannot_be_installed_together() {
        let state = [
            (theme("a", "blue"), true),
            (theme("a", "yellow"), false),
            (theme("b", "blue"), false),
            (theme("b", "yellow"), true),
        ];
        let ids = ["night-sky-blue".into(), "night-sky-yellow".into()];
        let available = menu_themes(Operation::Add, &state);
        assert!(common_apps(&available, &ids).is_empty());
    }
}
