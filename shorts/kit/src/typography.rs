//! Brand fonts (graafinen ohjeisto, Typografia): the open fonts this repository uses for
//! the four roles. The files are in `kit/media`; use them by family name and weight.
use fframes::FontQuery;

/// Display headings (Military Stencil / DIN Stencil in the guide). Weight 400.
pub const STENCIL: &str = "Saira Stencil One";
/// Sub-headings. Weights 600 and 700.
pub const CONDENSED: &str = "Barlow Condensed";
/// Body text. Weight 500.
pub const BODY: &str = "Inter";
/// Telemetry and technical text. Weights 500 and 700.
pub const MONO: &str = "JetBrains Mono";

/// A font query for `frame.text_width` and friends.
pub fn font(family: &str, size: usize, weight: u16) -> FontQuery<'_> {
    FontQuery { family, size, weight, ..Default::default() }
}

/// Width of `text` set in [`MONO`] at `size` px: every JetBrains Mono glyph is 0.6 em wide.
pub fn mono_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}
