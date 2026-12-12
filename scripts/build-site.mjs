#!/usr/bin/env node
// Builds the website for publishing: copies site/ into the folder given, then writes into the copy what a search
// engine or a reader without scripts would otherwise miss.
// - The release notes, from the releases in IamDejman/fm-lens-releases, go into releases/index.html. The page in site/
//   fetches them in the browser, and still does when GitHub has a newer release than the page was published with.
// - Each page's last change goes into sitemap.xml: the day its file last changed in git, and for the release notes the
//   day of the latest release when that is later. Git needs the whole history for this, not a shallow clone.
// - Each page in sitemap.xml gets a Markdown version beside it, index.html.md, made from the page itself so the two
//   always say the same, and a link to it in the page's head. An AI reads Markdown more easily than the page.
// - Every page gets a Content-Security-Policy in its head, naming what the site loads and each script written in the
//   page by its hash. The pages in site/ have none, so a page is checked against it only once built.
//
// Usage: node scripts/build-site.mjs <folder>
// GITHUB_TOKEN, when set, goes to GitHub, which then answers more often. It stops when GitHub does not answer, or when
// a page no longer has the place it writes into.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { releaseNotes, releaseNotesHtml } from "../site/release.js";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SITE = path.join(ROOT, "site");
/** The places in site/releases/index.html the notes are written into. */
const LIST = /<div id="releases" class="releases"><\/div>/;
const STATUS = /^ *<p id="status" role="status">[^<]*<\/p>\n/m;
/** Just after a page's canonical link, where the link to its Markdown version goes. */
const AFTER_CANONICAL = /(?<=<link rel="canonical" href="[^"]*">\n)/;
/** Just after a page's charset, where its policy goes: before anything the policy is to cover. */
const AFTER_CHARSET = /(?<=<meta charset="utf-8">\n)/;
/** A script written in a page, with its text. JSON-LD is data, which a browser does not run. */
const INLINE_SCRIPT = /<script\b(?![^>]*\bsrc=)(?![^>]*type="application\/ld\+json")[^>]*>([\s\S]*?)<\/script>/g;
/** The relay (relay/index.js), which the confirm and unsubscribe pages post to. */
const RELAY = "https://5om2ly4fvanjhg425jlb7s26dm0etzak.lambda-url.us-east-1.on.aws";
/** Where GitHub keeps the pictures and videos in release notes. */
const GITHUB_FILES = "https://github.com https://*.githubusercontent.com";
/** The sitemap's pages with no Markdown version: the download page is a script, with nothing to read. */
const NO_MARKDOWN = new Set(["/download/"]);

function fail(message) {
  console.error(message);
  process.exit(1);
}

/** The text with its one match of `place` replaced, stopping when it has none or several. */
function written(text, place, replacement, file) {
  const matches = text.match(new RegExp(place.source, `${place.flags}g`))?.length ?? 0;
  if (matches !== 1) {
    fail(`${file} has ${matches} of ${place}, where the build expects one.`);
  }
  return text.replace(place, () => replacement);
}

/**
 * A page's Content-Security-Policy: what the site loads and nothing else, so markup that should not be in a page, in
 * the release notes GitHub renders above all, runs no script. A script written in the page is allowed by its hash.
 */
function policy(html, file) {
  const relay = /const RELAY = "([^"]*)"/.exec(html)?.[1];
  if (relay && relay !== RELAY) {
    fail(`${file} posts to ${relay}, which the site's policy does not allow.`);
  }
  const hashes = [...html.matchAll(INLINE_SCRIPT)].map(
    ([, script]) => `'sha256-${createHash("sha256").update(script).digest("base64")}'`,
  );
  return [
    "default-src 'self'",
    ["script-src 'self' https://us-assets.i.posthog.com", ...hashes].join(" "),
    `connect-src 'self' https://api.github.com ${RELAY} https://us.i.posthog.com https://us-assets.i.posthog.com`,
    `img-src 'self' data: ${GITHUB_FILES}`,
    `media-src 'self' ${GITHUB_FILES}`,
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'self'",
  ].join("; ");
}

/** The day (2026-11-12) the file last changed in git, or null when git does not know the file. */
function lastChanged(file) {
  try {
    const day = execFileSync("git", ["-C", ROOT, "log", "-1", "--format=%cs", "--", file], { encoding: "utf8" });
    return day.trim() || null;
  } catch {
    return null;
  }
}

/** The value of an attribute in a tag's text, or undefined. */
function attribute(tag, name) {
  return new RegExp(`\\b${name}="([^"]*)"`).exec(tag)?.[1];
}

/**
 * A page as Markdown: what it says from its heading to the end of <main>, with its links made whole. It knows the
 * tags the site uses, drops any other tag and keeps its text.
 */
