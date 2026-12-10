"""The association's public facts must not carry placeholders onto the website or the PDFs.

A value that is not decided yet stays commented out (see header/yhteystiedot.adoc); a
placeholder such as "place" or "https://…" would be published as a broken link.
"""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[1]
PLACEHOLDER = re.compile(r"…|\.\.\.|example\.|^(place|tbd|todo|xxx)$|^https?://$", re.IGNORECASE)


def active_lines(text: str, comment: str) -> list[str]:
    """Lines that are not comments."""
    return [line for line in text.splitlines() if not line.lstrip().startswith(comment)]


def is_placeholder(value: str) -> bool:
    return not value.strip() or bool(PLACEHOLDER.search(value.strip()))


class SiteFactTests(unittest.TestCase):
    def test_placeholder_pattern(self):
        for value in ["place", "https://…", "https://", "hallitus@example.fi", "...", ""]:
            self.assertTrue(is_placeholder(value), value)
        for value in ["https://secure.membook.fi/joining/x/", "hallitus@arjy.fi", "1234567-8"]:
            self.assertFalse(is_placeholder(value), value)

    def test_contact_details_have_no_placeholders(self):
        text = (ROOT / "header/yhteystiedot.adoc").read_text(encoding="utf-8")
        for line in active_lines(text, "//"):
            match = re.match(r"^:(arjy-[a-z-]+):[ \t]*(.*?)[ \t]*$", line)
            if match:
                name, value = match.groups()
                self.assertFalse(is_placeholder(value),
                                 f"{name} is a placeholder ({value!r}): comment it out until decided")

    def test_site_links_have_no_placeholders(self):
        text = (ROOT / "site/src/_data/site.js").read_text(encoding="utf-8")
        code = "\n".join(active_lines(text, "//"))
        for value in re.findall(r"\burl:\s*\"([^\"]*)\"", code):
            self.assertFalse(is_placeholder(value), f"site.js url {value!r} is a placeholder")


if __name__ == "__main__":
    unittest.main()
