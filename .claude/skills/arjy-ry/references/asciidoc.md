# AsciiDoc in this repository

Asciidoctor PDF renders the PDFs (in the `arjy/asciidoc` Docker image); Asciidoctor.js renders
the website. Write AsciiDoc that works in both: no PDF-only extensions inside text that the
website includes.

## Shared attributes

`header/common.adoc` (included by both headers) sets Finnish captions (Kuva, Taulukko, Huom,
Vinkki, Tärkeää, Varoitus, Huomio, Sisällys, Liite), `:lang: fi`, section anchors, and the git
attributes `{git-version}`, `{git-commit}`, `{git-date}`, `{git-branch}` from `version.adoc`
(written by the render scripts; `tuntematon` without it). The website sets the same captions.

`header/booklet_header.adoc`: book doctype, `arjy` theme, title page, TOC, cover logo.
`header/minutes_header.adoc`: article doctype, `arjy-minutes` theme.
`header/yhteystiedot.adoc`: the association's contact details as `arjy-*` attributes.

Every document sets `:root:` to the path from its folder to the repository root (`../..` for
`booklets/<name>/` and `meetings/YYYY/`) before including a header.

## Conventions

- Finnish text, Finnish typography: en dash for ranges (`15–26`, `helmi–maaliskuu`), em dash
  with spaces in the brand line (`Ärjy ry — Etelä-Pohjanmaa Support Squad`), `§` after the
  number with a space (`4 §`), dates `10.12.2026` in text and ISO `2026-12-10` in attributes
  and file names, decimal comma in sums (`1 250,00 €`).
- One sentence per line is not required; wrap at about 100 characters.
- Headings: `==` chapters (booklets) or items (minutes, `== 3 § Otsikko`), `===` sections.
- Lists: `*` bullets, `.` numbered steps (only for real sequences), `Termi::` term lists.
- Emphasis: `*bold*` for a defined term or decision label, `_italic_` rarely.
- Links: `https://example.fi[teksti]`, `mailto:{arjy-email}[{arjy-email}]`, site-internal
  `link:/sivu/[teksti]`, cross-reference `<<anchor>>` with anchors `[#paatos-{docdate}-01]` (use `[#id]`, not `[[id]]`, when the id contains an
  attribute).
- Comments: `//` line, `////` block. Use them for instructions to the next editor.
- Conditionals: `ifdef::attr[]` … `endif::[]`, `ifndef::attr[]`. They may sit inside lists and
  paragraphs, because they are processed before parsing.
- Line breaks within a paragraph: `[%hardbreaks]` on the paragraph, or ` +` at the end of a
  line that is always followed by another.
- Tables: `[cols="2,3,1",options="header"]` and `|===`. Keep them narrow; on the website prefer
  term lists.
- Admonitions: `NOTE:`, `TIP:`, `IMPORTANT:`, `WARNING:`, `CAUTION:` (Huom, Vinkki, …).
- Includes: paths are relative to the file that contains the include line. Use
  `include::file.adoc[tag=name]` to take part of a file; mark it with `// tag::name[]` and
  `// end::name[]`.
- Images: `image::kuva.jpg[Alt text,pdfwidth=60%]`, file next to the document.

## Pitfalls

- An attribute entry with no value (`:arjy-email:`) is set (to empty), so `ifdef` is true.
  Comment the line out instead.
- An attribute defined in a booklet's header is not visible to a website page that includes
  only the tagged body. Define it inside the tag or in an included shared file.
- `{set:cellbgcolor:…}` stays in effect until `:cellbgcolor!:`; reset it after each coloured table.
- Text after `include::` on the same line is not allowed; keep includes on their own line.
- Do not put `= Title` inside an included region: it would start a new document title.
