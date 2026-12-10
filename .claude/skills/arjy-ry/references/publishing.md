# Rendering and publishing

## Render PDFs locally

Needs Docker. The image `arjy/asciidoc` (name in `container.conf`) is built from the
`Dockerfile` on first use: the official Asciidoctor image plus the brand fonts.

```sh
# Windows (PowerShell or cmd; Git Bash breaks the Docker volume path)
create-book-pdf.bat 2027-01-14                       # all minutes of a date
create-book-pdf.bat all 2027                         # all minutes of a year
create-book-pdf.bat booklets\tietosuoja\tietosuoja.adoc
# Linux / macOS
sh create-book-pdf.sh booklets/saannot/saannot.adoc
```

Output goes to `build/<name>.pdf`. Rebuild the image after changing the Dockerfile:
`docker build -t arjy/asciidoc .`. The optional CMake build is described in `readme.adoc`.

Look at the result: `python .claude/skills/arjy-ry/scripts/pdf_pages.py build/<name>.pdf <dir>`
and read the PNGs.

## Versions

Every PDF and the website footer carry `git describe`: a tag (`saannot-v1.0`), a tag plus
commits (`saannot-v1.0-3-gabc1234`) or a short hash, followed by the commit date. Uncommitted
changes, including new untracked files, add `-dirty`: that PDF is a draft and must not be
distributed as final.

To release a document: commit it, tag the commit, render again.

```sh
git tag -a tietosuoja-v1.0 -m "Tietosuojaseloste v1.0"
git push origin tietosuoja-v1.0       # also publishes a GitHub release with the PDFs
```

Tag names: `<booklet>-vMAJOR.MINOR` for booklets (e.g. `saannot-v1.0`). Tags and pushes are outward-facing: do them when the user asks.

## GitHub Actions (.github/workflows/pdf.yml)

Runs on pushes to `main`, pull requests, tags and manually.

| Job | Does |
|---|---|
| `test` | `python -m unittest discover -s tests` |
| `render` | Builds the Docker image, renders every booklet and all minutes, uploads `arjy-pdf-<version>` |
| `site` | Downloads the PDFs, builds the website with the Pages path prefix, checks `saannot.pdf` is there |
| `deploy` | On `main` only: publishes the site to GitHub Pages |
| `release` | On tags only: attaches all PDFs, minutes included, to a public GitHub release |

Minutes are never copied to the website, but the repository is public: anyone can read the
minutes sources on GitHub, and anyone signed in to GitHub can download the workflow artifacts
with the minutes PDFs. Treat minutes as public. Do not write personal data into them beyond
what an association's minutes need (names of attendees and officials, decisions), and tell
the user if they put sensitive details (personal identity codes, health, home addresses,
member lists) into minutes. If the board wants private minutes, the repository or the
minutes need to move somewhere private: raise it, do not decide it.

After a push, follow the run and check the live site:

```sh
gh run list --limit 1
gh run watch <id> --exit-status
curl -s -o /dev/null -w "%{http_code}" https://bittikettu.github.io/arjy-ry/<page>/
```

The footer of the live site shows the deployed commit.

## Commit messages

English, imperative subject under ~60 characters, a body that says what and why. End with the
co-author line the session's instructions give. Stage files by name; leave `.vscode/`,
`build/`, `site/_site/` and `site/node_modules/` out (the last three are ignored).
