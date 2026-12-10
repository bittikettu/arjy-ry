//! The page, top to bottom: the badge on its radar with the drone over it, the name, the
//! lead, the three tasks as waypoint cards, the call to join with a QR code, and the home.
//! Units are the A4 canvas (`kit::A4`, 150 per inch, 1 pt = 2.08 units).
use esittely::copy::{AREA, HOME, NAME, SQUAD, TELEMETRY, URL};
use fframes::{
    FFramesContext, Frame, Rotate, Svgr, Transform,
    BreakLinesOpts, TextAlign,
};
use kit::{
    A4, badge,
    drone::{Drone, Pose},
    hud::{GLOW, Hud},
    palette::{BLACK, CREAM, CYAN, OLIVE, PINE, TAN},
    radar,
    typography::{BODY, CONDENSED, MONO, STENCIL, font},
};
use qrcode::{Color as Module, QrCode};

/// Page margins: 16 mm.
const MARGIN: f32 = 96.;
const W: f32 = A4.width;
const CX: f32 = W / 2.;
const CONTENT_W: f32 = W - 2. * MARGIN;

/// The site's masthead line under the squad name.
const ROLE: &str = "ETELÄ-POHJANMAAN MAAKUNTAKOMPPANIAN TUKIYHDISTYS";
/// The website's lead (front page).
const LEAD: &str = "Tuemme maakuntajoukkojen koulutusta ja kalustohankintoja Etelä-Pohjanmaalla ja \
    Pohjanmaalla. Tavoitteenamme on vahvistaa paikallista valmiutta ja teknologista osaamista.";
/// The website's "Mitä teemme" (front page). Only the Defence Forces and MPK give military
/// training, so no task may say the association trains anyone.
const TASKS: [(&str, &str); 3] = [
    ("KALUSTO", "Hankimme maakuntakomppanian koulutusta palvelevaa kalustoa, erityisesti drone- ja taktiikkavälineitä."),
    ("TAPAHTUMAT", "Järjestämme kuntoilu-, kilpailu- ja retkeilytoimintaa sekä esitelmätilaisuuksia."),
    ("YHDYSSITEENÄ", "Pidämme jäsenet yhteydessä toisiinsa ja kerromme, miten reserviläinen voi toimia maanpuolustuksen hyväksi."),
];
/// The website's "Liity mukaan" band and the membership page.
const JOIN: &str = "Jäseneksi voi hakea vähintään 18-vuotias Suomen kansalainen, ja jäsenyydestä \
    päättää johtokunta. Yritykset ja yhteisöt voivat tukea yhdistystä kannattajajäseninä.";
const JOIN_URL: &str = "https://bittikettu.github.io/arjy-ry/jasenyys/";

/// The hero: the badge's centre and size.
const BADGE: (f32, f32, f32) = (CX, 320., 340.);
/// The route the task cards hang off, and the cards.
const CARDS_Y: f32 = 1180.;
const CARD_H: f32 = 278.;
const CARD_GAP: f32 = 24.;
/// The join band.
const JOIN_Y: f32 = 1512.;
const JOIN_H: f32 = 180.;
const QR_SIZE: f32 = 140.;

pub struct Page {
    hud: Hud,
    /// The QR code to the membership page as one path of dark modules, in module units,
    /// and its width in modules (with the quiet zone).
    qr: (String, f32),
}

impl Page {
    pub fn new() -> Self {
        Self { hud: Hud::new(esittely::copy::FOOTER, A4), qr: qr_path(JOIN_URL) }
    }

    pub fn render<'a>(&'a self, mut frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let (bx, by, bsize) = BADGE;
        let r = bsize / 2.;
        // The radar frozen mid-sweep (its sweep turns 150 degrees a second).
        let radar = radar::radar(4.75, bx, by, r, 1.);
        // The drone banks over the badge's upper right, heading up and to the right.
        let pose = Pose { heading: (0.82, -0.57), pitch: 0.18, roll: 0.3 };
        let drone = Drone::shared_4k().svg(0.37, (bx + 255., by - 115.), 400., pose, 1.);

