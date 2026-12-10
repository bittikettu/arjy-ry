# Agendas and meeting minutes (esityslistat ja pöytäkirjat)

## Files

- Template: `templates/meeting/minutes_template.adoc`, one template for both the agenda
  (esityslista) and the minutes (pöytäkirja). Theme `arjy-minutes` (article layout, running
  header with title, date and logo), set by `header/minutes_header.adoc`.
- Meeting: `meetings/YYYY/YYYY-MM-DD_<meeting>.adoc`, e.g. `meetings/2027/2027-01-14_hallitus.adoc`.
  The same file is first the agenda, then the minutes. The date-prefixed name is what makes a
  file a document; other `.adoc` files in `meetings/` are treated as includes (attachments,
  long tables).
- Keep `:root: ../..` so the header, theme and logo resolve.
- Signatures: `header/allekirjoitukset.adoc`, included by the template. It is shared by all
  minutes, so a change to it shows in every set rendered after it: change its layout only.

## Agenda or minutes: the `:esityslista:` switch

The header line `:esityslista:` (before the `minutes_header.adoc` include) makes the file the
agenda. `minutes_header.adoc` then sets `{asiakirja}` to "esityslista" for the title, and the
`ifndef::esityslista[]` blocks hide the minutes-only parts: Läsnä/Poissa rows, Toimenpiteet
and Allekirjoitukset. Sentences that differ by tense use one-line conditionals:

```asciidoc
ifdef::esityslista[Puheenjohtaja avaa kokouksen.]
ifndef::esityslista[Puheenjohtaja avasi kokouksen klo hh.mm.]
```

Deleting the line (and its comment) turns the agenda into the minutes. Commit the agenda as
sent before that, so its version stays in the history.

Create the file with the script, which fills the date and number and tells you which minutes
came before:

```sh
python .claude/skills/arjy-ry/scripts/new_minutes.py 2027-01-14 --agenda --meeting hallitus --number 1
```

Without `--agenda` the file starts as the minutes.

## Writing the agenda

- Title: `= Hallituksen kokous N/YYYY — {asiakirja}`. Fill Aika and Paikka, the proposed
  pöytäkirjantarkastajat in `:tarkastaja1:` / `:tarkastaja2:`. § 5 already lists the previous
  minutes' open actions (the script carries them); check the list.
- An item to decide: a short presentation (selostus), then a description list with its anchor:
  `[#paatos-{docdate}-NN]`, `Esitys::` the proposal in the present passive ("Hyväksytään …") and
  `Päätös::` the decision as it will read if the proposal passes, in the past tense
  ("Hyväksyttiin …"). Both are in the agenda that goes out with the notice. Leave `...` where
  the board has not drafted it, and tell the user what is still open.
- An item only for information has no `Esitys::`, so it gets no decision.
- Keep a blank line before every `==` heading; without it the heading becomes text of the list
  above it. `tests/test_new_minutes.py` checks this and the anchors in the template.

## What the bylaws require

The bylaws (`booklets/saannot/saannot.adoc`) call the board **johtokunta**. The template still
says "Hallituksen kokous"; follow the user's choice of word and keep it consistent within one
set of minutes. If the user has not decided, ask once and suggest johtokunta, which matches the bylaws.

**Johtokunnan kokous (§ 9)**
- Called by the chair, or the vice chair when the chair cannot. Notice at least 3 days before.
- Quorum: at least half of the members, the chair or vice chair included.
- Simple majority. A tie is decided by the chair's vote; in elections and closed ballots by lot.
  A closed ballot is held if any member asks.
- Members may take part by post or remotely, during or before the meeting. Record who took
  part remotely.

**Vuosikokous (§ 14, § 16, § 18)**: held every year in February–March. Notice at least 7 days
before (other association meetings 5 days), in the members' bulletin, by letter, by email or
in a newspaper published in Seinäjoki. The agenda must contain, in this order:

1. valitaan kokouksen puheenjohtaja, sihteeri, kaksi pöytäkirjantarkastajaa ja tarvittaessa kaksi ääntenlaskijaa
2. todetaan kokouksen laillisuus ja päätösvaltaisuus
3. hyväksytään kokouksen työjärjestys
4. esitetään tilinpäätös, vuosikertomus ja toiminnantarkastajien lausunto
5. päätetään tilinpäätöksen vahvistamisesta ja vastuuvapauden myöntämisestä johtokunnalle ja muille vastuuvelvollisille
6. vahvistetaan kuluvan toimintavuoden toimintasuunnitelma
7. vahvistetaan kuluvan toimintavuoden jäsenmaksujen suuruus jäsenryhmittäin
8. vahvistetaan kuluvan toimintavuoden talousarvio
9. valitaan yksi tai kaksi toiminnantarkastajaa ja heille varatoiminnantarkastajat
10. päätetään johtokunnan jäsenten lukumäärä (3–10 + puheenjohtaja, § 8)
11. valitaan johtokunnan puheenjohtaja (myös yhdistyksen puheenjohtaja)
12. valitaan johtokunnan muut jäsenet
13. käsitellään muut kokouskutsussa mainitut asiat

