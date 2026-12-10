//! The music and the moments it sets. Scenes cross-fade into their cue, so scenes 2-4
//! start `XF` before it.
use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack, FadeCurve};

/// Cue of each scene on the global clock: the moment its cross-fade has finished.
/// The music (120 BPM, 2 s bars, downbeats at 0.65 + 2k s) sets them: its pulse starts at
/// 3.65 s and it hits hard at 8.65 s, 16.65 s and 24.65 s. Measured with librosa: beat
/// tracking (all beats within 28 ms of the 0.5 s grid), the downbeat as the beat with the
/// most low-end onset energy, the hits as the loudness rises of over 8 dB, refined to
/// 8.64-8.65, 16.64-16.65 and 24.64-24.65 s. Between the hits the accents fall on the
/// downbeats 10.65, 12.65 and 14.65 s, and 20.65 and 22.65 s are the strongest after 16.65 s.
pub const C2: f32 = 3.65;
pub const C3: f32 = 8.65;
pub const C4: f32 = 16.65;
/// The music's last hit used, one second before the end: the badge bursts once more.
pub const FINAL_HIT: f32 = 24.65;
pub const END: f32 = 25.65;
/// The first beat of the music and the beat length, for small things that pulse with it.
pub const BEAT0: f32 = 0.65;
pub const BEAT: f32 = 0.5;
/// Length of the cross-fade into scenes 2-4. Inside those scenes the cue is at `XF`.
pub const XF: f32 = 0.4;
/// In `Missions`, the drone reaches each waypoint on these scene seconds: the accented
/// downbeats at global 10.65, 12.65 and 14.65 s.
pub const ARRIVALS: [f32; 3] = [2.4, 4.4, 6.4];
/// In `Join`, the sheen crosses the button on these scene seconds: the downbeats at global
/// 18.65, 20.65 and 22.65 s, and the final hit, when the drone is over the badge.
pub const SHEENS: [f32; 4] = [2.4, 4.4, 6.4, JOIN_HIT];
/// The final hit in `Join`'s own seconds.
pub const JOIN_HIT: f32 = FINAL_HIT - C4 + XF;

pub const MUSIC: &str = "arctsound-suspense-dark-647921.mp3";

/// The music, faded out at the end.
pub fn music() -> AudioMap<'static> {
    AudioMap::from([AudioTrack::new(MUSIC, Second(0.)..Second(END))
        .gain_db(-1.)
        .fade_out(1.5)
        .fade_curve(FadeCurve::EqualPower)])
}
