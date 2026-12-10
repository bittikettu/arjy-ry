//! The official badge (virallinen tunnus, `img/arjy-logo.png`) and the ring that bursts off
//! it when it lands.
use crate::palette::{BLACK, CYAN};
use fframes::{FFramesContext, Svgr};

/// The badge in the brand media.
pub const LOGO: &str = "arjy-logo.png";

/// The badge centred at (`x`, `y`), `size` px across, on a cyan rim.
pub fn badge<'a>(ctx: &FFramesContext<'a, '_>, x: f32, y: f32, size: f32, opacity: f32) -> Svgr<'a> {
    let Some(logo) = ctx.get_image(LOGO) else { return Svgr::empty() };
    let r = size / 2.;
    fframes::svgr!(
        <g opacity={opacity}>
            <circle cx={x} cy={y} r={r + 4.} fill={BLACK} stroke={CYAN} stroke-width="3" stroke-opacity="0.75" />
            <image href={logo.href()} x={x - r} y={y - r} width={size} height={size} />
        </g>
    )
}

/// A ring bursting outward from radius `r` at (`x`, `y`). `progress` runs 0..1 (animate it
/// with ease-out over about a second); nothing is drawn at 0.
pub fn shockwave<'a>(x: f32, y: f32, r: f32, progress: f32) -> Svgr<'a> {
    if progress <= 0. || progress >= 1. {
        return Svgr::empty();
    }
    let opacity = (1. - progress) * (progress * 12.).min(1.);
    fframes::svgr!(
        <circle cx={x} cy={y} r={r + 300. * progress} fill="none" stroke={CYAN}
            stroke-width={3. + 6. * (1. - progress)} opacity={opacity} />
    )
}
