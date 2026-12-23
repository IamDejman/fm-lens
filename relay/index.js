// The report relay: Report a problem in FM Lens posts here, and the relay files the report as an issue in the
// fm-lens repository with its own GitHub token, so nobody leaves the app. The app's wishlist posts here too
// (POST /wish), and a wish becomes a feature request. It keeps nothing: a report is checked,
// sent on to GitHub and forgotten. Each sender may send a few reports an hour and a day, and all of them together two
// hundred an hour and a thousand a day.
//
// It runs as an AWS Lambda function behind a function URL (relay/deploy.sh), and counts reports in a DynamoDB table
// that every instance shares. Environment: GITHUB_TOKEN (a fine-grained token that may write issues in GITHUB_REPO),
// GITHUB_REPO (owner/name, IamDejman/fm-lens by default) and LIMIT_TABLE (fm-lens-report-relay by default).
//
// Screenshots and videos go straight from the app to the S3 bucket UPLOAD_BUCKET, never through the relay: the app asks
// for upload addresses (POST /uploads), puts each file under the private `uploads/`, and sends the report with the
// files' keys. Filing the report checks that each file starts as its kind does, and copies it to `reports/`, which the
// bucket serves publicly and the issue links; the bucket drops `uploads/` after a day, so a file no report names is
// never public, and `reports/` after 90 days (relay/setup-attachments.sh). A file is filed once.
//
// A page may post here only from the app's window or the site (`ORIGINS`). What a sender wrote goes in the issue as a
// code block, where GitHub reads none of it as a mention, a reference or a link.
// Without UPLOAD_BUCKET, reports without files work as before.
//
// The app's email screen posts here too (POST /subscribe): the relay checks the address and keeps it in the DynamoDB
// table SUBSCRIBERS_TABLE (fm-lens-subscribers by default), and emails it a link to confirm (getfmlens.com/confirm)
// with a token that only confirms, for a week. Only POST /confirm with the address and that token puts it on the list,
// so nobody is put there by someone else. POST /unsubscribe with an address and its other token, which only
// unsubscribes, takes it off the list for good: the link in every email
// (getfmlens.com/unsubscribe) and email apps' own unsubscribe button (List-Unsubscribe) both post here.
// scripts/send-email.mjs sends the emails, from getfmlens.com with Amazon SES.
//
// Every 15 minutes an EventBridge schedule runs the function with `{ "job": "report-counts" }` (relay/setup-email.sh),
// which sends PostHog the download counts of FM Lens's releases and how many addresses are on the list.
//
// The same run asks PostHog which game versions the newest FM Lens connected to in the last day without a profile for
// them, and emails ALERT_EMAIL about each one once a week, so the profile can follow the game's update within hours.
// It needs POSTHOG_READ_KEY, a personal PostHog key that may only read queries, and ALERT_EMAIL
// (relay/setup-alerts.sh); without both, nothing is asked or sent.

import { createHash, createHmac, randomBytes, randomUUID } from "node:crypto";

/** The longest each part of a report may be, in characters, and the request as a whole, in bytes. */
export const LIMITS = { what: 5000, line: 200, checks: 2000, changes: 8000, request: 20_000 };

/** The files a report may carry: their types, with the extension each is kept under, and how many and how big. */
export const FILES = {
  "image/png": { ext: "png", kind: "image" },
  "image/jpeg": { ext: "jpg", kind: "image" },
  "image/gif": { ext: "gif", kind: "image" },
  "image/webp": { ext: "webp", kind: "image" },
  "video/mp4": { ext: "mp4", kind: "video" },
  "video/quicktime": { ext: "mov", kind: "video" },
};
export const FILE_LIMITS = {
  image: { count: 5, bytes: 10 * 1024 * 1024 },
  video: { count: 1, bytes: 50 * 1024 * 1024 },
};

/** How long an upload address works, in seconds. */
const UPLOAD_EXPIRES = 15 * 60;

/** A key the relay hands out for an upload: `uploads/<day>/<uuid>.<ext>`. */
const KEY =
  /^uploads\/\d{4}-\d{2}-\d{2}\/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\.(png|jpg|gif|webp|mp4|mov)$/;

/**
 * How many reports one sender may send an hour and a day, and all senders together an hour and a day: no sender can
 * use up the day's reports alone, and the hour's stay well under the 500 issues an hour GitHub lets one token open.
 */
export const PER_ADDRESS_HOUR = 5;
export const PER_ADDRESS_DAY = 10;
export const PER_HOUR = 200;
export const PER_DAY = 1000;

/**
 * How many addresses one sender may subscribe an hour and a day, and all senders together: each is emailed a link, so
 * few enough that strangers' addresses given here can't cost the sender its standing with SES.
 */
export const SUBSCRIBE_LIMITS = { addressHour: 5, addressDay: 10, hour: 100, day: 500 };

/**
 * How many confirm links one sender may press an hour and a day, and all senders together: more than the addresses
 * given, since a link may be pressed again, and far too few to guess a token.
 */
export const CONFIRM_LIMITS = { addressHour: 20, addressDay: 40, hour: 1000, day: 6000 };

/**
 * How many unsubscribe links one sender may press an hour and a day, and all senders together: many, as an email app
 * presses them for all its people from a few addresses.
 */
export const UNSUBSCRIBE_LIMITS = { addressHour: 200, addressDay: 1000, hour: 2000, day: 10_000 };

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;

/**
 * How long an upload stays filed, so that no second report names it: longer than the bucket keeps it, since its upload
 * address still takes another file for a while, which a second report would copy over the one the first issue links.
 */
const FILED_FOR = 7 * DAY;

/**
 * Who sent a request from `address`, for counting: an IPv4 address as it is, and an IPv6 address by its /64 network,
 * which one subscriber gets whole and may send from any address in.
 */
