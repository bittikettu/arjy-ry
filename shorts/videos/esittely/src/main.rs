//! Esittely: the Ärjy ry introduction short (1080x1920, 30 fps, 25.6 s).
//!
//! A drone-recon screen in the brand style (`kit`). The badge and its radar are drawn by
//! the video on the global clock and carried across every cut; the scenes draw on top:
//!
//! 1. `Hook`     the badge locks on, the name is scanned in
//! 2. `Who`      what the association is, and where (coordinates lock on)
//! 3. `Missions` a drone flies the route past the three tasks
//! 4. `Join`     who can join, and the call to action
//!
//! All facts come from the website (`site/src`): the front page, Toiminta and Jäsenyys.
//! Run it with `cargo run --release -p esittely -- <command>` (`--help` lists them).
use fframes::{StaticMediaProvider, include_media_dir};
use std::process::ExitCode;

mod scenes;
mod video;

// This video's own media: the music. Fonts and the logo come from the kit.
include_media_dir!(pub struct EsittelyMedia, "videos/esittely/media", stereo);

fn main() -> ExitCode {
    let (Ok(brand), Ok(own)) = (kit::BrandMedia::prepare(), EsittelyMedia::prepare()) else {
        eprintln!("can not load the media");
        return ExitCode::FAILURE;
    };
    let media = kit::media(&brand, &own);
    let video = video::Esittely::new();
    kit::run(&video, &media, env!("CARGO_PKG_NAME"))
}
