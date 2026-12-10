//! Every text on screen, in the order it appears.
use kit::palette::{CREAM, CYAN};

pub const FOOTER: &str = "UAV_RECON // ÄRJY RY // STAT: OK";

// 1. Hook
pub const TELEMETRY: &str = "KOHDE LUKITTU // 62°47'N 22°50'E";
pub const NAME: &str = "ÄRJY RY";
pub const SQUAD: &str = "ETELÄ-POHJANMAA SUPPORT SQUAD";

// 2. Who
pub const WHO_LABEL: &str = "// KUKA OLEMME";
/// The three lines and their colour: the middle one is the point.
pub const WHO_LINES: [(&str, &str); 3] = [
    ("Etelä-Pohjanmaan", CREAM),
    ("maakuntakomppanian", CYAN),
    ("tukiyhdistys", CREAM),
];
pub const COORDS: &str = "62°47'N 22°50'E";
pub const HOME: &str = "KOTIPAIKKA: SEINÄJOKI";
pub const AREA: &str = "TOIMINTA-ALUE: ETELÄ-POHJANMAA, POHJANMAA";

// 3. Missions
pub const MISSIONS_LABEL: &str = "// TEHTÄVÄT";
pub const MISSIONS_TITLE: &str = "MITÄ TEEMME";
/// Title and two lines of each task card.
pub const TASKS: [(&str, &str, &str); 3] = [
    // Only the Defence Forces and MPK give military training (laki vapaaehtoisesta
    // maanpuolustuksesta), so no card may say the association trains anyone.
    ("KALUSTO", "Drone- ja taktiikkavälineitä", "maakuntakomppanialle."),
    ("TAPAHTUMAT", "Kuntoilua, kilpailuja,", "retkeilyä ja esitelmiä."),
    ("YHDYSSITEENÄ", "Pidämme jäsenet yhteydessä", "toisiinsa."),
];

// 4. Join
pub const JOIN_TITLE: (&str, &str) = ("LIITY", "MUKAAN");
pub const BUTTON: &str = "LIITY JÄSENEKSI";
pub const URL: &str = "bittikettu.github.io/arjy-ry";

/// [`COORDS`] scrambling, then settling digit by digit, left to right, from scene second
/// 1.55 on.
pub fn scrambled_coords(t: f32, frame_index: usize) -> String {
    let mut digit = 0;
    COORDS
        .chars()
        .map(|c| {
            if !c.is_ascii_digit() {
                return c;
            }
            let settle = 1.55 + digit as f32 * 0.08;
            digit += 1;
            if t >= settle {
                c
            } else {
                let seed = (frame_index / 2) as u32 * 31 + digit as u32 * 17;
                char::from(b'0' + (seed.wrapping_mul(2654435761) >> 13) as u8 % 10)
            }
        })
        .collect()
}