function markdown(html, url, file) {
  const from = html.indexOf("<h1");
  const to = html.indexOf("</main>");
  if (from < 0 || to < from) {
    fail(`${file} has no <h1> before the end of <main>, which its Markdown version starts from.`);
  }
  const whole = (address) => new URL(address.replaceAll("&amp;", "&"), url).href;
  const text = html
    .slice(from, to)
    .replace(/<(script|style|svg)\b[\s\S]*?<\/\1>|<!--[\s\S]*?-->/g, "")
    .replace(/\s+/g, " ")
    .replace(/<img\b[^>]*>/g, (tag) => {
      const alt = attribute(tag, "alt");
      return alt ? `\n\n![${alt}](${whole(attribute(tag, "src"))})\n\n` : "";
    })
    .replace(/<a\b([^>]*)>(.*?)<\/a>/g, (_, tag, label) => {
      const address = attribute(tag, "href");
      return address ? `[${label.trim()}](${whole(address)})` : label;
    })
    .replace(/<table\b[^>]*>(.*?)<\/table>/g, (_, rows) => {
      const lines = [...rows.matchAll(/<tr\b[^>]*>(.*?)<\/tr>/g)].map(
        ([, row]) => `| ${[...row.matchAll(/<t[hd]\b[^>]*>(.*?)<\/t[hd]>/g)].map(([, cell]) => cell.trim()).join(" | ")} |`,
      );
      lines.splice(1, 0, lines[0].replace(/[^|]+/g, " --- "));
      return `\n\n${lines.join("\n")}\n\n`;
    })
    .replace(/<li\b[^>]*> ?<p\b[^>]*>/g, "<li>")
    .replace(/<ol\b[^>]*>(.*?)<\/ol>/g, (_, items) => {
      let number = 0;
      return `\n\n${items.replace(/<li\b[^>]*>/g, () => `\n${++number}. `)}\n\n`;
    })
    .replace(/<li\b[^>]*>/g, "\n- ")
    .replace(/<h([1-6])\b[^>]*>(.*?)<\/h\1>/g, (_, level, heading) => `\n\n${"#".repeat(level)} ${heading.trim()}\n\n`)
    .replace(/<dt\b[^>]*>(.*?)<\/dt>/g, (_, term) => `\n\n### ${term.trim()}\n\n`)
    .replace(/<\/?(strong|b)\b[^>]*>/g, "**")
    .replace(/<\/?(em|i)\b[^>]*>/g, "*")
    .replace(/<\/?code\b[^>]*>/g, "`")
    .replace(/<br\b[^>]*>/g, "\n")
    .replace(/<\/?(p|div|ul|dl|dd|section|article|header|main|blockquote|pre|time)\b[^>]*>/g, "\n\n")
    .replace(/<[^>]+>/g, "")
    .replace(/&(amp|lt|gt|quot|#39|nbsp);/g, (_, name) => ({ amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'", nbsp: " " })[name])
    .replace(/ *\n */g, "\n")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
  return `${text}\n\n[This page on getfmlens.com](${url})\n`;
}

if (!process.argv[2]) {
  fail("Usage: node scripts/build-site.mjs <folder>");
}
const out = path.resolve(process.argv[2]);
if (out === SITE || out.startsWith(SITE + path.sep)) {
  fail("Build into a folder outside site/.");
}

const releases = await releaseNotes(process.env.GITHUB_TOKEN);
if (!releases || releases.length === 0) {
  fail("GitHub did not answer with the releases, so the site is not built.");
}
cpSync(SITE, out, { recursive: true });

// Before the notes go in, so only the scripts the site's own pages have are allowed.
for (const name of readdirSync(out, { recursive: true }).filter((name) => name.endsWith(".html"))) {
  const pageFile = path.join(out, name);
  const file = path.join("site", name);
  const html = readFileSync(pageFile, "utf8");
  const meta = `  <meta http-equiv="Content-Security-Policy" content="${policy(html, file)}">\n`;
  writeFileSync(pageFile, written(html, AFTER_CHARSET, meta, file));
}

const notesFile = path.join(out, "releases", "index.html");
let notes = readFileSync(notesFile, "utf8");
notes = written(notes, STATUS, "", "site/releases/index.html");
notes = written(
  notes,
  LIST,
  `<div id="releases" class="releases" data-latest="${releases[0].version}">\n${releaseNotesHtml(releases)}\n</div>`,
  "site/releases/index.html",
);
writeFileSync(notesFile, notes);

const latestRelease = releases[0].published.slice(0, 10);
const sitemapFile = path.join(out, "sitemap.xml");
const pages = readFileSync(sitemapFile, "utf8");
for (const [, url, page] of pages.matchAll(/<loc>(https:\/\/getfmlens\.com(\/[^<]*))<\/loc>/g)) {
  if (NO_MARKDOWN.has(page)) {
    continue;
  }
  const file = path.join("site", page, "index.html");
  const pageFile = path.join(out, page, "index.html");
  const html = readFileSync(pageFile, "utf8");
  writeFileSync(`${pageFile}.md`, markdown(html, url, file));
  writeFileSync(
    pageFile,
    written(html, AFTER_CANONICAL, '  <link rel="alternate" type="text/markdown" href="index.html.md">\n', file),
  );
}

const sitemap = pages.replace(
  /<loc>https:\/\/getfmlens\.com(\/[^<]*)<\/loc>/g,
  (loc, page) => {
    let day = lastChanged(path.join("site", page, "index.html"));
    if (page === "/releases/" && (!day || latestRelease > day)) {
      day = latestRelease;
    }
    return day ? `${loc}<lastmod>${day}</lastmod>` : loc;
  },
);
writeFileSync(sitemapFile, sitemap);

console.log(`Built ${out} with the release notes up to FM Lens ${releases[0].version}.`);
