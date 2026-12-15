#!/usr/bin/env node
// Sends an email to everyone on FM Lens's list, from news@getfmlens.com with Amazon SES. The list is the DynamoDB table
// fm-lens-subscribers that the report relay keeps (relay/index.js); relay/setup-email.sh sets the list and SES up.
//
// Usage: AWS_PROFILE=<the relay's account> node scripts/send-email.mjs <email file> [--test <address> | --send |
// --counts | --html]
// - With none, it changes nothing: it says how many it would send to and prints the email.
// - --html sends nothing: it writes the email as it looks in an email app to <email file>.html, to open in a browser.
// - --test sends it to <address> alone.
// - --send sends it to everyone on the list. Each address it sends to is added to <email file>.sent, so running it
//   again after it stops sends only to the rest.
// - --counts sends nothing: it prints how many of this email were sent, delivered, opened, clicked and bounced, as SES
//   counted them in CloudWatch over the last 30 days. Opens and clicks are totals, not people: one person opening twice
//   counts twice, an email app that hides pictures counts none, and Apple Mail opens every email by itself. Emails
//   sent with --test are counted together, apart from every email's own counts.
//
// The email file is plain text: the subject on the first line, a blank line, then the email, with a blank line
// between paragraphs. Links are made clickable, and `[words](https://address)` puts a link behind words. A paragraph
// whose first line ends with a colon, with more lines under it, shows that line as a bold title. A paragraph that is
// only `![what it shows](https://address/of/image)` is a picture, as wide as the email; the plain text copy of the
// email leaves it out. A paragraph that is only `[words](https://address)` is a button. The email sits on a card under
// FM Lens's logo, in the site's colours. When a file named <email file>.design.html sits beside the email file, it is
// sent as the HTML in place of the card, with every `{{unsubscribe}}` in it replaced by the reader's unsubscribe link;
// the email file still gives the subject and the plain text copy. Every email ends with a link to unsubscribe, and carries the headers that let email apps show
// their own unsubscribe button. Addresses SES won't send to, after a bounce or a complaint, are skipped and marked
// so on the list.

import { execFile } from "node:child_process";
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { basename } from "node:path";
import { promisify } from "node:util";

const FROM = "FM Lens <news@getfmlens.com>";
const TABLE = "fm-lens-subscribers";
const LIST_REGION = "us-east-1";
const SES_REGION = "eu-west-1";
/** The report relay, as in app/src/report.ts: email apps' unsubscribe button posts to it. */
const RELAY = "https://5om2ly4fvanjhg425jlb7s26dm0etzak.lambda-url.us-east-1.on.aws";
/** Every email's footer asks for a star, as the app does once. */
const REPOSITORY = "https://github.com/IamDejman/fm-lens";
const FREE = "FM Lens is free and open source, and it will stay that way.";
/** The site's colours (site/styles.css) and its logo, which the email's header shows. */
const SITE = "https://getfmlens.com";
const LOGO = `${SITE}/images/icon-64.png`;
const COLOUR = { page: "#eef0f5", text: "#191b28", muted: "#586174", rule: "#d5d9e4", strip: "#251b37", accent: "#8338c4" };
const FONT = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif";
/** What --counts prints, by SES's name for each count. */
const COUNTS = {
  Send: "Sent",
  Delivery: "Delivered",
  Open: "Opens",
  Click: "Clicks",
  Bounce: "Bounced",
  Complaint: "Complaints",
};
/** How many emails are sent at once: SES lets this account send 14 a second. */
const AT_ONCE = 5;

const run = promisify(execFile);

/** Runs the AWS CLI with `args` and gives its JSON answer. */
async function aws(...args) {
  const { stdout } = await run("aws", [...args, "--output", "json"], { maxBuffer: 64 * 1024 * 1024 });
  return stdout.trim() === "" ? {} : JSON.parse(stdout);
}

const escape = (text) =>
  text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** `[words](address)`, a link behind words, or an address by itself. */
const LINK = /\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|https?:\/\/[^\s<]*[^\s<.,:;!?)]/g;

