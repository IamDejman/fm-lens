# FM Lens design system

Every screen of the app is built from one library, `app/src/ui/`, and one set of
tokens. This note says what is in it, the rules screens follow, how the rules are
checked, and how to grow the library.

## What is in it

Import everything from the entry point: `import { Button, Dialog } from "./ui"`.
Never import a file inside `ui/` directly.

| Need | Use | Renders |
| --- | --- | --- |
| A button | `Button` (`variant`: `default`, `primary`, `danger`) | `button`, `type="button"` unless set |
| A button that is only an icon | `IconButton` (`label` names it) | `button.icon-button[aria-label]` |
| A text, number, date, checkbox or radio field | `Input` | `input` |
| A drop-down list | `Select` | `select` |
| Text of several lines | `TextArea` | `textarea` |
| A modal dialog | `Dialog`, `DialogHead`, `DialogBody`, `DialogFoot` | `.modal-backdrop > .modal` in a portal, with Tab kept inside and Escape closing |
| A menu under a button | `DropMenu` (`icon` for a button that is only a drawing, `align="end"`, `beside`), `MenuItem` (`checked` for a choice), `MenuSeparator` | `[role=menu]` in a portal, arrow keys, focus back to the button |
| Less common actions, some of which open dialogs | `MoreMenu`, with `useDialogReturn` in each action that opens a dialog | `.more-menu`; its actions stay mounted while it is closed, so their dialogs survive, which a `DropMenu`'s would not |
| A choice of a few, always on show | `Segmented` (`segments`, `value`, `onPick`) | `div.segmented[role=group]` of pressed buttons |
| The parts of a profile | `Tabs` | `[role=tablist]`, arrow keys, one Tab stop |
| A box that filters what is on screen | `SearchBox` (`boxClassName` for the frame) | `label.search > input` |
| Finding one row to pick | `useSearch` with `SearchList`, or `PickList` where nothing is typed (`scrolls` for a long list) | a combobox over a `[role=listbox]`: arrow keys, Enter, late answers dropped, a live note |
| A failure across a panel | `Banner` | `div.banner` |
| Quiet text under a section | `Note` (`tone="error"`, `as`) | `p.note` |
| A line at the head of a form | `Hint` (`tone="error"`, `as`) | `p.hint` |
| A label beside a value | `Tag` (`tone`: `listed`, `you`, `women`, `injured`, `loan`; `as="li"` in a list) | `span.tag` |
| The arrow at the end of a button that opens something under it | `Chevron` | `svg.drop-chevron` |
| Hover text over a row | `useHoverNote` | a box in a portal |
| Joining class names | `cx` | |

`useModal` is exported for the library and the tests; screens use `Dialog`.

The styles of these components live in `app/src/ui/components.css`. Colours,
type sizes, weights, fonts, spacing, radii and shadows live only in
`app/src/ui/tokens.css`, for light and dark. `App.css` imports both first and
holds only the layout of screens.

## Rules

1. A screen never writes a raw `<button>`, `<input>`, `<select>` or
   `<textarea>`, never builds a modal or a menu by hand, and never writes the
   library's classes (those `components.css` styles: `modal*`, `banner`, `note`,
   `tag`, `segmented`, `search`, `pick-*`, `tab-*`, `drop-*`, `more-*` and so on)
   itself. `App.css` may place a component on its screen, never draw it again.
2. A stylesheet outside `tokens.css` never writes a colour (hex, `rgb()`,
   `hsl()`) or a font name: it uses a token. When a new colour is really needed,
   add a token, with its dark value, and say in a comment what it means.
3. Spacing, sizes and radii come from the `--space-*`, `--type-*` and
   `--radius*` tokens wherever a step fits.
4. A `Button` is `type="button"`. A button that submits its form says
   `type="submit"`.
5. `useSearch` asks again whenever its `read` changes: wrap it in `useCallback`.
   Call it in the screen, not in the list, so that what was typed is still there
   when the list comes back.
6. A dialog passes `labelledBy` (its heading's id), `canClose` while a call
   runs, `busy`, and `closeOnBackdrop` only when a press beside it should close
   it. A `<form>` around head, body and foot sits inside `Dialog`.

## How the rules are checked

`app/tests/design-system.test.mjs` runs with `npm test --prefix app`, and so in
CI. It fails on every place a screen or stylesheet goes around the library and
names what to use instead. There is no way to switch it off for a line: when
the library cannot express something, the library grows.

`app/tests/ui-library.test.tsx` covers what each component renders and how
dialogs and menus behave with the keyboard.

## Growing the library

1. Add the component under `app/src/ui/`, typed with the native element's props
   (`ComponentPropsWithRef<"…">`) so `ref` and every attribute pass through.
2. Put its styles in `components.css`, using tokens only.
3. Export it from `app/src/ui/index.ts` (the guard checks every file there is
   exported) and add it to the table above.
4. Cover it in `app/tests/ui-library.test.tsx`, and add a guard rule for the
   raw markup it replaces.

## Review

Before a UI change merges, run the guard and the library tests, and look at the
diff for: a new component that duplicates one in the table, a class or colour
copied instead of a variant or token, a dialog missing `labelledBy` or
`canClose`, a button in a form without its type, and copy that breaks the
AGENTS.md copy rules.
