//! Timing helpers shared by the videos. Times are seconds on the caller's clock (a scene's
//! or the video's).

/// `text` cut to the characters typed `cps` per second since `start`.
pub fn typed(text: &str, t: f32, start: f32, cps: f32) -> String {
    let n = ((t - start) * cps).max(0.) as usize;
    text.chars().take(n).collect()
}

/// A typing cursor: shown while typing, then blinking for a moment, then gone.
pub fn cursor_on(text: &str, t: f32, start: f32, cps: f32) -> bool {
    let done = start + text.chars().count() as f32 / cps;
    t >= start && (t < done || (t < done + 1.2 && (t * 2.5).fract() < 0.5))
}

/// Linear 0..1 progress: 0 before `start`, 1 after `start + d`.
pub fn ramp(t: f32, start: f32, d: f32) -> f32 {
    ((t - start) / d).clamp(0., 1.)
}

/// Ease-out (cubic) of a 0..1 progress: a quick start and a soft landing.
pub fn ease_out(p: f32) -> f32 {
    1. - (1. - p).powi(3)
}

/// True in the first half of every beat after `first` (`beat` seconds long): a light that
/// blinks with the music.
pub fn on_beat(t: f32, first: f32, beat: f32) -> bool {
    t >= first && ((t - first) / beat).fract() < 0.5
}
