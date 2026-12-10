"""Create meeting minutes from the template.

Usage (from the repository root):
    python .claude/skills/arjy-ry/scripts/new_minutes.py 2027-01-14 [--meeting hallitus]
        [--number 1] [--title "Johtokunnan kokous 1/2027 — pöytäkirja"]

Writes meetings/YYYY/YYYY-MM-DD_<meeting>.adoc with the date, number and decision anchor
filled in, refuses to overwrite, and prints the previous minutes of the same meeting so their
open actions can be carried over to § 5.
"""
import argparse
import datetime as dt
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
TEMPLATE = ROOT / "templates" / "meeting" / "minutes_template.adoc"


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("date", help="meeting date, YYYY-MM-DD")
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

    text = TEMPLATE.read_text(encoding="utf-8")
    number = args.number or "N"
    text = text.replace("N/YYYY", f"{number}/{date.year}", 1)
    if args.title:
        text = re.sub(r"^= .*$", f"= {args.title}", text, count=1, flags=re.M)
    text = text.replace(":docdate: YYYY-MM-DD", f":docdate: {date.isoformat()}")
    text = text.replace("paatos-YYYY-MM-DD-", f"paatos-{date.isoformat()}-")
    text = text.replace("|Aika |pp.kk.vvvv", f"|Aika |{date.day}.{date.month}.{date.year}", 1)

    folder.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8", newline="\n")
    print(f"Created {target.relative_to(ROOT).as_posix()}")

    earlier = sorted(p for p in (ROOT / "meetings").glob(f"*/*_{args.meeting}.adoc")
                     if p.name[:10] < date.isoformat())
    if earlier:
        print(f"Previous minutes: {earlier[-1].relative_to(ROOT).as_posix()}"
              " (carry its open actions to § 5 and the Toimenpiteet table)")
    else:
        print("No previous minutes of this meeting.")
    print("Still to fill: time, place, attendees, items, decisions, actions."
          + ("" if args.number or args.title else " Also the meeting number (N)."))
    return 0


if __name__ == "__main__":
    sys.exit(main())
