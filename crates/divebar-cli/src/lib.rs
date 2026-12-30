//! Command-line application support for the `divebar` executable.
//!
//! The thin binary calls [`run`]. Command parsing and rendering live here so
//! Rustdoc can document `divebar_cli` separately from the `divebar` domain library.

#![deny(missing_docs)]

use std::{
    io::{self, Write},
    process::ExitCode,
};

use divebar::Catalog;

/// Derive-based command-line interface and subcommand implementations.
mod cli;

/// Human-readable and structured rendering of command results.
mod output;

/// Application result type retaining underlying library, serialization, and I/O errors.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Parse options, report failures on stderr, and preserve useful shell exit statuses.
pub fn run() -> ExitCode {
    let cli = match cli::Cli::try_from_args(std::env::args_os()) {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };

    match execute(cli) {
        Ok(status) => status,
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("divebar: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Load a validated catalog, dispatch one command, and write only its result to stdout.
fn execute(mut cli: cli::Cli) -> Result<ExitCode> {
    let command = cli
        .command
        .take()
        .unwrap_or(cli::command::Command::Interactive);
    let catalog_free = matches!(
        command,
        cli::command::Command::Validate | cli::command::Command::Colorschemes
    );
    let listing_schemes = matches!(&command, cli::command::Command::Colorschemes);

    // Validation and theme listing need no ingredient-name lookups or inventory.
    // Browsing commands retain strict, fail-fast catalog loading.
    let catalog = if catalog_free {
        Catalog::new(Vec::new(), Vec::new())?
    } else {
        Catalog::from_directories(&cli.ingredients_dir, &cli.recipes_dir)?
    };

    let inventory = if catalog_free || matches!(&command, cli::command::Command::Inventory(_)) {
        None
    } else {
        cli::inventory::load(&cli, &catalog)?
    };

    let response = match command {
        cli::command::Command::Inventory(args) => {
            args.run(&cli, catalog)?;
            return Ok(ExitCode::SUCCESS);
        }
        cli::command::Command::Colorschemes => cli::colorschemes::run(),
        cli::command::Command::Interactive => {
            let scheme = divebar_tui::Colorscheme::load(&cli.colorscheme)?;
            let depth = cli
                .color_depth
                .unwrap_or_default()
                .resolve(cli.color.enabled());
            divebar_tui::run_with_theme(
                catalog,
                inventory,
                divebar_tui::Theme::new(scheme, depth),
            )?;

            return Ok(ExitCode::SUCCESS);
        }
        cli::command::Command::Ingredients(args) => args.run(&catalog, inventory.as_ref())?,
        cli::command::Command::Recipes(args) => args.run(&catalog, inventory.as_ref())?,
        cli::command::Command::Validate => {
            cli::validate::run(&cli.ingredients_dir, &cli.recipes_dir)
        }
        cli::command::Command::Overview => cli::overview::run(&catalog, inventory.as_ref()),
    };

    let theme = if matches!(cli.output, output::format::OutputFormat::Pretty) {
        // Listing built-ins must remain usable to recover from a broken custom
        // theme path. Built-in selections still style the listing normally.
        let scheme = if listing_schemes
            && !divebar_tui::Colorscheme::builtin_names()
                .iter()
                .any(|name| cli.colorscheme == std::path::Path::new(name))
        {
            divebar_tui::Colorscheme::tokyonight()
        } else {
            divebar_tui::Colorscheme::load(&cli.colorscheme)?
        };
        divebar_tui::Theme::new(
            scheme,
            cli.color_depth
                .unwrap_or_default()
                .resolve(cli.color.enabled()),
        )
    } else {
        divebar_tui::Theme::monochrome()
    };
    let rendered = output::render(&response, &catalog, cli.output, &theme)?;

    writeln!(io::stdout().lock(), "{rendered}")?;

    Ok(
        if matches!(
            response,
            output::response::Response::Validation { valid: false, .. }
        ) {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        },
    )
}
