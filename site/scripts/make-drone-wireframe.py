"""Draw the front page's drone wireframe, src/assets/img/drone-wireframe.svg, from the 3D model
shorts/assets/evo_max_4t.glb with Sculta (https://github.com/wrong-nebula/sculta).

Sculta loads the model, remeshes its 72 overlapping parts into one watertight solid (2 mm
voxels) and draws a four-view engineering sheet. This script keeps the top view's edges,
joins them into one path and colours it brand cyan; the page sets its opacity.

Run again if the model changes:
    python site/scripts/make-drone-wireframe.py [--sculta PATH]
The Sculta CLI is taken from --sculta, the SCULTA environment variable or PATH.
"""
import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MODEL = ROOT / "shorts" / "assets" / "evo_max_4t.glb"
OUT = ROOT / "site" / "src" / "assets" / "img" / "drone-wireframe.svg"
CYAN = "#00D2FF"
# Remesh voxel size, m: fine enough to keep the arms and propellers (the drone is 0.6 m wide).
VOXEL = 0.002
# The sheet draws the top view (X-Y) in its lower left quarter; the sheet is 1200 x 900.
TOP_VIEW = (0, 450, 600, 900)
PAD = 4


def sculta_cli(given):
    path = given or os.environ.get("SCULTA") or shutil.which("sculta")
    if not path:
        sys.exit("Sculta CLI not found: pass --sculta PATH or set SCULTA")
    return path


def draw_sheet(cli, sheet):
    code = f'drone = load("{MODEL.as_posix()}") | remesh(voxel_size={VOXEL})\n'
    run = subprocess.run([cli, "eval", "--strict", "--draw", str(sheet)], input=code,
                         text=True, capture_output=True)
    print(run.stdout.strip())
    if run.returncode != 0 or "WT=ok" not in run.stdout:
        sys.exit(f"Sculta failed:\n{run.stderr}")


def top_view_segments(sheet):
    """The edges of the top view: the model's line group that lies in the top view's quarter."""
    x0, y0, x1, y1 = TOP_VIEW
    for attrs, body in re.findall(r"<g([^>]*)>(.*?)</g>", sheet.read_text(encoding="utf-8"), re.S):
        if "stroke-linecap" not in attrs:
            continue  # dimension lines and the title block
        segs = [tuple(map(float, m)) for m in
                re.findall(r'x1="([\d.]+)" y1="([\d.]+)" x2="([\d.]+)" y2="([\d.]+)"', body)]
        if segs and all(x0 <= s[0] <= x1 and y0 <= s[1] <= y1 for s in segs):
            return segs
    sys.exit("No top view found in the Sculta sheet: has its layout changed?")


def chains(segs):
    """Join segments that share end points into polylines, so the path needs fewer moves."""
    key = lambda x, y: (round(x, 1), round(y, 1))
    ends = defaultdict(list)
    for i, (ax, ay, bx, by) in enumerate(segs):
        ends[key(ax, ay)].append(i)
        ends[key(bx, by)].append(i)
    used = [False] * len(segs)
    out = []
    for i, (ax, ay, bx, by) in enumerate(segs):
        if used[i]:
            continue
        used[i] = True
        line = [key(ax, ay), key(bx, by)]
        while True:
            nxt = next((j for j in ends[line[-1]] if not used[j]), None)
            if nxt is None:
                break
            used[nxt] = True
            cx, cy, dx, dy = segs[nxt]
            line.append(key(dx, dy) if key(cx, cy) == line[-1] else key(cx, cy))
        out.append(line)
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--sculta", help="path to the Sculta CLI")
    cli = sculta_cli(ap.parse_args().sculta)
    with tempfile.TemporaryDirectory() as tmp:
        sheet = Path(tmp) / "sheet.svg"
        draw_sheet(cli, sheet)
        segs = top_view_segments(sheet)
    lines = chains(segs)
    xs = [x for line in lines for x, _ in line]
    ys = [y for line in lines for _, y in line]
    ox, oy = min(xs) - PAD, min(ys) - PAD
    w, h = max(xs) - ox + PAD, max(ys) - oy + PAD
    fmt = lambda v: f"{v:.1f}".rstrip("0").rstrip(".")
    d = "".join("M" + "L".join(f"{fmt(x - ox)} {fmt(y - oy)}" for x, y in line) for line in lines)
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {fmt(w)} {fmt(h)}">'
           f"<!-- Autel EVO Max 4T from above, drawn by site/scripts/make-drone-wireframe.py -->"
           f'<path d="{d}" fill="none" stroke="{CYAN}" stroke-width="0.8" '
           f'stroke-linecap="round" stroke-linejoin="round"/></svg>\n')
    OUT.write_text(svg, encoding="utf-8")
    print(f"{OUT.relative_to(ROOT)}: {len(segs)} edges in {len(lines)} lines, "
          f"{fmt(w)} x {fmt(h)}, {len(svg.encode()) // 1024} kB")


if __name__ == "__main__":
    main()
