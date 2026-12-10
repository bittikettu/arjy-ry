//! The four scenes, in order. Times inside a scene are its own seconds; scenes 2-4 start
//! `XF` before their cue, so their cue is at `XF`.
use fframes::{FFramesContext, Frame};
use kit::typography::font;

mod hook;
mod join;
mod missions;
mod who;

pub use hook::Hook;
pub use join::Join;
pub use missions::Missions;
pub use who::Who;

/// The largest font size, from `start` down in steps of 2 to `min`, at which `text` set in
/// `family` with `spacing` units of letter-spacing is at most `max_w` wide, and its width
/// there. `None` while the font can not be measured.
pub fn fit<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    (family, weight): (&'static str, u16),
    text: &'a str,
    spacing: f32,
    max_w: f32,
    (start, min): (usize, usize),
) -> Option<(usize, f32)> {
    let mut size = start;
    loop {
        let w = frame.text_width(ctx, font(family, size, weight), text)? as f32
            + spacing * text.chars().count() as f32;
        if w <= max_w || size <= min {
            return Some((size, w));
        }
        size -= 2;
    }
}
