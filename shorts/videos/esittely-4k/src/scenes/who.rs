//! 2. Who: Etelä-Pohjanmaan maakuntakomppanian tukiyhdistys, home in Seinäjoki.
use super::fit;
use crate::video::{C2, C3, TEXT_X, XF};
use esittely::copy::{AREA, COORDS, HOME, WHO_LABEL, WHO_LINES, scrambled_coords};
use fframes::{
    Duration, FFramesContext, Frame, Overlap, Scene, Svgr, Transform, animation::Easing,
};
use kit::{
    motion::{ease_out, ramp, typed},
    palette::{CREAM, CYAN, TAN},
    typography::{CONDENSED, MONO, mono_width},
};
use std::sync::OnceLock;

#[derive(Debug, Default)]
pub struct Who {
    /// Font size at which the longest line fits the text column.
    size: OnceLock<usize>,
}

/// The text column, up to the badge's radar.
const COLUMN: f32 = 880.;
/// Baseline of the first line.
const TOP: f32 = 400.;
/// The coordinates settle at this scene second; the brackets then close on them.
const LOCK_AT: f32 = 2.25;

impl Who {
    fn size<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> usize {
        if let Some(size) = self.size.get() {
            return *size;
        }
        match fit(frame, ctx, (CONDENSED, 700), WHO_LINES[1].0, 0., COLUMN, (118, 60)) {
            Some((size, _)) => *self.size.get_or_init(|| size),
            None => 110,
        }
    }
}

impl Scene for Who {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(C3 - C2)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(XF)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let size = self.size(&mut frame, ctx) as f32;
        let gap = size * 1.02;

        // Each line rises out of its own slot, one after another.
        let lines: Vec<Svgr> = WHO_LINES
            .iter()
            .enumerate()
            .map(|(i, (text, color))| {
                let y = TOP + i as f32 * gap;
                let e = ease_out(ramp(t, 0.75 + i as f32 * 0.13, 0.5));
                let id = format!("who-line-{i}");
                let clip = format!("url(#{id})");
                fframes::svgr!(
                    <g>
                        <defs><clipPath id={id}><rect x="0" y={y - size} width={TEXT_X + COLUMN + 40.} height={size * 1.25} /></clipPath></defs>
                        <g clip-path={clip}>
                            <text x={TEXT_X} y={y + size * (1. - e)} font-family={CONDENSED} font-size={size} font-weight="700" fill={*color}>{*text}</text>
                        </g>
                    </g>
                )
            })
            .collect();

        let coords_y = TOP + 2. * gap + 130.;
        // Brackets close in on the coordinates once they are settled.
        let lock = frame.animate(&fframes::timeline!(
            at LOCK_AT, animate 1.0_f32 => 0.0, Easing::Spring { mass: 1.0, stiffness: 300.0, damping: 26.0 },
        ));
        let pad = 22. + 60. * lock;
        let (bx0, bx1) = (TEXT_X - pad, TEXT_X + mono_width(COORDS, 54.) + pad);
        let (by0, by1) = (coords_y - 54. - pad * 0.5, coords_y + 16. + pad * 0.5);
        let brackets = format!(
            "M{bx0} {}V{by0}H{}M{} {by0}H{bx1}V{}M{bx1} {}V{by1}H{}M{} {by1}H{bx0}V{}",
            by0 + 24., bx0 + 24., bx1 - 24., by0 + 24., by1 - 24., bx1 - 24., bx0 + 24., by1 - 24.
        );
        let lock_color = if t >= LOCK_AT { CYAN } else { TAN };

        fframes::svgr!(
            <g opacity={frame.animate(fframes::timeline!(at 4.9 => 5.2, animate 1.0_f32 => 0.0, Easing::EaseIn))}
               transform={frame.animate(fframes::timeline!(at 4.9 => 5.2, animate Transform::translate(0, 0) => Transform::translate(-80, 0), Easing::EaseIn))}>
                <text x={TEXT_X} y={TOP - size - 28.} font-family={MONO} font-size="30" font-weight="700" fill={CYAN} letter-spacing="2">{typed(WHO_LABEL, t, 0.45, 30.)}</text>
                {lines}
                <g opacity={ramp(t, 1.25, 0.25)}>
                    <text x={TEXT_X} y={coords_y} font-family={MONO} font-size="54" font-weight="700" fill={CREAM}>{scrambled_coords(t, frame.index)}</text>
                    <path d={brackets} fill="none" stroke={lock_color} stroke-width="4" opacity={ramp(t, 1.9, 0.3)} />
                </g>
                <text x={TEXT_X} y={coords_y + 92.} font-family={MONO} font-size="30" font-weight="500" fill={TAN}>{typed(HOME, t, 2.45, 34.)}</text>
                <text x={TEXT_X} y={coords_y + 138.} font-family={MONO} font-size="30" font-weight="500" fill={TAN}>{typed(AREA, t, 2.85, 40.)}</text>
            </g>
        )
    }
}
