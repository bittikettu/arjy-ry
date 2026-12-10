//! Ärjy ry brand kit for the shorts.
//!
//! Everything a video shares lives here, so the videos stay in one style:
//!
//! - [`palette`] and [`typography`]: the colours and fonts of the graphical guide
//!   (`booklets/graafinen-ohjeisto`).
//! - [`hud`]: the drone-recon screen every short is drawn on (grid, corners, REC, clock).
//! - [`radar`], [`badge`], [`drone`]: the brand's recurring elements.
//! - [`motion`]: small timing helpers (typing, ramps, beats).
//! - [`run`]: the command line of a video (render, preview, frame, strip, inspect, audio).
//!
//! The brand media (fonts, the logo) is embedded once in [`BrandMedia`]; a video combines it
//! with its own media folder through [`media`].
use fframes::{CombinedMediaProvider, MediaProvider, include_media_dir};

pub mod badge;
pub mod drone;
pub mod hud;
pub mod motion;
pub mod palette;
pub mod radar;
mod runner;
pub mod typography;

pub use runner::run;

// Fonts register by family name (see `typography`), the logo as `badge::LOGO`.
include_media_dir!(pub struct BrandMedia, "kit/media");

/// Shorts are portrait 1080x1920 at 30 fps.
pub const WIDTH: usize = 1080;
pub const HEIGHT: usize = 1920;
pub const FPS: usize = 30;
pub const W: f32 = WIDTH as f32;
pub const H: f32 = HEIGHT as f32;
/// Horizontal centre of the frame.
pub const CX: f32 = W / 2.;

/// The brand media and a video's own media as one provider for [`run`]. The video's files
/// are looked up first, so a video can replace a brand file by using the same name.
pub fn media<'a>(
    brand: &'a BrandMedia,
    own: &'a (dyn MediaProvider<'a> + 'a),
) -> CombinedMediaProvider<'a, 2> {
    CombinedMediaProvider::from([own, brand as &dyn MediaProvider])
}
