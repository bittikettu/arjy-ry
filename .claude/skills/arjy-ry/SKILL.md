---
name: arjy-ry
description: Work in the Ärjy ry repository, the documents and website of the Etelä-Pohjanmaa maakuntakomppania support association. Covers meeting minutes (pöytäkirja, kokous, vuosikokous, johtokunta, hallitus), booklets (kirjanen, esite, opas, säännöt, tietosuojaseloste), the Eleventy website (sivusto, verkkosivut, uutinen, ajankohtaista, Jäsenyys, Yhteystiedot), the brand styles (värit, fontit, teema, logo), AsciiDoc, rendering PDFs with Docker, git version tags, GitHub Actions and GitHub Pages. Use this skill for any request in this repository about writing, changing, styling, rendering, publishing or checking a document or page, even a small one such as "lisää uutinen", "tee pöytäkirja huomisesta kokouksesta", "päivitä sähköposti sivuille" or "muuta otsikon väriä", and before editing anything under booklets/, meetings/, templates/, header/, theme/ or site/.
---

# Ärjy ry: documents and website

Ärjy ry is the support association (tukiyhdistys) of the Etelä-Pohjanmaa maakuntakomppania,
based in Seinäjoki. This repository is its single source for meeting minutes, booklets and
the public website. Everything is AsciiDoc in Git, rendered to PDF with the brand theme and
to the website with Eleventy. Members read the results in Finnish: write all content in
Finnish. Code comments, commit messages and the README are in English.

Read `readme.adoc` for the full tooling description. This file says how to work. The
reference files below say how to do each kind of task: read the one you need before starting.

| Task | Read |
|---|---|
| Meeting minutes, agenda, annual meeting, action items | `references/minutes.md` |
| A booklet, guide, bylaws or privacy policy as a PDF | `references/booklets.md` |
| Website pages, news, navigation, contact details, layout or CSS | `references/website.md` |
| Colours, fonts, logo, inline roles, Signal logo | `references/brand.md` |
| AsciiDoc syntax and the repository's conventions | `references/asciidoc.md` |
| Rendering PDFs, versions, tags, releases, Actions, Pages | `references/publishing.md` |

## Principles

**One source for each fact.** A text that appears both as a PDF and on the website lives in the
booklet and the web page includes it between `tag::` comments (bylaws, privacy policy). Contact
details live in `header/yhteystiedot.adoc`, which both the PDFs and the website read. Before
writing a fact into a page, check whether it already has a home, and put it there instead of
copying it. Copies drift apart, and on an association's legal documents that matters.

**Do not invent the association's facts.** Contact details, business ID, member fees, board
members, dates and links are decided by the board. If a value is unknown, leave it unset (the
pages hide unset values) and tell the user what is missing, rather than writing a plausible
placeholder. A placeholder on a public site is published misinformation; `place` or `https://…`
left in a link becomes a broken link that members click.

**Minutes are an archive.** Past minutes record what was decided. Do not rewrite them when
the tooling or templates change; correct a factual error only when the user asks, and say
what changed. Minutes are never published on the website.

**The bylaws decide.** `booklets/saannot/saannot.adoc` is the association's rules. Membership
types, meeting deadlines, quorum, the board's name (johtokunta) and the annual meeting agenda
come from there. When a request conflicts with the bylaws, say so.

**Check legal edges and say so.** Public fundraising needs a permit or a small-collection
notice under the Finnish Money Collection Act (rahankeräyslaki), so do not publish a donation
account or a call to donate without it. The privacy policy must stay true: adding analytics,
cookies, a third-party embed or a new data field means updating `booklets/tietosuoja/`.
Signal's logo has usage rules (see `references/brand.md`).

**Follow the brand, spend boldness once.** The brand guide (`img/typography.jpeg`,
`booklets/graafinen-ohjeisto/`) fixes colours, fonts and their roles. New pages reuse the
existing classes and tokens; do not introduce new colours or fonts. On the website the hero
masthead is the one loud element; everything else stays quiet.

## Workflow

1. Read the relevant reference file and the files you will change.
2. Make the change in the source of the fact (see above).
3. Verify the result the way a reader sees it, not only that the build passed:
   - PDF: render it (`create-book-pdf.bat` / `.sh`) and look at the pages as images with
     `scripts/pdf_pages.py`.
   - Website: build it and screenshot the changed pages at desktop and phone width with
     `scripts/screenshot.py`.
   - Tooling changes: `python -m unittest discover -s tests`.
4. Report what changed, what you checked, and anything the user still has to decide or fill in.
5. Commit and push only when the user asks. A push to `main` publishes the website and the
   PDFs, so it is an outward-facing action: confirm before pushing, and never push broken links
   or placeholders. Leave `.vscode/` and other files you did not make out of commits.

## Scripts

Run from the repository root.

- `scripts/new_minutes.py DATE [--agenda] [--meeting hallitus] [--number N] [--title "..."]`
  creates `meetings/YYYY/DATE_<meeting>.adoc` from the template, as the agenda with `--agenda`
  (delete its `:esityslista:` line to make it the minutes), and carries the previous minutes'
  open actions into § 5 and the action table.
- `scripts/decisions.py YEAR [--check]` writes the year's decision register
  `build/paatokset-YEAR.adoc` from the minutes and reports decisions without an anchor or a
  `Päätös::`; `--check` only checks.
- `scripts/pdf_pages.py PDF OUTDIR [--scale 1.1]` renders every page of a PDF to PNG for review.
- `scripts/screenshot.py URL OUT.png [--width 1440] [--height 2000] [--mobile]` screenshots a
  page with headless Chrome. `--mobile` renders it inside a 390 px frame, because headless
  Chrome will not shrink its window that narrow.

(The paths are relative to this skill: `.claude/skills/arjy-ry/scripts/`.)

## Environment notes (Windows)

- Git Bash rewrites arguments that start with `/` into Windows paths, so
  `eleventy --pathprefix=/arjy-ry/` breaks. Prefix the command with `MSYS_NO_PATHCONV=1`, but
  not for the Docker scripts, which then lose their volume path. Run `create-book-pdf.bat`
  from PowerShell instead.
- The Eleventy preview server (`npm start` in `site/`) watches only `site/`. After editing a
  booklet, `header/` or adding a new page directory, restart it. If a page seems stale, a full
  `npx @11ty/eleventy` build into a scratch `--output` directory tells you the truth.
- `pypdfium2` and `fitz` may live in the user site-packages; run `pdf_pages.py` without `-I`.
