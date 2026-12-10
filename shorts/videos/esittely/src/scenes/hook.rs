//! 1. Hook: the badge locks on (drawn by the video), the name is scanned in.
use crate::video::C2;
use fframes::{Duration, FFramesContext, Frame, Scene, Svgr, Transform, animation::Easing};
use kit::{
    CX,
    hud::GLOW,
    motion::{cursor_on, typed},
    palette::{CREAM, CYAN, OLIVE, TAN},
    typography::{CONDENSED, MONO, STENCIL, mono_width},
};

#[derive(Debug)]
pub struct Hook;

const TELEMETRY: &str = "KOHDE LUKITTU // 62°47'N 22°50'E";

impl Scene for Hook {
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(C2)
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let tx = CX - mono_width(TELEMETRY, 28.) / 2.;
        let typed_telemetry = typed(TELEMETRY, t, 0.0, 34.);
        let cursor_x = tx + mono_width(&typed_telemetry, 28.) + 4.;
        let cursor = cursor_on(TELEMETRY, t, 0.0, 34.).then(|| {
            fframes::svgr!(<rect x={cursor_x} y="356" width="15" height="30" fill={CYAN} />)
        });
        // A rule under the squad name grows out from the centre.
        let rule = frame.animate(&fframes::timeline!(at 1.5 => 2.2, animate 0.5_f32 => 380.0, Easing::EaseInOut));

        fframes::svgr!(
            <g opacity={frame.animate(fframes::timeline!(at C2 - 0.35 => C2 - 0.05, animate 1.0_f32 => 0.0, Easing::EaseIn))}
               transform={frame.animate(fframes::timeline!(at C2 - 0.35 => C2 - 0.05, animate Transform::translate(0, 0) => Transform::translate(0, -50), Easing::EaseIn))}>
                <defs>
                    <clipPath id="scan">
                        <rect x="0" y="1150" height="320"
                            width={frame.animate(fframes::timeline!(at 0.65 => 1.35, animate 1.0_f32 => 1080.0, Easing::EaseInOut))} />
                    </clipPath>
                </defs>

                // Telemetry typed above the badge.
                <text x={tx} y="380" font-family={MONO} font-size="28" font-weight="500" fill={CYAN}>{typed_telemetry}</text>
                {cursor}

                // The name, revealed by a scan line moving across it.
                <g clip-path="url(#scan)">
                    <text x="540" y="1350" font-family={STENCIL} font-size="210" font-weight="400" fill={CYAN} text-anchor="middle" letter-spacing="4">"ÄRJY RY"</text>
                </g>
                <g opacity={frame.animate(fframes::timeline!(at 0.6 => 0.7, animate 0.0_f32 => 1.0, Easing::EaseOut, at 1.3 => 1.6, animate 1.0_f32 => 0.0, Easing::EaseIn))}
                   transform={frame.animate(fframes::timeline!(at 0.65 => 1.35, animate Transform::translate(1, 0) => Transform::translate(1080, 0), Easing::EaseInOut))}>
                    <rect x="-10" y="1150" width="20" height="240" fill={CYAN} filter={GLOW} />
                    <rect x="-2" y="1150" width="4" height="240" fill={CREAM} />
                </g>

                <g opacity={frame.animate(fframes::timeline!(at 1.35 => 1.7, animate 0.0_f32 => 1.0, Easing::EaseOut))}
                   transform={frame.animate(fframes::timeline!(at 1.35, animate Transform::translate(0, 30) => Transform::translate(0, 0), Easing::Spring { mass: 1.0, stiffness: 150.0, damping: 18.0 }))}>
                    <text x="540" y="1445" font-family={CONDENSED} font-size="64" font-weight="700" fill={TAN} text-anchor="middle" letter-spacing="3">"ETELÄ-POHJANMAA SUPPORT SQUAD"</text>
                </g>
                <rect x={CX - rule} y="1478" width={2. * rule} height="3" fill={OLIVE} />
            </g>
        )
    }
}
