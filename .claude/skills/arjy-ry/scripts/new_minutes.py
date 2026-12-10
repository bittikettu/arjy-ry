"""Create a meeting's agenda or minutes from the template.

Usage (from the repository root):
    python .claude/skills/arjy-ry/scripts/new_minutes.py 2027-01-14 [--agenda]
        [--meeting hallitus] [--number 1] [--title "Hallituksen kokous 1/2027 — {asiakirja}"]

Writes meetings/YYYY/YYYY-MM-DD_<meeting>.adoc with the date and number filled in, refuses
to overwrite, and prints the previous minutes of the same meeting so their open actions can
be carried over to § 5. One file serves as both documents: with --agenda it keeps the
:esityslista: line, which hides the minutes-only parts and names the document esityslista.
Deleting that line later turns the agenda into the minutes.
"""
import argparse
import datetime as dt
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
TEMPLATE = ROOT / "templates" / "meeting" / "minutes_template.adoc"
# The agenda switch and the comment line that explains it.
AGENDA_SWITCH = re.compile(r"^// Esityslista: .*\n:esityslista:\n", flags=re.M)


def fill_template(text: str, date: dt.date, number: str | None = None,
                  title: str | None = None, agenda: bool = False) -> str:
    """Fill the template's number, date and time row, and set agenda or minutes."""
    text = text.replace("N/YYYY", f"{number or 'N'}/{date.year}", 1)
    if title:
        text = re.sub(r"^= .*$", lambda _: f"= {title}", text, count=1, flags=re.M)
    text = text.replace(":docdate: YYYY-MM-DD", f":docdate: {date.isoformat()}")
    text = text.replace("|Aika |pp.kk.vvvv", f"|Aika |{date.day}.{date.month}.{date.year}", 1)
    if not agenda:
        text = AGENDA_SWITCH.sub("", text, count=1)
    return text


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("date", help="meeting date, YYYY-MM-DD")
    parser.add_argument("--agenda", action="store_true",
                        help="start as the agenda (esityslista); delete :esityslista: for the minutes")
    parser.add_argument("--meeting", default="hallitus",
                        help="file name part: hallitus, johtokunta, vuosikokous, … (default hallitus)")
    parser.add_argument("--number", help="running number of the meeting in the year (N in N/YYYY)")
    parser.add_argument("--title", help="full title line text, replacing the template's title")
    args = parser.parse_args()

    try:
        date = dt.date.fromisoformat(args.date)
    except ValueError:
        parser.error("date must be YYYY-MM-DD")
    if not re.fullmatch(r"[a-z0-9-]+", args.meeting):
        parser.error("--meeting must be lowercase ASCII letters, digits and hyphens")

    folder = ROOT / "meetings" / f"{date.year}"
    target = folder / f"{date.isoformat()}_{args.meeting}.adoc"
    if target.exists():
        print(f"Exists already, not overwritten: {target.relative_to(ROOT).as_posix()}", file=sys.stderr)
        return 1

    text = fill_template(TEMPLATE.read_text(encoding="utf-8"), date, args.number, args.title,
                         args.agenda)
    folder.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8", newline="\n")
    kind = "agenda (delete the :esityslista: line to make it the minutes)" if args.agenda else "minutes"
    print(f"Created {target.relative_to(ROOT).as_posix()} as the {kind}")

    earlier = sorted(p for p in (ROOT / "meetings").glob(f"*/*_{args.meeting}.adoc")
                     if p.name[:10] < date.isoformat())
    if earlier:
        print(f"Previous minutes: {earlier[-1].relative_to(ROOT).as_posix()}"
              " (carry its open actions to § 5 and the Toimenpiteet table)")
    else:
        print("No previous minutes of this meeting.")
    todo = ("time, place, minute checkers, items, proposals and decisions" if args.agenda
            else "time, place, attendees, items, decisions, actions")
    print(f"Still to fill: {todo}."
          + (" Also the meeting number (N)." if "N/" in text.split("\n", 1)[0] else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
