//! 3. Missions: a drone flies down the column of task cards; each card unfolds at its
//! waypoint. The heading stands on the left under the badge.
use crate::video::{ARRIVALS, C3, C4, CORNER, TEXT_X, XF};
use esittely::copy::{MISSIONS_LABEL, MISSIONS_TITLE, TASKS};
use fframes::{
    Duration, FFramesContext, Frame, Overlap, Rotate, Scene, Svgr, Transform,
    animation::{Easing, KeyFramesAnimation},
};
use kit::{
    drone::{Drone, Flight, Pt, Route},
    motion::{ease_out, ramp, typed},
    palette::{BLACK, CREAM, CYAN, OLIVE, PINE, TAN},
    typography::{BODY, CONDENSED, MONO},
};

/// Waypoints of the drone route, down the left edge of the cards; each card hangs off one.
const WAYPOINTS: [Pt; 3] = [(900., 260.), (900., 515.), (900., 770.)];
const CARD_X: f32 = 980.;
const CARD_W: f32 = 770.;
const CARD_H: f32 = 225.;
/// The card's top edge sits this far above its waypoint.
const CARD_ABOVE: f32 = 55.;
/// The drone's image size on the route (the drone spans about 0.56 of it).
const DRONE_SIZE: f32 = 260.;
/// How much larger it is when it enters, close to the camera.
const DRONE_CLOSE: f32 = 3.0;
/// Speed past the waypoints, units/s: slow enough to read the card that opens.
const CRUISE: f32 = 140.;
/// When it has left the last waypoint and is gone, in scene seconds.
const GONE: f32 = 7.6;

/// Up from below the frame on the right (close to the camera, so large), arcing over to
/// come down into the first waypoint facing along the route, past the other two, out to the
/// left between the heading and the footer.
const ROUTE: [[Pt; 4]; 4] = [
    [(1500., 1500.), (1750., 360.), (900., 20.), WAYPOINTS[0]],
    [WAYPOINTS[0], (900., 360.), (825., 425.), WAYPOINTS[1]],
    [WAYPOINTS[1], (900., 615.), (825., 680.), WAYPOINTS[2]],
    [WAYPOINTS[2], (900., 860.), (760., 890.), (-300., 890.)],
];

pub struct Missions {
    /// The whole flight, from below the frame.
    flight: Flight,
    /// The drawn route, from the first waypoint on (the climb in is not drawn).
    trail: Route,
    /// Length of the climb in.
    climb: f32,
    /// One unfold spring per card, started at its arrival.
    unfold: [KeyFramesAnimation<f32>; 3],
}

impl std::fmt::Debug for Missions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Missions").finish()
    }
}

impl Missions {
    pub fn new() -> Self {
        let route = Route::new(&ROUTE);
        // It shoots in on the music's hit (scene second XF) and brakes hard into the first
        // waypoint, cruises past the waypoints on their downbeats without stopping, and
        // speeds away. The fast ends are about twice the average speed of their leg: faster
        // and the smooth distance curve would overshoot and run back.
        let enter = XF - 0.15;
        let climb = route.node_distance(1);
        let exit = route.length - route.node_distance(3);
        let flight = Flight::new(
            route,
            &[
                (enter, 0, 2.1 * climb / (ARRIVALS[0] - enter)),
                (ARRIVALS[0], 1, CRUISE),
                (ARRIVALS[1], 2, CRUISE),
                (ARRIVALS[2], 3, CRUISE),
                (GONE, 4, 2.1 * exit / (GONE - ARRIVALS[2])),
            ],
            6.,
        );
        let spring = Easing::Spring { mass: 1.0, stiffness: 110.0, damping: 17.0 };
        let unfold = ARRIVALS.map(|a| fframes::timeline!(at a, animate 0.0_f32 => 1.0, spring));
        Self { flight, trail: Route::new(&ROUTE[1..]), climb, unfold }
    }

