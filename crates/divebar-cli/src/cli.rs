//! Global options, colored help configuration, and command-line parsing.

use std::{ffi::OsString, path::PathBuf};

use clap::{CommandFactory, FromArgMatches, Parser, ValueEnum};

use crate::output::format::OutputFormat;
use color_mode::ColorMode;
use command::Command;
use terminal_colors::TerminalColors;

/// Terminal color policy shared by help and pretty output.
pub(crate) mod color_mode;

/// Top-level subcommand variants.
pub(crate) mod command;

/// Registered interactive colorscheme listing.
pub(crate) mod colorschemes;

/// Ingredient listing, text search, details, and recipe lookup.
mod ingredients;

/// Optional inventory-file discovery and supply filtering.
pub(crate) mod inventory;

/// Application and collection statistics.
pub(crate) mod overview;

/// Cocktail listing, fuzzy name search, details, and related drinks.
mod recipes;

/// Catalog validation reporting.
pub(crate) mod validate;

/// Interactive RGB/indexed/ANSI capability overrides.
mod terminal_colors;

/// Divebar's global options and selected subcommand.
#[derive(Debug, Parser)]
#[command(name = "divebar", version, about = "Explore your cocktail recipe box",
    after_help = "Run without a subcommand to open the interactive browser.",
    styles = help_styles())]
pub(crate) struct Cli {
    /// Ingredient definitions directory, relative to the current working directory.
    #[arg(
        long,
        global = true,
        env = "DIVEBAR_INGREDIENTS_DIR",
        default_value = "ingredients"
    )]
    pub(crate) ingredients_dir: PathBuf,

    /// Cocktail recipes directory, relative to the current working directory.
    #[arg(
        long,
        global = true,
        env = "DIVEBAR_RECIPES_DIR",
        default_value = "recipes"
    )]
    pub(crate) recipes_dir: PathBuf,

    /// Inventory file (default: Inventory.txt in the current directory, if present).
    #[arg(long, global = true, env = "DIVEBAR_INVENTORY_FILE")]
    pub(crate) inventory_file: Option<PathBuf>,

    /// Ignore inventory when browsing (inventory editing still loads its file).
    #[arg(long, global = true, env = "DIVEBAR_NO_INVENTORY")]
    pub(crate) no_inventory: bool,

    /// Result format; JSON, TOML, and plain output never contain terminal styling.
    #[arg(long, short = 'o', global = true, value_enum, default_value_t = OutputFormat::Pretty)]
    pub(crate) output: OutputFormat,

    /// Color policy for help, pretty output, and the interactive browser.
    #[arg(long, global = true, value_enum, default_value_t = ColorMode::Auto)]
    pub(crate) color: ColorMode,

    /// Colorscheme for interactive/pretty output: tokyonight, catppuccin, or local TOML.
    #[arg(
        long,
        global = true,
        env = "DIVEBAR_COLORSCHEME",
        default_value = "tokyonight"
    )]
    pub(crate) colorscheme: PathBuf,

    /// Interactive/pretty color depth (DIVEBAR_COLOR_DEPTH; default: auto).
    #[arg(long, global = true, value_enum)]
    pub(crate) color_depth: Option<TerminalColors>,

    /// Operation to perform; omitted commands open the interactive browser.
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

impl Cli {
    /// Parse supplied arguments, applying explicit color choices even to Clap help.
    ///
    /// Returns Clap's errors for usage failures and help/version display requests;
    /// the executable delegates their formatting and exit status back to Clap.
    pub(crate) fn try_from_args(
        args: impl IntoIterator<Item = impl Into<OsString> + Clone>,
    ) -> std::result::Result<Self, clap::Error> {
        let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
        let color = help_color(&args);
        let matches = Self::command().color(color).try_get_matches_from(args)?;

        let mut cli = Self::from_arg_matches(&matches)?;

        // Resolve this fallback after global options have propagated. Otherwise
        // Clap validates an invalid root env value before a post-subcommand override.
        if cli.color_depth.is_none() {
            let depth = match std::env::var_os("DIVEBAR_COLOR_DEPTH") {
                None => TerminalColors::Auto,
                Some(value) => {
                    let value = value.into_string().map_err(|_| {
                        Self::command().error(
                            clap::error::ErrorKind::InvalidValue,
                            "DIVEBAR_COLOR_DEPTH must be UTF-8",
                        )
                    })?;
                    TerminalColors::from_str(&value, false).map_err(|error| {
                        Self::command().error(
                            clap::error::ErrorKind::InvalidValue,
                            format!("invalid DIVEBAR_COLOR_DEPTH: {error}"),
                        )
                    })?
                }
            };
            cli.color_depth = Some(depth);
        }

        Ok(cli)
    }
}

/// Give help headings, usage, literals, and placeholders distinct terminal colors.
fn help_styles() -> clap::builder::Styles {
    use anstyle::{AnsiColor, Effects};

    clap::builder::Styles::styled()
        .header(AnsiColor::Magenta.on_default() | Effects::BOLD)
        .usage(AnsiColor::Cyan.on_default() | Effects::BOLD)
        .literal(AnsiColor::Green.on_default() | Effects::BOLD)
        .placeholder(AnsiColor::Yellow.on_default())
}

/// Recognize a global color override before Clap handles early-exit help requests.
///
/// The full parser still validates every argument. Values after `--` are positional,
/// and only supported policy values affect help rendering.
fn help_color(args: &[OsString]) -> clap::ColorChoice {
    let mut color = clap::ColorChoice::Auto;
    let mut args = args.iter().skip(1).peekable();

    while let Some(arg) = args.next() {
        if arg == "--" {
            break;
        }

        let value = if arg == "--color" {
            args.peek().and_then(|value| value.to_str())
        } else {
            arg.to_str()
                .and_then(|value| value.strip_prefix("--color="))
        };

        match value {
            Some("always") => color = clap::ColorChoice::Always,
            Some("never") => color = clap::ColorChoice::Never,
            Some("auto") => color = clap::ColorChoice::Auto,
            _ => {}
        }
    }

    color
}
