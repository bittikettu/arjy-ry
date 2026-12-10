"""Render every page of a PDF to PNG, to look at a rendered document.

Usage: python .claude/skills/arjy-ry/scripts/pdf_pages.py build/saannot.pdf OUTDIR [--scale 1.1]
Writes OUTDIR/<name>-p1.png, -p2.png, … Needs pypdfium2 or PyMuPDF (pip install pypdfium2).
"""
import argparse
import sys
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("pdf")
    parser.add_argument("outdir")
    parser.add_argument("--scale", type=float, default=1.1, help="1.0 = 72 dpi (default 1.1)")
    args = parser.parse_args()
    pdf, out = Path(args.pdf), Path(args.outdir)
    out.mkdir(parents=True, exist_ok=True)
    pages = []
    try:
        import pypdfium2 as pdfium
        doc = pdfium.PdfDocument(str(pdf))
        for i in range(len(doc)):
            path = out / f"{pdf.stem}-p{i + 1}.png"
            doc[i].render(scale=args.scale).to_pil().save(path)
            pages.append(path)
    except ImportError:
        try:
            import pymupdf
        except ImportError:
            print("Install pypdfium2 or PyMuPDF: pip install pypdfium2", file=sys.stderr)
            return 1
        doc = pymupdf.open(pdf)
        for i, page in enumerate(doc):
            path = out / f"{pdf.stem}-p{i + 1}.png"
            page.get_pixmap(matrix=pymupdf.Matrix(args.scale, args.scale)).save(path)
            pages.append(path)
    print(f"{len(pages)} pages:")
    for path in pages:
        print(f"  {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
