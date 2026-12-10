use crate::scenes::{Hook, Join, Missions, Who};
use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Scene, Scenes, Svgr, Video,
    animation::{Easing, KeyFramesAnimation},
};
use kit::{badge, hud::Hud, motion, radar};

pub use esittely::cues::*;

pub struct Esittely {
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

impl std::fmt::Debug for Esittely {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Esittely").finish()
    }
}

impl Esittely {
    pub fn new() -> Self {
        // The badge: centre of the hook, top of `Who`, a corner badge during `Missions`,
        // back above the call to action. Each move lands on a hit of the music.
        let logo_x = fframes::timeline!(
            at C3 - 0.5 => C3, animate 540.0_f32 => 175.0, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate 175.0_f32 => 540.0, Easing::EaseInOut,
        );
        let logo_y = fframes::timeline!(
            at C2 - 0.3 => C2 + 0.3, animate 800.0_f32 => 500.0, Easing::EaseInOut,
            at C3 - 0.5 => C3, animate 500.0_f32 => 330.0, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate 330.0_f32 => 610.0, Easing::EaseInOut,
        );
        let logo_size = fframes::timeline!(
            at C2 - 0.3 => C2 + 0.3, animate 620.0_f32 => 340.0, Easing::EaseInOut,
            at C3 - 0.5 => C3, animate 340.0_f32 => 170.0, Easing::EaseInOut,
            at C4 - 0.5 => C4, animate 170.0_f32 => 420.0, Easing::EaseInOut,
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
            hook: Hook,
            who: Who::default(),
            missions: Missions::new(),
            join: Join::new(),
            hud: Hud::new(esittely::copy::FOOTER, kit::PORTRAIT),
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
                // The radar is up from the first frame, so the short never opens on an empty screen.
                {radar::radar(t, x, y, r, frame.animate(&self.radar))}
                {badge::shockwave(x, y, r, frame.animate(&self.shockwave))}
                {badge::badge(ctx, x, y, size, fade)}
            </g>
        )
    }
}

impl Video for Esittely {
    const FPS: usize = kit::FPS;
    const WIDTH: usize = kit::WIDTH;
    const HEIGHT: usize = kit::HEIGHT;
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
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 1920" width={kit::WIDTH} height={kit::HEIGHT}>
                {self.hud.background()}
                {ctx.render_scenes(&frame)}
                {badge}
                {self.hud.overlay(t, motion::on_beat(t, BEAT0, BEAT))}
            </svg>
        )
    }
}