    fn card<'a>(&'a self, frame: &Frame, i: usize, t: f32) -> Svgr<'a> {
        let (wx, wy) = WAYPOINTS[i];
        let a = ARRIVALS[i];
        let (title, line1, line2) = TASKS[i];
        let p = frame.animate(&self.unfold[i]);
        let top = wy - CARD_ABOVE;

        // Waypoint marker: an outlined diamond that fills when the drone arrives.
        let reached = t >= a;
        let pulse = ramp(t, a, 0.7);
        let pulse_o = if reached { 1. - pulse } else { 0. };
        let (marker_fill, marker_stroke) = if reached { (CYAN, CYAN) } else { (BLACK, TAN) };

        // Corner brackets grow from the waypoint out to the card.
        let x0 = wx + (CARD_X - wx) * p;
        let x1 = wx + (CARD_X + CARD_W - wx) * p;
        let y0 = wy + (top - wy) * p;
        let y1 = wy + (top + CARD_H - wy) * p;
        let arm = 36. * p.min(1.);
        let corners = format!(
            "M{x0} {}V{y0}H{}M{} {y0}H{x1}V{}M{x1} {}V{y1}H{}M{} {y1}H{x0}V{}",
            y0 + arm, x0 + arm, x1 - arm, y0 + arm, y1 - arm, x1 - arm, x0 + arm, y1 - arm
        );
        let shown = if reached { 1. } else { 0. };

        let tx = CARD_X + 40.;
        let title_in = ramp(t, a + 0.35, 0.35);
        let line1_in = ramp(t, a + 0.5, 0.3);
        let line2_in = ramp(t, a + 0.58, 0.3);
        let panel = ramp(t, a + 0.2, 0.35);
        let code = format!("WP-0{}", i + 1);

        fframes::svgr!(
            <g>
                <g opacity={ramp(t, 0.3, 0.5)}>
                <circle cx={wx} cy={wy} r={16. + 50. * pulse} fill="none" stroke={CYAN} stroke-width="3" opacity={pulse_o} />
                <rect x={wx - 13.} y={wy - 13.} width="26" height="26" fill={marker_fill} stroke={marker_stroke} stroke-width="3"
                    transform={Transform { rotate: Rotate { angle: 45., origin: Some((wx as f64, wy as f64)) }, ..Default::default() }} />
                </g>
                <g opacity={shown}>
                    <rect x={CARD_X} y={top} width={CARD_W} height={CARD_H} rx="6" fill={PINE} fill-opacity={0.88 * panel}
                        stroke={OLIVE} stroke-width="2" stroke-opacity={panel} />
                    <path d={format!("M{} {wy}H{x0}", wx + 16.)} stroke={CYAN} stroke-width="2" stroke-opacity="0.7" />
                    <path d={corners} fill="none" stroke={CYAN} stroke-width="4" />
                    <text x={tx} y={top + 46.} font-family={MONO} font-size="24" font-weight="700" fill={CYAN} letter-spacing="2">{typed(&code, t, a + 0.3, 25.)}</text>
                    <text x={tx - 30. * (1. - ease_out(title_in))} y={top + 112.} opacity={title_in} font-family={CONDENSED} font-size="64" font-weight="700" fill={CREAM} letter-spacing="1">{title}</text>
                    <text x={tx} y={top + 160. + 12. * (1. - line1_in)} opacity={line1_in * 0.9} font-family={BODY} font-size="34" font-weight="500" fill={CREAM}>{line1}</text>
                    <text x={tx} y={top + 202. + 12. * (1. - line2_in)} opacity={line2_in * 0.9} font-family={BODY} font-size="34" font-weight="500" fill={CREAM}>{line2}</text>
                </g>
            </g>
        )
    }
}

impl Scene for Missions {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(C4 - C3)
    }

    fn overlap(&self) -> Overlap {
        Overlap::Previous(XF)
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let flown = self.flight.distance(t);
        let cards: Vec<Svgr> = (0..3).map(|i| self.card(&frame, i, t)).collect();
        // Large while it climbs in from below, its flying size from the first waypoint on.
        let close = (1. - flown / self.climb).max(0.).powf(1.2);
        let size = DRONE_SIZE * (1. + DRONE_CLOSE * close);
        let flyer = (flown < self.flight.route.length - 1.).then(|| {
            Drone::shared_4k().svg(t, self.flight.position(t), size, self.flight.pose(t), 1.)
        });
        // The heading stands under the corner badge.
        let (_, badge_y, badge_size) = CORNER;
        let label_y = badge_y + badge_size / 2. + 110.;

        fframes::svgr!(
            <g opacity={frame.animate(fframes::timeline!(at 8.05 => 8.35, animate 1.0_f32 => 0.0, Easing::EaseIn))}>
                <g opacity={frame.animate(fframes::timeline!(at 0.35 => 0.7, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.35, animate Transform::translate(0, 30) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 150.0, damping: 18.0 }))}>
                    <text x={TEXT_X} y={label_y} font-family={MONO} font-size="26" font-weight="700" fill={CYAN} letter-spacing="2">{MISSIONS_LABEL}</text>
                    <text x={TEXT_X - 3.} y={label_y + 96.} font-family={CONDENSED} font-size="104" font-weight="700" fill={CREAM}>{MISSIONS_TITLE}</text>
                </g>

                // Planned route (dashed) and the flown part (solid).
                <path d={self.trail.d.as_str()} fill="none" stroke={TAN} stroke-width="3" stroke-dasharray="14 12"
                    stroke-opacity={frame.animate(fframes::timeline!(at 0.3 => 0.8, animate 0.0_f32 => 0.45, Easing::EaseOut))} />
                <path d={self.trail.d.as_str()} fill="none" stroke={CYAN} stroke-width="5" stroke-linecap="round"
                    stroke-dasharray={self.trail.length} stroke-dashoffset={(self.trail.length - (flown - self.climb).max(0.)).max(0.)} />
                {cards}
                {flyer}
            </g>
        )
    }
}