Wrap these in the template's opening and closing items (avaus, päättäminen). For an annual
meeting, number the §s to match and drop the board-only items (Talous, Hankinnat).

**Association meetings (§ 17)**: one vote per full member, youth member, honorary chair and
honorary member; supporting members may attend and speak but not vote, nor members more than
3 months late with their fee. Changing the bylaws or dissolving needs 3/4 of the votes cast
and must be in the notice (§ 21, § 22).

**Ylimääräinen kokous (§ 15)**: when a meeting decides, the board sees cause, or 1/10 of the
voting members demand it in writing; held within 30 days of the demand.

**Signatures (§ 20)**: the name of the association is signed by the chair together with the
vice chair, or either of them together with the secretary or treasurer. Minutes are signed by
the chair and secretary and checked by the two pöytäkirjantarkastajat.

## Writing the minutes

- Title line: `= Hallituksen kokous N/YYYY — {asiakirja}` (or johtokunnan, vuosikokous …);
  `{asiakirja}` prints esityslista or pöytäkirja. N is the running number of that body's
  meetings in the year.
- `:docdate:` is the meeting date in ISO form; it prints in the running header.
- `:tarkastaja1:` and `:tarkastaja2:` in the header are the two pöytäkirjantarkastajat; § 3 and
  the signature block print them, so set the names once there.
- Fill the Aika / Paikka / Läsnä / Poissa table. Name the chair and secretary in Läsnä.
- Each item is `== N § Otsikko`. Write what was presented in plain past tense
  ("Rahastonhoitaja esitteli …"), then the decision.
- Delete `:esityslista:` and fill the attendees. Each decision is a description list
  `Esitys:: …` / `Päätös:: …`; correct `Päätös::` where the meeting decided otherwise than
  proposed. Its anchor is `[#paatos-{docdate}-01]` on the line before `Esitys::`, numbered in
  order within the meeting; renumber when you add or remove a decision.
  `{docdate}` resolves to the meeting date, so the id is `paatos-2027-01-14-01`. Use the `[#…]`
  form: `[[paatos-{docdate}-01]]` does not resolve the attribute as a block anchor and turns
  into an inline anchor inside the paragraph. Refer to it with `<<paatos-{docdate}-01>>` in
  the same file, or by date and § in another.
- Purchases (§ Hankinnat) go in the table: item, price in euros, supplier, recipient.
- Member matters (§ Jäsenasiat) carry no personal data: the repository is public. Record
  counts by membership type and refer to the member register ("Hyväksyttiin 3 uutta jäsentä
  jäsenrekisteriin kirjattujen hakemusten mukaisesti"). No names or reasons for applications,
  resignations, warnings or expulsions (bylaws § 7); those stay in the register. If a user
  writes a name there, point this out and suggest the count form.
- An item not discussed: write `Ei käsitelty.` Do not delete the heading.
- Unknown facts (names, sums, times) stay as the template's placeholders and are reported to
  the user; never guess a name or an amount.

## Decision register (päätösluettelo)

`scripts/decisions.py YEAR` collects every anchored decision of the year's minutes into
`build/paatokset-YEAR.adoc` (meeting, §, item, decision; attributes such as `{tarkastaja1}`
resolved), rendered with `create-book-pdf.bat build\paatokset-YEAR.adoc`. Files still marked
`:esityslista:` are skipped. It exits with 1 and lists the problems when a decision has no
anchor or no `Päätös::`, a `Päätös::` is still `...`, or an anchor repeats: run it with
`--check` after writing minutes. CI renders the register for every year into the workflow
artifact; like the minutes, it is not published on the website. Never edit the generated
file: correct the minutes.

## Action items (Toimenpiteet)

- One row per action: what, one owner, due date, status.
- Status roles: `[.open]#Avoin#`, `[.waiting]#Odottaa#`, `[.blocked]#Estynyt#`, `[.done]#Valmis#`.
- At the next meeting, § 5 goes through the previous minutes' table. `new_minutes.py` copies
  every action that is not Valmis into § 5 (as a list) and the new table; update their status
  in the new table at the meeting. It warns when the previous file is still an agenda. Do not
  edit the old minutes' table; the new minutes record the new state.

## Attachments (Liitteet)

List attachments under `[appendix] == Liitteet`, or write `Ei liitteitä.` Put an attachment
that is a document of its own next to the minutes as an include file (a name without the date
prefix) and include it, or reference the booklet or file by name.

## Check and render

```sh
create-book-pdf.bat 2027-01-14          # Windows: all minutes of that date
sh create-book-pdf.sh 2027-01-14        # Linux/macOS
python .claude/skills/arjy-ry/scripts/pdf_pages.py build/2027-01-14_hallitus.pdf <scratch>
```

Look at the pages: header, table, decisions, action statuses in colour, signature block on its
own lines. An uncommitted file renders with a `-dirty` version: that is a draft. The final PDF
is rendered after the minutes are committed (see `publishing.md`).
