"""Screenshot a web page with headless Chrome or Edge.

Usage: python .claude/skills/arjy-ry/scripts/screenshot.py URL OUT.png
           [--width 1440] [--height 2000] [--mobile]

--mobile renders the page in a 390 px wide frame: headless Chrome does not shrink its window
below about 500 px, so a plain narrow window would not show the phone layout. Set CHROME to
the browser's path if it is not found.
"""
import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

CANDIDATES = [
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "google-chrome", "chromium", "chromium-browser", "microsoft-edge",
]


def find_browser() -> str | None:
    if os.environ.get("CHROME"):
        return os.environ["CHROME"]
    for candidate in CANDIDATES:
        found = candidate if Path(candidate).is_file() else shutil.which(candidate)
        if found:
            return found
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("url")
    parser.add_argument("out")
    parser.add_argument("--width", type=int, default=1440)
    parser.add_argument("--height", type=int, default=2000)
    parser.add_argument("--mobile", action="store_true", help="390 px wide phone layout")
    args = parser.parse_args()

    browser = find_browser()
    if not browser:
        print("Chrome or Edge not found; set CHROME to its path.", file=sys.stderr)
        return 1

    url, width, wrapper = args.url, args.width, None
    if args.mobile:
        width = 390
        wrapper = tempfile.NamedTemporaryFile("w", suffix=".html", delete=False, encoding="utf-8")
        wrapper.write(f'<!DOCTYPE html><html><body style="margin:0">'
                      f'<iframe src="{args.url}" style="width:390px;height:{args.height}px;border:0">'
                      f'</iframe></body></html>')
        wrapper.close()
        url = Path(wrapper.name).as_uri()

    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)
    try:
        subprocess.run([browser, "--headless=new", "--disable-gpu", "--hide-scrollbars",
                        f"--window-size={width},{args.height}", "--virtual-time-budget=3000",
                        f"--screenshot={out}", url],
                       check=True, capture_output=True, timeout=120)
    finally:
        if wrapper:
            os.unlink(wrapper.name)
    print(out)
    return 0 if out.exists() else 1


if __name__ == "__main__":
    sys.exit(main())
