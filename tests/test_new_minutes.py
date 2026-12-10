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


if __name__ == "__main__":
    unittest.main()
