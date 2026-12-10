//! Esite: the Ärjy ry brochure, one A4 page in the brand style of the videos and the
//! website: the badge on its radar with the Autel drone over it, the name, what the
//! association does and how to join, with a QR code to the membership page.
//!
//! It is an fframes "video" of a single frame on the A4 canvas (1240x1754 units), rendered
//! at 300 dpi (2480x3508 px):
//!
//! ```sh
//! cargo run --release -p esite -- frame 0 -o out/esite      # writes out/esite/0.png
//! ```
//!
//! The texts are the website's (`site/src/index.njk`) and the introduction video's
//! (`videos/esittely/src/copy.rs`).
use fframes::{AudioMap, Color, Duration, FFramesContext, Frame, StaticMediaProvider, Svgr, Video};
use std::process::ExitCode;

mod page;

struct Esite {
    page: page::Page,
}

impl std::fmt::Debug for Esite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Esite").finish()
    }
}

impl Video for Esite {
    const FPS: usize = kit::FPS;
    /// A4 at 300 dpi: the canvas at twice the size.
    const WIDTH: usize = 2480;
    const HEIGHT: usize = 3508;
    const BACKGROUND_COLOR: Color = Color::BLACK;

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(1)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        self.page.render(frame, ctx)
    }
}

fn main() -> ExitCode {
    let Ok(brand) = kit::BrandMedia::prepare() else {
        eprintln!("can not load the media");
        return ExitCode::FAILURE;
    };
    let media = kit::media(&brand, &brand);
    kit::run(&Esite { page: page::Page::new() }, &media, env!("CARGO_PKG_NAME"))
}