const linked = (html) =>
  html.replace(
    LINK,
    (url, words, address) => `<a href="${address ?? url}" style="color:${COLOUR.accent}">${words ?? url}</a>`,
  );

/** `text` for the plain text copy: a link behind words shows as the words, then its address. */
const plain = (text) => text.replace(LINK, (url, words, address) => (words ? `${words} (${address})` : url));

/** The email in `file`: its subject, its paragraphs, and the tag SES counts it under, from the file's name. */
function readEmailFile(file) {
  const [subject, blank, ...rest] = readFileSync(file, "utf8").replace(/\r\n/g, "\n").split("\n");
  const paragraphs = rest
    .join("\n")
    .split(/\n\s*\n/)
    .map((paragraph) => paragraph.trim())
    .filter(Boolean);
  if (!subject?.trim() || blank?.trim() !== "" || paragraphs.length === 0) {
    throw new Error(`${file} needs the subject on its first line, a blank line, then the email.`);
  }
  const tag = basename(file).replace(/\.[^.]*$/, "").replace(/[^A-Za-z0-9_-]/g, "-");
  const designFile = `${file}.design.html`;
  const design = existsSync(designFile) ? readFileSync(designFile, "utf8") : null;
  if (design && !design.includes("{{unsubscribe}}")) {
    throw new Error(`${designFile} needs {{unsubscribe}} where its unsubscribe link goes.`);
  }
  return { subject: subject.trim(), paragraphs, tag, design };
}

/** A picture paragraph, `![what it shows](address)`: its two parts. */
const PICTURE = /^!\[([^\]]*)\]\((https:\/\/[^\s)]+)\)$/;

/** A button paragraph, `[words](address)`: its two parts. */
const BUTTON = /^\[([^\]]+)\]\((https:\/\/[^\s)]+)\)$/;

const P = "margin:0 0 16px";

/** `paragraph` as HTML: a picture, a button, or text with its links, its line breaks and a title if it has one. */
function htmlOf(paragraph) {
  const picture = PICTURE.exec(paragraph);
  if (picture) {
    const [, alt, src] = picture;
    return `<p style="${P}"><img src="${escape(src)}" alt="${escape(alt)}" width="512" style="display:block;width:100%;max-width:512px;height:auto;border:1px solid ${COLOUR.rule};border-radius:8px"></p>`;
  }
  const button = BUTTON.exec(paragraph);
  if (button) {
    const [, words, href] = button;
    return `<table role="presentation" cellpadding="0" cellspacing="0" style="margin:8px 0 24px"><tr><td style="background:${COLOUR.accent};border-radius:8px"><a href="${escape(href)}" style="display:inline-block;padding:13px 26px;font-weight:700;font-size:16px;color:#ffffff;text-decoration:none">${escape(words)}</a></td></tr></table>`;
  }
  const [first, ...rest] = paragraph.split("\n");
  if (rest.length > 0 && first.endsWith(":")) {
    const title = first.slice(0, -1);
    return `<h2 style="margin:28px 0 6px;font-size:18px;line-height:1.3;color:${COLOUR.text};border-left:3px solid ${COLOUR.accent};padding-left:10px">${linked(escape(title))}</h2><p style="${P}">${linked(escape(rest.join("\n"))).replace(/\n/g, "<br>")}</p>`;
  }
  return `<p style="${P}">${linked(escape(paragraph)).replace(/\n/g, "<br>")}</p>`;
}

