"""Checks for the decision register script."""
import importlib.util
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / ".claude/skills/arjy-ry/scripts/decisions.py"
spec = importlib.util.spec_from_file_location("decisions", SCRIPT)
decisions = importlib.util.module_from_spec(spec)
spec.loader.exec_module(decisions)

MINUTES = """= Hallituksen kokous 3/2027 — {asiakirja}
:root: ../..
include::{root}/header/minutes_header.adoc[]
:docdate: 2027-03-04
:tarkastaja1: Anna A
:tarkastaja2: Bertta B

== 3 § Pöytäkirjantarkastajien valinta

[#paatos-{docdate}-01]
Esitys:: Valitaan pöytäkirjantarkastajiksi {tarkastaja1} ja {tarkastaja2}.
Päätös:: Valittiin pöytäkirjantarkastajiksi {tarkastaja1} ja {tarkastaja2}.

== 6 § Talous

Rahastonhoitaja esitteli tilanteen.

[#paatos-{docdate}-02]
Esitys:: Hyväksytään laskut
liitteen mukaisesti.
Päätös:: Hyväksyttiin laskut | yhteensä 120 €.

== 7 § Hankinnat

[#paatos-{docdate}-03]
Esitys:: ...
Päätös:: ...

== 8 § Jäsenasiat

Esitys:: Ilman tunnistetta.
Päätös:: Hyväksyttiin.

== 9 § Muut asiat

[#paatos-{docdate}-02]
Esitys:: Toistuva tunniste.
"""


class DecisionTests(unittest.TestCase):
    def setUp(self):
        self.minutes = decisions.read_minutes(Path("2027-03-04_hallitus.adoc"), MINUTES)

    def test_title_date_and_decisions(self):
        self.assertEqual(self.minutes.title, "Hallituksen kokous 3/2027")
        self.assertEqual(self.minutes.date, "2027-03-04")
        self.assertFalse(self.minutes.agenda)
        first, second = self.minutes.decisions[:2]
        self.assertEqual(first.anchor, "paatos-2027-03-04-01")
        self.assertEqual(first.item, "3 § Pöytäkirjantarkastajien valinta")
        self.assertEqual(first.decision, "Valittiin pöytäkirjantarkastajiksi Anna A ja Bertta B.")
        self.assertEqual(second.proposal, "Hyväksytään laskut liitteen mukaisesti.")

    def test_problems_are_reported(self):
        problems = "\n".join(self.minutes.problems)
        self.assertIn("paatos-2027-03-04-03 (7 § Hankinnat): Päätös:: is still '...'", problems)
        self.assertIn("Esitys:: in '8 § Jäsenasiat' has no [#paatos-…] anchor", problems)
        self.assertIn("paatos-2027-03-04-02: the anchor repeats", problems)
        self.assertIn("paatos-2027-03-04-02 (9 § Muut asiat): no Päätös::", problems)

    def test_clean_minutes_have_no_problems(self):
        clean = MINUTES.split("== 7 §")[0]
        self.assertEqual(decisions.read_minutes(Path("x.adoc"), clean).problems, [])

    def test_agenda_is_marked_and_left_out_of_the_register(self):
        agenda_text = MINUTES.replace(":root: ../..", ":root: ../..\n:esityslista:")
        agenda = decisions.read_minutes(Path("2027-03-04_hallitus.adoc"), agenda_text)
        self.assertTrue(agenda.agenda)
        self.assertFalse(any("still '...'" in p for p in agenda.problems))
        text = decisions.register("2027", [agenda])
        self.assertIn("Vuoden pöytäkirjoissa ei ole kirjattuja päätöksiä.", text)

    def test_register_document(self):
        text = decisions.register("2027", [self.minutes])
        self.assertTrue(text.startswith("= Päätösluettelo 2027\n:root: ..\n"))
        self.assertIn(":docdate: 2027-03-04", text)
        self.assertIn("== Hallituksen kokous 3/2027, 4.3.2027", text)
        self.assertIn("|3 § |Pöytäkirjantarkastajien valinta |Valittiin", text)
        self.assertIn("Hyväksyttiin laskut \\| yhteensä 120 €.", text, "pipes are escaped")

    def test_template_has_no_problems_but_placeholders(self):
        template = (ROOT / "templates/meeting/minutes_template.adoc").read_text(encoding="utf-8")
        minutes = decisions.read_minutes(Path("t.adoc"), template)
        self.assertTrue(minutes.agenda, "the template starts as an agenda")
        self.assertEqual(minutes.problems, [])
        self.assertEqual(len(minutes.decisions), 8)


if __name__ == "__main__":
    unittest.main()