export function senderOf(address) {
  const mapped = /^::ffff:(\d+\.\d+\.\d+\.\d+)$/i.exec(address);
  if (mapped) {
    return mapped[1];
  }
  if (!address.includes(":")) {
    return address;
  }
  const groups = (part) => (part === "" ? [] : part.split(":"));
  // An IPv4 address at the end takes two groups.
  const size = (list) => list.reduce((n, group) => n + (group.includes(".") ? 2 : 1), 0);
  const [head, tail] = address.split("::").map(groups);
  const zeros = tail === undefined ? [] : Array(Math.max(0, 8 - size(head) - size(tail))).fill("0");
  const all = [...head, ...zeros, ...(tail ?? [])];
  return `${all
    .slice(0, 4)
    .map((group) => Number.parseInt(group, 16).toString(16))
    .join(":")}::/64`;
}

/**
 * The report in `input`, or why it is turned away. `what` is required; `version`, `fmBuild` and `macos` (the system) are one line
 * each, `checks` lists the checks on the game that did not pass, and `changes` what the user changed before it happened.
 */
export function readReport(input) {
  if (typeof input !== "object" || input === null || Array.isArray(input)) {
    return { error: "invalid" };
  }
  const text = (key, max, required = false) => {
    const value = input[key];
    if (value === undefined || value === null || value === "") {
      return required ? undefined : "";
    }
    if (typeof value !== "string" || value.length > max) {
      return undefined;
    }
    return value.trim();
  };
  const report = {
    what: text("what", LIMITS.what, true),
    version: text("version", LIMITS.line),
    fmBuild: text("fmBuild", LIMITS.line),
    // Sent as `macos` by every version, from when FM Lens ran on macOS only.
    system: text("macos", LIMITS.line),
    checks: text("checks", LIMITS.checks),
    changes: text("changes", LIMITS.changes),
  };
  if (Object.values(report).some((value) => value === undefined) || report.what === "") {
    return { error: "invalid" };
  }
  for (const key of ["version", "fmBuild", "system"]) {
    if (/[\r\n]/.test(report[key])) {
      return { error: "invalid" };
    }
  }
  return { report };
}

/**
 * The files asked for in `input` (`{ files: [{ type, size }] }`), or why they are turned away: a type not in `FILES`,
 * more of a kind than `FILE_LIMITS` allows, or one too big.
 */
export function readFiles(input) {
  const files = input?.files;
  if (!Array.isArray(files) || files.length === 0) {
    return { error: "invalid" };
  }
  const counts = { image: 0, video: 0 };
  const read = [];
  for (const file of files) {
    // Only a type of its own: `FILES.constructor` is every object's.
    const type = typeof file?.type === "string" && Object.hasOwn(FILES, file.type) ? FILES[file.type] : undefined;
    if (!type || !Number.isInteger(file.size) || file.size <= 0) {
      return { error: "invalid" };
    }
    const limit = FILE_LIMITS[type.kind];
    counts[type.kind] += 1;
    if (counts[type.kind] > limit.count || file.size > limit.bytes) {
      return { error: "tooLarge" };
    }
    read.push({ type: file.type, size: file.size, ext: type.ext });
  }
  return { files: read };
}

/** The keys in `input.attachments`, or why they are turned away: not ones the relay hands out, or too many. */
export function readAttachments(input) {
  const keys = input?.attachments;
  if (keys === undefined) {
    return { keys: [] };
  }
  if (!Array.isArray(keys) || keys.some((key) => typeof key !== "string" || !KEY.test(key))) {
    return { error: "invalid" };
  }
  const counts = { image: 0, video: 0 };
  for (const key of keys) {
    const kind = isVideo(key) ? "video" : "image";
    counts[kind] += 1;
    if (counts[kind] > FILE_LIMITS[kind].count) {
      return { error: "invalid" };
    }
  }
  return { keys: [...new Set(keys)] };
}

const isVideo = (key) => /\.(mp4|mov)$/.test(key);

/** How many of a file's first bytes say what it is. */
const FILE_START = 16;

/** The boxes an MP4 or QuickTime file may start with: the box's name follows its four bytes of length. */
const VIDEO_BOXES = ["ftyp", "moov", "mdat", "wide", "free", "skip"];

/**
 * Whether `bytes`, a file's first ones, are how a file of the kind `key` ends in starts. The type an upload names is
 * only what its sender says, and a filed report makes the file public.
 */
export function startsAsItsKind(key, bytes) {
  const at = (offset, text) => bytes.subarray(offset, offset + text.length).toString("latin1") === text;
  switch (key.slice(key.lastIndexOf(".") + 1)) {
    case "png":
      return at(0, "\x89PNG\r\n\x1a\n");
    case "jpg":
      return at(0, "\xff\xd8\xff");
    case "gif":
      return at(0, "GIF87a") || at(0, "GIF89a");
    case "webp":
      return at(0, "RIFF") && at(8, "WEBP");
    default:
      return VIDEO_BOXES.some((box) => at(4, box));
  }
}

/** The longest address there may be, in characters (RFC 5321). */
const MAX_EMAIL = 254;

/** One address: no spaces, one @, and a domain with a dot and a top-level part of letters. */
const EMAIL = /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)*\.[a-z]{2,}$/i;

/** The address in `input` (`{ email }`), trimmed, or why it is turned away. */
export function readEmail(input) {
  const email = typeof input?.email === "string" ? input.email.trim() : "";
  if (email.length > MAX_EMAIL || !EMAIL.test(email)) {
    return { error: "invalid" };
  }
  return { email };
}

