use crate::scenes::{Hook, Join, Missions, Who};
use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, FFramesContext, FadeCurve,
    Frame, Scene, Scenes, Svgr, Video,
    animation::{Easing, KeyFramesAnimation},
};
use kit::{badge, hud::Hud, motion, radar};

/// Cue of each scene on the global clock: the moment its cross-fade has finished.
/// The music (120 BPM, 2 s bars, downbeats at 0.65 + 2k s) sets them: its pulse starts at
/// 3.65 s and it hits hard at 8.65 s, 16.65 s and 24.65 s (measured from the file's loudness).
pub const C2: f32 = 3.65;
pub const C3: f32 = 8.65;
pub const C4: f32 = 16.65;
/// The music's last hit used, one second before the end: the badge bursts once more.
pub const FINAL_HIT: f32 = 24.65;
pub const END: f32 = 25.65;
/// The first beat of the music and the beat length, for small things that pulse with it.
const BEAT0: f32 = 0.65;
const BEAT: f32 = 0.5;
const MUSIC: &str = "arctsound-suspense-dark-647921.mp3";
/// Length of the cross-fade into scenes 2-4. Inside those scenes the cue is at `XF`.
pub const XF: f32 = 0.4;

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
            hud: Hud::new("UAV_RECON // ÄRJY RY // STAT: OK"),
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
        AudioMap::from([AudioTrack::new(MUSIC, Second(0.)..Second(END))
            .gain_db(-1.)
            .fade_out(1.5)
            .fade_curve(FadeCurve::EqualPower)])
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
