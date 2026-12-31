//! Semantic widget styling from one palette and terminal color capability.

use ratatui::style::{Modifier, Style};

use crate::{ColorDepth, Colorscheme, RgbColor};

/// A colorscheme rendered at a chosen terminal depth; no widget owns hard-coded colors.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Immutable source palette and display name.
    scheme: Colorscheme,

    /// RGB, indexed, ANSI, or modifier-only rendering.
    depth: ColorDepth,
}

impl Default for Theme {
    /// Deterministic Tokyo Night RGB theme; terminal entry points detect depth separately.
    fn default() -> Self {
        Self::new(Colorscheme::tokyonight(), ColorDepth::Truecolor)
    }
}

impl Theme {
    /// Pair a validated palette with an explicit rendering capability.
    pub fn new(scheme: Colorscheme, depth: ColorDepth) -> Self {
        Self { scheme, depth }
    }

    /// Tokyo Night with no explicit foreground/background styling.
    pub fn monochrome() -> Self {
        Self::new(Colorscheme::tokyonight(), ColorDepth::Monochrome)
    }

    /// Current scheme's human-readable name.
    pub fn name(&self) -> &str {
        self.scheme.name()
    }

    /// Effective terminal color capability.
    pub fn depth(&self) -> ColorDepth {
        self.depth
    }

    /// Application-wide foreground and background.
    pub fn base(&self) -> Style {
        if self.depth == ColorDepth::Monochrome {
            Style::default()
        } else {
            self.foreground(self.scheme.colors().foreground)
                .bg(self.depth.color(self.scheme.colors().background))
        }
    }

    /// Black header space outside the tabs, with no explicit colors in monochrome mode.
    pub fn chrome(&self) -> Style {
        if self.depth == ColorDepth::Monochrome {
            Style::default()
        } else {
            self.muted().bg(ratatui::style::Color::Black)
        }
    }

    /// Active tabs share the content background; inactive tabs use a dimmed contrasting surface.
    pub fn tab(&self, active: bool) -> Style {
        if self.depth == ColorDepth::Monochrome {
            if active {
                self.accent().add_modifier(Modifier::REVERSED)
            } else {
                Style::default().add_modifier(Modifier::DIM)
            }
        } else if active {
            self.base().patch(self.accent())
        } else {
            self.muted()
                .bg(self.depth.color(self.scheme.colors().selection_background))
                .add_modifier(Modifier::DIM)
        }
    }

    /// Focused borders, section headings, and keyboard legend.
    pub fn accent(&self) -> Style {
        self.foreground(self.scheme.colors().accent)
            .add_modifier(Modifier::BOLD)
    }

    /// Bold ingredient/recipe titles.
    pub fn title(&self) -> Style {
        self.foreground(self.scheme.colors().title)
            .add_modifier(Modifier::BOLD)
    }

    /// Secondary metadata.
    pub fn muted(&self) -> Style {
        self.foreground(self.scheme.colors().muted)
    }

    /// Panel borders; focused borders share the accent role.
    pub fn border(&self, focused: bool) -> Style {
        if focused {
            self.accent()
        } else {
            self.foreground(self.scheme.colors().border)
        }
    }

    /// One shared bold, non-underlined style for all navigable names and URLs.
    pub fn link(&self) -> Style {
        self.foreground(self.scheme.colors().link)
            .add_modifier(Modifier::BOLD)
    }

    /// Selected list rows; ANSI-16/monochrome also invert to remain visibly distinct.
    pub fn selection(&self) -> Style {
        if self.depth == ColorDepth::Monochrome {
            Style::default().add_modifier(Modifier::REVERSED)
        } else {
            let style = self
                .foreground(self.scheme.colors().selection_foreground)
                .bg(self.depth.color(self.scheme.colors().selection_background))
                .add_modifier(Modifier::BOLD);
            if self.depth == ColorDepth::Ansi16 {
                style.add_modifier(Modifier::REVERSED)
            } else {
                style
            }
        }
    }

    /// Positive inventory status.
    pub fn success(&self) -> Style {
        self.foreground(self.scheme.colors().success)
            .add_modifier(Modifier::BOLD)
    }

    /// Missing supplies and nonfatal errors.
    pub fn error(&self) -> Style {
        self.foreground(self.scheme.colors().error)
            .add_modifier(Modifier::BOLD)
    }

    /// Convert a semantic role without setting explicit colors in monochrome mode.
    fn foreground(&self, color: RgbColor) -> Style {
        if self.depth == ColorDepth::Monochrome {
            Style::default()
        } else {
            Style::default().fg(self.depth.color(color))
        }
    }
}