        let lead = paragraph(&mut frame, ctx, LEAD, 23, CREAM, MARGIN, 962., CONTENT_W, TextAlign::Center);
        let cards: Vec<Svgr> = (0..3).map(|i| self.card(&mut frame, ctx, i)).collect();
        let join = self.join(&mut frame, ctx);

        fframes::svgr!(
            <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1240 1754" width="2480" height="3508">
                {self.hud.background()}
                // Corner brackets (7 mm in from the edge) and the telemetry along the top.
                <path d="M40 120V40H120M1120 40H1200V120M1200 1634V1714H1120M120 1714H40V1634" fill="none" stroke={OLIVE} stroke-width="4" />
                <text x={MARGIN} y="92" font-family={MONO} font-size="19" font-weight="700" fill={CYAN} letter-spacing="1">{TELEMETRY}</text>
                <text x={W - MARGIN} y="92" font-family={MONO} font-size="19" font-weight="500" fill={TAN} text-anchor="end" letter-spacing="1">"UAV_RECON // STAT: OK"</text>

                {radar}
                {badge::badge(ctx, bx, by, bsize, 1.)}
                {drone}

                // The name, as on the site's masthead, and where the association is.
                <text x={CX} y="742" font-family={STENCIL} font-size="150" font-weight="400" fill={CYAN} text-anchor="middle" letter-spacing="4">{NAME}</text>
                <text x={CX} y="802" font-family={CONDENSED} font-size="42" font-weight="700" fill={TAN} text-anchor="middle" letter-spacing="3">{SQUAD}</text>
                <rect x={CX - 200.} y="822" width="400" height="3" fill={OLIVE} />
                <text x={CX} y="866" font-family={CONDENSED} font-size="28" font-weight="700" fill={CREAM} text-anchor="middle" letter-spacing="2">{ROLE}</text>
                <text x={CX} y="902" font-family={MONO} font-size="16" font-weight="500" fill={TAN} text-anchor="middle" letter-spacing="1">{format!("{HOME} // {AREA}")}</text>
                {lead}

                <text x={MARGIN} y="1088" font-family={MONO} font-size="18" font-weight="700" fill={CYAN} letter-spacing="2">"// TEHTÄVÄT"</text>
                <text x={MARGIN - 2.} y="1144" font-family={CONDENSED} font-size="50" font-weight="700" fill={CREAM}>"MITÄ TEEMME"</text>
                // The route the cards hang off, flown through all three waypoints.
                <path d={format!("M{} {}H{}", MARGIN + 18., CARDS_Y, W - MARGIN - 40.)} stroke={CYAN} stroke-width="3" />
                {cards}

                {join}

                // The website, in the footer.
                <text x={CX} y="1730" font-family={MONO} font-size="20" font-weight="700" fill={CYAN} text-anchor="middle" letter-spacing="1">{URL}</text>
            </svg>
        )
    }

    /// Task card `i`: a waypoint marker on the route, the code, the title and the text.
    fn card<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>, i: usize) -> Svgr<'a> {
        let (title, text) = TASKS[i];
        let w = (CONTENT_W - 2. * CARD_GAP) / 3.;
        let x = MARGIN + i as f32 * (w + CARD_GAP);
        let (wx, wy) = (x + 18., CARDS_Y);
        let top = CARDS_Y + 26.;
        let pad = 24.;
        let arm = 26.;
        let (x1, y1) = (x + w, top + CARD_H);
        let corners = format!(
            "M{x} {}V{top}H{}M{} {top}H{x1}V{}M{x1} {}V{y1}H{}M{} {y1}H{x}V{}",
            top + arm, x + arm, x1 - arm, top + arm, y1 - arm, x1 - arm, x + arm, y1 - arm
        );
        let body = paragraph(frame, ctx, text, 20, CREAM, x + pad, top + 136., w - 2. * pad, TextAlign::Left);
        let code = format!("WP-0{}", i + 1);
        fframes::svgr!(
            <g>
                <rect x={x} y={top} width={w} height={CARD_H} rx="5" fill={PINE} fill-opacity="0.9" stroke={OLIVE} stroke-width="2" />
                <path d={format!("M{wx} {wy}V{top}")} stroke={CYAN} stroke-width="2" stroke-opacity="0.7" />
                <path d={corners} fill="none" stroke={CYAN} stroke-width="3" />
                <rect x={wx - 10.} y={wy - 10.} width="20" height="20" fill={CYAN}
                    transform={Transform { rotate: Rotate { angle: 45., origin: Some((wx as f64, wy as f64)) }, ..Default::default() }} />
                <text x={x + pad} y={top + 46.} font-family={MONO} font-size="17" font-weight="700" fill={CYAN} letter-spacing="2">{code}</text>
                <text x={x + pad} y={top + 98.} font-family={CONDENSED} font-size="46" font-weight="700" fill={CREAM} letter-spacing="1">{title}</text>
                {body}
            </g>
        )
    }

    /// The call to join: a panel with the title, who can join, and the QR code.
    fn join<'a>(&'a self, frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let (x, y, w, h) = (MARGIN, JOIN_Y, CONTENT_W, JOIN_H);
        let qr_x = x + w - 28. - QR_SIZE;
        let qr_y = y + (h - QR_SIZE) / 2.;
        // Leave the wrapped text a margin: the line breaker measures a little short.
        let text_w = qr_x - x - 2. * 32. - 90.;
        let body = paragraph(frame, ctx, JOIN, 21, CREAM, x + 32., y + 104., text_w, TextAlign::Left);
        let (path, modules) = &self.qr;
        let scale = QR_SIZE / modules;
        fframes::svgr!(
            <g>
                <rect x={x} y={y} width={w} height={h} rx="6" fill={PINE} stroke={OLIVE} stroke-width="2" />
                <rect x={x} y={y} width="8" height={h} fill={CYAN} />
                <text x={x + 32.} y={y + 62.} font-family={STENCIL} font-size="52" font-weight="400" fill={CREAM}>"LIITY "<tspan fill={CYAN}>"MUKAAN"</tspan></text>
                {body}
                // The QR code, dark on cream so every phone reads it, with a cyan glow behind.
                <rect x={qr_x - 6.} y={qr_y - 6.} width={QR_SIZE + 12.} height={QR_SIZE + 12.} rx="6" fill={CYAN} filter={GLOW} opacity="0.5" />
                <rect x={qr_x} y={qr_y} width={QR_SIZE} height={QR_SIZE} rx="4" fill={CREAM} />
                <path d={path.as_str()} fill={BLACK}
                    transform={Transform { translate_x: qr_x as f64, translate_y: qr_y as f64, scale: fframes::Scale::from(scale as f64), ..Default::default() }} />
            </g>
        )
    }
}

