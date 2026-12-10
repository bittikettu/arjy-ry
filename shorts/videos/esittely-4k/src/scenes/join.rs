//! 4. Join: the call to action beside the badge; the drone flies over the badge on the
//! final hit.
use crate::video::{BADGE_X, C4, END, JOIN_HIT as HIT, TEXT_X, XF};
use esittely::copy::{BUTTON, JOIN_TITLE, URL};
use fframes::{
    Duration, FFramesContext, Frame, Overlap, Scale, Scene, Svgr, Transform, animation::Easing,
};
use kit::{
    drone::{Drone, Flight, Route},
    hud::GLOW,
    motion::{ramp, typed},
    palette::{BLACK, CREAM, CYAN, TAN},
    typography::{CONDENSED, MONO, STENCIL, font},
};
use std::sync::OnceLock;

#[derive(Debug)]
pub struct Join {
    /// Width of "LIITY" at the title size, to set "MUKAAN" after it.
    first_width: OnceLock<f32>,
    /// The drone flies over the badge on the music's final hit.
    flyover: Flight,
}

const TITLE_SIZE: usize = 116;
const TITLE_GAP: f32 = 34.;
const TITLE_Y: f32 = 440.;
/// The button, under the title.
const BUTTON_Y: f32 = 520.;
const BUTTON_W: f32 = 620.;
const BUTTON_H: f32 = 116.;
const URL_Y: f32 = 730.;
/// The sheen crosses the button on these downbeats (scene seconds); the last is the final hit.
const SHEENS: [f32; 3] = [2.4, 4.4, HIT];
/// The flyover's speed, units/s: even, so it is over the badge on the hit.
const FLYOVER_SPEED: f32 = 1250.;

impl Join {
    pub fn new() -> Self {
        // In along the top edge above the title, over the top of the badge, out down the
        // right edge.
        let route = Route::new(&[
            [(-250., 140.), (400., 40.), (1000., 200.), (BADGE_X, 330.)],
            [(BADGE_X, 330.), (1840., 460.), (2000., 700.), (2200., 950.)],
        ]);
        let (to_badge, after) = (route.node_distance(1), route.length - route.node_distance(1));
        let v = FLYOVER_SPEED;
        Self {
            first_width: OnceLock::new(),
            flyover: Flight::new(route, &[(HIT - to_badge / v, 0, v), (HIT, 1, v), (HIT + after / v, 2, v)], 0.),
        }
    }

    fn first_width<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> f32 {
        if let Some(w) = self.first_width.get() {
            return *w;
        }
        match frame.text_width(ctx, font(STENCIL, TITLE_SIZE, 400), JOIN_TITLE.0) {
            Some(w) => *self.first_width.get_or_init(|| w as f32),
            None => 300.,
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
        let second_x = TEXT_X + self.first_width(&mut frame, ctx) + TITLE_GAP;
        let glow = 0.55 + 0.25 * (t * 2.4).sin();
        // The latest sheen that has started crosses the button and leaves it fully.
        let sheen_start = SHEENS.iter().rev().find(|s| t >= **s).copied().unwrap_or(SHEENS[0]);
        let sheen_x = TEXT_X - 200. + (BUTTON_W + 220.) * ramp(t, sheen_start, 0.75);
        let url_typed = typed(URL, t, 2.4, 30.);
        // The button springs up from 85 % around its centre.
        let (bcx, bcy) = (TEXT_X + BUTTON_W / 2., BUTTON_Y + BUTTON_H / 2.);
        let grow = frame.animate(&fframes::timeline!(at 1.9, animate 0.85_f32 => 1.0, Easing::Spring { mass: 1.0, stiffness: 220.0, damping: 14.0 }));
        let button_t = Transform {
            translate_x: (bcx * (1. - grow)) as f64,
            translate_y: (bcy * (1. - grow)) as f64,
            scale: Scale::from(grow as f64),
            ..Default::default()
        };

        let flown = self.flyover.distance(t);
        let flyover = (flown > 0. && flown < self.flyover.route.length).then(|| {
            Drone::shared_4k().svg(t, self.flyover.position(t), 400., self.flyover.pose(t), 1.)
        });

        fframes::svgr!(
            <g>
                <defs>
                    <clipPath id="button"><rect x={TEXT_X} y={BUTTON_Y} width={BUTTON_W} height={BUTTON_H} rx="12" /></clipPath>
                    <linearGradient id="sheen" x1="0" y1="0" x2="1" y2="0">
                        <stop offset="0" stop-color="#FFFFFF" stop-opacity="0" />
                        <stop offset="0.5" stop-color="#FFFFFF" stop-opacity="0.55" />
                        <stop offset="1" stop-color="#FFFFFF" stop-opacity="0" />
                    </linearGradient>
                </defs>

                // "LIITY" and "MUKAAN" slide in from opposite sides.
                <g opacity={frame.animate(fframes::timeline!(at 0.65 => 0.9, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.65, animate Transform::translate(-90, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 180.0, damping: 20.0 }))}>
                    <text x={TEXT_X} y={TITLE_Y} font-family={STENCIL} font-size={TITLE_SIZE} font-weight="400" fill={CREAM}>{JOIN_TITLE.0}</text>
                </g>
                <g opacity={frame.animate(fframes::timeline!(at 0.75 => 1.0, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.75, animate Transform::translate(90, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 180.0, damping: 20.0 }))}>
                    <text x={second_x} y={TITLE_Y} font-family={STENCIL} font-size={TITLE_SIZE} font-weight="400" fill={CYAN}>{JOIN_TITLE.1}</text>
                </g>

                // The button springs up, glows and catches the light.
                <g opacity={frame.animate(fframes::timeline!(at 1.9 => 2.1, animate 0.0_f32 => 1.0, Easing::EaseOut))} transform={button_t}>
                    <rect x={TEXT_X + 10.} y={BUTTON_Y + 10.} width={BUTTON_W - 20.} height={BUTTON_H - 20.} rx="12" fill={CYAN} filter={GLOW} opacity={glow} />
                    <rect x={TEXT_X} y={BUTTON_Y} width={BUTTON_W} height={BUTTON_H} rx="12" fill={CYAN} />
                    <g clip-path="url(#button)">
                        <rect x={sheen_x} y={BUTTON_Y} width="200" height={BUTTON_H} fill="url(#sheen)" />
                    </g>
                    <text x={bcx} y={BUTTON_Y + 78.} font-family={CONDENSED} font-size="62" font-weight="700" fill={BLACK} text-anchor="middle" letter-spacing="3">{BUTTON}</text>
                </g>

                <text x={TEXT_X} y={URL_Y} font-family={MONO} font-size="32" font-weight="500" fill={TAN}>{url_typed}</text>
                {flyover}
            </g>
        )
    }
}
