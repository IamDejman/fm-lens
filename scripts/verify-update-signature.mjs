#!/usr/bin/env node
// Checks an update's signature the way an installed copy of FM Lens does, against the updater's public key in
// app/src-tauri/tauri.conf.json: scripts/release.sh runs it on each update before it writes latest.json, so a release
// signed with any other key, or not signed at all, stops there and not on people's machines.
//
// Usage: node scripts/verify-update-signature.mjs <file> <file.sig> [<public key, as tauri.conf.json holds it>]
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [file, signatureFile, givenKey] = process.argv.slice(2);
if (!file || !signatureFile) {
  console.error("usage: verify-update-signature.mjs <file> <file.sig> [<public key>]");
  process.exit(2);
}

/** The lines of a minisign key or signature, which Tauri keeps as base64 of the whole text. */
const lines = (encoded) => Buffer.from(encoded.trim(), "base64").toString("utf8").split("\n");

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const config = JSON.parse(readFileSync(join(root, "app/src-tauri/tauri.conf.json"), "utf8"));
// A public key is "Ed", the key's id (8 bytes) and the Ed25519 key (32 bytes).
const publicKey = Buffer.from(lines(givenKey ?? config.plugins.updater.pubkey)[1], "base64");
// A signature is "ED" (of the file's BLAKE2b hash) or "Ed" (of the file), the key's id and the signature (64 bytes);
// the global signature below it covers that signature and the trusted comment.
const [, signatureLine, trustedLine, globalLine] = lines(readFileSync(signatureFile, "utf8"));
const signature = Buffer.from(signatureLine ?? "", "base64");
const global = Buffer.from(globalLine ?? "", "base64");
const trusted = (trustedLine ?? "").replace(/^trusted comment: /, "");

function fail(why) {
  console.error(`${file}: ${why}`);
  process.exit(1);
}

if (publicKey.length !== 42 || signature.length !== 74 || global.length !== 64) fail("not a minisign key and signature");
const algorithm = signature.subarray(0, 2).toString("latin1");
if (algorithm !== "ED" && algorithm !== "Ed") fail(`unknown signature algorithm ${algorithm}`);
if (!signature.subarray(2, 10).equals(publicKey.subarray(2, 10))) fail("signed with a key other than the updater's");

// Node takes a raw Ed25519 key wrapped as a SubjectPublicKeyInfo.
const key = createPublicKey({
  key: Buffer.concat([Buffer.from("302a300506032b6570032100", "hex"), publicKey.subarray(10)]),
  format: "der",
  type: "spki",
});
const content = readFileSync(file);
const message = algorithm === "ED" ? createHash("blake2b512").update(content).digest() : content;
const signed = signature.subarray(10);
if (!verify(null, message, key, signed)) fail("the signature does not match the file");
if (!verify(null, Buffer.concat([signed, Buffer.from(trusted, "utf8")]), key, global)) {
  fail("the signature's trusted comment was changed");
}
