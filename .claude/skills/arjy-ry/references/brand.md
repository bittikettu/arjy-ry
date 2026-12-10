# Brand (Brändiopas v1.0)

Sources: `img/typography.jpeg` (the original guide) and `booklets/graafinen-ohjeisto/` (the
same guide as a booklet). The PDF theme is `theme/arjy-theme.yml`; the web theme is
`site/src/assets/css/site.css`. They implement the same guide for paper and for screens.

## Name and voice

- Ärjy ry — Etelä-Pohjanmaa Support Squad. "Ärjy ry" in running text (lowercase ry); ÄRJY RY
  in display type. The association is the support association of the Etelä-Pohjanmaa
  maakuntakomppania; the bylaws speak of maakuntajoukot.
- Finnish, plain and factual. Active verbs, no hype, no military role-play in copy. Name things
  as members know them (jäsenhakemus, johtokunta, vuosikokous).
- Do not use the Finnish Defence Forces' (Puolustusvoimat) or other organisations' logos or
  names in a way that suggests they publish or endorse the material.

## Colours

| Name | Hex | Role |
|---|---|---|
| Sähkönsininen / electric cyan | `#00D2FF` | Accent, buttons, links, active state, drones |
| Taktinen oliivi / tactical olive | `#4A5833` | Main brand colour, surfaces, table heads, PDF headings |
| Kojootinruskea / coyote tan | `#B89C6A` | Secondary text, subheads on dark, list markers |
| Taktinen musta / tactical black | `#11161B` | Web background, PDF cover |
| Kärpänvalkoinen / warm cream | `#F4F1E6` | Body text on dark, paper, light panels |
| Havunvihreä / deep pine | `#212B18` | Footers, lower sections, dark print surfaces |

Extensions used by the themes (not in the original guide):

- `#007C99` "cyan-print": cyan for text and links on white paper, where `#00D2FF` is unreadable.
- `#D9CFB8` rule colour in PDFs; on the web `--panel #161D23`, `--line #2C3741`, `--muted #8A949E`.
- Status colours in minutes: done `#3C7A2E`, waiting `#B07A12`, blocked `#B3362B`.

Do not add colours beyond these. Cyan on white paper is for rules and accents only.

## Type

| Role | Font | Use |
|---|---|---|
| Display | Saira Stencil One (open stand-in for Military/DIN Stencil) | Cover title, web h1, brand name |
| Sub-headings | Barlow Condensed Bold/SemiBold, uppercase | h2/h3, table heads, buttons, menu |
| Body | Inter (Roboto as fallback) | All running text |
| Technical | JetBrains Mono | Telemetry lines, minutes header, dates, IDs, code |

All four are SIL OFL. The Dockerfile installs them for the PDFs (checksum-verified); the
website self-hosts them from `@fontsource` packages. Never load them from Google Fonts: the
privacy policy promises no third-party requests.

## Inline roles (AsciiDoc)

Work in both PDFs and web pages:

- `[.cyan]#…#`, `[.olive]#…#`, `[.coyote]#…#` colour; `[.mono]#…#`, `[.stencil]#…#` font.
- Minutes statuses: `[.open]#Avoin#`, `[.waiting]#Odottaa#`, `[.blocked]#Estynyt#`, `[.done]#Valmis#`.

PDF only (brand guide samples): `[.display]`, `[.subhead]`, `[.lead]`, `[.telemetry]`,
`[.small]`, `[.button]`, `[.on-dark]`, `[.on-dark-cyan]`, `[.on-dark-coyote]`,
`[.on-dark-muted]`. Coloured table cells: `{set:cellbgcolor:#4A5833}` … `:cellbgcolor!:`.

Telemetry line pattern, used sparingly as a brand detail:
`UAV_RECON // ALT: 242m AGL // 62°45'41"N 22°51'08"E // STAT: OK`. The site footer uses the
same pattern for the build version.

## Logo

- `img/logo.jpeg`: original photo of the embroidered patch.
- `img/arjy-logo.png`, `img/arjy-logo-small.png`: circular transparent crops for PDFs.
- `site/src/assets/img/arjy-logo-{128,320,640}.webp`, favicon, touch icon, `og-image.jpg`:
  web sizes, made by `site/scripts/make-images.py`.

Do not recolour, crop into another shape, or put text over the patch.

## Signal logo

`site/src/assets/img/signal/Signal-Logo-White_on_Ultramarine.svg` is Signal's official logo,
unmodified, from https://signal.org/brand/. Signal's rules (also in the folder's README.txt):
use only the official files and do not alter them beyond proportional scaling (no
recolouring, rounding, rotating or effects); keep clear space of half the logo's size around
it; never smaller than 26 × 26 px; do not combine it with other logos or imply partnership or
endorsement; use "Signal" as an adjective (Signal-ryhmä, Signal-sovellus). Pages that show it
carry the trademark note.
