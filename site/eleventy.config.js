// Ärjy ry website. Content pages are AsciiDoc (.adoc), like the booklets; pages that
// loop over data (front page, news list, contacts) are Nunjucks (.njk). Markdown also works.
// AsciiDoc is converted with Asciidoctor.js, so a page can include the same sources
// as the PDF booklets (see src/saannot/index.adoc).
import fs from "node:fs/promises";
import path from "node:path";
import { convert } from "@asciidoctor/core";
import { HtmlBasePlugin } from "@11ty/eleventy";

const FONTS = {
  "inter": ["400-normal", "400-italic", "600-normal", "700-normal"],
  "barlow-condensed": ["600-normal", "700-normal"],
  "saira-stencil-one": ["400-normal"],
  "jetbrains-mono": ["400-normal", "700-normal"],
};

export default function (eleventyConfig) {
  // Rewrites absolute URLs (/toiminta/) for a project site (/arjy-ry/toiminta/).
  // The prefix comes from --pathprefix; GitHub Actions passes the Pages base path.
  eleventyConfig.addPlugin(HtmlBasePlugin);

  eleventyConfig.addPassthroughCopy({ "src/assets/img": "assets/img" });
  eleventyConfig.addPassthroughCopy({ "src/assets/css": "assets/css" });
  // Self-hosted brand fonts (SIL OFL): no requests to third-party font services.
  for (const [family, faces] of Object.entries(FONTS)) {
    for (const face of faces) {
      const file = `${family}-latin-${face}.woff2`;
      eleventyConfig.addPassthroughCopy({ [`node_modules/@fontsource/${family}/files/${file}`]: `assets/fonts/${file}` });
    }
  }
  // Booklet PDFs rendered by create-book-pdf.sh (../build) are published under /julkaisut/.
  // Only booklets: meeting minutes are not published on the website. Copied after the build
  // rather than as passthrough: a passthrough source outside site/ moves the dev server's
  // watch root, and then changes to src/_data/ are not picked up.
  eleventyConfig.on("eleventy.after", async ({ directories }) => {
    const target = path.join(directories.output, "julkaisut");
    await fs.mkdir(target, { recursive: true });
    // One PDF per booklet folder (booklets/<name>/<name>.adoc → build/<name>.pdf).
    const booklets = await fs.readdir(path.join("..", "booklets"), { withFileTypes: true });
    for (const name of booklets.filter((entry) => entry.isDirectory()).map((entry) => `${entry.name}.pdf`)) {
      await fs.copyFile(path.join("..", "build", name), path.join(target, name))
        .catch((error) => { if (error.code !== "ENOENT") throw error; });
    }
  });

  // Facts from src/_data/site.js as AsciiDoc attributes: {site-email}, ifdef::site-email[] …
  // Empty values are left unset, so ifdef/ifndef can test them.
  const siteAttributes = (site = {}) => Object.fromEntries(
    Object.entries(site)
      .filter(([, value]) => typeof value === "string" && value !== "")
      .map(([key, value]) => [`site-${key.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase())}`, value]));

  eleventyConfig.addExtension("adoc", {
    compile(inputContent, inputPath) {
      return async (data) => convert(inputContent, {
        safe: "unsafe",
        base_dir: path.dirname(inputPath),
        standalone: false,
        attributes: {
          "lang": "fi",
          "sectanchors": "",
          "showtitle!": "",
          "note-caption": "Huom",
          "tip-caption": "Vinkki",
          "important-caption": "Tärkeää",
          "warning-caption": "Varoitus",
          "caution-caption": "Huomio",
          ...siteAttributes(data.site),
        },
      });
    },
  });
  eleventyConfig.addTemplateFormats("adoc");

  const months = ["tammikuuta", "helmikuuta", "maaliskuuta", "huhtikuuta", "toukokuuta", "kesäkuuta",
    "heinäkuuta", "elokuuta", "syyskuuta", "lokakuuta", "marraskuuta", "joulukuuta"];
  eleventyConfig.addFilter("pvm", (date) =>
    `${date.getUTCDate()}. ${months[date.getUTCMonth()]} ${date.getUTCFullYear()}`);
  eleventyConfig.addFilter("isoDate", (date) => date.toISOString().slice(0, 10));

  eleventyConfig.addCollection("uutiset", (api) =>
    api.getFilteredByGlob("src/ajankohtaista/*.{adoc,md}").sort((a, b) => b.date - a.date));
}

export const config = {
  dir: { input: "src", output: "_site", includes: "_includes", data: "_data" },
  markdownTemplateEngine: "njk",
  htmlTemplateEngine: "njk",
};