/// `text` wrapped to the box `x`..`x + width` at `size` units in the body font, its first
/// baseline at `y`.
#[allow(clippy::too_many_arguments)]
fn paragraph<'a>(
    frame: &mut Frame,
    ctx: &FFramesContext<'a, '_>,
    text: &str,
    size: usize,
    fill: &'a str,
    x: f32,
    y: f32,
    width: f32,
    align: TextAlign,
) -> Svgr<'a> {
    // `align` places each line inside the box from `x`; the anchor stays at the start.
    frame
        .text_break_lines(
            ctx,
            text,
            BreakLinesOpts {
                font: font(BODY, size, 500),
                width: width as usize,
                line_height: 1.45,
                x: x as i32,
                y: y as i32,
                align,
                fill,
                ..Default::default()
            },
        )
        .unwrap_or_else(Svgr::empty)
}

/// The QR code of `url` (error correction M) as one SVG path of its dark modules, one unit
/// per module, with the four-module quiet zone; and its width in modules.
fn qr_path(url: &str) -> (String, f32) {
    let Ok(code) = QrCode::with_error_correction_level(url, qrcode::EcLevel::M) else {
        return (String::new(), 1.);
    };
    let n = code.width();
    let quiet = 4;
    let mut d = String::new();
    for (i, module) in code.to_colors().into_iter().enumerate() {
        if module == Module::Dark {
            let (x, y) = (i % n + quiet, i / n + quiet);
            d += &format!("M{x} {y}h1v1h-1z");
        }
    }
    (d, (n + 2 * quiet) as f32)
}
