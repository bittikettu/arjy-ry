use crate::scenes::{Hook, Join, Missions, Who};
use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Scene, Scenes, Svgr, Video,
    animation::{Easing, KeyFramesAnimation},
};
use kit::{LANDSCAPE, badge, hud::Hud, motion, radar};

pub use esittely::cues::*;

/// The badge's place beside the text in the hook, `Who` and `Join`: the right third, where
/// the website's front page has it.
pub const BADGE_X: f32 = 1420.;
pub const BADGE_Y: f32 = 540.;
/// The left edge of the text column, and how wide it may be next to the badge's radar.
pub const TEXT_X: f32 = 170.;
/// The badge as a corner mark above the heading during `Missions`.
pub const CORNER: (f32, f32, f32) = (290., 400., 240.);

pub struct Esittely4k {
    hook: Hook,
    who: Who,
    missions: Missions,
    join: Join,
    hud: Hud,
    logo_x: KeyFramesAnimation<f32>,
    logo_y: KeyFramesAnimation<f32>,
    logo_size: KeyFramesAnimation<f32>,
    radar: KeyFramesAnimation<f32>,
    shockwave: KeyFramesAnimation<f32>,
}

impl std::fmt::Debug for Esittely4k {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Esittely4k").finish()
    }
}

impl Esittely4k {
    pub fn new() -> Self {
        // The badge: beside the name in the hook, smaller beside `Who`, a corner mark above
        // the heading in `Missions`, back beside the call to action. Each move lands on a hit.
        let (cx, cy, cs) = CORNER;
        let logo_x = fframes::timeline!(
            at C3 - 0.5 => C3, animate BADGE_X => cx, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate cx => BADGE_X, Easing::EaseInOut,
        );
        let logo_y = fframes::timeline!(
            at C3 - 0.5 => C3, animate BADGE_Y => cy, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate cy => BADGE_Y, Easing::EaseInOut,
        );
        let logo_size = fframes::timeline!(
            at C2 - 0.3 => C2 + 0.3, animate 480.0_f32 => 380.0, Easing::EaseInOut,
            at C3 - 0.5 => C3, animate 380.0_f32 => cs, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate cs => 440.0, Easing::EaseInOut,
        );
        let radar = fframes::timeline!(
            at C3 - 0.5 => C3 - 0.15, animate 1.0_f32 => 0.0, Easing::EaseIn,
            at C4 - 0.3 => C4 + 0.3, animate 0.0_f32 => 1.0, Easing::EaseOut,
        );
        // A ring bursts off the badge when it lands: in the hook, before the call to action
        // and on the final hit.
        let shockwave = fframes::timeline!(
            at 0.15 => 1.1, animate 0.0_f32 => 1.0, Easing::EaseOut,
            at C4 => C4 + 0.95, animate 0.0_f32 => 1.0, Easing::EaseOut,
            at FINAL_HIT => FINAL_HIT + 0.95, animate 0.0_f32 => 1.0, Easing::EaseOut,
        );

        Self {
            hook: Hook::default(),
            who: Who::default(),
            missions: Missions::new(),
            join: Join::new(),
            hud: Hud::new(esittely::copy::FOOTER, LANDSCAPE),
            logo_x,
            logo_y,
            logo_size,
            radar,
            shockwave,
        }
    }

    /// The badge with its radar and shockwave, on the global clock.
    fn badge<'a>(&'a self, frame: &Frame, ctx: &FFramesContext<'a, '_>, t: f32) -> Svgr<'a> {
        let x = frame.animate(&self.logo_x);
        let y = frame.animate(&self.logo_y);
        // The hook: the badge springs up from 60 % on the music's first hit.
        let pop = frame.animate(&fframes::timeline!(
            at 0.1, animate 0.6_f32 => 1.0, Easing::Spring { mass: 1.0, stiffness: 220.0, damping: 14.0 },
        ));
        let fade = frame.animate(&fframes::timeline!(at 0.1 => 0.3, animate 0.0_f32 => 1.0, Easing::EaseOut));
        // A slow breath keeps the badge alive while it holds.
        let breath = 1. + 0.012 * (t * 1.6).sin();
        let size = frame.animate(&self.logo_size) * pop * breath;
        let r = size / 2.;

        fframes::svgr!(
            <g>
                {radar::radar(t, x, y, r, frame.animate(&self.radar))}
                {badge::shockwave(x, y, r, frame.animate(&self.shockwave))}
                {badge::badge(ctx, x, y, size, fade)}
            </g>
        )
    }
}

impl Video for Esittely4k {
    const FPS: usize = kit::FPS;
    /// 4K UHD: the 1920x1080 canvas at twice the size.
    const WIDTH: usize = 3840;
    const HEIGHT: usize = 2160;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }

    fn audio(&self) -> AudioMap<'_> {
        music()
    }

    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![&self.hook as &dyn Scene, &self.who, &self.missions, &self.join])
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds();
        let badge = self.badge(&frame, ctx, t);
        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1920 1080" width={Self::WIDTH} height={Self::HEIGHT}>
                {self.hud.background()}
                {ctx.render_scenes(&frame)}
                {badge}
                {self.hud.overlay(t, motion::on_beat(t, BEAT0, BEAT))}
            </svg>
        )
    }
}
