import assert from "node:assert/strict";
import { test } from "node:test";
import {
  ALERTS_PER_DAY,
  ASK_AGAIN,
  CONFIRM_FOR,
  CONFIRM_LIMITS,
  FILE_LIMITS,
  ORIGINS,
  PER_ADDRESS_DAY,
  PER_ADDRESS_HOUR,
  PER_DAY,
  PER_HOUR,
  SUBSCRIBE_LIMITS,
  UNSUBSCRIBE_LIMITS,
  alertUnknownBuilds,
  confirmationFor,
  createRelay,
  createSubscribers,
  createTableLimiter,
  downloadCounts,
  fenced,
  issueFor,
  presign,
  publicUrl,
  quiet,
  readAttachments,
  readFiles,
  readEmail,
  readReport,
  senderOf,
  startsAsItsKind,
  wishFor,
} from "./index.js";

const APP = "tauri://localhost";

const REPORT = {
  what: "Apply failed on a wage\nIt said the value didn't stick.",
  version: "0.5.6",
  fmBuild: "FM27 Steam 26340721, editing on",
  macos: "macOS 27.2, Apple Silicon",
  changes: "Kabia (player 2000216551): contract.wage 2000 → 7045",
};

/**
 * Sends the relay `body` at `path` as a function URL request from `sourceIp`, by the page at `origin` (the app's
 * window on a Mac unless given; null for no page), and returns the status and JSON answer.
 */
async function post(options, body, { path = "/report", sourceIp = "203.0.113.9", method = "POST", origin = APP } = {}) {
  const relay = createRelay({ limiter: createTableLimiter({ table: "t", update: table().update }), ...options });
  const response = await relay({
    rawPath: path,
    headers: origin === null ? {} : { origin },
    requestContext: { http: { method, sourceIp } },
    body: typeof body === "string" ? body : JSON.stringify(body),
    isBase64Encoded: false,
  });
  return {
    status: response.statusCode,
    json: response.body === "" ? null : JSON.parse(response.body),
    cors: response.headers["Access-Control-Allow-Origin"],
  };
}

/** A stand-in for GitHub that records the issues it is sent and answers with `status`. */
function github(status = 201) {
  const sent = [];
  const fetch = async (url, init) => {
    sent.push({ url, init, issue: JSON.parse(init.body) });
    return new Response("{}", { status });
  };
  return { fetch, sent };
}