/** The email for `to`, whose unsubscribe link carries `token`, as SES's SendEmail takes it. */
function emailFor({ subject, paragraphs, tag, design }, to, token) {
  const query = `email=${encodeURIComponent(to)}&token=${token}`;
  const unsubscribe = `https://getfmlens.com/unsubscribe/?${query}`;
  const text = `${paragraphs.filter((paragraph) => !PICTURE.test(paragraph)).map(plain).join("\n\n")}\n\n--\n${FREE} A star on GitHub encourages me: ${REPOSITORY}\nUnsubscribe: ${unsubscribe}\n`;
  const footer = `font-size:13px;line-height:1.5;color:${COLOUR.muted}`;
  const card = [
    '<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">',
    `<meta name="color-scheme" content="light"><title>${escape(subject)}</title></head>`,
    `<body style="margin:0;padding:0;background:${COLOUR.page}">`,
    `<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:${COLOUR.page}"><tr><td align="center" style="padding:24px 12px">`,
    `<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:600px;font-family:${FONT};font-size:16px;line-height:1.6;color:${COLOUR.text}">`,
    `<tr><td style="background:${COLOUR.strip};border-radius:12px 12px 0 0;padding:18px 28px">`,
    `<a href="${SITE}/?utm_source=email" style="text-decoration:none;color:#ffffff;font-size:20px;font-weight:800"><img src="${LOGO}" alt="" width="32" height="32" style="vertical-align:middle;border:0;border-radius:6px;margin-right:10px">FM Lens</a>`,
    "</td></tr>",
    `<tr><td style="background:#ffffff;border-radius:0 0 12px 12px;padding:28px 28px 12px">`,
    ...paragraphs.map(htmlOf),
    "</td></tr>",
    `<tr><td style="padding:20px 28px 0;${footer}">${FREE} A <a href="${REPOSITORY}" style="color:${COLOUR.muted}">star on GitHub</a> encourages me.<br><a href="${escape(unsubscribe)}" style="color:${COLOUR.muted}">Unsubscribe</a></td></tr>`,
    "</table></td></tr></table></body></html>",
  ].join("\n");
  const html = design ? design.replaceAll("{{unsubscribe}}", escape(unsubscribe)) : card;
  const utf8 = (Data) => ({ Data, Charset: "UTF-8" });
  return {
    FromEmailAddress: FROM,
    Destination: { ToAddresses: [to] },
    ConfigurationSetName: "fm-lens",
    EmailTags: [{ Name: "email", Value: tag }],
    Content: {
      Simple: {
        Subject: utf8(subject),
        Body: { Text: utf8(text), Html: utf8(html) },
        Headers: [
          { Name: "List-Unsubscribe", Value: `<${RELAY}/unsubscribe?${query}>` },
          { Name: "List-Unsubscribe-Post", Value: "List-Unsubscribe=One-Click" },
        ],
      },
    },
  };
}

/** Everyone on the list, as `{ email, status, token }`. */
async function readList() {
  const { Items = [] } = await aws("dynamodb", "scan", "--table-name", TABLE, "--region", LIST_REGION);
  return Items.map((item) => ({ email: item.email.S, status: item.status?.S, token: item.token?.S }));
}

/** The addresses SES won't send to, with why: "BOUNCE" or "COMPLAINT". */
async function readSuppressed() {
  const { SuppressedDestinationSummaries = [] } = await aws(
    "sesv2",
    "list-suppressed-destinations",
    "--region",
    SES_REGION,
  );
  return new Map(SuppressedDestinationSummaries.map((row) => [row.EmailAddress.toLowerCase(), row.Reason]));
}

/** Marks `email` on the list as one SES won't send to. */
async function markSuppressed(email, reason) {
  await aws(
    "dynamodb",
    "update-item",
    "--region",
    LIST_REGION,
    "--table-name",
    TABLE,
    "--key",
    JSON.stringify({ email: { S: email } }),
    "--update-expression",
    "SET #status = :reason",
    "--expression-attribute-names",
    JSON.stringify({ "#status": "status" }),
    "--expression-attribute-values",
    JSON.stringify({ ":reason": { S: reason === "COMPLAINT" ? "complained" : "bounced" } }),
  );
}

async function send(email) {
  await aws("sesv2", "send-email", "--region", SES_REGION, "--cli-input-json", JSON.stringify(email));
}

