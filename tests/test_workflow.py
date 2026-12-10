"""Workflow regression checks; uses a fake renderer, no Docker or Ruby required."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="arjy workflow ")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name in ["CMakeLists.txt", "container.conf"]:
            shutil.copy2(ROOT / name, self.root / name)
        for name in ["cmake", "theme", "header", "img", "templates"]:
            shutil.copytree(ROOT / name, self.root / name)

    def run_cmake(self, *args, ok=True):
        result = subprocess.run(["cmake", *map(str, args)], cwd=self.root,
                                capture_output=True, text=True)
        if ok:
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def test_pdf_check_rejects_missing_and_non_pdf(self):
        fake = self.root / "bad.pdf"
        fake.write_text("renderer error")
        self.run_cmake("-DARJY_CMD=check", f"-DARJY_PDFS={fake}",
                       "-P", "cmake/arjy_tools.cmake", ok=False)
        self.run_cmake("-DARJY_CMD=check", "-DARJY_PDFS=missing.pdf",
                       "-P", "cmake/arjy_tools.cmake", ok=False)
        self.run_cmake("-DARJY_CMD=check", "-P", "cmake/arjy_tools.cmake", ok=False)

    def test_git_version_file(self):
        version = self.root / "version.adoc"
        def generate():
            self.run_cmake("-DARJY_CMD=version", f"-DARJY_ROOT={self.root}",
                           "-P", "cmake/arjy_tools.cmake")
            return version.read_text()
        self.assertIn(":git-version: tuntematon", generate(), "no repository")
        (self.root / ".gitignore").write_text("version.adoc\noutput/\n")
        git = ["git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid"]
        for args in (["init", "-q"], ["add", "-A"], ["commit", "-q", "-m", "init"],
                     ["tag", "v1.0"]):
            subprocess.run([*git, *args], cwd=self.root, check=True)
        text = generate()
        self.assertIn(":git-version: v1.0\n", text)
        self.assertRegex(text, r":git-commit: [0-9a-f]{7}\n:git-date: \d{4}-\d\d-\d\d\n")
        before = version.stat().st_mtime_ns
        time.sleep(1.1)
        generate()
        self.assertEqual(version.stat().st_mtime_ns, before, "unchanged version is not rewritten")
        (self.root / "meetings").mkdir()
        (self.root / "meetings/new.adoc").write_text("= New\n")
        self.assertIn(":git-version: v1.0-dirty\n", generate(), "untracked file marks dirty")

    def test_no_meetings_builds_booklets(self):
        launcher, generator = self.fake_renderer()
        for name in ["saannot", "esite"]:
            booklet = self.root / f"booklets/{name}/{name}.adoc"
            booklet.parent.mkdir(parents=True)
            booklet.write_text(f"= {name}\n")
        out = self.run_cmake("-S", ".", "-B", "output", *generator,
                             f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}")
        self.assertIn("No meeting minutes found", out)
        self.assertIn("0 selected by MEETING, 2 booklets", out)
        self.run_cmake("--build", "output", "--target", "booklet-saannot")
        self.assertEqual([Path(p).name for p in self.renders()], ["saannot.pdf"])
        self.run_cmake("--build", "output")
        self.assertEqual(sorted(Path(p).name for p in self.renders()),
                         ["esite.pdf", "saannot.pdf"], "default build renders the booklets once")
        self.run_cmake("--build", "output", "--target", "meeting-pdf")
        self.run_cmake("--build", "output", "--target", "verify")
        # An explicit year must still have minutes.
        self.run_cmake("-S", ".", "-B", "year", "-DYEAR=2030",
                       f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}", ok=False)

    def test_selected_booklet_is_not_built_twice(self):
        launcher, generator = self.fake_renderer()
        booklet = self.root / "booklets/saannot/saannot.adoc"
        booklet.parent.mkdir(parents=True)
        booklet.write_text("= Säännöt\n")
        self.run_cmake("-S", ".", "-B", "output", *generator,
                       "-DMEETING=booklets/saannot/saannot.adoc",
                       f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}")
        self.run_cmake("--build", "output")
        self.run_cmake("--build", "output", "--target", "booklet-pdf")
        self.assertEqual(len(self.renders()), 1)

    def test_select_document_by_path(self):
        launcher = shutil.which("cmake")  # any existing program; nothing is built
        out = self.run_cmake("-S", ".", "-B", "output",
                             "-DMEETING=templates/booklet/booklet_template.adoc",
                             f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}")
        self.assertIn("Renderer:", out)
        self.run_cmake("-S", ".", "-B", "missing", "-DMEETING=booklets/none.adoc",
                       f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}", ok=False)

    def fake_renderer(self):
        """A stub asciidoctor-pdf that writes a minimal PDF and logs each render.

        Returns the launcher and the CMake generator arguments."""
        renderer = self.root / "renderer.py"
        renderer.write_text('''import pathlib, sys
root = pathlib.Path(__file__).parent
if (root / "fail").exists():
    sys.exit(2)
output = pathlib.Path(sys.argv[sys.argv.index("-o") + 1])
output.write_bytes(b"%PDF-1.7\\n%%EOF\\n")
with (root / "renders.log").open("a") as log:
    log.write(str(output) + "\\n")
''')
        if os.name == "nt":
            launcher = self.root / "renderer.cmd"
            launcher.write_text(f'@echo off\n"{sys.executable}" "{renderer}" %*\n')
            make = shutil.which("mingw32-make")
            generator = ["-G", "MinGW Makefiles", f"-DCMAKE_MAKE_PROGRAM={make}"] if make else []
        else:
            launcher = self.root / "renderer"
            launcher.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{renderer}" "$@"\n')
            launcher.chmod(0o755)
            generator = []
        return launcher, generator

    def renders(self):
        log = self.root / "renders.log"
        return log.read_text().splitlines() if log.exists() else []

    def test_build_multiple_outputs_and_dependencies(self):
        # The stub checks build orchestration; a real Docker export is tested separately.
        launcher, generator = self.fake_renderer()
        for date in ["2026-11-05", "2026-11-12"]:
            note = self.root / f"meetings/2026/{date}_hallitus.adoc"
            note.parent.mkdir(parents=True, exist_ok=True)
            note.write_text(f"= Hallituksen kokous\n:docdate: {date}\n\n== 1 § Kokouksen avaus\n")
        nested = self.root / "meetings/2026/nested.adoc"
        shared = self.root / "meetings/2026/shared.adoc"
        nested.write_text("Nested text\n")
        shared.write_text("include::nested.adoc[]\n")
        note = self.root / "meetings/2026/2026-11-05_hallitus.adoc"
        with note.open("a") as stream:
            stream.write("\ninclude::shared.adoc[]\n")
        self.run_cmake("-S", ".", "-B", "output", *generator, "-DMEETING=all",
                       f"-DASCIIDOCTOR_PDF_EXECUTABLE={launcher}")
        def build(ok=True):
            self.run_cmake("--build", "output", "--target", "meeting-pdf", ok=ok)
        def renders():
            return len((self.root / "renders.log").read_text().splitlines())
        build()
        self.assertEqual(renders(), 2)
        build()
        self.assertEqual(renders(), 2, "unchanged inputs should not rerender")
        time.sleep(1.1)
        nested.write_text("Updated nested text\n")
        build()
        self.assertEqual(renders(), 3, "nested include should rebuild its meeting")
        time.sleep(1.1)
        theme = self.root / "theme/arjy-minutes-theme.yml"
        theme.write_text(theme.read_text() + "\n# dependency test\n")
        build()
        self.assertEqual(renders(), 5, "theme should rebuild both outputs")
        self.assertIn("2026-11-12_hallitus", self.run_cmake("--build", "output", "--target", "meetings"))
        (self.root / "fail").touch()
        time.sleep(1.1)
        note.touch()
        build(ok=False)


if __name__ == "__main__":
    unittest.main()