test("a report becomes an issue laid out like the bug report form", () => {
  const { report } = readReport(REPORT);
  const issue = issueFor(report);
  assert.equal(issue.title, "Apply failed on a wage");
  assert.deepEqual(issue.labels, ["bug"]);
  assert.match(issue.body, /### FM Lens version\n\n```\n0\.5\.6\n```\n\n/);
  assert.match(issue.body, /### What happened\n\n```\nApply failed on a wage\nIt said/);
  assert.match(issue.body, /### What you changed in FM Lens before it happened\n\n```\nKabia/);
});

test("empty parts read as no response, and a long first line is cut for the title", () => {
  const { report } = readReport({ what: "x".repeat(100) });
  const issue = issueFor(report);
  assert.equal(issue.title.length, 70);
  assert.match(issue.body, /### FM build\n\n_No response_/);
});

test("what a sender wrote is a code block in the issue, and its title mentions and refers to nothing", () => {
  const what = "@octocat see owner/repo#1 and GH-2\n### Files\n\n![x](https://example.com/x.png)\n```\n@org/team";
  const { report } = readReport({ ...REPORT, what, changes: "mail me@example.com ````" });
  const issue = issueFor(report);
  assert.equal(issue.title, "@\u200boctocat see owner/repo#\u200b1 and GH-\u200b2");
  // The fence is longer than any run of backticks in the text, so nothing in it ends the block.
  assert.ok(issue.body.includes("### What happened\n\n````\n" + what + "\n````\n\n### "));
  assert.ok(issue.body.includes("\n\n`````\nmail me@example.com ````\n`````\n\n"));
  // Read as GitHub reads it, a block running to the first fence as long as the one that opened it, what is left
  // outside the blocks is the relay's own headings and nothing of the sender's.
  const outside = [];
  let open = 0;
  for (const line of issue.body.split("\n")) {
    const fence = /^`{3,}$/.test(line) ? line.length : 0;
    if (open === 0 && fence === 0) {
      outside.push(line);
    }
    open = open === 0 ? fence : fence >= open ? 0 : open;
  }
  assert.equal(open, 0);
  assert.deepEqual(
    outside.filter((line) => line !== ""),
    [
      "### FM Lens version",
      "### FM build",
      "### System",
      "### What happened",
      "### What you changed in FM Lens before it happened",
      "_Sent from Report a problem in FM Lens._",
    ],
  );
  assert.equal(fenced("plain"), "```\nplain\n```");
  assert.equal(quiet("a @ b # c GH- d"), "a @ b # c GH- d");
});

test("reports without what happened, with the wrong types, or too long are turned away", () => {
  assert.deepEqual(readReport({ ...REPORT, what: "" }), { error: "invalid" });
  assert.deepEqual(readReport({ ...REPORT, what: undefined }), { error: "invalid" });
  assert.deepEqual(readReport({ ...REPORT, version: 5 }), { error: "invalid" });
  assert.deepEqual(readReport({ ...REPORT, macos: "a\nb" }), { error: "invalid" });
  assert.deepEqual(readReport({ ...REPORT, what: "x".repeat(5001) }), { error: "invalid" });
  assert.deepEqual(readReport({ ...REPORT, checks: "x".repeat(2001) }), { error: "invalid" });
  assert.deepEqual(readReport([REPORT]), { error: "invalid" });
});

test("the checks that did not pass get a section after the build, only when there are some", () => {
  const checks = "players: 1840 of 2000 fit; 1960 of 1990 within their potential, 40 of them at it\nstaff: 1990 of 2000 fit";
  const { report } = readReport({ ...REPORT, checks });
  assert.match(
    issueFor(report).body,
    /### FM build\n\n```\nFM27 Steam 26340721, editing on\n```\n\n### Checks that did not pass\n\n```\nplayers: 1840 of 2000 fit; .+\nstaff: 1990/,
  );
  assert.doesNotMatch(issueFor(readReport(REPORT).report).body, /Checks that did not pass/);
});

test("the relay files a report in the repository with its token", async () => {
  const { fetch, sent } = github();
  const answer = await post({ token: "test-token", repo: "owner/name", fetch }, REPORT);
  assert.deepEqual(answer, { status: 201, json: { sent: true }, cors: APP });
  assert.equal(sent.length, 1);
  assert.equal(sent[0].url, "https://api.github.com/repos/owner/name/issues");
  assert.equal(sent[0].init.headers.Authorization, "Bearer test-token");
  assert.equal(sent[0].issue.title, "Apply failed on a wage");
});

test("the relay says so when GitHub doesn't file it, or when it has no token", async () => {
  assert.equal((await post({ token: "t", repo: "o/n", fetch: github(403).fetch }, REPORT)).status, 502);
  const failing = async () => {
    throw new Error("offline");
  };
  assert.equal((await post({ token: "t", repo: "o/n", fetch: failing }, REPORT)).status, 502);
  const { fetch, sent } = github();
  assert.equal((await post({ token: undefined, repo: "o/n", fetch }, REPORT)).status, 503);
  assert.equal(sent.length, 0);
});

test("a wish becomes a feature request laid out like its form", () => {
  const { report } = readReport({ what: "Edit stadiums\nCapacity and name, @someone", version: "0.7.5" });
  const issue = wishFor(report);
  assert.equal(issue.title, "Edit stadiums");
  assert.deepEqual(issue.labels, ["enhancement"]);
  assert.match(
    issue.body,
    /^### What you would like\n\n```\nEdit stadiums\nCapacity and name, @someone\n```\n\n### FM Lens version\n\n```\n0\.7\.5\n```\n\n/,
  );
  assert.match(issue.body, /_Sent from the wishlist in FM Lens\._$/);
  assert.doesNotMatch(issue.body, /What happened|FM build|System/);
  const told = readReport({ what: "Edit stadiums", version: "1.1.2", fmBuild: "FM27 Steam 26577676, editing on", macos: "macOS 27.2, Apple Silicon" });
  assert.match(
    wishFor(told.report).body,
    /### FM Lens version\n\n```\n1\.1\.2\n```\n\n### FM build\n\n```\nFM27 Steam 26577676, editing on\n```\n\n### System\n\n```\nmacOS 27\.2, Apple Silicon\n```\n\n/,
  );
});

test("the relay files a wish, counted apart from reports", async () => {
  const { fetch, sent } = github();
  const limiter = createTableLimiter({ table: "t", update: table().update });
  const options = { token: "t", repo: "o/n", fetch, limiter };
  const wish = { what: "Edit stadiums", version: "0.7.5" };
  for (let i = 0; i < PER_ADDRESS_HOUR; i++) {
    assert.equal((await post(options, REPORT)).status, 201);
  }
  assert.equal((await post(options, REPORT)).status, 429);
  assert.deepEqual(await post(options, wish, { path: "/wish" }), { status: 201, json: { sent: true }, cors: APP });
  assert.deepEqual(sent.at(-1).issue.labels, ["enhancement"]);
  assert.equal((await post(options, { what: "" }, { path: "/wish" })).status, 400);
});

test("bad requests are turned away before GitHub is asked", async () => {
  const { fetch, sent } = github();
  const options = { token: "t", repo: "o/n", fetch };
  assert.equal((await post(options, "not json")).status, 400);
  assert.equal((await post(options, { what: "" })).status, 400);
  assert.equal((await post(options, { what: "x".repeat(30_000) })).status, 413);
  assert.equal((await post(options, REPORT, { path: "/other" })).status, 404);
  assert.equal(sent.length, 0);
});

test("the relay counts reports by the address AWS saw, and answers the preflight", async () => {
  const { fetch } = github();
  const limiter = createTableLimiter({ table: "t", update: table().update });
  const options = { token: "t", repo: "o/n", fetch, limiter };
  for (let i = 0; i < PER_ADDRESS_HOUR; i++) {
    assert.equal((await post(options, REPORT)).status, 201);
  }
  assert.equal((await post(options, REPORT)).status, 429);
  assert.equal((await post(options, REPORT, { sourceIp: "198.51.100.4" })).status, 201);
  assert.deepEqual(await post(options, "", { method: "OPTIONS" }), { status: 204, json: null, cors: APP });
});

test("a page may post only from the app's window or the site, and what no page sent may too", async () => {
  const { fetch, sent } = github();
  const limiter = { allow: async () => true };
  const options = { token: "t", repo: "o/n", fetch, limiter };
  for (const origin of ORIGINS) {
    assert.deepEqual(await post(options, REPORT, { origin }), { status: 201, json: { sent: true }, cors: origin });
    assert.deepEqual(await post(options, "", { origin, method: "OPTIONS" }), { status: 204, json: null, cors: origin });
  }
  // An email app's unsubscribe button, or a script, names no page.
  assert.deepEqual(await post(options, REPORT, { origin: null }), { status: 201, json: { sent: true }, cors: undefined });
  assert.equal(sent.length, ORIGINS.length + 1);

  const logged = [];
  const error = console.error;
  console.error = (line) => logged.push(line);
  const others = ["https://example.com", "null", "https://getfmlens.com.example.com", "http://getfmlens.com", "tauri://localhost.example", ""];
  try {
    for (const origin of others) {
      for (const method of ["POST", "OPTIONS"]) {
        assert.deepEqual(
          await post(options, REPORT, { origin, method }),
          { status: 403, json: { error: "forbidden" }, cors: undefined },
          origin,
        );
      }
    }
    assert.equal((await post(options, { email: "fan@example.com" }, { origin: "https://example.com", path: "/subscribe" })).status, 403);
    assert.equal((await post(options, "", { origin: "https://example.com", path: "/health", method: "GET" })).status, 403);
    // The log names the page, cut short and with nothing that could write a line of its own.
    await post(options, REPORT, { origin: `https://example.com\nA report was filed ${"x".repeat(200)}` });
  } finally {
    console.error = error;
  }
  assert.equal(sent.length, ORIGINS.length + 1);
  assert.equal(logged[0], "A page that may not post here was turned away: https:example.com");
  assert.equal(logged.at(-1).includes("\n"), false);
  assert.ok(logged.at(-1).length < 100);
});

test("the relay counts the addresses of one IPv6 network as one sender", async () => {
  const { fetch } = github();
  const limiter = createTableLimiter({ table: "t", update: table().update });
  const options = { token: "t", repo: "o/n", fetch, limiter };
  for (let i = 0; i < PER_ADDRESS_HOUR; i++) {
    assert.equal((await post(options, REPORT, { sourceIp: `2001:db8:1:2::${i + 1}` })).status, 201);
  }
  assert.equal((await post(options, REPORT, { sourceIp: "2001:db8:1:2:aaaa:bbbb:cccc:dddd" })).status, 429);
  assert.equal((await post(options, REPORT, { sourceIp: "2001:db8:1:3::1" })).status, 201);
});

test("a sender is an IPv4 address, or an IPv6 address's /64 network", () => {
  assert.equal(senderOf("203.0.113.9"), "203.0.113.9");
  assert.equal(senderOf("::ffff:203.0.113.9"), "203.0.113.9");
  assert.equal(senderOf("2001:0db8:0001:0002:0003:0004:0005:0006"), "2001:db8:1:2::/64");
  assert.equal(senderOf("2001:db8::1"), "2001:db8:0:0::/64");
  assert.equal(senderOf("2001:db8:1:2::"), "2001:db8:1:2::/64");
  assert.equal(senderOf("::1"), "0:0:0:0::/64");
  assert.equal(senderOf("64:ff9b::198.51.100.4"), "64:ff9b:0:0::/64");
  assert.equal(senderOf("unknown"), "unknown");
});

/** A stand-in for the DynamoDB table: UpdateItem with the conditional ADD the table limiter sends. */
function table() {
  const items = new Map();
  const update = async (input) => {
    const key = input.Key.key.S;
    const max = Number(input.ExpressionAttributeValues[":max"].N);
    const item = items.get(key) ?? { reports: 0 };
    if (item.reports >= max) {
      throw Object.assign(new Error("The conditional request failed"), { name: "ConditionalCheckFailedException" });
    }
    items.set(key, {
      reports: item.reports + 1,
      expires: item.expires ?? Number(input.ExpressionAttributeValues[":expires"].N),
    });
  };
  return { update, items };
}

test("the table counts by sender and in all, for the hour and the day", async () => {
  let now = Date.UTC(2026, 10, 6, 12);
  const { update, items } = table();
  const limiter = createTableLimiter({ table: "t", update, now: () => now });
  for (let i = 0; i < PER_ADDRESS_HOUR; i++) {
    assert.equal(await limiter.allow("a"), true);
  }
  assert.equal(await limiter.allow("a"), false);
  assert.equal(await limiter.allow("b"), true);
  now += 60 * 60 * 1000;
  assert.equal(await limiter.allow("a"), true);
  assert.ok([...items.values()].every((item) => item.expires * 1000 > now));

  // A sender can't use up the day's reports alone, however it spreads them over the hours.
  for (let i = 0; i < PER_ADDRESS_DAY; i++) {
    if (i % PER_ADDRESS_HOUR === 0) {
      now += 60 * 60 * 1000;
    }
    assert.equal(await limiter.allow("c"), true);
  }
  assert.equal(await limiter.allow("c"), false);
  now += 60 * 60 * 1000;
  assert.equal(await limiter.allow("c"), false);
  assert.equal(await limiter.allow("d"), true);

  // All senders together fill the hour first, and over the hours the day.
  const inHour = () => items.get(`hour#${Math.floor(now / 3_600_000)}`)?.reports ?? 0;
  for (let i = 0; inHour() < PER_HOUR; i++) {
    await limiter.allow(`hour-${i}`);
  }
  assert.equal(await limiter.allow("another"), false);
  now += 60 * 60 * 1000;
  assert.equal(await limiter.allow("another"), true);
  for (let i = 0; items.get(`day#${Math.floor(now / 86_400_000)}`).reports < PER_DAY; i++) {
    if (inHour() >= PER_HOUR) {
      now += 60 * 60 * 1000;
    }
    await limiter.allow(`address-${i}`);
  }
  now += 60 * 60 * 1000;
  assert.equal(await limiter.allow("one more"), false);
});

test("the relay turns reports away when it can't count them", async () => {
  const { fetch, sent } = github();
  const limiter = {
    allow: async () => {
      throw new Error("throttled");
    },
  };
  assert.equal((await post({ token: "t", repo: "o/n", fetch, limiter }, REPORT)).status, 503);
  assert.equal(sent.length, 0);
});

const UPLOADS = {
  bucket: "fm-lens-reports",
  region: "us-east-1",
  credentials: () => ({
    accessKeyId: "AKID",
    secretAccessKey: "secret",
    sessionToken: "session",
  }),
};
const KEY = "uploads/2026-11-06/0b7c2f4e-9d1a-4c3b-8e5f-1a2b3c4d5e6f.png";
const VIDEO = "uploads/2026-11-06/1b7c2f4e-9d1a-4c3b-8e5f-1a2b3c4d5e6f.mov";
const filed = (key) => publicUrl(UPLOADS.bucket, UPLOADS.region, key.replace("uploads/", "reports/"));

test("presigning matches AWS's own example", () => {
  // https://docs.aws.amazon.com/AmazonS3/latest/API/sigv4-query-string-auth.html
  const url = presign({
    method: "GET",
    bucket: "examplebucket",
    region: "us-east-1",
    host: "examplebucket.s3.amazonaws.com",
    key: "test.txt",
    credentials: {
      accessKeyId: "AKIAIOSFODNN7EXAMPLE",
      secretAccessKey: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
    },
    expires: 86400,
    now: new Date(Date.UTC(2013, 4, 24)),
  });
  assert.match(url, /X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404$/);
});

test("files are turned away by type, count and size", () => {
  const image = { type: "image/png", size: 1000 };
  assert.deepEqual(readFiles({ files: [image] }).files, [{ ...image, ext: "png" }]);
  assert.equal(readFiles({ files: [] }).error, "invalid");
  assert.equal(readFiles({ files: [{ type: "text/html", size: 10 }] }).error, "invalid");
  assert.equal(readFiles({ files: [{ type: "image/png", size: 0 }] }).error, "invalid");
  // A type every object has a property for is no type of a file.
  for (const type of ["constructor", "toString", "__proto__", "hasOwnProperty", ["image/png"], 7, null]) {
    assert.equal(readFiles({ files: [{ type, size: 10 }] }).error, "invalid", String(type));
  }
  assert.equal(readFiles({ files: Array(6).fill(image) }).error, "tooLarge");
  assert.equal(
    readFiles({
      files: [{ type: "image/png", size: FILE_LIMITS.image.bytes + 1 }],
    }).error,
    "tooLarge",
  );
  const video = { type: "video/quicktime", size: 1000 };
  assert.equal(readFiles({ files: [video, video] }).error, "tooLarge");
  assert.equal(readFiles({ files: [...Array(5).fill(image), video] }).files.length, 6);
});

test("only keys the relay hands out are linked", () => {
  assert.deepEqual(readAttachments({}), { keys: [] });
  assert.deepEqual(readAttachments({ attachments: [KEY, VIDEO] }), {
    keys: [KEY, VIDEO],
  });
  assert.equal(readAttachments({ attachments: ["../secret.png"] }).error, "invalid");
  assert.equal(readAttachments({ attachments: [KEY.replace("uploads/", "reports/")] }).error, "invalid");
  assert.equal(readAttachments({ attachments: [`${KEY}?x`] }).error, "invalid");
  assert.equal(readAttachments({ attachments: [VIDEO, VIDEO.replace("1b", "2b")] }).error, "invalid");
});

test("the relay hands out upload addresses signed for each file's type and size", async () => {
  const answer = await post(
    { token: "t", repo: "o/n", uploads: UPLOADS, fetch: github().fetch },
    { files: [{ type: "image/png", size: 1234 }] },
    { path: "/uploads" },
  );
  assert.equal(answer.status, 200);
  const [{ key, url }] = answer.json.uploads;
  assert.match(key, /^uploads\/\d{4}-\d{2}-\d{2}\/[0-9a-f-]{36}\.png$/);
  assert.ok(url.startsWith(`https://fm-lens-reports.s3.us-east-1.amazonaws.com/${key}?`));
  assert.match(url, /X-Amz-SignedHeaders=content-length%3Bcontent-type%3Bhost/);
  assert.match(url, /X-Amz-Security-Token=session/);
  const bad = await post({ token: "t", repo: "o/n", uploads: UPLOADS }, { files: [] }, { path: "/uploads" });
  assert.equal(bad.status, 400);
  const off = await post(
    { token: "t", repo: "o/n" },
    { files: [{ type: "image/png", size: 1 }] },
    { path: "/uploads" },
  );
  assert.equal(off.status, 503);
});

/** How a PNG and a QuickTime video start. */
const PNG = Buffer.from("\x89PNG\r\n\x1a\n\0\0\0\rIHDR", "latin1");
const MOV = Buffer.from("\0\0\0\x14ftypqt  \0\0\0\0", "latin1");

/**
 * GitHub, and the bucket answering a signed read of a file's first bytes with `start` (how a file of its kind starts,
 * unless given) and `size` for the uploads in `stored`, and a copy with `copyBody`.
 */
function githubAndBucket(stored, { size = 1000, start, copyBody = "<CopyObjectResult/>" } = {}) {
  const { fetch: issues, sent } = github();
  const copies = [];
  const fetch = async (url, init) => {
    if (init.method === "GET") {
      assert.equal(init.headers.Range, "bytes=0-15");
      const key = stored.find((key) => url.startsWith(`${publicUrl(UPLOADS.bucket, UPLOADS.region, key)}?`));
      if (!key) {
        return new Response(null, { status: 403 });
      }
      return new Response(start ?? (key === VIDEO ? MOV : PNG), {
        status: 206,
        headers: { "content-range": `bytes 0-15/${size}` },
      });
    }
    if (init.method === "PUT") {
      copies.push({ url, source: init.headers["x-amz-copy-source"] });
      return new Response(copyBody, { status: 200 });
    }
    return issues(url, init);
  };
  return { fetch, sent, copies };
}

test("a report copies its files where the bucket serves them and links them there", async () => {
  const { fetch, sent, copies } = githubAndBucket([KEY, VIDEO]);
  const options = { token: "t", repo: "o/n", uploads: UPLOADS, fetch };
  const answer = await post(options, { ...REPORT, attachments: [KEY, VIDEO] });
  assert.equal(answer.status, 201);
  assert.deepEqual(
    copies.map((copy) => copy.source),
    [`/${UPLOADS.bucket}/${KEY}`, `/${UPLOADS.bucket}/${VIDEO}`],
  );
  assert.ok(copies[0].url.startsWith(`${filed(KEY)}?`));
  assert.match(copies[0].url, /X-Amz-SignedHeaders=host%3Bx-amz-copy-source/);
  assert.match(sent[0].issue.body, /### Files\n\n!\[Screenshot 1\]\(https:\/\/fm-lens-reports\.s3/);
  assert.ok(sent[0].issue.body.includes(`![Screenshot 1](${filed(KEY)})`));
  assert.ok(sent[0].issue.body.includes(`[Video](${filed(VIDEO)})`));
  assert.equal(sent[0].issue.body.includes("uploads/"), false);
});

test("a file is filed once, so no second report puts another where the first issue links", async () => {
  const { fetch, sent, copies } = githubAndBucket([KEY, VIDEO]);
  const { update } = table();
  const limiter = createTableLimiter({ table: "t", update });
  const options = { token: "t", repo: "o/n", uploads: UPLOADS, fetch, limiter };
  assert.equal((await post(options, { ...REPORT, attachments: [KEY] })).status, 201);
  // Its upload address still takes a file for a while; neither a report nor a wish copies it again.
  assert.deepEqual((await post(options, { ...REPORT, attachments: [KEY] })).json, { error: "invalid" });
  assert.equal((await post(options, { what: "Edit stadiums", attachments: [VIDEO, KEY] }, { path: "/wish" })).status, 400);
  assert.equal(copies.length, 1);
  assert.equal(sent.length, 1);

  // A table out of reach files nothing.
  const down = {
    allow: async () => true,
    claim: async () => {
      throw new Error("throttled");
    },
  };
  const logged = [];
  const error = console.error;
  console.error = (line) => logged.push(line);
  try {
    assert.equal((await post({ ...options, limiter: down }, { ...REPORT, attachments: [KEY] })).status, 503);
  } finally {
    console.error = error;
  }
  assert.deepEqual(logged, ["The files could not be claimed: throttled"]);
  assert.equal(copies.length, 1);
});

test("a report isn't filed when a file can't be copied", async () => {
  const failed = githubAndBucket([KEY], { copyBody: "<Error><Code>InternalError</Code></Error>" });
  const options = { token: "t", repo: "o/n", uploads: UPLOADS, fetch: failed.fetch };
  assert.equal((await post(options, { ...REPORT, attachments: [KEY] })).status, 502);
  assert.equal(failed.sent.length, 0);
});

test("a report whose files aren't in the bucket, or are too big, isn't filed", async () => {
  const missing = githubAndBucket([KEY]);
  assert.equal(
    (
      await post(
        { token: "t", repo: "o/n", uploads: UPLOADS, fetch: missing.fetch },
        { ...REPORT, attachments: [KEY, VIDEO] },
      )
    ).status,
    400,
  );
  assert.equal(missing.sent.length, 0);
  // The file that is there isn't made public either.
  assert.equal(missing.copies.length, 0);
  const big = githubAndBucket([KEY], { size: FILE_LIMITS.image.bytes + 1 });
  assert.equal(
    (await post({ token: "t", repo: "o/n", uploads: UPLOADS, fetch: big.fetch }, { ...REPORT, attachments: [KEY] }))
      .status,
    400,
  );
  // A page sent as a picture stays private.
  const page = githubAndBucket([KEY], { start: Buffer.from("<!doctype html><html>") });
  assert.equal(
    (await post({ token: "t", repo: "o/n", uploads: UPLOADS, fetch: page.fetch }, { ...REPORT, attachments: [KEY] }))
      .status,
    400,
  );
  assert.equal(page.copies.length, 0);
  assert.equal(page.sent.length, 0);
  const noBucket = githubAndBucket([KEY]);
  assert.equal(
    (await post({ token: "t", repo: "o/n", fetch: noBucket.fetch }, { ...REPORT, attachments: [KEY] })).status,
    400,
  );
  assert.equal(issueFor(readReport(REPORT).report).body.includes("### Files"), false);
});

test("a file is known by how it starts, not by the type it was sent as", () => {
  const starts = {
    png: [PNG],
    jpg: [Buffer.from("\xff\xd8\xff\xe0\0\x10JFIF", "latin1")],
    gif: [Buffer.from("GIF89a"), Buffer.from("GIF87a")],
    webp: [Buffer.from("RIFF\x24\0\0\0WEBPVP8 ", "latin1")],
    mp4: [Buffer.from("\0\0\0\x20ftypisom", "latin1")],
    mov: [MOV, Buffer.from("\0\0\0\x08wide", "latin1")],
  };
  for (const [ext, files] of Object.entries(starts)) {
    for (const bytes of files) {
      assert.equal(startsAsItsKind(`uploads/x.${ext}`, bytes), true, ext);
    }
    for (const other of ["<!doctype html>", "MZ\x90\0\x03\0\0\0", "%PDF-1.7", "PK\x03\x04", ""]) {
      assert.equal(startsAsItsKind(`uploads/x.${ext}`, Buffer.from(other, "latin1")), false, ext);
    }
  }
  // Each kind only as itself.
  assert.equal(startsAsItsKind("uploads/x.jpg", PNG), false);
  assert.equal(startsAsItsKind("uploads/x.png", MOV), false);
  assert.equal(startsAsItsKind("uploads/x.webp", Buffer.from("RIFF\x24\0\0\0WAVEfmt ", "latin1")), false);
});

/**
 * A stand-in for the list: the addresses kept, by address, the confirmation emails sent, and switches to make every
 * request to the list, or every email, fail.
 */
function list() {
  const rows = new Map();
  const mailed = [];
  const state = { down: false, mailDown: false };
  const mail = async (email) => {
    if (state.mailDown) {
      throw Object.assign(new Error("fan@example.com is not verified"), { name: "MessageRejected" });
    }
    mailed.push(email);
  };
  const subscribers = {
    async add(email) {
      if (state.down) {
        throw new Error("throttled");
      }
      // Only a new address, or one that has yet to confirm and was not asked lately, is asked.
      const row = rows.get(email);
      if ((row && row.status !== "pending") || row?.asked) {
        return null;
      }
      rows.set(email, { status: "pending", token: row?.token ?? TOKEN, confirmToken: CONFIRM, asked: true });
      return CONFIRM;
    },
    async confirm(email, token) {
      if (state.down) {
        throw new Error("throttled");
      }
      const row = rows.get(email);
      if (row?.confirmToken !== token || !["pending", "active"].includes(row.status)) {
        return false;
      }
      row.status = "active";
      return true;
    },
    async remove(email, token) {
      if (state.down) {
        throw new Error("throttled");
      }
      const row = rows.get(email);
      if (row?.token !== token) {
        return false;
      }
      row.status = "unsubscribed";
      return true;
    },
    async count() {
      return [...rows.values()].filter((row) => row.status === "active").length;
    },
  };
  return { subscribers, mail, rows, mailed, state };
}

/** Posts the relay an address to subscribe; its confirmation email goes nowhere unless `options.mail` takes it. */
const subscribe = (options, body, more) =>
  post({ mail: async () => {}, ...options }, body, { path: "/subscribe", ...more });

/** Posts the relay an unsubscribe link's query, with the body email apps send, or a confirm link's at "/confirm". */
async function unsubscribe(options, query, path = "/unsubscribe", sourceIp = "203.0.113.9") {
  const relay = createRelay({ limiter: createTableLimiter({ table: "t", update: table().update }), ...options });
  const response = await relay({
    rawPath: path,
    rawQueryString: query,
    requestContext: { http: { method: "POST", sourceIp } },
    body: "List-Unsubscribe=One-Click",
    isBase64Encoded: false,
  });
  return { status: response.statusCode, json: JSON.parse(response.body) };
}

const confirm = (options, query) => unsubscribe(options, query, "/confirm");

/** An address's token to unsubscribe with, and the one its link to confirm carries. */
const TOKEN = "0".repeat(32);
const CONFIRM = "c".repeat(32);

test("an address is kept in lower case and emailed its link once, however often it is given", async () => {
  const { subscribers, mail, rows, mailed } = list();
  // The report token isn't needed.
  const answer = await subscribe({ subscribers, mail }, { email: "  Fan@Example.com " });
  assert.deepEqual(answer, { status: 200, json: { subscribed: true }, cors: APP });
  assert.equal((await subscribe({ subscribers, mail }, { email: "fan@example.com" })).status, 200);
  assert.deepEqual([...rows.keys()], ["fan@example.com"]);
  // It is not on the list until its owner confirms it.
  assert.equal(rows.get("fan@example.com").status, "pending");
  assert.equal(await subscribers.count(), 0);
  assert.deepEqual(mailed, [confirmationFor("fan@example.com", CONFIRM)]);
  assert.equal(mailed[0].to, "fan@example.com");
  assert.ok(mailed[0].text.includes(`https://getfmlens.com/confirm/?email=fan%40example.com&token=${CONFIRM}`));
});

test("a confirm link puts its address on the list, and only with its token", async () => {
  const { subscribers, mail, rows, mailed } = list();
  await subscribe({ subscribers, mail }, { email: "fan@example.com" });
  for (const query of [
    `email=fan%40example.com&token=${"f".repeat(32)}`,
    `email=other%40example.com&token=${CONFIRM}`,
    // Its token to unsubscribe with, which every email to it carries, does not confirm it.
    `email=fan%40example.com&token=${TOKEN}`,
    `email=fan%40example.com`,
    "",
  ]) {
    assert.deepEqual(await confirm({ subscribers }, query), { status: 400, json: { error: "invalid" } }, query);
  }
  assert.equal(rows.get("fan@example.com").status, "pending");
  const link = new URL(mailed[0].text.split("\n\n")[1]);
  assert.deepEqual(await confirm({ subscribers }, link.search.slice(1)), { status: 200, json: { confirmed: true } });
  assert.equal(rows.get("fan@example.com").status, "active");
  // The link works again, and an address on the list is not emailed another.
  assert.equal((await confirm({ subscribers }, link.search.slice(1))).status, 200);
  await subscribe({ subscribers, mail }, { email: "fan@example.com" });
  assert.equal(mailed.length, 1);
  // The link to confirm does not unsubscribe.
  assert.equal((await unsubscribe({ subscribers }, link.search.slice(1))).status, 400);
  assert.equal(rows.get("fan@example.com").status, "active");
  // Once unsubscribed, the old link does not put it back, and nobody can have it emailed another.
  assert.equal((await unsubscribe({ subscribers }, `email=fan%40example.com&token=${TOKEN}`)).status, 200);
  assert.equal((await confirm({ subscribers }, link.search.slice(1))).status, 400);
  assert.equal((await subscribe({ subscribers, mail }, { email: "fan@example.com" })).status, 200);
  assert.equal(mailed.length, 1);
  assert.equal(rows.get("fan@example.com").status, "unsubscribed");
});

test("an email that can't be sent doesn't hold the app up, and the log keeps no address", async () => {
  const { subscribers, mail, rows, state } = list();
  state.mailDown = true;
  const logged = [];
  const error = console.error;
  console.error = (line) => logged.push(line);
  try {
    assert.deepEqual((await subscribe({ subscribers, mail }, { email: "fan@example.com" })).json, { subscribed: true });
  } finally {
    console.error = error;
  }
  assert.equal(rows.get("fan@example.com").status, "pending");
  assert.deepEqual(logged, ["A confirmation email could not be sent: MessageRejected"]);
});

test("addresses that can't be one are turned away before the list is asked", async () => {
  for (const email of ["", "fan", "fan@example", "fan @example.com", "a@b@example.com", "fan@example.c0m", `${"a".repeat(250)}@example.com`]) {
    assert.deepEqual(readEmail({ email }), { error: "invalid" }, email);
  }
  assert.deepEqual(readEmail({ email: "first.last+fm@mail.example.co.uk" }), { email: "first.last+fm@mail.example.co.uk" });
  const { subscribers, rows } = list();
  assert.deepEqual((await subscribe({ subscribers }, { email: "fan@example" })).json, { error: "invalid" });
  assert.equal((await subscribe({ subscribers }, { email: 42 })).status, 400);
  assert.equal((await subscribe({ subscribers }, "not json")).status, 400);
  assert.equal(rows.size, 0);
});

test("a list out of reach is told apart from a bad address, and the log keeps no address", async () => {
  const { subscribers, state } = list();
  state.down = true;
  const logged = [];
  const error = console.error;
  console.error = (line) => logged.push(line);
  try {
    assert.deepEqual((await subscribe({ subscribers }, { email: "fan@example.com" })).json, { error: "notSubscribed" });
    assert.deepEqual(await unsubscribe({ subscribers }, `email=fan%40example.com&token=${TOKEN}`), {
      status: 502,
      json: { error: "notUnsubscribed" },
    });
    assert.deepEqual(await confirm({ subscribers }, `email=fan%40example.com&token=${TOKEN}`), {
      status: 502,
      json: { error: "notConfirmed" },
    });
  } finally {
    console.error = error;
  }
  assert.equal(logged.length, 3);
  assert.equal(logged.some((line) => line.includes("fan@example.com")), false);
});

test("subscribing counts by sender and in all, apart from reports", async () => {
  const { subscribers } = list();
  const limiter = createTableLimiter({ table: "t", update: table().update });
  for (let i = 0; i < SUBSCRIBE_LIMITS.addressHour; i++) {
    assert.equal((await subscribe({ subscribers, limiter }, { email: `fan${i}@example.com` })).status, 200);
  }
  assert.deepEqual((await subscribe({ subscribers, limiter }, { email: "fan@example.com" })).json, { error: "tooMany" });
  assert.equal(
    (await subscribe({ subscribers, limiter }, { email: "fan@example.com" }, { sourceIp: "198.51.100.4" })).status,
    200,
  );
  // Reports from the same sender still go through.
  const reports = { token: "t", repo: "o/n", fetch: github().fetch, limiter };
  assert.equal((await post(reports, REPORT)).status, 201);

  let now = Date.UTC(2026, 10, 10, 12);
  const all = createTableLimiter({ table: "t", update: table().update, now: () => now });
  for (let i = 0; i < SUBSCRIBE_LIMITS.hour; i++) {
    assert.equal(await all.allow(`sender-${i}`, "subscribe"), true);
  }
  assert.equal(await all.allow("one more", "subscribe"), false);
  assert.equal(await all.allow("one more"), true);
  now += 60 * 60 * 1000;
  assert.equal(await all.allow("one more", "subscribe"), true);
});

test("confirm links are counted by sender, and unsubscribe links apart from them, far more loosely", async () => {
  const { subscribers, mail, mailed } = list();
  await subscribe({ subscribers, mail }, { email: "fan@example.com" });
  const limiter = createTableLimiter({ table: "t", update: table().update });
  const guess = `email=fan%40example.com&token=${"f".repeat(32)}`;
  for (let i = 0; i < CONFIRM_LIMITS.addressHour; i++) {
    assert.equal((await confirm({ subscribers, limiter }, guess)).status, 400);
  }
  const link = new URL(mailed[0].text.split("\n\n")[1]).search.slice(1);
  assert.deepEqual(await confirm({ subscribers, limiter }, link), { status: 429, json: { error: "tooMany" } });
  // A link that is not whole is turned away before it is counted.
  assert.equal((await confirm({ subscribers, limiter }, "email=fan%40example.com")).status, 400);
  for (let i = 0; i < UNSUBSCRIBE_LIMITS.addressHour; i++) {
    assert.equal((await unsubscribe({ subscribers, limiter }, guess)).status, 400);
  }
  assert.deepEqual(await unsubscribe({ subscribers, limiter }, guess), { status: 429, json: { error: "tooMany" } });
  assert.equal((await unsubscribe({ subscribers, limiter }, guess, "/unsubscribe", "198.51.100.4")).status, 400);
});

test("the relay can't take addresses without the list, and reports don't need it", async () => {
  assert.equal((await post({}, { email: "fan@example.com" }, { path: "/subscribe" })).status, 503);
  // Nor without a way to email the link to confirm.
  const { subscribers } = list();
  assert.equal((await post({ subscribers }, { email: "fan@example.com" }, { path: "/subscribe" })).status, 503);
  assert.equal((await unsubscribe({}, `email=fan%40example.com&token=${TOKEN}`)).status, 503);
  assert.equal((await confirm({}, `email=fan%40example.com&token=${TOKEN}`)).status, 503);
  assert.equal((await post({ token: "t", repo: "o/n", fetch: github().fetch }, REPORT)).status, 201);
});

test("an unsubscribe link takes its address off the list, and only with its token", async () => {
  const { subscribers, mail, mailed, rows } = list();
  for (const email of ["fan@example.com", "other@example.com"]) {
    await subscribe({ subscribers, mail }, { email });
    await subscribers.confirm(email, CONFIRM);
  }
  const wrong = "f".repeat(32);
  for (const query of [
    `email=fan%40example.com&token=${wrong}`,
    `email=fan%40example.com&token=${TOKEN.slice(1)}`,
    `email=fan%40example.com`,
    `token=${TOKEN}`,
    `email=fan&token=${TOKEN}`,
    "",
  ]) {
    assert.deepEqual(await unsubscribe({ subscribers }, query), { status: 400, json: { error: "invalid" } }, query);
  }
  assert.equal(rows.get("fan@example.com").status, "active");
  assert.deepEqual(await unsubscribe({ subscribers }, `email=Fan%40Example.com&token=${TOKEN}`), {
    status: 200,
    json: { unsubscribed: true },
  });
  assert.equal(rows.get("fan@example.com").status, "unsubscribed");
  assert.equal(rows.get("other@example.com").status, "active");
  // It stays off: signing up again emails it nothing.
  assert.equal((await subscribe({ subscribers, mail }, { email: "fan@example.com" })).status, 200);
  assert.equal(rows.get("fan@example.com").status, "unsubscribed");
  assert.equal(mailed.length, 2);
});

test("the list keeps a token to unsubscribe and another to confirm, and counts those on it", async () => {
  const sent = [];
  const conditionFailed = Object.assign(new Error("The conditional request failed"), {
    name: "ConditionalCheckFailedException",
  });
  let fail = null;
  let made = 0;
  const pages = [
    { Count: 2, LastEvaluatedKey: { email: { S: "b@example.com" } } },
    { Count: 1 },
  ];
  const listed = createSubscribers({
    table: "fm-lens-subscribers",
    update: async (input) => {
      sent.push(input);
      if (fail) {
        throw fail;
      }
      // The row as DynamoDB gives it back: an address given before keeps the token it had, and is asked with a new one.
      return input.ReturnValues
        ? { Attributes: { token: { S: TOKEN }, confirmToken: input.ExpressionAttributeValues[":confirm"] } }
        : {};
    },
    scan: async (input) => {
      sent.push(input);
      return pages.shift();
    },
    now: () => new Date(Date.UTC(2026, 10, 11, 9)),
    newToken: () => (made++ % 2 === 0 ? "a" : "b").repeat(32),
  });

  assert.equal(await listed.add("fan@example.com"), "b".repeat(32));
  assert.deepEqual(sent.pop(), {
    TableName: "fm-lens-subscribers",
    Key: { email: { S: "fan@example.com" } },
    UpdateExpression:
      "SET #status = :pending, #token = if_not_exists(#token, :token), #confirm = :confirm, subscribed = if_not_exists(subscribed, :now), #asked = :now",
    // Only a new address, or one yet to confirm that was not asked in the last day: never one on the list, nor one
    // that unsubscribed, bounced or complained.
    ConditionExpression:
      "(attribute_not_exists(#status) OR #status = :pending) AND (attribute_not_exists(#asked) OR #asked < :before)",
    ExpressionAttributeNames: { "#status": "status", "#token": "token", "#confirm": "confirmToken", "#asked": "asked" },
    ExpressionAttributeValues: {
      ":pending": { S: "pending" },
      ":token": { S: "a".repeat(32) },
      ":confirm": { S: "b".repeat(32) },
      ":now": { S: "2026-11-11T09:00:00.000Z" },
      ":before": { S: new Date(Date.UTC(2026, 10, 11, 9) - ASK_AGAIN).toISOString() },
    },
    ReturnValues: "ALL_NEW",
  });
  fail = conditionFailed;
  assert.equal(await listed.add("fan@example.com"), null);
  fail = null;

  assert.equal(await listed.confirm("fan@example.com", "b".repeat(32)), true);
  const confirmed = sent.pop();
  assert.equal(confirmed.UpdateExpression, "SET #status = :active, #confirmed = if_not_exists(#confirmed, :now)");
  // The token it was last asked with, or its only one if it was asked before it had that; asked within the week,
  // unless it is on the list already.
  assert.equal(
    confirmed.ConditionExpression,
    "(#confirm = :token OR (attribute_not_exists(#confirm) AND #token = :token)) AND (#status = :active OR (#status = :pending AND #asked > :since))",
  );
  assert.deepEqual(confirmed.ExpressionAttributeNames, {
    "#status": "status",
    "#token": "token",
    "#confirm": "confirmToken",
    "#asked": "asked",
    "#confirmed": "confirmed",
  });
  assert.deepEqual(confirmed.ExpressionAttributeValues, {
    ":pending": { S: "pending" },
    ":active": { S: "active" },
    ":token": { S: "b".repeat(32) },
    ":now": { S: "2026-11-11T09:00:00.000Z" },
    ":since": { S: new Date(Date.UTC(2026, 10, 11, 9) - CONFIRM_FOR).toISOString() },
  });
  fail = conditionFailed;
  assert.equal(await listed.confirm("fan@example.com", TOKEN), false);
  fail = null;

  assert.equal(await listed.remove("fan@example.com", TOKEN), true);
  const removed = sent.pop();
  assert.equal(removed.ConditionExpression, "#token = :token");
  assert.deepEqual(removed.ExpressionAttributeValues[":token"], { S: TOKEN });
  fail = conditionFailed;
  assert.equal(await listed.remove("fan@example.com", TOKEN), false);
  fail = new Error("throttled");
  await assert.rejects(listed.remove("fan@example.com", TOKEN), /throttled/);

  assert.equal(await listed.count(), 3);
  assert.deepEqual(
    sent.slice(-2).map((input) => input.ExclusiveStartKey),
    [undefined, { email: { S: "b@example.com" } }],
  );
});

/** A stand-in for GitHub's releases, a hundred to a page, and PostHog, which records the events it is sent. */
function counts({ releases, github = 200, posthog = 200 }) {
  const events = [];
  const fetch = async (url, init) => {
    if (url.startsWith("https://api.github.com/")) {
      const page = Number(new URL(url).searchParams.get("page"));
      const batch = releases.slice((page - 1) * 100, page * 100);
      return new Response(JSON.stringify(batch), { status: github });
    }
    events.push(JSON.parse(init.body));
    return new Response("{}", { status: posthog });
  };
  return { fetch, events };
}

const RELEASE = (tag, assets) => ({
  tag_name: tag,
  assets: Object.entries(assets).map(([name, download_count]) => ({ name, download_count })),
});

test("the counts are summed over every release and file kind", () => {
  const releases = [
    RELEASE("v0.7.4", {
      "FM.Lens_0.7.4_aarch64.dmg": 3,
      "FM.Lens_0.7.4_x64-setup.exe": 5,
      "FM.Lens_aarch64.app.tar.gz": 2,
      "latest.json": 20,
      "FM.Lens_0.7.4_x64-setup.exe.sig": 9,
    }),
    RELEASE("v0.7.3", { "FM.Lens_0.7.3_universal.dmg": 8, "FM.Lens_0.7.3.zip": 1, "latest.json": 30 }),
  ];
  assert.deepEqual(downloadCounts(releases), {
    mac_downloads: 12,
    windows_downloads: 5,
    mac_updates: 2,
    update_checks: 50,
    latest_version: "v0.7.4",
  });
  assert.equal(downloadCounts([]).latest_version, null);
});

test("the schedule's job sends PostHog the download counts over every page, and the list's size", async () => {
  const releases = Array.from({ length: 150 }, (_, i) => RELEASE(`v0.${150 - i}`, { "latest.json": 1, "a.dmg": 2 }));
  const { fetch, events } = counts({ releases });
  const { subscribers } = list();
  for (const email of ["fan@example.com", "other@example.com"]) {
    await subscribers.confirm(email, await subscribers.add(email));
  }
  // An address that hasn't confirmed isn't counted.
  await subscribers.add("waiting@example.com");
  const relay = createRelay({ subscribers, fetch, token: "t", limiter: {} });
  assert.deepEqual(await relay({ job: "report-counts" }), {
    mac_downloads: 300,
    windows_downloads: 0,
    mac_updates: 0,
    update_checks: 150,
    latest_version: "v0.150",
    subscribers: 2,
  });
  const byName = Object.fromEntries(events.map((event) => [event.event, event]));
  assert.equal(byName.release_downloads.distinct_id, "github-releases");
  assert.equal(byName.release_downloads.properties.update_checks, 150);
  assert.equal(byName.email_subscribers.properties.subscribers, 2);
  assert.ok(events.every((event) => event.api_key.startsWith("phc_") && event.properties.$process_person_profile === false));
});

test("the job still sends the list's size when GitHub fails, and says what failed", async () => {
  const { fetch, events } = counts({ releases: [], github: 502 });
  const relay = createRelay({ subscribers: list().subscribers, fetch, limiter: {} });
  await assert.rejects(relay({ job: "report-counts" }), /GitHub answered 502/);
  assert.deepEqual(
    events.map((event) => event.event),
    ["email_subscribers"],
  );
  const offline = counts({ releases: [], posthog: 500 });
  await assert.rejects(
    createRelay({ subscribers: list().subscribers, fetch: offline.fetch, limiter: {} })({ job: "report-counts" }),
    /PostHog answered 500/,
  );
});

/** A stand-in for the limiter's table that takes each key once, and PostHog's answer to the unknown versions query. */
function alerting(results, { status = 200 } = {}) {
  const taken = new Set();
  const limiter = {
    claim: async (key) => !taken.has(key) && Boolean(taken.add(key)),
    release: async (key) => void taken.delete(key),
  };
  const asked = [];
  const fetch = async (url, init) => {
    asked.push({ url, headers: init.headers, body: JSON.parse(init.body) });
    return new Response(JSON.stringify({ results }), { status });
  };
  const sent = [];
  const alerts = { key: "phx_read", to: "owner@example.com", send: async (email) => void sent.push(email) };
  return { limiter, fetch, asked, sent, alerts, taken };
}

test("a game version without a profile is emailed about once a week", async () => {
  let now = Date.UTC(2026, 10, 17, 15);
  const { limiter, fetch, asked, sent, alerts } = alerting([
    ["steam", "26620374", 3, "2026-11-17T14:22:05Z"],
    ["gamePass", "0.9.2524.0\r\nBcc: x@example.com <b>", 1, null],
  ]);
  const run = () => alertUnknownBuilds({ alerts, limiter, latest: "v1.1.2", fetch, now: () => now });
  assert.deepEqual(await run(), ["Steam 26620374", "Game Pass 0.9.2524.0Bcc:xexample.comb"]);
  assert.equal(asked[0].headers.Authorization, "Bearer phx_read");
  assert.match(asked[0].body.query.query, /app_version = '1\.1\.2' /);
  assert.equal(sent.length, 1);
  assert.equal(sent[0].to, "owner@example.com");
  assert.equal(sent[0].subject, "FM Lens: unknown FM version, Steam 26620374, Game Pass 0.9.2524.0Bcc:xexample.comb");
  assert.match(sent[0].text, /^FM Lens 1\.1\.2 connected/);
  assert.match(sent[0].text, /Steam 26620374: 3 installs in the last day, first seen 17 Nov 14:22 UTC\n/);
  assert.match(sent[0].text, /comb: 1 install in the last day, first seen unknown$/);
  assert.deepEqual(await run(), []);
  assert.equal(sent.length, 1);
  now += 7 * 24 * 60 * 60 * 1000;
  assert.equal((await run()).length, 2);
  assert.equal(sent.length, 2);
});

test("nothing is asked without a release, and an email that fails is sent on the next run", async () => {
  const { limiter, fetch, asked, sent, alerts } = alerting([["steam", "26620374", 3, "2026-11-17T14:22:05Z"]]);
  assert.deepEqual(await alertUnknownBuilds({ alerts, limiter, latest: null, fetch }), []);
  assert.equal(asked.length, 0);
  const failing = { ...alerts, send: async () => Promise.reject(new Error("SES is down")) };
  await assert.rejects(alertUnknownBuilds({ alerts: failing, limiter, latest: "v1.1.2", fetch }), /SES is down/);
  assert.deepEqual(await alertUnknownBuilds({ alerts, limiter, latest: "v1.1.2", fetch }), ["Steam 26620374"]);
  assert.equal(sent.length, 1);
  const down = alerting([], { status: 500 });
  await assert.rejects(
    alertUnknownBuilds({ alerts, limiter: down.limiter, latest: "v1.1.2", fetch: down.fetch }),
    /PostHog answered 500/,
  );
});

test("no more than a few emails go out in a day, whatever the events say", async () => {
  const now = Date.UTC(2026, 10, 17, 15);
  const { limiter, sent, alerts } = alerting([]);
  for (let i = 0; i < ALERTS_PER_DAY + 2; i++) {
    const answer = async () => new Response(JSON.stringify({ results: [["steam", `build${i}`, 1, null]] }));
    await alertUnknownBuilds({ alerts, limiter, latest: "v1.1.2", fetch: answer, now: () => now });
  }
  assert.equal(sent.length, ALERTS_PER_DAY);
});

test("the job alerts after the counts, with the newest release", async () => {
  const { fetch: countsFetch } = counts({ releases: [RELEASE("v1.1.3", { "latest.json": 1 })] });
  const { limiter, fetch: queryFetch, asked, sent, alerts } = alerting([["gamePass", "0.9.2524.0", 6, null]]);
  const fetch = (url, init) => (url.includes("/query/") ? queryFetch(url, init) : countsFetch(url, init));
  const relay = createRelay({ subscribers: list().subscribers, fetch, limiter, alerts });
  assert.equal((await relay({ job: "report-counts" })).latest_version, "v1.1.3");
  assert.match(asked[0].body.query.query, /app_version = '1\.1\.3' /);
  assert.equal(sent.length, 1);
});

test("the limiter takes a key once, and again once it is given back", async () => {
  const items = new Map();
  const update = async (input) => {
    const key = input.Key.key.S;
    if (input.UpdateExpression.startsWith("SET reports = :zero")) {
      items.set(key, 0);
      return;
    }
    if ((items.get(key) ?? 0) >= Number(input.ExpressionAttributeValues[":max"].N)) {
      throw Object.assign(new Error("The conditional request failed"), { name: "ConditionalCheckFailedException" });
    }
    items.set(key, (items.get(key) ?? 0) + 1);
  };
  const limiter = createTableLimiter({ table: "t", update });
  assert.equal(await limiter.claim("k", 1), true);
  assert.equal(await limiter.claim("k", 1), false);
  await limiter.release("k");
  assert.equal(await limiter.claim("k", 1), true);
});
