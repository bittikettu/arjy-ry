//! 4. Join: who can join, the button and the site address; a last flash on the final hit.
use crate::video::{C4, END, FINAL_HIT, XF};
use fframes::{
    Duration, FFramesContext, Frame, Overlap, Scale, Scene, Svgr, Transform,
    animation::Easing,
};
use kit::{
    CX,
    drone::{Drone, Flight, Route},
    hud::GLOW,
    motion::{ramp, typed},
    palette::{BLACK, CREAM, CYAN, TAN},
    typography::{BODY, CONDENSED, MONO, STENCIL, font, mono_width},
};
use std::sync::OnceLock;

#[derive(Debug)]
pub struct Join {
    /// Widths of "LIITY" and "MUKAAN" at the title size, to centre the pair.
    widths: OnceLock<(f32, f32)>,
    /// The drone flies over the badge on the music's final hit.
    flyover: Flight,
}

const TITLE_SIZE: usize = 116;
const TITLE_GAP: f32 = 34.;
const URL: &str = "bittikettu.github.io/arjy-ry";
/// The sheen crosses the button on these downbeats (scene seconds).
const SHEENS: [f32; 3] = [2.4, 4.4, FINAL_HIT - C4 + XF];
/// The final hit in scene seconds: the drone is over the badge then.
const HIT: f32 = FINAL_HIT - C4 + XF;

impl Join {
    pub fn new() -> Self {
        Self {
            widths: OnceLock::new(),
            // At an even speed, so it is over the badge on the hit.
            flyover: Flight::new(
                Route::new(&[[(-260., 640.), (250., 330.), (800., 300.), (1340., 430.)]]),
                &[(HIT - 0.8, 0, 1250.), (HIT + 0.8, 1, 1250.)],
                0.,
            ),
        }
    }

    fn widths<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> (f32, f32) {
        if let Some(w) = self.widths.get() {
            return *w;
        }
        let f = font(STENCIL, TITLE_SIZE, 400);
        match (frame.text_width(ctx, f, "LIITY"), frame.text_width(ctx, f, "MUKAAN")) {
            (Some(a), Some(b)) => *self.widths.get_or_init(|| (a as f32, b as f32)),
            _ => (300., 420.),
        }
    }
}

impl Scene for Join {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(END - C4)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(XF)
    }

    fn render_frame<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let (w1, w2) = self.widths(&mut frame, ctx);
        // "LIITY" and "MUKAAN" slide in from opposite sides and meet in the middle.
        let left_x = CX - (w1 + w2 + TITLE_GAP) / 2.;
        let right_x = left_x + w1 + TITLE_GAP;
        let glow = 0.55 + 0.25 * (t * 2.4).sin();
        // The latest sheen that has started crosses the button and leaves it fully.
        let sheen_start = SHEENS.iter().rev().find(|s| t >= **s).copied().unwrap_or(SHEENS[0]);
        let sheen_x = -200. + 1100. * ramp(t, sheen_start, 0.75);
        let url_typed = typed(URL, t, 2.4, 30.);

        let flown = self.flyover.distance(t);
        let flyover = (flown > 0. && flown < self.flyover.route.length).then(|| {
            Drone::shared().svg(t, self.flyover.position(t), 440., self.flyover.pose(t), 1.)
        });

        fframes::svgr!(
            <g>
                <defs>
                    <clipPath id="button"><rect x="230" y="1300" width="620" height="116" rx="12" /></clipPath>
                    <linearGradient id="sheen" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0" stop-color="#FFFFFF" stop-opacity="0" />
                        <stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.55" />
                        <stop offset="1" stop-color="#FFFFFF" stop-opacity="0" />
                    </linearGradient>
                </defs>

                <g opacity={frame.animate(fframes::timeline!(at 0.65 => 0.9, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.65, animate Transform::translate(-90, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 180.0, damping: 20.0 }))}>
                    <text x={left_x} y="1110" font-family={STENCIL} font-size={TITLE_SIZE} font-weight="400" fill={CREAM}>"LIITY"</text>
                </g>
                <g opacity={frame.animate(fframes::timeline!(at 0.75 => 1.0, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.75, animate Transform::translate(90, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 180.0, damping: 20.0 }))}>
                    <text x={right_x} y="1110" font-family={STENCIL} font-size={TITLE_SIZE} font-weight="400" fill={CYAN}>"MUKAAN"</text>
                </g>

/*                <g opacity={frame.animate(fframes::timeline!(at 1.2 => 1.5, animate 0.0_f32 => 0.9, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 1.2 => 1.6, animate Transform::translate(0, 20) => Transform::translate(0, 0), Easing::EaseOut))}>
                    <text x="540" y="1196" font-family={BODY} font-size="40" font-weight="500" fill={CREAM} text-anchor="middle">"Jäseneksi pääsee jokainen vähintään"</text>
                </g>
                <g opacity={frame.animate(fframes::timeline!(at 1.3 => 1.6, animate 0.0_f32 => 0.9, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 1.3 => 1.7, animate Transform::translate(0, 20) => Transform::translate(0, 0), Easing::EaseOut))}>
                    <text x="540" y="1248" font-family={BODY} font-size="40" font-weight="500" fill={CREAM} text-anchor="middle">"18-vuotias Suomen kansalainen."</text>
                </g>
                */

                // The button springs up, glows and catches the light.
                <g opacity={frame.animate(fframes::timeline!(at 1.9 => 2.1, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 1.9, animate Transform { translate_x: 540. * 0.15, translate_y: 1358. * 0.15, scale: Scale::from(0.85), ..Default::default() } => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 220.0, damping: 14.0 }))}>
                    <rect x="240" y="1310" width="600" height="96" rx="12" fill={CYAN} filter={GLOW} opacity={glow} />
                    <rect x="230" y="1300" width="620" height="116" rx="12" fill={CYAN} />
                    <g clip-path="url(#button)">
                        <rect x={sheen_x} y="1300" width="200" height="116" fill="url(#sheen)" />
                    </g>
                    <text x="540" y="1378" font-family={CONDENSED} font-size="62" font-weight="700" fill={BLACK} text-anchor="middle" letter-spacing="3">"LIITY JÄSENEKSI"</text>
                </g>

                <text x={CX - mono_width(URL, 32.) / 2.} y="1490" font-family={MONO} font-size="32" font-weight="500" fill={TAN}>{url_typed}</text>
                {flyover}
            </g>
        )
    }
}