/** Where filing a report puts the upload at `key`, which the bucket serves. */
const filedKey = (key) => key.replace(/^uploads\//, "reports/");

/** Where the bucket serves `key`. */
export function publicUrl(bucket, region, key) {
  return `https://${bucket}.s3.${region}.amazonaws.com/${encodePath(key)}`;
}

/** An issue's title: the first line of `what`, cut at 70 characters. */
function titleOf(what) {
  const firstLine = quiet(what.split("\n")[0].trim());
  return firstLine.length > 70 ? `${firstLine.slice(0, 69)}…` : firstLine;
}

/** A part of an issue as GitHub's issue forms lay it out, with what the sender wrote as a code block. */
const section = (label, value) => `### ${label}\n\n${value === "" ? "_No response_" : fenced(value)}`;

/** The files of an issue, which the relay names itself. */
const filesSection = (files) => `### Files\n\n${files.map(fileLink).join("\n\n")}`;

/**
 * `text` as a code block, whose fence is longer than any run of backticks in it, so nothing in it ends the block.
 * GitHub shows a code block as it is: no mention notifies, no `owner/repo#1` writes in another repository's issue, and
 * no heading or link of the sender's passes for the relay's own.
 */
export function fenced(text) {
  const longest = Math.max(0, ...(text.match(/`+/g) ?? []).map((run) => run.length));
  const fence = "`".repeat(Math.max(3, longest + 1));
  return `${fence}\n${text}\n${fence}`;
}

/** The issue for `report`, laid out as GitHub lays out its own bug report form (.github/ISSUE_TEMPLATE/bug_report.yml). */
export function issueFor(report, files = []) {
  const title = titleOf(report.what);
  const body = [
    section("FM Lens version", report.version),
    section("FM build", report.fmBuild),
    ...(report.checks ? [section("Checks that did not pass", report.checks)] : []),
    section("System", report.system),
    section("What happened", report.what),
    section("What you changed in FM Lens before it happened", report.changes),
    ...(files.length > 0 ? [filesSection(files)] : []),
    "_Sent from Report a problem in FM Lens._",
  ].join("\n\n");
  return { title, body, labels: ["bug"] };
}

/**
 * The issue for a wish from the app's wishlist (`readReport` reads it: `what`, the app's `version` and, from 1.1.2,
 * the FM build and the system), laid out as GitHub lays out the feature request form
 * (.github/ISSUE_TEMPLATE/feature_request.yml).
 */
export function wishFor(wish, files = []) {
  const body = [
    section("What you would like", wish.what),
    section("FM Lens version", wish.version),
    ...(wish.fmBuild ? [section("FM build", wish.fmBuild)] : []),
    ...(wish.system ? [section("System", wish.system)] : []),
    ...(files.length > 0 ? [filesSection(files)] : []),
    "_Sent from the wishlist in FM Lens._",
  ].join("\n\n");
  return { title: titleOf(wish.what), body, labels: ["enhancement"] };
}

/**
 * `text`, an issue's title, with its @mentions and its references to issues (`#1`, `GH-1`) broken by a zero-width
 * space, so a report, which anyone may send, can't have the relay's token notify people or write in other issues.
 */
export const quiet = (text) => text.replace(/@(?=[\w-])|#(?=\d)|\bGH-(?=\d)/gi, (found) => `${found}\u200b`);

/** A screenshot shown in the issue, or a link to a video, which GitHub plays only from its own storage. */
function fileLink(url, index) {
  return isVideo(url) ? `[Video](${url})` : `![Screenshot ${index + 1}](${url})`;
}

/** `value` encoded as SigV4 wants it: everything but A-Z, a-z, 0-9 and -._~. */
function encode(value) {
  return encodeURIComponent(value).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`);
}

const encodePath = (key) => key.split("/").map(encode).join("/");

const sha256 = (value) => createHash("sha256").update(value).digest("hex");
const hmac = (key, value) => createHmac("sha256", key).update(value).digest();

/**
 * A presigned S3 URL (Signature Version 4, query string) for `method` on `key` in `bucket`. `headers` are signed as
 * well, besides the host, so the request must send them as they are: an upload its Content-Type and Content-Length.
 */
export function presign({
  method,
  bucket,
  region,
  key,
  headers = {},
  credentials,
  expires,
  now = new Date(),
  host = `${bucket}.s3.${region}.amazonaws.com`,
}) {
  const stamp = now
    .toISOString()
    .replace(/[-:]/g, "")
    .replace(/\.\d{3}/, "");
  const day = stamp.slice(0, 8);
  const scope = `${day}/${region}/s3/aws4_request`;
  const signed = {
    ...Object.fromEntries(Object.entries(headers).map(([k, v]) => [k.toLowerCase(), String(v)])),
    host,
  };
  const names = Object.keys(signed).sort();
  const query = {
    "X-Amz-Algorithm": "AWS4-HMAC-SHA256",
    "X-Amz-Credential": `${credentials.accessKeyId}/${scope}`,
    "X-Amz-Date": stamp,
    "X-Amz-Expires": String(expires),
    "X-Amz-SignedHeaders": names.join(";"),
    ...(credentials.sessionToken ? { "X-Amz-Security-Token": credentials.sessionToken } : {}),
  };
  const canonicalQuery = Object.keys(query)
    .sort()
    .map((name) => `${encode(name)}=${encode(query[name])}`)
    .join("&");
  const canonical = [
    method,
    `/${encodePath(key)}`,
    canonicalQuery,
    names.map((name) => `${name}:${signed[name].trim()}\n`).join(""),
    names.join(";"),
    "UNSIGNED-PAYLOAD",
  ].join("\n");
  const toSign = ["AWS4-HMAC-SHA256", stamp, scope, sha256(canonical)].join("\n");
  const signingKey = hmac(hmac(hmac(hmac(`AWS4${credentials.secretAccessKey}`, day), region), "s3"), "aws4_request");
  const signature = createHmac("sha256", signingKey).update(toSign).digest("hex");
  return `https://${host}/${encodePath(key)}?${canonicalQuery}&X-Amz-Signature=${signature}`;
}

/**
 * Counts reports in the DynamoDB table `table`, by sender and in all for each clock hour and day, so every
 * instance of the function sees the same counts. `update` sends one UpdateItem request; each count adds one only while
 * it is under its limit, and DynamoDB drops it a window after its own ends (the table's TTL is on `expires`).
 */
export function createTableLimiter({ table, update, now = Date.now }) {
  const count = async (key, max, expires) => {
    try {
      await update({
        TableName: table,
        Key: { key: { S: key } },
        UpdateExpression: "ADD reports :one SET expires = if_not_exists(expires, :expires)",
        ConditionExpression: "attribute_not_exists(reports) OR reports < :max",
        ExpressionAttributeValues: {
          ":one": { N: "1" },
          ":max": { N: String(max) },
          ":expires": { N: String(Math.floor(expires / 1000)) },
        },
      });
      return true;
    } catch (err) {
      if (err instanceof Error && err.name === "ConditionalCheckFailedException") {
        return false;
      }
      throw err;
    }
  };
  return {
    /** Takes `key` once: true for the first to ask, false after that, until `release` or the item expires. */
    claim: (key, expires) => count(key, 1, expires),
    /** Gives `key` back, so the next to ask may take it. */
    async release(key) {
      await update({
        TableName: table,
        Key: { key: { S: key } },
        UpdateExpression: "SET reports = :zero",
        ExpressionAttributeValues: { ":zero": { N: "0" } },
      });
    },
    /**
     * Counts one report from `address`, or with `what` "wish", one wish, or "uploads", one request for upload
     * addresses, or "subscribe", one address to subscribe (`SUBSCRIBE_LIMITS`), or "confirm", one confirm link
     * pressed (`CONFIRM_LIMITS`), or "unsubscribe", one unsubscribe link (`UNSUBSCRIBE_LIMITS`). Reports and wishes
     * together stay under the 500 issues an hour GitHub lets one token open.
     */
    async allow(address, what = "report") {
      const at = now();
      const hour = Math.floor(at / HOUR);
      const day = Math.floor(at / DAY);
      const prefix = what === "report" ? "" : `${what}#`;
      const max = { subscribe: SUBSCRIBE_LIMITS, confirm: CONFIRM_LIMITS, unsubscribe: UNSUBSCRIBE_LIMITS }[what] ?? {
        addressHour: PER_ADDRESS_HOUR,
        addressDay: PER_ADDRESS_DAY,
        hour: PER_HOUR,
        day: PER_DAY,
      };
      return (
        (await count(`${prefix}address#${address}#${hour}`, max.addressHour, (hour + 2) * HOUR)) &&
        (await count(`${prefix}address#${address}#day#${day}`, max.addressDay, (day + 2) * DAY)) &&
        (await count(`${prefix}hour#${hour}`, max.hour, (hour + 2) * HOUR)) &&
        (await count(`${prefix}day#${day}`, max.day, (day + 2) * DAY))
      );
    },
  };
}

/**
 * The pages that may post here: the app's window, as each system names it (and as `npm run tauri dev` does), and the
 * site, whose confirm and unsubscribe pages do. Any other page is turned away, so no site can have its visitors'
 * browsers send reports, each from its own address. A request that names no origin is no page's: email apps'
 * unsubscribe button sends none.
 */
export const ORIGINS = [
  "tauri://localhost",
  "http://tauri.localhost",
  "https://tauri.localhost",
  "http://localhost:1420",
  "https://getfmlens.com",
];

/** What tells the browser of the page at `origin`, one of `ORIGINS`, that it may read the answer. */
const corsFor = (origin) => ({
  ...(origin ? { "Access-Control-Allow-Origin": origin } : {}),
  "Access-Control-Allow-Methods": "POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
  "Access-Control-Max-Age": "86400",
  Vary: "Origin",
});

/** How long an address that was emailed its link to confirm waits before it is emailed another. */
export const ASK_AGAIN = DAY;

/** How long a link to confirm works. */
export const CONFIRM_FOR = 7 * DAY;

/** The site's page that confirms an address: the link in the email `confirmationFor` writes. */
const CONFIRM_PAGE = "https://getfmlens.com/confirm/";

/** The email that asks `email` to confirm, with the link that carries its `token`. */
export function confirmationFor(email, token) {
  return {
    to: email,
    subject: "Confirm your email for FM Lens",
    text: [
      "Confirm this address to get FM Lens updates by email:",
      `${CONFIRM_PAGE}?${new URLSearchParams({ email, token })}`,
      "If you did not ask for this, ignore this email.",
    ].join("\n\n"),
  };
}

/**
 * The list of addresses in the DynamoDB table `table`, one row for each `email`: its `status` ("pending" until its
 * owner confirms it, then "active", "unsubscribed", or "bounced" or "complained" once SES won't send to it), its
 * `token`, a random secret its unsubscribe links carry, its `confirmToken`, another its newest confirm link carries,
 * and when it was `subscribed`, last `asked` to confirm, `confirmed` and `unsubscribed`. Neither token does the
 * other's work: an email passed on lets its reader unsubscribe the address, as any newsletter does, and never put it
 * back. Only "active" addresses are emailed news and counted. `update` sends one UpdateItem request and `scan` one
 * Scan request.
 */
export function createSubscribers({
  table,
  update,
  scan,
  now = () => new Date(),
  newToken = () => randomBytes(16).toString("hex"),
}) {
  const names = { "#status": "status", "#token": "token" };
  const confirmNames = { ...names, "#confirm": "confirmToken", "#asked": "asked" };
  /** Runs `update`, and gives its answer, or null when its condition didn't hold. */
  const unless = async (input) => {
    try {
      return (await update(input)) ?? {};
    } catch (err) {
      if (err instanceof Error && err.name === "ConditionalCheckFailedException") {
        return null;
      }
      throw err;
    }
  };
  return {
    /**
     * Keeps `email` to be confirmed, with a new token to confirm with, and gives that token for the email that asks.
     * Gives null when there is no one to ask: the address is on the list already, was asked within `ASK_AGAIN`, or
     * is one never to ask again, as it unsubscribed, bounced or complained.
     */
    async add(email) {
      const at = now();
      const kept = await unless({
        TableName: table,
        Key: { email: { S: email } },
        UpdateExpression:
          "SET #status = :pending, #token = if_not_exists(#token, :token), #confirm = :confirm, subscribed = if_not_exists(subscribed, :now), #asked = :now",
        ConditionExpression:
          "(attribute_not_exists(#status) OR #status = :pending) AND (attribute_not_exists(#asked) OR #asked < :before)",
        ExpressionAttributeNames: confirmNames,
        ExpressionAttributeValues: {
          ":pending": { S: "pending" },
          ":token": { S: newToken() },
          ":confirm": { S: newToken() },
          ":now": { S: at.toISOString() },
          ":before": { S: new Date(at.getTime() - ASK_AGAIN).toISOString() },
        },
        ReturnValues: "ALL_NEW",
      });
      return kept?.Attributes?.confirmToken?.S ?? null;
    },
    /**
     * Puts `email` on the list when `token` is the one it was last asked to confirm with, within `CONFIRM_FOR`; for
     * an address on the list already, the link goes on saying so. An address asked before it had such a token confirms
     * with its only one. Gives whether it is on the list.
     */
    async confirm(email, token) {
      const at = now();
      const confirmed = await unless({
        TableName: table,
        Key: { email: { S: email } },
        UpdateExpression: "SET #status = :active, #confirmed = if_not_exists(#confirmed, :now)",
        ConditionExpression:
          "(#confirm = :token OR (attribute_not_exists(#confirm) AND #token = :token)) AND (#status = :active OR (#status = :pending AND #asked > :since))",
        ExpressionAttributeNames: { ...confirmNames, "#confirmed": "confirmed" },
        ExpressionAttributeValues: {
          ":pending": { S: "pending" },
          ":active": { S: "active" },
          ":token": { S: token },
          ":now": { S: at.toISOString() },
          ":since": { S: new Date(at.getTime() - CONFIRM_FOR).toISOString() },
        },
      });
      return confirmed !== null;
    },
    /** Takes `email` off the list when `token` is its unsubscribe token. Gives whether it was. */
    async remove(email, token) {
      const removed = await unless({
        TableName: table,
        Key: { email: { S: email } },
        UpdateExpression: "SET #status = :unsubscribed, unsubscribed = :now",
        ConditionExpression: "#token = :token",
        ExpressionAttributeNames: names,
        ExpressionAttributeValues: {
          ":unsubscribed": { S: "unsubscribed" },
          ":token": { S: token },
          ":now": { S: now().toISOString() },
        },
      });
      return removed !== null;
    },
    /** How many addresses are on the list. */
    async count() {
      let count = 0;
      let start;
      do {
        const page = await scan({
          TableName: table,
          Select: "COUNT",
          FilterExpression: "#status = :active",
          ExpressionAttributeNames: { "#status": "status" },
          ExpressionAttributeValues: { ":active": { S: "active" } },
          ...(start ? { ExclusiveStartKey: start } : {}),
        });
        count += page.Count;
        start = page.LastEvaluatedKey;
      } while (start);
      return count;
    },
  };
}

/** A confirm or unsubscribe link's token: what `createSubscribers` makes. */
const TOKEN = /^[0-9a-f]{32}$/;

/** Where FM Lens's releases are, and so their download counts. */
const RELEASES = "IamDejman/fm-lens-releases";

/** PostHog's address for one event, and the project's public key, the one the app and the site send with. */
const CAPTURE_URL = "https://us.i.posthog.com/i/v0/e/";
const POSTHOG_KEY = "phc_xoND6FWuBkhD46EWt7tr89NnoUQ5yQoHm2QDMrVCjU2q";

/**
 * The download counts over all of `releases` (newest first, as GitHub lists them), as the "FM Lens growth" dashboard
 * reads them:
 * - mac_downloads: the disk images and zips people download;
 * - windows_downloads: the Windows installers, which installed copies on Windows also download to update;
 * - mac_updates: the .app.tar.gz files installed copies on macOS update from;
 * - update_checks: latest.json, which every copy reads when it opens, to look for an update.
 */
export function downloadCounts(releases) {
  const total = (pattern) =>
    releases
      .flatMap((release) => release.assets ?? [])
      .filter((asset) => pattern.test(asset.name))
      .reduce((sum, asset) => sum + asset.download_count, 0);
  return {
    mac_downloads: total(/\.(dmg|zip)$/),
    windows_downloads: total(/-setup\.exe$/),
    mac_updates: total(/\.app\.tar\.gz$/),
    update_checks: total(/^latest\.json$/),
    latest_version: releases[0]?.tag_name ?? null,
  };
}

/**
 * Sends PostHog the download counts (`release_downloads`) and how many addresses are on the list (`email_subscribers`),
 * each as soon as it is known, so one failing doesn't hold back the other. Throws if either fails, after both are tried.
 */
async function reportCounts({ token, subscribers, fetch }) {
  const capture = async (event, distinctId, properties) => {
    const response = await fetch(CAPTURE_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        api_key: POSTHOG_KEY,
        event,
        distinct_id: distinctId,
        timestamp: new Date().toISOString(),
        properties: { ...properties, $process_person_profile: false, $geoip_disable: true },
      }),
      signal: AbortSignal.timeout(10_000),
    });
    if (!response.ok) {
      throw new Error(`PostHog answered ${response.status} to ${event}`);
    }
    return properties;
  };
  const downloads = async () => {
    const releases = [];
    for (let page = 1; ; page++) {
      const response = await fetch(`https://api.github.com/repos/${RELEASES}/releases?per_page=100&page=${page}`, {
        headers: {
          Accept: "application/vnd.github+json",
          ...(token ? { Authorization: `Bearer ${token}` } : {}),
          "User-Agent": "fm-lens-report-relay",
          "X-GitHub-Api-Version": "2022-11-28",
        },
        signal: AbortSignal.timeout(10_000),
      });
      if (!response.ok) {
        throw new Error(`GitHub answered ${response.status} for the releases`);
      }
      const batch = await response.json();
      releases.push(...batch);
      if (batch.length < 100) {
        return capture("release_downloads", "github-releases", downloadCounts(releases));
      }
    }
  };
  const list = async () => capture("email_subscribers", "fm-lens-list", { subscribers: await subscribers.count() });
  const [sent, failed] = [[], []];
  for (const result of await Promise.allSettled([downloads(), list()])) {
    if (result.status === "fulfilled") {
      sent.push(result.value);
    } else {
      failed.push(result.reason instanceof Error ? result.reason.message : String(result.reason));
    }
  }
  if (failed.length > 0) {
    throw new Error(`The counts were not all sent: ${failed.join("; ")}`);
  }
  return Object.assign({}, ...sent);
}

/** PostHog's query address for the FM Lens project, which a personal key that may read queries can ask. */
const QUERY_URL = "https://us.posthog.com/api/projects/717473/query/";

/**
 * The game versions FM Lens `version` (digits and dots) connected to in the last day with no profile for them, most
 * installs first. The version is part of the text, as PostHog answers from its cache whatever a query's values are.
 */
const unknownBuilds = (version) =>
  "select properties.storefront s, properties.fm_build b, count(distinct distinct_id) installs, min(timestamp) seen " +
  "from events where event = 'fm_connected' and properties.known_build = false " +
  `and properties.app_version = '${version}' ` +
  "and timestamp > now() - interval 1 day and {filters} group by s, b order by installs desc limit 10";

/** The most emails about unknown game versions in a day: the events come from anyone who has the public key. */
export const ALERTS_PER_DAY = 3;

/** A value from an event, as the email shows it: anyone can send events, so nothing but plain characters, and few. */
const plain = (value) =>
  String(value ?? "")
    .replace(/[^\w.+:-]/g, "")
    .slice(0, 40) || "unknown";

/** The stores as the email names them. */
const STORES = { steam: "Steam", gamePass: "Game Pass", epic: "Epic" };

/** When an event was sent, as the email says it: "20 Nov 03:18 UTC". */
function when(timestamp) {
  const at = new Date(String(timestamp ?? ""));
  if (Number.isNaN(at.getTime())) {
    return "unknown";
  }
  const day = at.toLocaleDateString("en-GB", { day: "numeric", month: "short", timeZone: "UTC" });
  return `${day} ${at.toISOString().slice(11, 16)} UTC`;
}

/**
 * Emails `alerts.to` about each game version the newest FM Lens (`latest`, a release tag) connected to in the last day
 * without a profile, once a week for each version, and at most `ALERTS_PER_DAY` emails a day. `alerts.send` sends the
 * email and `limiter` remembers which versions were told; a version whose email fails is told on the next run.
 * Returns the versions the email named.
 */
export async function alertUnknownBuilds({ alerts, limiter, latest, fetch, now = Date.now }) {
  const version = /^v?(\d+\.\d+\.\d+)$/.exec(latest ?? "")?.[1];
  if (!version) {
    return [];
  }
  const response = await fetch(QUERY_URL, {
    method: "POST",
    headers: { Authorization: `Bearer ${alerts.key}`, "Content-Type": "application/json" },
    body: JSON.stringify({
      query: { kind: "HogQLQuery", query: unknownBuilds(version), filters: { filterTestAccounts: true } },
    }),
    signal: AbortSignal.timeout(10_000),
  });
  if (!response.ok) {
    throw new Error(`PostHog answered ${response.status} to the unknown versions query`);
  }
  const { results = [] } = await response.json();
  const at = now();
  const week = Math.floor(at / (7 * DAY));
  const day = Math.floor(at / DAY);
  const claimed = [];
  for (const [storefront, build, installs, first] of results) {
    const key = `alert#build#${plain(storefront)} ${plain(build)}#week#${week}`;
    if (await limiter.claim(key, (week + 2) * 7 * DAY)) {
      const name = `${STORES[storefront] ?? plain(storefront)} ${plain(build)}`;
      claimed.push({ name, key, installs: Number(installs) || 0, first: when(first) });
    }
  }
  if (claimed.length === 0) {
    return [];
  }
  // One of the day's emails, or none: the versions stay told, as more of the same would follow.
  let slot = 0;
  while (slot < ALERTS_PER_DAY && !(await limiter.claim(`alert#day#${day}#${slot}`, (day + 2) * DAY))) {
    slot++;
  }
  if (slot === ALERTS_PER_DAY) {
    return [];
  }
  try {
    await alerts.send({
      to: alerts.to,
      subject: `FM Lens: unknown FM version, ${claimed.map((build) => build.name).join(", ")}`,
      text: [
        `FM Lens ${version} connected to a game version it has no profile for. Those installs are read-only.`,
        "",
        ...claimed.map(
          (build) =>
            `${build.name}: ${build.installs} ${build.installs === 1 ? "install" : "installs"} in the last day, ` +
            `first seen ${build.first}`,
        ),
      ].join("\n"),
    });
  } catch (err) {
    await Promise.allSettled(claimed.map((build) => limiter.release(build.key)));
    throw err;
  }
  return claimed.map((build) => build.name);
}

/**
 * The relay's handler for function URL requests, and for the schedule's `{ "job": "report-counts" }`.
 * `alerts`, when set, is the key, address and sender `alertUnknownBuilds` takes. `token` and `repo`
 * name where issues go, `subscribers` (`createSubscribers`) is the list, `mail` sends an email (`{ to, subject, text }`)
 * and `limiter` counts requests; `fetch` is swapped in by the tests. Requests are counted by the address AWS saw them
 * come from, which a sender can't set, an IPv6 one by its network (`senderOf`).
 */
export function createRelay({ token, repo, limiter, uploads, subscribers, mail, alerts, fetch = globalThis.fetch }) {
  return async (event) => {
    // Only the schedule sends `job`: a function URL request's event is made by AWS, with the request's body as a string.
    if (event.job === "report-counts") {
      const counts = await reportCounts({ token, subscribers, fetch });
      // The alert asks about the newest release, which the counts name.
      if (alerts) {
        await alertUnknownBuilds({ alerts, limiter, latest: counts.latest_version, fetch });
      }
      return counts;
    }
    const method = event.requestContext?.http?.method ?? "";
    const path = event.rawPath ?? "/";
    // AWS gives the headers' names in lower case.
    const origin = event.headers?.origin;
    const allowed = origin === undefined || ORIGINS.includes(origin);
    const cors = corsFor(allowed ? origin : undefined);
    const answer = (statusCode, body) => ({
      statusCode,
      headers: { ...cors, "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    if (!allowed) {
      console.error(`A page that may not post here was turned away: ${plain(origin)}`);
      return answer(403, { error: "forbidden" });
    }
    if (method === "OPTIONS") {
      return { statusCode: 204, headers: cors, body: "" };
    }
    if (method === "GET" && path === "/health") {
      return answer(200, { ok: true });
    }
    const paths = ["/report", "/wish", "/uploads", "/subscribe", "/confirm", "/unsubscribe"];
    if (method !== "POST" || !paths.includes(path)) {
      return answer(404, { error: "notFound" });
    }
    const list = path === "/subscribe" || path === "/confirm" || path === "/unsubscribe";
    const ready = list
      ? Boolean(subscribers) && (path !== "/subscribe" || Boolean(mail))
      : Boolean(token) && (path !== "/uploads" || Boolean(uploads));
    if (!ready) {
      return answer(503, { error: "unavailable" });
    }

    const address = senderOf(event.requestContext?.http?.sourceIp ?? "unknown");
    const allow = async (what) => {
      try {
        return (await limiter.allow(address, what)) ? null : answer(429, { error: "tooMany" });
      } catch (err) {
        console.error(`The counts could not be read: ${err instanceof Error ? err.message : String(err)}`);
        return answer(503, { error: "unavailable" });
      }
    };

    // The address and its token come in the link, so the site's unsubscribe page and email apps' unsubscribe button,
    // which posts `List-Unsubscribe=One-Click`, send the same request. Without its token nobody can take an address
    // off, or put one on: only its owner was emailed the link to confirm.
    if (path === "/confirm" || path === "/unsubscribe") {
      const confirm = path === "/confirm";
      const query = new URLSearchParams(event.rawQueryString ?? "");
      const { email, error } = readEmail({ email: query.get("email") });
      const secret = query.get("token") ?? "";
      if (error || !TOKEN.test(secret)) {
        return answer(400, { error: "invalid" });
      }
      // Both are counted by sender, unsubscribing far more loosely: email apps send it for many people from one address.
      const refused = await allow(confirm ? "confirm" : "unsubscribe");
      if (refused) {
        return refused;
      }
      try {
        const done = await subscribers[confirm ? "confirm" : "remove"](email.toLowerCase(), secret);
        if (!done) {
          return answer(400, { error: "invalid" });
        }
        return answer(200, confirm ? { confirmed: true } : { unsubscribed: true });
      } catch (err) {
        // Never the address: the log keeps none.
        const what = confirm ? "put on" : "taken off";
        console.error(`An address could not be ${what} the list: ${err instanceof Error ? err.message : String(err)}`);
        return answer(502, { error: confirm ? "notConfirmed" : "notUnsubscribed" });
      }
    }
    const raw = event.isBase64Encoded ? Buffer.from(event.body ?? "", "base64").toString("utf8") : (event.body ?? "");
    if (Buffer.byteLength(raw, "utf8") > LIMITS.request) {
      return answer(413, { error: "tooLong" });
    }
    let input;
    try {
      input = JSON.parse(raw);
    } catch {
      return answer(400, { error: "invalid" });
    }
    if (path === "/subscribe") {
      const { email, error } = readEmail(input);
      if (error) {
        return answer(400, { error });
      }
      const refused = await allow("subscribe");
      if (refused) {
        return refused;
      }
      const address = email.toLowerCase();
      let secret;
      try {
        secret = await subscribers.add(address);
      } catch (err) {
        // Never the address: the log keeps none.
        console.error(`An address could not be kept: ${err instanceof Error ? err.message : String(err)}`);
        return answer(502, { error: "notSubscribed" });
      }
      // The app opens once its address is taken, so an email that can't be sent doesn't hold it up: the address stays
      // to be confirmed, and is asked again the next time it is given after `ASK_AGAIN`.
      if (secret) {
        try {
          await mail(confirmationFor(address, secret));
        } catch (err) {
          // Only the error's name: SES can put the address in its message.
          console.error(`A confirmation email could not be sent: ${err instanceof Error ? err.name : "error"}`);
        }
      }
      return answer(200, { subscribed: true });
    }

    if (path === "/uploads") {
      const { files, error } = readFiles(input);
      if (error) {
        return answer(error === "tooLarge" ? 413 : 400, { error });
      }
      const refused = await allow("uploads");
      if (refused) {
        return refused;
      }
      const day = new Date().toISOString().slice(0, 10);
      const credentials = uploads.credentials();
      return answer(200, {
        uploads: files.map((file) => {
          const key = `uploads/${day}/${randomUUID()}.${file.ext}`;
          const url = presign({
            method: "PUT",
            bucket: uploads.bucket,
            region: uploads.region,
            key,
            headers: { "Content-Type": file.type, "Content-Length": file.size },
            credentials,
            expires: UPLOAD_EXPIRES,
          });
          return { key, url };
        }),
      });
    }

    const { report, error } = readReport(input);
    const { keys, error: filesError } = readAttachments(input);
    if (error || filesError || (keys.length > 0 && !uploads)) {
      return answer(400, { error: error ?? filesError ?? "invalid" });
    }
    // Wishes are counted apart from reports, so that one never uses up the other.
    const wish = path === "/wish";
    const refused = await allow(wish ? "wish" : "report");
    if (refused) {
      return refused;
    }
    // A file is filed once, or a second report could put another file where the first issue links.
    try {
      for (const key of keys) {
        if (!(await limiter.claim(`filed#${key}`, Date.now() + FILED_FOR))) {
          return answer(400, { error: "invalid" });
        }
      }
    } catch (err) {
      console.error(`The files could not be claimed: ${err instanceof Error ? err.message : String(err)}`);
      return answer(503, { error: "unavailable" });
    }
    // Each file must be in the bucket, as big as its kind may be at the most, and start as its kind does. It is then
    // copied where the bucket serves it, for the issue to link.
    const signed = (method, key, headers) =>
      presign({
        method,
        bucket: uploads.bucket,
        region: uploads.region,
        key,
        headers,
        credentials: uploads.credentials(),
        expires: 60,
      });
    let files;
    try {
      const found = await Promise.all(
        keys.map(async (key) => {
          // The file's first bytes; the answer's Content-Range ends with its size ("bytes 0-15/1000").
          const start = await fetch(signed("GET", key), {
            method: "GET",
            headers: { Range: `bytes=0-${FILE_START - 1}` },
            signal: AbortSignal.timeout(10_000),
          });
          if (start.status !== 206) {
            await start.body?.cancel();
            return false;
          }
          const size = Number(/\/(\d+)$/.exec(start.headers.get("content-range") ?? "")?.[1]);
          const bytes = Buffer.from(await start.arrayBuffer());
          return size <= FILE_LIMITS[isVideo(key) ? "video" : "image"].bytes && startsAsItsKind(key, bytes);
        }),
      );
      // None is copied unless all may be, so that no file is public without its issue.
      if (found.includes(false)) {
        return answer(400, { error: "invalid" });
      }
      files = await Promise.all(
        keys.map(async (key) => {
          const copySource = { "x-amz-copy-source": `/${uploads.bucket}/${encodePath(key)}` };
          const copy = await fetch(signed("PUT", filedKey(key), copySource), {
            method: "PUT",
            headers: copySource,
            signal: AbortSignal.timeout(30_000),
          });
          // S3 can answer a copy 200 and still say in the body that it failed.
          if (!copy.ok || (await copy.text()).includes("<Error>")) {
            throw new Error(`the bucket answered ${copy.status} to a copy`);
          }
          return publicUrl(uploads.bucket, uploads.region, filedKey(key));
        }),
      );
    } catch (err) {
      console.error(`The files could not be checked: ${err instanceof Error ? err.message : String(err)}`);
      return answer(502, { error: "notFiled" });
    }
    try {
      const response = await fetch(`https://api.github.com/repos/${repo}/issues`, {
        method: "POST",
        headers: {
          Accept: "application/vnd.github+json",
          Authorization: `Bearer ${token}`,
          "Content-Type": "application/json",
          "User-Agent": "fm-lens-report-relay",
          "X-GitHub-Api-Version": "2022-11-28",
        },
        body: JSON.stringify(wish ? wishFor(report, files) : issueFor(report, files)),
        signal: AbortSignal.timeout(15_000),
      });
      if (!response.ok) {
        console.error(`GitHub answered ${response.status}`);
        return answer(502, { error: "notFiled" });
      }
      return answer(201, { sent: true });
    } catch (err) {
      console.error(`GitHub could not be reached: ${err instanceof Error ? err.message : String(err)}`);
      return answer(502, { error: "notFiled" });
    }
  };
}

let relay;

/** The Lambda entry point. The AWS SDK comes with Lambda's Node.js runtime, so it is loaded only there. */
export async function handler(event) {
  if (!relay) {
    const { DynamoDBClient, ScanCommand, UpdateItemCommand } = await import("@aws-sdk/client-dynamodb");
    const { SESv2Client, SendEmailCommand } = await import("@aws-sdk/client-sesv2");
    const client = new DynamoDBClient({});
    const ses = new SESv2Client({ region: process.env.SES_REGION || "eu-west-1" });
    const mail = ({ to, subject, text }) =>
      ses.send(
        new SendEmailCommand({
          FromEmailAddress: "FM Lens <news@getfmlens.com>",
          Destination: { ToAddresses: [to] },
          Content: { Simple: { Subject: { Data: subject }, Body: { Text: { Data: text } } } },
        }),
      );
    const alerts =
      process.env.POSTHOG_READ_KEY && process.env.ALERT_EMAIL
        ? { key: process.env.POSTHOG_READ_KEY, to: process.env.ALERT_EMAIL, send: mail }
        : undefined;
    relay = createRelay({
      alerts,
      mail,
      token: process.env.GITHUB_TOKEN,
      repo: process.env.GITHUB_REPO || "IamDejman/fm-lens",
      subscribers: createSubscribers({
        table: process.env.SUBSCRIBERS_TABLE || "fm-lens-subscribers",
        update: (input) => client.send(new UpdateItemCommand(input)),
        scan: (input) => client.send(new ScanCommand(input)),
      }),
      uploads: process.env.UPLOAD_BUCKET
        ? {
            bucket: process.env.UPLOAD_BUCKET,
            region: process.env.AWS_REGION,
            // The function's own role, which may put objects in the bucket.
            credentials: () => ({
              accessKeyId: process.env.AWS_ACCESS_KEY_ID,
              secretAccessKey: process.env.AWS_SECRET_ACCESS_KEY,
              sessionToken: process.env.AWS_SESSION_TOKEN,
            }),
          }
        : undefined,
      limiter: createTableLimiter({
        table: process.env.LIMIT_TABLE || "fm-lens-report-relay",
        update: (input) => client.send(new UpdateItemCommand(input)),
      }),
    });
  }
  return relay(event);
}
