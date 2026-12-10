//! 2. Who: Etelä-Pohjanmaan maakuntakomppanian tukiyhdistys, home in Seinäjoki.
use crate::video::{C2, C3, XF};
use fframes::{
    Duration, FFramesContext, Frame, Overlap, Scene, Svgr, Transform, animation::Easing,
};
use kit::{
    W,
    motion::{ease_out, ramp, typed},
    palette::{CREAM, CYAN, TAN},
    typography::{CONDENSED, MONO, font, mono_width},
};
use std::sync::OnceLock;

#[derive(Debug, Default)]
pub struct Who {
    /// Font size at which the longest line fits the text column.
    size: OnceLock<usize>,
}

const LINES: [(&str, &str); 3] = [
    ("Etelä-Pohjanmaan", CREAM),
    ("maakuntakomppanian", CYAN),
    ("tukiyhdistys", CREAM),
];
const COORDS: &str = "62°47'N 22°50'E";
const HOME: &str = "KOTIPAIKKA: SEINÄJOKI";
const AREA: &str = "TOIMINTA-ALUE: ETELÄ-POHJANMAA, POHJANMAA";
const LABEL: &str = "// KUKA OLEMME";
const TEXT_X: f32 = 120.;
/// The coordinates settle at this scene second; the brackets then close on them.
const LOCK_AT: f32 = 2.25;

impl Who {
    fn size<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> usize {
        if let Some(size) = self.size.get() {
            return *size;
        }
        let mut size = 118;
        loop {
            match frame.text_width(ctx, font(CONDENSED, size, 700), LINES[1].0) {
                Some(w) if w as f32 > W - 2. * TEXT_X && size > 60 => size -= 2,
                Some(_) => return *self.size.get_or_init(|| size),
                None => return size,
            }
        }
    }
}

/// The coordinates scrambling, then settling digit by digit, left to right.
fn scrambled(t: f32, frame_index: usize) -> String {
    let mut digit = 0;
    COORDS
        .chars()
        .map(|c| {
            if !c.is_ascii_digit() {
                return c;
            }
            let settle = 1.55 + digit as f32 * 0.08;
            digit += 1;
            if t >= settle {
                c
            } else {
                let seed = (frame_index / 2) as u32 * 31 + digit as u32 * 17;
                char::from(b'0' + (seed.wrapping_mul(2654435761) >> 13) as u8 % 10)
            }
        })
        .collect()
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
        let top = 1010.;

        // Each line rises out of its own slot, one after another.
        let lines: Vec<Svgr> = LINES
            .iter()
            .enumerate()
            .map(|(i, (text, color))| {
                let y = top + i as f32 * gap;
                let e = ease_out(ramp(t, 0.75 + i as f32 * 0.13, 0.5));
                let id = format!("who-line-{i}");
                let clip = format!("url(#{id})");
                fframes::svgr!(
                    <g>
                        <defs><clipPath id={id}><rect x="0" y={y - size} width={W} height={size * 1.25} /></clipPath></defs>
                        <g clip-path={clip}>
                            <text x={TEXT_X} y={y + size * (1. - e)} font-family={CONDENSED} font-size={size} font-weight="700" fill={*color}>{*text}</text>
                        </g>
                    </g>
                )
            })
            .collect();

        let coords_y = top + 2. * gap + 150.;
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
                <text x={TEXT_X} y={top - size - 28.} font-family={MONO} font-size="30" font-weight="700" fill={CYAN} letter-spacing="2">{typed(LABEL, t, 0.45, 30.)}</text>
                {lines}
                <g opacity={ramp(t, 1.25, 0.25)}>
                    <text x={TEXT_X} y={coords_y} font-family={MONO} font-size="54" font-weight="700" fill={CREAM}>{scrambled(t, frame.index)}</text>
                    <path d={brackets} fill="none" stroke={lock_color} stroke-width="4" opacity={ramp(t, 1.9, 0.3)} />
                </g>
                <text x={TEXT_X} y={coords_y + 100.} font-family={MONO} font-size="30" font-weight="500" fill={TAN}>{typed(HOME, t, 2.45, 34.)}</text>
                <text x={TEXT_X} y={coords_y + 148.} font-family={MONO} font-size="30" font-weight="500" fill={TAN}>{typed(AREA, t, 2.85, 40.)}</text>
            </g>
        )
    }
}
