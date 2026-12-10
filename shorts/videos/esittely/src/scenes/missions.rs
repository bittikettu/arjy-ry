//! 3. Missions: a drone flies the route; each task card unfolds at its waypoint.
use crate::video::{C3, C4, XF};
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

/// Waypoints of the drone route; each task card hangs off one.
const WAYPOINTS: [Pt; 3] = [(150., 550.), (150., 880.), (150., 1210.)];
/// When the drone reaches each waypoint, in scene seconds: the downbeats at global 9.65,
/// 11.65 and 13.65 s.
const ARRIVALS: [f32; 3] = [1.4, 3.4, 5.4];
const CARD_X: f32 = 230.;
const CARD_W: f32 = 760.;
const CARD_H: f32 = 270.;
/// The card's top edge sits this far above its waypoint.
const CARD_ABOVE: f32 = 60.;
/// The drone's image size on the route, px (the drone spans about 170 px of it).
const DRONE_SIZE: f32 = 300.;
/// How much larger it is when it enters, close to the camera.
const DRONE_CLOSE: f32 = 3.0;
/// Speed past the waypoints, px/s: slow enough to read the card that opens.
const CRUISE: f32 = 140.;

const TASKS: [(&str, &str, &str); 3] = [
    // Only the Defence Forces and MPK give military training (laki vapaaehtoisesta
    // maanpuolustuksesta), so no card may say the association trains anyone.
    ("KALUSTO", "Drone- ja taktiikkavälineitä", "maakuntakomppanialle."),
    ("TAPAHTUMAT", "Kuntoilua, kilpailuja,", "retkeilyä ja esitelmiä."),
    ("YHDYSSITEENÄ", "Pidämme jäsenet yhteydessä", "toisiinsa."),
];

/// Up from below the frame (close to the camera, so large), arcing over to come down into
/// the first waypoint already facing along the route, past the other two, out at the bottom
/// right below the cards.
const ROUTE: [[Pt; 4]; 4] = [
    [(700., 2500.), (1000., 700.), (150., 250.), WAYPOINTS[0]],
    [WAYPOINTS[0], (150., 680.), (60., 760.), WAYPOINTS[1]],
    [WAYPOINTS[1], (150., 1010.), (60., 1090.), WAYPOINTS[2]],
    [WAYPOINTS[2], (150., 1600.), (260., 1660.), (1220., 1650.)],
];

pub struct Missions {
    /// The whole flight, from below the frame.
    flight: Flight,
    /// The drawn route, from the first waypoint on (the climb in is not drawn).
    trail: Route,
    /// Length of the climb in, px.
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
        // Time, route node and speed (px/s) there. It shoots in on the music's hit (scene
        // second XF) and brakes hard into the first waypoint, cruises past the waypoints on
        // their downbeats without stopping, and speeds away at the end.
        let flight = Flight::new(
            Route::new(&ROUTE),
            &[
                (XF - 0.15, 0, 3200.),
                (ARRIVALS[0], 1, CRUISE),
                (ARRIVALS[1], 2, CRUISE),
                (ARRIVALS[2], 3, CRUISE),
                (7.6, 4, 1500.),
            ],
            6.,
        );
        let spring = Easing::Spring { mass: 1.0, stiffness: 110.0, damping: 17.0 };
        let unfold = ARRIVALS.map(|a| fframes::timeline!(at a, animate 0.0_f32 => 1.0, spring));
        Self {
            flight,
            trail: Route::new(&ROUTE[1..]),
            climb: Route::new(&ROUTE[..1]).length,
            unfold,
        }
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
        let arm = 40. * p.min(1.);
        let corners = format!(
            "M{x0} {}V{y0}H{}M{} {y0}H{x1}V{}M{x1} {}V{y1}H{}M{} {y1}H{x0}V{}",
            y0 + arm, x0 + arm, x1 - arm, y0 + arm, y1 - arm, x1 - arm, x0 + arm, y1 - arm
        );
        let shown = if reached { 1. } else { 0. };

        let tx = CARD_X + 44.;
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
                    <text x={tx} y={top + 54.} font-family={MONO} font-size="26" font-weight="700" fill={CYAN} letter-spacing="2">{typed(&code, t, a + 0.3, 25.)}</text>
                    <text x={tx - 30. * (1. - ease_out(title_in))} y={top + 130.} opacity={title_in} font-family={CONDENSED} font-size="76" font-weight="700" fill={CREAM} letter-spacing="1">{title}</text>
                    <text x={tx} y={top + 188. + 14. * (1. - line1_in)} opacity={line1_in * 0.9} font-family={BODY} font-size="38" font-weight="500" fill={CREAM}>{line1}</text>
                    <text x={tx} y={top + 236. + 14. * (1. - line2_in)} opacity={line2_in * 0.9} font-family={BODY} font-size="38" font-weight="500" fill={CREAM}>{line2}</text>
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
            Drone::shared().svg(t, self.flight.position(t), size, self.flight.pose(t), 1.)
        });

        fframes::svgr!(
            <g opacity={frame.animate(fframes::timeline!(at 8.05 => 8.35, animate 1.0_f32 => 0.0, Easing::EaseIn))}>
                // Heading beside the corner badge.
                <g opacity={frame.animate(fframes::timeline!(at 0.35 => 0.7, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 0.35, animate Transform::translate(40, 0) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 150.0, damping: 18.0 }))}>
                    <text x="290" y="300" font-family={MONO} font-size="26" font-weight="700" fill={CYAN} letter-spacing="2">"// TEHTÄVÄT"</text>
                    <text x="288" y="384" font-family={CONDENSED} font-size="92" font-weight="700" fill={CREAM}>"MITÄ TEEMME"</text>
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