/** How many emails tagged `tag` SES counted in the last 30 days, by COUNTS's keys. */
async function readCounts(tag) {
  const day = 24 * 60 * 60 * 1000;
  const end = new Date(Math.ceil(Date.now() / day) * day);
  const counts = await Promise.all(
    Object.keys(COUNTS).map(async (metric) => {
      const { Datapoints = [] } = await aws(
        "cloudwatch",
        "get-metric-statistics",
        "--region",
        SES_REGION,
        "--namespace",
        "AWS/SES",
        "--metric-name",
        metric,
        "--dimensions",
        `Name=email,Value=${tag}`,
        "--start-time",
        new Date(end - 30 * day).toISOString(),
        "--end-time",
        end.toISOString(),
        "--period",
        String((30 * day) / 1000),
        "--statistics",
        "Sum",
      );
      return [metric, Datapoints.reduce((sum, point) => sum + point.Sum, 0)];
    }),
  );
  return Object.fromEntries(counts);
}

async function main() {
  const [file, flag, address] = process.argv.slice(2);
  if (!file || (flag && !["--test", "--send", "--counts", "--html"].includes(flag)) || (flag === "--test" && !address)) {
    throw new Error("Usage: node scripts/send-email.mjs <email file> [--test <address> | --send | --counts | --html]");
  }
  const email = readEmailFile(file);
  if (flag === "--html") {
    writeFileSync(`${file}.html`, emailFor(email, "you@example.com", "0".repeat(32)).Content.Simple.Body.Html.Data);
    console.log(`Wrote ${file}.html. Nothing sent.`);
    return;
  }
  if (flag === "--counts") {
    const counts = await readCounts(email.tag);
    console.log(`"${email.subject}", last 30 days:`);
    for (const [metric, label] of Object.entries(COUNTS)) {
      console.log(`${label.padEnd(11)}${counts[metric]}`);
    }
    return;
  }
  const list = await readList();

  if (flag === "--test") {
    const to = address.trim().toLowerCase();
    const row = list.find((entry) => entry.email === to);
    if (!row) {
      console.warn(`${to} is not on the list, so its unsubscribe link won't work.`);
    }
    await send(emailFor({ ...email, tag: "test" }, to, row?.token ?? "0".repeat(32)));
    console.log(`Sent "${email.subject}" to ${to}.`);
    return;
  }

  const log = `${file}.sent`;
  const sent = new Set(existsSync(log) ? readFileSync(log, "utf8").split("\n").filter(Boolean) : []);
  const suppressed = await readSuppressed();
  const active = list.filter((entry) => entry.status === "active");
  const blocked = active.filter((entry) => suppressed.has(entry.email));
  const to = active.filter((entry) => !suppressed.has(entry.email) && !sent.has(entry.email));
  console.log(
    `"${email.subject}": ${to.length} to send to, of ${active.length} on the list` +
      (sent.size > 0 ? `, ${sent.size} sent already` : "") +
      (blocked.length > 0 ? `, ${blocked.length} SES won't send to` : "") +
      ".",
  );

  if (flag !== "--send") {
    console.log(`\n${emailFor(email, "you@example.com", "0".repeat(32)).Content.Simple.Body.Text.Data}`);
    console.log("Nothing sent. --test <address> sends it to one address, --send to everyone.");
    return;
  }

  for (const entry of blocked) {
    await markSuppressed(entry.email, suppressed.get(entry.email));
  }
  const failed = [];
  let next = 0;
  const worker = async () => {
    while (next < to.length) {
      const entry = to[next++];
      try {
        await send(emailFor(email, entry.email, entry.token));
        appendFileSync(log, `${entry.email}\n`);
      } catch (err) {
        failed.push(`${entry.email}: ${err instanceof Error ? err.message.trim() : String(err)}`);
      }
    }
  };
  await Promise.all(Array.from({ length: AT_ONCE }, worker));
  console.log(`Sent to ${to.length - failed.length}.`);
  if (failed.length > 0) {
    console.error(`Not sent to ${failed.length}; run it again to try them:\n${failed.join("\n")}`);
    process.exitCode = 1;
  }
}

main().catch((err) => {
  console.error(err instanceof Error ? err.message : String(err));
  process.exitCode = 1;
});
