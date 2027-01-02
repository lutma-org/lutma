use clap::{Parser, Subcommand};
use commands::theme::{self, Operation};
use inquire::InquireError;
use std::process::ExitCode;

mod commands;
mod ui;

#[derive(Subcommand)]
enum Commands {
    /// Manage application themes
    Theme {
        #[arg(long, global = true)]
        app: Option<String>,

        #[command(subcommand)]
        command: ThemeCommands,
    },
}

#[derive(Subcommand)]
enum ThemeCommands {
    /// Install one or more themes
    Add {
        #[arg(value_name = "THEME[:VARIANT]")]
        themes: Vec<String>,
    },

    /// Apply an installed theme
    Apply {
        #[arg(value_name = "THEME[:VARIANT]")]
        theme: Option<String>,
    },

    /// Remove one or more installed themes
    Remove {
        #[arg(value_name = "THEME[:VARIANT]")]
        themes: Vec<String>,
    },

    /// List available or installed themes
    List {
        #[arg(long)]
        installed: bool,
    },
}

#[derive(Parser)]
#[command(version, about = "Lutma - environment manager", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() -> ExitCode {
    let Commands::Theme { app, command } = Cli::parse().command;

    let result = match command {
        ThemeCommands::Add { themes } => theme::run(Operation::Add, app, themes),
        ThemeCommands::Apply { theme } => {
            theme::run(Operation::Apply, app, theme.into_iter().collect())
        }
        ThemeCommands::Remove { themes } => theme::run(Operation::Remove, app, themes),
        ThemeCommands::List { installed } => theme::list::list(app.as_deref(), installed),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => match error.downcast_ref::<InquireError>() {
            Some(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
                eprintln!("Theme selection cancelled.");
                ExitCode::from(130)
            }
            _ => {
                eprintln!("Error: {error}");
                ExitCode::FAILURE
            }
        },
    }
}
