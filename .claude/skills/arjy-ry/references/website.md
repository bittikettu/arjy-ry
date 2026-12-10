# Website (site/)

Eleventy 3 static site, published to GitHub Pages at https://bittikettu.github.io/arjy-ry/
from `main` by `.github/workflows/pdf.yml`. Node 20+.

```sh
cd site
npm install
npm start            # http://localhost:8080, rebuilds on save inside site/
npx @11ty/eleventy   # one build into site/_site
```

## Layout of site/

| Path | What |
|---|---|
| `eleventy.config.js` | AsciiDoc support (Asciidoctor.js), fonts, PDF copy, date filters, `uutiset` collection |
| `src/_data/site.js` | Site facts; reads contact details from `header/yhteystiedot.adoc`; social links |
| `src/_data/nav.js` | Main navigation, in order |
| `src/_data/build.js` | `git describe` version and date for the footer |
| `src/_includes/layouts/base.njk` | Head, header, footer |
| `src/_includes/layouts/page.njk` | Content page: title, optional `lead` and `pdf` button, prose |
| `src/_includes/layouts/post.njk` | News item: date, title, prose, back link |
| `src/index.njk` | Front page (hero, Mitä teemme, latest news, join band) |
| `src/<page>/index.adoc` | Content pages: toiminta, jasenyys, tue, saannot, tietosuoja |
| `src/yhteystiedot/index.njk`, `src/ajankohtaista/index.njk` | Pages that loop over data |
| `src/ajankohtaista/YYYY-MM-DD-<slug>.adoc` | News items |
| `src/assets/css/site.css` | The whole theme |
| `src/assets/img/` | Web images (from `scripts/make-images.py`) and `signal/` |

## Content pages

Write content pages in AsciiDoc, like the booklets. Front matter:

```asciidoc
---
layout: layouts/page.njk
title: Toiminta                  # h1 and <title>
lead: One or two sentences under the title.     # optional
description: For search results and link previews.   # optional, defaults to the site description
pdf: /julkaisut/<name>.pdf       # optional: shows a "Lataa PDF" button
---

== Ensimmäinen väliotsikko

Teksti. link:/jasenyys/[Linkki toiselle sivulle].
```

- Start sections at `==` (rendered as `<h2>`); the layout prints the `<h1>`.
- Internal links are absolute from the site root: `link:/saannot/[säännöt]`. The base plugin
  adds the `/arjy-ry/` prefix at build time. Never write `/arjy-ry/` yourself.
- External links: `https://example.fi[teksti]`.
- A button: `link:/jasenyys/[Liity jäseneksi,role=button]`.
- Term lists (`Termi:: kuvaus`) render as the coyote-headed list used for membership types.
  Prefer them to tables on the web: tables do not fit phone screens.
- Comments for maintainers: `////` blocks. They are not in the HTML at all, unlike `<!-- -->`.
- Nunjucks (`.njk`) is only for pages that loop over data. Markdown works but is not used.

To add a page to the menu, add `{ title, url }` to `src/_data/nav.js`. Keep the menu at about
five items; it wraps to two lines on phones. Legal and secondary pages (tietosuoja, graafinen
ohjeisto) go in the footer list in `base.njk` instead.

## News (Ajankohtaista)

One file per item: `src/ajankohtaista/YYYY-MM-DD-<slug>.adoc`. The date comes from the file
name; the slug is lowercase ASCII with hyphens.

```asciidoc
---
layout: layouts/post.njk
title: Vuosikokous 12.3.2027
description: One sentence for link previews.
---

Ärjy ry:n vuosikokous pidetään …
```

The newest three appear on the front page. Write news in plain Finnish: what, when, where,
what the reader should do. Do not announce something the board has not decided.

## Contact details and other facts

Edit `header/yhteystiedot.adoc`, not the pages:

```asciidoc
:arjy-email: hallitus@example.fi
:arjy-address: c/o …, 60100 Seinäjoki
:arjy-business-id: 1234567-8
:arjy-register-number: 123.456
:arjy-membership-form: https://secure.membook.fi/joining/…
:arjy-signal-group: https://signal.group/#…
```

