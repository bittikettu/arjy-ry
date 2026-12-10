# Ärjy ry shorts

Videos of Ärjy ry (portrait shorts at 1080x1920 and landscape 4K at 3840x2160, 30 fps) and
printed pages (A4 at 300 dpi), made in code with
[fframes](https://github.com/dmtrKovalenko/fframes) and rendered with Skia on the GPU (Vulkan).
Every video shares one brand kit, so they all look like the graphical guide
(`booklets/graafinen-ohjeisto`).

| folder | what |
| --- | --- |
| `kit/` | the brand kit: styling modules, brand media and the command line of every video |
| `kit/media/` | brand fonts and the badge, embedded into every video |
| `kit/licenses/` | licences of the brand fonts (SIL OFL) |
| `assets/` | 3D models: `evo_max_4t.glb`, the Autel EVO Max 4T drone |
| `videos/<name>/` | one video: its scenes in `src/`, its own media (music, footage) in `media/` |
| `prints/<name>/` | one printed page: a single-frame fframes "video" on the A4 canvas |
| `out/` | rendered videos and pages, `out/<name>.mp4` and `out/<name>.png` (not in git) |

## The kit

| module | what |
| --- | --- |
| `palette` | the six brand colours (Sähkönsininen, Taktinen oliivi, ...) |
| `typography` | the four font roles: Saira Stencil One, Barlow Condensed, Inter, JetBrains Mono |
| `hud` | the drone-recon screen for either canvas: background, grid, corner brackets, REC light, clock, footer; the `GLOW` filter |
| `radar` | radar rings, sweep and blips around a point |
| `badge` | the official badge and the ring that bursts off it |
| `drone` | the Autel EVO Max 4T in 3D (`Drone::shared`, or `shared_4k` at twice the resolution), `Route`, a path on screen, and `Flight`, a smooth flight along it (leans into acceleration, banks in turns, never stops dead) |
| `motion` | typing, ramps, easing, beats |
| `run` | the command line: `render`, `preview`, `frame`, `strip`, `inspect`, `timeline`, `audio`, ... |

`kit::PORTRAIT` (1080x1920), `kit::LANDSCAPE` (1920x1080) and `kit::A4` (1240x1754, A4 at
150 units per inch) are the canvases a video or page draws on. A 4K video draws on `LANDSCAPE` and scales it 2x with the SVG `viewBox`, so type
sizes stay the same and everything is rendered sharp at full resolution.

A video's `main.rs` combines the brand media with its own and hands the video to the kit:

```rust
include_media_dir!(pub struct MyMedia, "videos/my-video/media", stereo);

fn main() -> ExitCode {
    let (Ok(brand), Ok(own)) = (kit::BrandMedia::prepare(), MyMedia::prepare()) else {
        return ExitCode::FAILURE;
    };
    let media = kit::media(&brand, &own);
    kit::run(&video::MyVideo::new(), &media, env!("CARGO_PKG_NAME"))
}
```

## Videos

### `esittely`: introduction short (portrait, 25.6 s)

A drone-recon HUD. The facts come from the website (`site/src`: front page, Toiminta,
Jäsenyys). The crate's library (`src/lib.rs`) holds what every format of the introduction
shares: all on-screen text in `copy.rs` and the music cues in `cues.rs`. Change a text there
and both videos follow.

| scene | time | content |
| --- | --- | --- |
| `Hook` | 0.0-3.6 s | radar, the badge locks on, ÄRJY RY is scanned in |
| `Who` | 3.6-8.6 s | maakuntakomppanian tukiyhdistys, coordinates of Seinäjoki lock on |
| `Missions` | 8.6-16.6 s | the drone climbs in on the hit and flies past the three tasks: Kalusto, Tapahtumat, Yhdyssiteenä |
| `Join` | 16.6-25.6 s | Liity mukaan, the Liity jäseneksi button, the site address; the drone flies over the badge on the last hit |

The cuts sit on the music (`arctsound-suspense-dark-647921.mp3`, 120 BPM): its pulse starts
at 3.65 s and it hits at 8.65 s, 16.65 s and 24.65 s. The cues are the constants in
`videos/esittely/src/cues.rs`.

The music is not in git: Pixabay's licence allows using it in the videos but not sharing
the file itself. Download "Suspense Dark" by arctsound from
<https://pixabay.com/music/suspense-suspense-dark-647921/> and save it as
`videos/esittely/media/arctsound-suspense-dark-647921.mp3` before building; the name must
match, and `.gitignore` keeps the file out of commits.

### `esittely-4k`: introduction (landscape 4K, 25.6 s)

The same script, texts, music and timing as `esittely`, laid out for a wide screen like the
website's front page: text on the left, the badge and its radar on the right. In `Missions`
the heading stands under the corner badge and the drone flies down a column of task cards.
It uses `esittely`'s library for the texts and cues and its `media/` folder for the music.

## Prints

### `esite`: brochure (one A4 page)

The badge on its radar with the drone over it, the name, the website's lead, the three
tasks as waypoint cards, the call to join with a QR code to the membership page, and the
website address. Texts come from the website's front page (`site/src/index.njk`) and the
introduction's `copy.rs`; when those change, update `prints/esite/src/page.rs` to match.
The page is dark to the edges like the videos: print it on a printer that prints to the
edge, or at a print shop. It renders to `out/esite.png`, 2480x3508 px (300 dpi).

### A new video

1. Copy `videos/esittely` to `videos/<name>` (the folder name is the package name).
2. Change `name` in its `Cargo.toml` and the media path in `include_media_dir!` in `main.rs`.
3. Replace the scenes, video and media with the new ones; build on the kit's modules.

Every folder in `videos/` is a workspace member and `render.ps1` renders it automatically.

## The fframes skill for AI agents

The videos and pages were made with the help of an AI coding agent (Claude Code) and its
fframes skill: how to plan, write, check and render fframes videos. Install it from the
repository root with

```sh
npx skills add https://fframes.studio
```

It installs the `fframes-video` skill into `.agents/skills/` and `.claude/skills/` and
records it in `skills-lock.json`.

## Build on Windows

fframes links a shared FFmpeg 9.0 build on Windows and needs LLVM for bindgen. `render.ps1`
sets these itself; set them in the shell for `cargo` commands:

```powershell
$env:FFMPEG_DIR = "$env:LOCALAPPDATA\fframes\ffmpeg-n9.0.2-39-g7adfbe40dc-win64-gpl-shared-9.0"
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
$env:PATH = "$env:FFMPEG_DIR\bin;$env:PATH"
```

## Render

```powershell
.\render.ps1                  # every video into out\<name>.mp4, every page into out\<name>.png
.\render.ps1 esittely         # one video
.\render.ps1 esittely-4k      # the 4K landscape version (about 40 s to render)
.\render.ps1 esite            # the brochure, out\esite.png
.\render.ps1 esittely -Draft  # half resolution, fast
```

On macOS and Linux: `./render.sh`, `./render.sh esittely`, `DRAFT=1 ./render.sh`.

## Work on a video

Run the commands from this folder with `-p <video>`; `--release` throughout, the first
build warms the cache.

```sh
cargo run --release -p esittely -- timeline                  # scenes, duration, audio tracks
cargo run --release -p esittely -- preview 8s                # real-time GPU window with sound (space, h/l, j/k, q)
cargo run --release -p esittely -- strip Missions -n 10      # contact sheet, writes strip.png
cargo run --release -p esittely -- frame 1s,50%,end          # PNGs into frames/
cargo run --release -p esittely -- inspect --pops            # missing fonts, clipped text, pops
cargo run --release -p esittely -- audio analyze             # loudness (LUFS), peaks
cargo run --release -p esittely -- render                    # writes out/esittely.mp4
```

Times accept frames (`120`), seconds (`3.2s`), `m:ss`, percentages (`50%`), scenes
(`Missions`, `#2`) and offsets inside scenes (`Missions@1.5s`). If a frame panics, rerun with
`RUST_BACKTRACE=1`.

The model in `assets/` also holds Blender's empty default scene, which the glTF loader
refuses; `kit/src/drone.rs` gives it an empty node list when it loads the file. Exporting
only the `EvoMax4T` scene from Blender makes that step a no-op.
