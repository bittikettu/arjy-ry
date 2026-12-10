# Booklets (kirjaset, esitteet, oppaat)

## Existing booklets

| Folder | Content | On the website |
|---|---|---|
| `booklets/saannot/` | Bylaws (säännöt) | `/saannot/` includes `tag::saannot[]` |
| `booklets/tietosuoja/` | Privacy policy (tietosuojaseloste) | `/tietosuoja/` includes `tag::tietosuoja[]` |
| `booklets/graafinen-ohjeisto/` | Brand guide | PDF only, linked in the site footer |

Every booklet's PDF is published at `/julkaisut/<name>.pdf` on the website automatically.

## New booklet

1. Copy `templates/booklet/booklet_template.adoc` to `booklets/<name>/<name>.adoc`. The folder
   and file share the name (lowercase, no spaces, ASCII: `jasenopas`, not `jäsenopas`), because
   the PDF and its web address take that name.
2. The first lines are the document header:
   ```asciidoc
   = Ärjy ry: Jäsenopas
   Ärjy ry — Etelä-Pohjanmaa Support Squad
   v1.0, 2027-01-14
   :root: ../..
   include::{root}/header/booklet_header.adoc[]
   ```
   `Ärjy ry: Subtitle` gives the stencil title ÄRJY RY and the subtitle on the cover. The
   revision line (`v1.0, date`) is optional; without it the cover shows the git date.
3. Short chapters: add `:pdf-theme: arjy-compact` after the include line, so chapters do not
   start on a new page. `:toclevels: 1` keeps the table of contents short.
4. Images go in the same folder: `image::kuva.jpg[Alt text,pdfwidth=60%]`.
5. Render, look at every page, and fix what looks wrong (see the end of this file).

The cover (black, logo, stencil title, coyote subtitle, git version) comes from the theme. Do
not build a cover by hand.

## A booklet that is also a web page

When the same text belongs on the website (rules, policies, guides members read online), the
booklet is the source and the page includes it. Do not copy the text.

In the booklet, mark the body:

```asciidoc
:toclevels: 1

// The website (site/src/<page>/index.adoc) includes the text between these tags.
// tag::<name>[]
== Ensimmäinen luku
…
// end::<name>[]
```

The page `site/src/<page>/index.adoc`:

```asciidoc
---
layout: layouts/page.njk
title: Jäsenopas
lead: One sentence on what the reader finds here. Sama teksti on ladattavissa PDF-kirjasena.
description: Search and link preview description.
pdf: /julkaisut/<name>.pdf
---

// Single source: the text comes from the PDF booklet (booklets/<name>/<name>.adoc).
include::../../../booklets/<name>/<name>.adoc[tag=<name>]
```

Rules that keep both outputs working:

- Inside the tagged region, use only attributes that both sides define. The booklet header
  (`{root}`, `{git-version}`) is outside the tag and not available on the website.
- Contact details: include `../../header/yhteystiedot.adoc` inside the tagged region and use
  `{arjy-email}` and the other `arjy-*` attributes, with `ifdef::arjy-email[]` around anything
  that needs the value. An include path is relative to the file that contains it, so the same
  line resolves from the booklet and from the page.
- `==` headings are chapters in the booklet and `<h2>` on the page; both work.
- A `:toc:` in the page header gives the web page its own table of contents (see `saannot`).
- Lines that depend on optional values: use `[%hardbreaks]` paragraphs rather than ` +` line
  ends, so a missing optional line does not leave a stray `+`.

## Bylaws (säännöt)

The bylaws are registered with the Finnish Patent and Registration Office (PRH). A change is
valid only after an association meeting decides it with 3/4 of the votes (§ 21) and PRH
registers it. Edit `booklets/saannot/saannot.adoc` only to record a change that has been
decided, and tag the release (`saannot-vX.Y`) so the PDF shows the version.

## Privacy policy (tietosuojaseloste)

`booklets/tietosuoja/tietosuoja.adoc` describes what the association does with personal data.
Keep it true: update it (and `:updated:` in its header) when the membership register, the
joining form fields, the Signal group, the website's cookies or analytics, or the retention
times change. Section 5 lists the data; it must match what the Membook joining form asks.

## Check

```sh
create-book-pdf.bat booklets\<name>\<name>.adoc            # PowerShell / cmd
python .claude/skills/arjy-ry/scripts/pdf_pages.py build/<name>.pdf <scratch-dir>
```

Read every page image: cover title and subtitle fit, headings are olive with a cyan rule,
tables have the olive header, no orphaned heading at a page bottom, the footer shows the
version. If the text is also on the website, rebuild the site and screenshot the page too.
