//! 1. Hook: the badge locks on (drawn by the video), the name is scanned in beside it.
use super::fit;
use crate::video::{C2, TEXT_X};
use esittely::copy::{NAME, SQUAD, TELEMETRY};
use fframes::{Duration, FFramesContext, Frame, Scene, Svgr, Transform, animation::Easing};
use kit::{
    hud::GLOW,
    motion::{cursor_on, typed},
    palette::{CREAM, CYAN, OLIVE, TAN},
    typography::{CONDENSED, MONO, STENCIL, mono_width},
};
use std::sync::OnceLock;

/// The text column, up to the badge's radar.
const COLUMN: f32 = 800.;
const NAME_Y: f32 = 600.;
const NAME_SPACING: f32 = 4.;
const SQUAD_SPACING: f32 = 3.;

#[derive(Debug, Default)]
pub struct Hook {
    /// Name size and width, squad line size: as large as fits the column.
    sizes: OnceLock<(f32, f32, f32)>,
}

impl Hook {
    fn sizes<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> (f32, f32, f32) {
        if let Some(s) = self.sizes.get() {
            return *s;
        }
        let name = fit(frame, ctx, (STENCIL, 400), NAME, NAME_SPACING, COLUMN, (200, 120));
        let squad = fit(frame, ctx, (CONDENSED, 700), SQUAD, SQUAD_SPACING, COLUMN, (64, 40));
        match (name, squad) {
            (Some((n, w)), Some((s, _))) => *self.sizes.get_or_init(|| (n as f32, w, s as f32)),
            _ => (180., 760., 52.),
        }
    }
}

impl Scene for Hook {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(C2)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let (name_size, name_w, squad_size) = self.sizes(&mut frame, ctx);
        let typed_telemetry = typed(TELEMETRY, t, 0.0, 34.);
        let cursor_x = TEXT_X + mono_width(&typed_telemetry, 28.) + 4.;
        let cursor = cursor_on(TELEMETRY, t, 0.0, 34.).then(|| {
            fframes::svgr!(<rect x={cursor_x} y="306" width="15" height="30" fill={CYAN} />)
        });
        // A scan line crosses the name and reveals it.
        let scan = frame.animate(&fframes::timeline!(at 0.65 => 1.35, animate 0.0_f32 => 1.0, Easing::EaseInOut));
        let (scan_from, scan_to) = (TEXT_X - 30., TEXT_X + name_w + 50.);
        let scan_x = scan_from + (scan_to - scan_from) * scan;
        let name_top = NAME_Y - name_size * 0.9;
        // A rule under the squad name grows out from the left.
        let rule = frame.animate(&fframes::timeline!(at 1.5 => 2.2, animate 0.5_f32 => 420.0, Easing::EaseInOut));
        let squad_y = NAME_Y + squad_size * 1.6;

        fframes::svgr!(
            <g opacity={frame.animate(fframes::timeline!(at C2 - 0.35 => C2 - 0.05, animate 1.0_f32 => 0.0, Easing::EaseIn))}
               transform={frame.animate(fframes::timeline!(at C2 - 0.35 => C2 - 0.05, animate Transform::translate(0, 0) => Transform::translate(0, -50), Easing::EaseIn))}>
                <defs>
                    <clipPath id="scan">
                        <rect x={scan_from} y={name_top} height={name_size * 1.2} width={(scan_x - scan_from).max(1.)} />
                    </clipPath>
                </defs>

                // Telemetry typed above the name.
                <text x={TEXT_X} y="330" font-family={MONO} font-size="28" font-weight="500" fill={CYAN}>{typed_telemetry}</text>
                {cursor}

                // The name, revealed by a scan line moving across it.
                <g clip-path="url(#scan)">
                    <text x={TEXT_X} y={NAME_Y} font-family={STENCIL} font-size={name_size} font-weight="400" fill={CYAN} letter-spacing={NAME_SPACING}>{NAME}</text>
                </g>
                <g opacity={frame.animate(fframes::timeline!(at 0.6 => 0.7, animate 0.0_f32 => 1.0, Easing::EaseOut, at 1.3 => 1.6, animate 1.0_f32 => 0.0, Easing::EaseIn))}
                   transform={Transform::translate(scan_x, 0.)}>
                    <rect x="-10" y={name_top} width="20" height={name_size * 1.1} fill={CYAN} filter={GLOW} />
                    <rect x="-2" y={name_top} width="4" height={name_size * 1.1} fill={CREAM} />
                </g>

                <g opacity={frame.animate(fframes::timeline!(at 1.35 => 1.7, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 1.35, animate Transform::translate(0, 30) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 150.0, damping: 18.0 }))}>
                    <text x={TEXT_X} y={squad_y} font-family={CONDENSED} font-size={squad_size} font-weight="700" fill={TAN} letter-spacing={SQUAD_SPACING}>{SQUAD}</text>
                </g>
                <rect x={TEXT_X} y={squad_y + 34.} width={rule} height="3" fill={OLIVE} />
            </g>
        )
    }
}