A value that is not decided stays commented out (`// :arjy-email: …`); an empty value would
count as set. `site.js` turns `arjy-business-id` into `site.businessId`, and in AsciiDoc pages
into `{site-business-id}`. Templates test `{% if site.email %}`; AsciiDoc pages test
`ifdef::site-email[]`. Social links are the `social` list in `site.js`; each needs a real URL
before it is pushed.

What depends on which value:

| Value | Shows |
|---|---|
| `email` | Yhteystiedot, Jäsenyys step 2 (when no form), tietosuoja § 1–2 |
| `membershipForm` | Jäsenyys button and step 2 |
| `signalGroup` | Yhteystiedot Signal section, tietosuoja § 11 |
| `businessId`, `registerNumber`, `address` | Yhteystiedot, tietosuoja § 1 |

## Design system

The site is the brand guide's dark "WWW-sivut" theme. Use the existing tokens and classes;
read `brand.md` for the palette and type roles.

- Tokens in `:root`: `--cyan --olive --coyote --black --cream --pine`, derived `--panel --line
  --muted`, fonts `--font-display --font-heading --font-body --font-mono`, `--measure` (68ch
  prose width), `--wide` (72rem page), `--gutter`.
- Classes: `.button`, `.button--ghost`, `.actions` (button row), `.lead`, `.telemetry`,
  `.prose` (content column), `.page`, `.page-header`, `.section`, `.tasks`/`.task`,
  `.news-list`, `.band` (pine call-to-action strip), `.facts` (definition grid), `.signal`.
- Front page hero: `.masthead` (stencil title in a double olive/cyan frame with corner
  brackets) and `.reticle` (logo in a targeting ring). This is the site's one bold element;
  do not repeat it on other pages.
- Cyan is for buttons, links and the active menu item. Stencil (Saira Stencil One) is for the
  h1 and brand name only. Barlow Condensed uppercase for h2/h3, buttons and menu. Mono for
  telemetry lines, dates and IDs only.
- Asciidoctor output is styled under `.prose` (`.sect1`, `.sect2`, `.dlist`, `#toc`, tables,
  admonitions). Section `===` headings inside the bylaws are the cyan mono "§" numbers.
- New CSS goes next to the related rules with a short comment on why. Keep selectors flat
  (one class, or `.prose` plus one) so they do not fight each other.
- Quality floor: works at 390 px wide, visible keyboard focus (global `:focus-visible`),
  `prefers-reduced-motion` respected, alt text on content images, empty `alt` on decorative ones.

Images: regenerate `src/assets/img/` with `python site/scripts/make-images.py` if
`img/arjy-logo.png` changes. The hero's drone wireframe (`drone-wireframe.svg`, on
`.reticle::after`) comes from `python site/scripts/make-drone-wireframe.py --sculta PATH` if
`shorts/assets/evo_max_4t.glb` changes. Use WebP for photos and the logo; keep each under ~200 kB.

## Privacy and legal

The site sets no cookies, loads no analytics or third-party resources, and self-hosts its
fonts; the privacy policy says so. Keep it that way, or update `booklets/tietosuoja/` in the
same change. Do not embed YouTube, maps, social feeds or forms from other domains without
that update. Do not publish a donation account (rahankeräyslaki, see SKILL.md).

## Check

```sh
cd site && npx @11ty/eleventy --quiet
python ../.claude/skills/arjy-ry/scripts/screenshot.py http://localhost:8080/<page>/ <scratch>/desktop.png
python ../.claude/skills/arjy-ry/scripts/screenshot.py http://localhost:8080/<page>/ <scratch>/phone.png --mobile
```

Look at both images. Check that conditional content appears with and without its value:
build into a scratch `--output` folder with a test value, then restore the file. Check
internal links with the prefix the live site uses:
`MSYS_NO_PATHCONV=1 npx @11ty/eleventy --pathprefix=/arjy-ry/ --output=<scratch>` and grep
the `href`s. A brand-new page file or a change under `booklets/` or `header/` needs a
restart of `npm start`.
