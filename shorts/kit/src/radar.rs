//! A radar around a point (usually the badge): rings that draw themselves on, tick marks,
//! a crosshair, a sweep and blips that light up when the sweep passes them. It echoes the
//! radar inside the logo.
use crate::motion::ramp;
use crate::palette::CYAN;
use fframes::{Rotate, Svgr, Transform};

/// Ring radii as multiples of the inner radius `r`.
const RINGS: [f32; 3] = [1.18, 1.42, 1.66];
/// Sweep speed, degrees per second.
const SWEEP: f32 = 150.;
/// Blips: angle in degrees and distance as a multiple of `r`.
const BLIPS: [(f32, f32); 5] = [(35., 1.3), (140., 1.55), (215., 1.25), (300., 1.5), (95., 1.6)];

/// Outer radius of the radar drawn around an inner radius `r`.
pub fn outer_radius(r: f32) -> f32 {
    r * RINGS[2]
}

/// The radar centred at (`x`, `y`) around an inner radius `r` (the badge's radius).
/// `t` drives the sweep and draws the rings on during the first second of the video.
pub fn radar<'a>(t: f32, x: f32, y: f32, r: f32, opacity: f32) -> Svgr<'a> {
    if opacity <= 0.001 {
        return Svgr::empty();
    }
    let draw = 0.45 + 0.55 * ramp(t, 0., 0.9);
    let rings: Vec<Svgr> = RINGS
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let rr = r * k;
            let c = std::f32::consts::TAU * rr;
            let opacity = [0.55, 0.38, 0.24][i];
            fframes::svgr!(
                <circle cx={x} cy={y} r={rr} fill="none" stroke={CYAN} stroke-width="2"
                    stroke-opacity={opacity} stroke-dasharray={c} stroke-dashoffset={c * (1. - draw)}
                    transform={Transform { rotate: Rotate { angle: -90. + i as f64 * 40., origin: Some((x as f64, y as f64)) }, ..Default::default() }} />
            )
        })
        .collect();

    // Tick marks on the outer ring, every 10 degrees, longer at the quarters.
    let outer = outer_radius(r);
    let mut ticks = String::new();
    for i in 0..36 {
        let len = if i % 9 == 0 { 26. } else { 12. };
        let (s, c) = (i as f32 * 10.).to_radians().sin_cos();
        ticks += &format!(
            "M{:.1} {:.1}L{:.1} {:.1}",
            x + c * outer,
            y + s * outer,
            x + c * (outer + len),
            y + s * (outer + len)
        );
    }

    // The sweep: a fan of thin wedges fading behind the leading edge.
    let sweep = (t * SWEEP) % 360.;
    let wedges: Vec<Svgr> = (0..10)
        .map(|i| {
            let a0 = (sweep - i as f32 * 4.).to_radians();
            let a1 = (sweep - (i + 1) as f32 * 4.).to_radians();
            let d = format!(
                "M{x} {y}L{:.1} {:.1}A{outer} {outer} 0 0 0 {:.1} {:.1}Z",
                x + a0.cos() * outer,
                y + a0.sin() * outer,
                x + a1.cos() * outer,
                y + a1.sin() * outer
            );
            let o = 0.22 * (1. - i as f32 / 10.);
            fframes::svgr!(<path d={d} fill={CYAN} fill-opacity={o} />)
        })
        .collect();

    let blips: Vec<Svgr> = BLIPS
        .iter()
        .map(|(a, k)| {
            let since = (sweep - a).rem_euclid(360.);
            let glow = (1. - since / 200.).max(0.);
            let (s, c) = a.to_radians().sin_cos();
            let (bx, by) = (x + c * r * k, y + s * r * k);
            fframes::svgr!(
                <g opacity={glow}>
                    <circle cx={bx} cy={by} r={r * 0.035 + 4.} fill={CYAN} />
                    <circle cx={bx} cy={by} r={r * 0.08 + 8.} fill="none" stroke={CYAN} stroke-width="1.5" stroke-opacity="0.5" />
                </g>
            )
        })
        .collect();

    let cross = format!(
        "M{} {y}H{}M{x} {}V{}",
        x - outer - 40.,
        x + outer + 40.,
        y - outer - 40.,
        y + outer + 40.
    );

    fframes::svgr!(
        <g opacity={opacity}>
            {wedges}
            {rings}
            <path d={cross} stroke={CYAN} stroke-width="1.5" stroke-opacity="0.3" />
            <path d={ticks} stroke={CYAN} stroke-width="2" stroke-opacity="0.45" />
            {blips}
        </g>
    )
}
