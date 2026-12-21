//! The screen's own settings, kept with the session and saved with it:
//! the notation's view, the theme, the corners, the language and the
//! rotation lock.

use serde::{Deserialize, Serialize};

/// How the notation lays out several bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum View {
    /// All bars visible, one under another.
    #[default]
    Stacked,
    /// One row, scrolled left and right.
    Scrolled,
}

/// The screen's colours, as Settings lists them: four dark, four
/// light. A light one turns the screen to dark ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Theme {
    /// Near black: the screen's first look.
    #[default]
    Black,
    /// Deep blue.
    Navy,
    /// Deep purple.
    Plum,
    /// Deep green.
    Green,
    /// Warm white.
    White,
    /// Pale yellow.
    Cream,
    /// Pale pink.
    Rose,
    /// Pale blue.
    Sky,
}

/// The corners of buttons, fields and panels: the look stays flat
/// either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Corners {
    /// Slightly rounded: the screen's first look (the user, 2026-12-21).
    #[default]
    Round,
    /// Square.
    Square,
    /// Round through: the part buttons and switches circles, like
    /// drums, every other button a pill (the user, 2026-12-21).
    Circle,
}

/// The screen's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Language {
    /// The phone's own: Russian on a Russian phone, else English.
    #[default]
    Phone,
    /// English.
    English,
    /// Russian.
    Russian,
}

/// Which way up the screen is, a quarter turn at a time from the
/// phone's own portrait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, export_to = "session.ts"))]
pub enum Rotation {
    /// Upright: the screen's first look.
    Portrait,
    /// On its side, a quarter turn left.
    Landscape,
    /// Upside down.
    ReversePortrait,
    /// On its other side.
    ReverseLandscape,
}
