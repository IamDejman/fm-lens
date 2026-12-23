// The design system's guard: screens build their UI from src/ui and its tokens, never around them. Every rule below
// names what to use instead; docs/internal/DESIGN-SYSTEM.md has the whole list.

import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const SRC = fileURLToPath(new URL("../src/", import.meta.url));
const LIBRARY = join(SRC, "ui");
const TOKENS = join(LIBRARY, "tokens.css");

/** What a screen may not write, and what it uses instead. */
const MARKUP_RULES = [
  { pattern: /<button\b/, use: "Button, IconButton or MenuItem from ./ui" },
  { pattern: /<input\b/, use: "Input from ./ui" },
  { pattern: /<select\b/, use: "Select from ./ui" },
  { pattern: /<textarea\b/, use: "TextArea from ./ui" },
  { pattern: /^(?!.*<Dialog\b).*(?<!\[)\brole=["{]["']?alertdialog\b|aria-modal/, use: "Dialog from ./ui" },
  { pattern: /(?<!\[)\brole=["{]["']?(menu|menuitem|menuitemradio)["'}]/, use: "DropMenu and MenuItem from ./ui" },
  { pattern: /(?<!\[)\brole=["{]["']?(listbox|option|combobox)["'}]/, use: "SearchList or PickList from ./ui" },
  { pattern: /(?<!\[)\brole=["{]["']?(tablist|tab)["'}]/, use: "Tabs from ./ui" },
  { pattern: /(?<!\[)\brole=["{]["']?tooltip["'}]/, use: "useHoverNote from ./ui" },
  { pattern: /\buseModal\(/, use: "Dialog from ./ui, which makes the box modal" },
  {
    pattern: /className=(?:"|\{[^}]*?["'`])[^"'`]*(?<![\w-])(modal(?:-backdrop|-head|-body|-foot)?|banner|icon-button)(?![\w-])/,
    use: "Dialog, DialogHead, DialogBody, DialogFoot, Banner or IconButton from ./ui",
  },
  {
    pattern: /className=(?:"|\{[^}]*?["'`])[^"'`]*(?<![\w-])(note|hint|tag)(?![\w-])/,
    use: "Note, Hint or Tag from ./ui",
  },
  {
    pattern:
      /className=(?:"|\{[^}]*?["'`])[^"'`]*(?<![\w-])(segmented|search|pick-(?:search|list|options?|note)|tab-(?:bar|list|pill)|drop-(?:menu|toggle|chevron)|menu-separator|more-(?:menu|toggle|panel)|hover-note)(?![\w-])/,
    use: "Segmented, SearchBox, SearchList, PickList, Tabs, DropMenu, MenuSeparator, MoreMenu or useHoverNote from ./ui",
  },
  { pattern: /from ["']\.\/ui\/[^"']+["']/, use: 'the library\'s one entry point, "./ui"' },
];

/** What a stylesheet outside tokens.css may not write. */
const STYLE_RULES = [
  { pattern: /#[0-9a-fA-F]{3,8}\b/, use: "a colour token from src/ui/tokens.css" },
  { pattern: /\b(rgba?|hsla?)\((?!\s*var\()/, use: "a colour or shadow token from src/ui/tokens.css" },
  { pattern: /font-family:(?!\s*(var\(|inherit))/, use: "var(--display), var(--body) or var(--mono)" },
];

function files(dir, ending) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? files(path, ending) : name.endsWith(ending) ? [path] : [];
  });
}

/** Each line of `path` that breaks one of `rules`, with what to use instead. Comments are not code. */
function breaches(path, rules) {
  const found = [];
  let inComment = false;
  readFileSync(path, "utf8")
    .split("\n")
    .forEach((line, index) => {
      let code = line;
      if (inComment) {
        const end = code.indexOf("*/");
        if (end === -1) return;
        code = code.slice(end + 2);
        inComment = false;
      }
      code = code.replace(/\/\*.*?\*\//g, "");
      const open = code.indexOf("/*");
      if (open !== -1) {
        code = code.slice(0, open);
        inComment = true;
      }
      code = code.replace(/(^|\s)\/\/.*$/, "");
      for (const rule of rules) {
        if (rule.pattern.test(code)) {
          found.push(`${relative(SRC, path)}:${index + 1}: use ${rule.use}\n    ${line.trim()}`);
        }
      }
    });
  return found;
}

test("screens use the library's components, not raw controls, dialogs or menus", () => {
  const screens = files(SRC, ".tsx").filter((path) => !path.startsWith(LIBRARY));
  const found = screens.flatMap((path) => breaches(path, MARKUP_RULES));
  assert.deepEqual(found, [], `${found.length} place(s) bypass src/ui:\n${found.join("\n")}`);
});

test("stylesheets take colours, depth and type from the tokens", () => {
  const sheets = files(SRC, ".css").filter((path) => path !== TOKENS);
  const found = sheets.flatMap((path) => breaches(path, STYLE_RULES));
  assert.deepEqual(found, [], `${found.length} literal(s) outside src/ui/tokens.css:\n${found.join("\n")}`);
});

test("the library's components and tokens are all reachable from its entry point", () => {
  const entry = readFileSync(join(LIBRARY, "index.ts"), "utf8");
  for (const path of files(LIBRARY, ".tsx")) {
    const name = relative(LIBRARY, path).replace(/\.tsx$/, "");
    assert.match(entry, new RegExp(`from "\\./${name}"`), `src/ui/index.ts does not export ./${name}`);
  }
  const app = readFileSync(join(SRC, "App.css"), "utf8");
  assert.match(app, /^@import "\.\/ui\/tokens\.css";\n@import "\.\/ui\/components\.css";/, "App.css must import the tokens first");
});

test("a screen's stylesheet places the library's components and does not draw them again", () => {
  const ownRules = (path) => new Set([...readFileSync(path, "utf8").matchAll(/^\.([\w-]+) \{/gm)].map((match) => match[1]));
  const library = ownRules(join(LIBRARY, "components.css"));
  const again = [...ownRules(join(SRC, "App.css"))].filter((name) => library.has(name));
  assert.deepEqual(again, [], `src/App.css styles these classes of src/ui/components.css: ${again.join(", ")}`);
});
