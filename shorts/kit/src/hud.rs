//! The drone-recon screen every short is drawn on: a background (tactical black, grid,
//! vignette) under the content and an overlay (corner brackets, REC light, mission clock,
//! footer telemetry) above it.
//!
//! ```ignore
//! svgr!(<svg ...>
//!     {self.hud.background()}
//!     {ctx.render_scenes(&frame)}
//!     {self.hud.overlay(t, rec)}
//! </svg>)
//! ```
use crate::palette::{BLACK, CREAM, CYAN, GRID, OLIVE, TAN};
use crate::typography::MONO;
use crate::{HEIGHT, WIDTH};
use fframes::Svgr;

/// A soft cyan glow, defined by [`Hud::background`]: `filter={GLOW}` on a shape behind the
/// sharp one.
pub const GLOW: &str = "url(#glow)";

/// Spacing of the grid lines, px.
const GRID_STEP: usize = 90;

pub struct Hud {
    grid: String,
    footer: &'static str,
}

impl std::fmt::Debug for Hud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hud").field("footer", &self.footer).finish()
    }
}

impl Hud {
    /// `footer` is the telemetry line at the bottom, e.g. `"UAV_RECON // ÄRJY RY // STAT: OK"`.
    pub fn new(footer: &'static str) -> Self {
        let mut grid = String::new();
        for x in (0..=WIDTH).step_by(GRID_STEP) {
            grid += &format!("M{x} 0V{HEIGHT}");
        }
        for y in (0..=HEIGHT).step_by(GRID_STEP) {
            grid += &format!("M0 {y}H{WIDTH}");
        }
        Self { grid, footer }
    }

    /// Background and shared `<defs>` (the [`GLOW`] filter). Draw it first.
    pub fn background(&self) -> Svgr<'_> {
        fframes::svgr!(
            <g>
                <defs>
                    <radialGradient id="vignette" cx="0.5" cy="0.45" r="0.75">
                        <stop offset="0.55" stop-color="#000000" stop-opacity="0" />
                        <stop offset="1" stop-color="#000000" stop-opacity="0.55" />
                    </radialGradient>
                    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
                        <feGaussianBlur stdDeviation="14" />
                    </filter>
                </defs>
                <rect width="1080" height="1920" fill={BLACK} />
                <path d={self.grid.as_str()} stroke={GRID} stroke-width="1.5" />
                <rect width="1080" height="1920" fill="url(#vignette)" />
            </g>
        )
    }

    /// The HUD above the content. `t` is the video's clock in seconds; `rec` lights the REC
    /// dot (blink it with `motion::on_beat` to pulse with the music).
    pub fn overlay(&self, t: f32, rec: bool) -> Svgr<'_> {
        let rec = if rec { 1. } else { 0.25 };
        let clock = format!("T+{:02}:{:04.1}", (t / 60.) as u32, t % 60.);
        fframes::svgr!(
            <g>
                <path d="M48 128V48H128M952 48H1032V128M1032 1792V1872H952M128 1872H48V1792" fill="none" stroke={OLIVE} stroke-width="4" />
                <circle cx="96" cy="148" r="9" fill={CYAN} opacity={rec} />
                <text x="118" y="158" font-family={MONO} font-size="28" font-weight="700" fill={CREAM} fill-opacity="0.7" letter-spacing="2">"REC"</text>
                <text x="984" y="158" font-family={MONO} font-size="28" font-weight="500" fill={CREAM} fill-opacity="0.7" text-anchor="end">{clock}</text>
                <text x="540" y="1800" font-family={MONO} font-size="24" font-weight="500" fill={TAN} fill-opacity="0.7" text-anchor="middle" letter-spacing="2">{self.footer}</text>
            </g>
        )
    }
}
