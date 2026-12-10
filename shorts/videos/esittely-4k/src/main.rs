//! Esittely 4K: the Ärjy ry introduction as a landscape video (3840x2160, 30 fps, 25.6 s),
//! for the website and YouTube.
//!
//! The same script, texts and music as the portrait short (`videos/esittely`, whose library
//! holds them), laid out for a wide screen like the website's front page: text on the left,
//! the badge on the right. It draws on a 1920x1080 canvas that the SVG `viewBox` scales to
//! 4K, so every line and letter is rendered sharp at full resolution.
//!
//! 1. `Hook`     the badge locks on, the name is scanned in beside it
//! 2. `Who`      what the association is, and where (coordinates lock on)
//! 3. `Missions` a drone flies down the column of task cards
//! 4. `Join`     the call to action; the drone flies over the badge on the last hit
//!
//! Run it with `cargo run --release -p esittely-4k -- <command>` (`--help` lists them).
use fframes::{StaticMediaProvider, include_media_dir};
use std::process::ExitCode;

mod scenes;
mod video;

// The music, from the portrait short's media folder. Fonts and the logo come from the kit.
include_media_dir!(pub struct EsittelyMedia, "videos/esittely/media", stereo);

fn main() -> ExitCode {
    let (Ok(brand), Ok(own)) = (kit::BrandMedia::prepare(), EsittelyMedia::prepare()) else {
        eprintln!("can not load the media");
        return ExitCode::FAILURE;
    };
    let media = kit::media(&brand, &own);
    let video = video::Esittely4k::new();
    kit::run(&video, &media, env!("CARGO_PKG_NAME"))
}
