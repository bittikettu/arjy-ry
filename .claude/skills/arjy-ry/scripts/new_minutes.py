"""Create a meeting's agenda or minutes from the template.

Usage (from the repository root):
    python .claude/skills/arjy-ry/scripts/new_minutes.py 2027-01-14 [--agenda]
        [--meeting hallitus] [--number 1] [--title "Hallituksen kokous 1/2027 — {asiakirja}"]

Writes meetings/YYYY/YYYY-MM-DD_<meeting>.adoc with the date and number filled in, refuses
to overwrite, and carries the open actions (status not Valmis) of the previous minutes of the
same meeting into § 5 and the Toimenpiteet table. One file serves as both documents: with --agenda it keeps the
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


EMPTY_ACTION_ROW = "| | | |[.open]#Avoin#\n"


def open_actions(minutes: str) -> list[list[str]]:
    """The rows of a minutes' Toimenpiteet table whose status is not Valmis.

    Each row is a list of cell texts: what, owner, due date, status.
    """
    heading = re.search(r"^== Toimenpiteet[ \t]*$", minutes, flags=re.M)
    if not heading:
        return []
    table = re.search(r'^\[cols="([^"]*)"([^\]]*)\]\n\|===\n(.*?)^\|===', minutes[heading.end():],
                      flags=re.M | re.S)
    if not table:
        return []
    columns = len(table.group(1).split(","))
    body = re.sub(r"(?m)^//.*\n", "", table.group(3))
    cells = [cell.strip() for cell in re.split(r"(?<!\\)\|", body)][1:]
    rows = [cells[i:i + columns] for i in range(0, len(cells) - columns + 1, columns)]
    if "header" in table.group(2):
        rows = rows[1:]
    return [row for row in rows
            if any(row[:-1]) and "[.done]" not in row[-1]]


def carry_actions(text: str, actions: list[list[str]], previous: dt.date) -> str:
    """Write open actions of the previous minutes into § 5 and the Toimenpiteet table."""
    if not actions:
        return text
    items = []
    for what, *details, status in actions:
        details = ", ".join(" ".join(d.split()) for d in details if d)
        items.append(f"* {' '.join(what.split())}" + (f" ({details})" if details else "")
                     + f": {status}")
    listing = (f"Edellisen kokouksen {previous.day}.{previous.month}.{previous.year} avoimet "
               "toimenpiteet:\n\n" + "\n".join(items) + "\n\n")
    item5 = re.search(r"^== \d+ § Edellisen kokouksen.*$", text, flags=re.M)
    if item5:
        anchor = text.find("[#paatos-", item5.end())
        if anchor != -1:
            text = text[:anchor] + listing + text[anchor:]
    rows = "".join(f"|{what} |{' '.join(who.split())} |{' '.join(due.split())} |{status}\n"
                   for what, who, due, status in (a[:4] for a in actions if len(a) >= 4))
    return text.replace(EMPTY_ACTION_ROW, rows + EMPTY_ACTION_ROW, 1)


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
    earlier = sorted(p for p in (ROOT / "meetings").glob(f"*/*_{args.meeting}.adoc")
                     if p.name[:10] < date.isoformat())
    actions = []
    if earlier:
        previous_text = earlier[-1].read_text(encoding="utf-8")
        actions = open_actions(previous_text)
        text = carry_actions(text, actions, dt.date.fromisoformat(earlier[-1].name[:10]))

    folder.mkdir(parents=True, exist_ok=True)
    target.write_text(text, encoding="utf-8", newline="\n")
    kind = "agenda (delete the :esityslista: line to make it the minutes)" if args.agenda else "minutes"
    print(f"Created {target.relative_to(ROOT).as_posix()} as the {kind}")

    if earlier:
        previous = earlier[-1].relative_to(ROOT).as_posix()
        print(f"Previous minutes: {previous}: {len(actions)} open action(s) carried to § 5 and"
              " the Toimenpiteet table; update their status")
        if re.search(r"(?m)^:esityslista:$", previous_text):
            print(f"Warning: {previous} is still an agenda (:esityslista: is set); its minutes"
                  " were not finished", file=sys.stderr)
    else:
        print("No previous minutes of this meeting.")
    todo = ("time, place, minute checkers, items, proposals and decisions" if args.agenda
            else "time, place, attendees, items, decisions, actions")
    print(f"Still to fill: {todo}."
          + (" Also the meeting number (N)." if "N/" in text.split("\n", 1)[0] else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
