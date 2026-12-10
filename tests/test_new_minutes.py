"""Checks for the meeting template and the script that fills it."""
import datetime as dt
import importlib.util
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / ".claude/skills/arjy-ry/scripts/new_minutes.py"
spec = importlib.util.spec_from_file_location("new_minutes", SCRIPT)
new_minutes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(new_minutes)

DATE = dt.date(2027, 1, 14)


class MeetingTemplateTests(unittest.TestCase):
    def setUp(self):
        self.template = new_minutes.TEMPLATE.read_text(encoding="utf-8")

    def test_agenda_keeps_switch_and_minutes_drop_it(self):
        agenda = new_minutes.fill_template(self.template, DATE, "1", agenda=True)
        minutes = new_minutes.fill_template(self.template, DATE, "1")
        self.assertRegex(agenda, r"(?m)^:esityslista:$")
        self.assertNotRegex(minutes, r"(?m)^:esityslista:$")
        self.assertNotIn("// Esityslista:", minutes)
        for text in (agenda, minutes):
            self.assertIn("= Hallituksen kokous 1/2027 — {asiakirja}\n", text)
            self.assertIn(":docdate: 2027-01-14", text)
            self.assertIn("|Aika |14.1.2027 klo hh.mm", text)
        # Only the switch differs.
        self.assertEqual(len(agenda.splitlines()) - len(minutes.splitlines()), 2)

    def test_switch_sits_before_the_header_include(self):
        switch = self.template.index(":esityslista:")
        self.assertLess(switch, self.template.index("include::{root}/header/minutes_header.adoc[]"))
        header = (ROOT / "header/minutes_header.adoc").read_text(encoding="utf-8")
        self.assertIn("ifdef::esityslista[:asiakirja: esityslista]", header)
        self.assertIn("ifndef::esityslista[:asiakirja: pöytäkirja]", header)

    def test_conditionals_are_balanced(self):
        for path in (new_minutes.TEMPLATE, ROOT / "header/allekirjoitukset.adoc"):
            text = path.read_text(encoding="utf-8")
            opened = len(re.findall(r"(?m)^ifn?def::[\w-]+\[\]$", text))
            closed = len(re.findall(r"(?m)^endif::\[\]$", text))
            self.assertEqual(opened, closed, path.name)

    def test_every_proposal_has_a_decision_and_a_unique_anchor(self):
        lines = self.template.splitlines()
        anchors = [line for line in lines if line.startswith("[#paatos-{docdate}-")]
        self.assertEqual(len(anchors), len(set(anchors)))
        for i, line in enumerate(lines):
            if line.startswith("Esitys::"):
                self.assertTrue(lines[i - 1].startswith("[#paatos-{docdate}-"), line)
                self.assertTrue(lines[i + 1].startswith("Päätös::"), line)

    def test_headings_have_a_blank_line_before(self):
        # Preprocessor lines (ifdef, ifndef, endif) vanish before parsing: skip them.
        lines = [line for line in self.template.splitlines()
                 if not re.match(r"(ifn?def|endif)::[\w-]*\[\]$", line)]
        for i, line in enumerate(lines[1:], 1):
            if line.startswith("== "):
                before = i - 1
                while lines[before].startswith("["):  # block attributes such as [appendix]
                    before -= 1
                self.assertEqual(lines[before].strip(), "", line)


PREVIOUS = """= Hallituksen kokous 1/2027 — {asiakirja}
:docdate: 2027-01-14

== Toimenpiteet

// Tilat: [.open]#Avoin#, [.done]#Valmis#.
[cols="5a,2,2,1",options="header"]
|===
|Toimenpide |Vastuuhenkilö |Määräpäivä |Tila
|Tilaa drone |Matti |31.1.2027 |[.done]#Valmis#
|Päivitä
jäsenrekisteri |Liisa |15.2.2027 |[.open]#Avoin#
|Kysy tarjous |Pekka | |[.waiting]#Odottaa#
| | | |[.open]#Avoin#
|===
"""


class CarryActionsTests(unittest.TestCase):
    def test_open_actions_skip_done_and_empty_rows(self):
        actions = new_minutes.open_actions(PREVIOUS)
        self.assertEqual([a[0] for a in actions], ["Päivitä\njäsenrekisteri", "Kysy tarjous"])
        self.assertEqual(actions[1], ["Kysy tarjous", "Pekka", "", "[.waiting]#Odottaa#"])

    def test_no_table_means_no_actions(self):
        self.assertEqual(new_minutes.open_actions("= Kokous\n\n== 1 § Avaus\n"), [])

    def test_actions_go_to_item_5_and_the_table(self):
        template = new_minutes.TEMPLATE.read_text(encoding="utf-8")
        text = new_minutes.fill_template(template, DATE, "2", agenda=True)
        carried = new_minutes.carry_actions(text, new_minutes.open_actions(PREVIOUS),
                                            dt.date(2027, 1, 14))
        item5 = carried.split("== 5 §")[1].split("== 6 §")[0]
        self.assertIn("Edellisen kokouksen 14.1.2027 avoimet toimenpiteet:", item5)
        self.assertIn("* Päivitä jäsenrekisteri (Liisa, 15.2.2027): [.open]#Avoin#", item5)
        self.assertIn("* Kysy tarjous (Pekka): [.waiting]#Odottaa#", item5)
        self.assertLess(item5.index("* Kysy tarjous"), item5.index("[#paatos-{docdate}-04]"))
        self.assertIn("|Kysy tarjous |Pekka | |[.waiting]#Odottaa#\n| | | |[.open]#Avoin#\n",
                      carried)
        self.assertNotIn("Tilaa drone", carried)

    def test_nothing_to_carry_leaves_text_unchanged(self):
        text = new_minutes.fill_template(new_minutes.TEMPLATE.read_text(encoding="utf-8"), DATE)
        self.assertEqual(new_minutes.carry_actions(text, [], DATE), text)


if __name__ == "__main__":
    unittest.main()
