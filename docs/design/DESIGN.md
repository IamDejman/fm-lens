---
name: FM Lens
description: A free real-time editor for Football Manager 27, built around its own mark, an ink rail, white cards and one green.
colors:
  bg: "#edefee"
  panel: "#ffffff"
  raised: "#f3f5f4"
  hover: "#e4e8e5"
  field: "#ffffff"
  zebra: "rgb(14 16 32 / 0.035)"
  border: "#dde1de"
  border-strong: "#7c847f"
  text: "#0e1020"
  muted: "#586069"
  accent: "#45d50b"
  accent-hover: "#3bbd08"
  accent-soft: "rgb(69 213 11 / 0.2)"
  accent-faint: "rgb(69 213 11 / 0.1)"
  on-accent: "#0e1020"
  accent-line: "#0e1020"
  strip: "#0e1020"
  on-strip: "#ffffff"
  slab: "#0e1020"
  strip-focus: "#8fb1ff"
  accent-text: "#2457c5"
  pending: "#8a6a00"
  pending-soft: "#ffe27a"
  on-pending: "#16181d"
  danger: "#b23a2b"
  danger-soft: "rgb(178 58 43 / 0.09)"
  ok: "#1f7547"
  scrim: "rgb(17 19 31 / 0.45)"
  tier-1: "#b3402f"
  tier-2: "#8f5d0e"
  tier-3: "#5a761b"
  tier-4: "#1f7547"
  on-tier: "#ffffff"
  mix-1: "#a8483a"
  mix-2: "#a8781e"
  mix-3: "#6f8a2c"
  mix-4: "#2f7a52"
  mix-5: "#4f5b6b"
  mix-6: "#7c4a6e"
  scroll: "#b9c0bb"
  dark-bg: "#090b14"
  dark-panel: "#141726"
  dark-raised: "#1c2032"
  dark-hover: "#252a3f"
  dark-field: "#0e101b"
  dark-zebra: "rgb(242 244 243 / 0.03)"
  dark-border: "#2c3146"
  dark-border-strong: "#6d7590"
  dark-text: "#f2f4f3"
  dark-muted: "#aab2c0"
  dark-accent: "#45d50b"
  dark-accent-hover: "#5fe02a"
  dark-accent-soft: "rgb(69 213 11 / 0.2)"
  dark-accent-faint: "rgb(69 213 11 / 0.1)"
  dark-on-accent: "#0e1020"
  dark-accent-line: "#45d50b"
  dark-strip: "#04050b"
  dark-slab: "#2b3150"
  dark-accent-text: "#8fb1ff"
  dark-pending: "#e8c547"
  dark-pending-soft: "#e8c547"
  dark-danger: "#f0705f"
  dark-danger-soft: "rgb(240 112 95 / 0.14)"
  dark-ok: "#57b784"
  dark-scrim: "rgb(0 0 0 / 0.6)"
  dark-tier-1: "#e8775f"
  dark-tier-2: "#dca244"
  dark-tier-3: "#a8c45e"
  dark-tier-4: "#57b784"
  dark-on-tier: "#090b14"
  dark-mix-1: "#d4765f"
  dark-mix-2: "#d6a24a"
  dark-mix-3: "#a3bd5c"
  dark-mix-4: "#5bb383"
  dark-mix-5: "#8d9aab"
  dark-mix-6: "#b87fa8"
  dark-scroll: "#3b4159"
typography:
  title:
    fontFamily: "Geologica Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "24px"
    fontWeight: 800
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  display:
    fontFamily: "Geologica Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "24px"
    fontWeight: 700
    lineHeight: 1
  group-head:
    fontFamily: "Geologica Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 700
  label:
    fontFamily: "Geologica Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 700
    lineHeight: "16px"
  body:
    fontFamily: "Instrument Sans Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.45
  body-small:
    fontFamily: "Instrument Sans Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.3
    fontFeature: "'tnum' 1"
  button:
    fontFamily: "Instrument Sans Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    lineHeight: 1.3
  column-head:
    fontFamily: "Instrument Sans Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    letterSpacing: "0.5px"
  small-print:
    fontFamily: "Instrument Sans Variable, system-ui, -apple-system, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: "27px"
rounded:
  sm: "6px"
  base: "10px"
  lg: "16px"
  pill: "999px"
  dot: "50%"
spacing:
  space-1: "4px"
  space-2: "8px"
  space-3: "12px"
  space-4: "16px"
  space-5: "24px"
  space-6: "32px"
components:
  rail:
    backgroundColor: "{colors.strip}"
    textColor: "{colors.on-strip}"
    width: "88px"
  rail-tab:
    textColor: "rgb(255 255 255 / 0.64)"
    height: "58px"
  rail-tab-active:
    textColor: "{colors.on-strip}"
  topbar:
    height: "60px"
    typography: "{typography.title}"
  open-row:
    backgroundColor: "{colors.slab}"
    textColor: "{colors.on-strip}"
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.on-accent}"
  colophon:
    textColor: "{colors.muted}"
    typography: "{typography.small-print}"
    padding: "0 16px"
---

# Design System: FM Lens

## Overview

**Creative North Star: "The Aperture"**

FM Lens is built around its own mark, the camera shutter with a football at its centre. The mark gives the app its three parts: ink, white and one green. An ink side rail holds the sections. White rounded cards sit on a cool grey page. The mark's green is the one accent, always a fill with ink on it: the main action, the blade beside what is open, the count of changes.

Two typefaces are bundled with the app so Windows (WebView2) and macOS (WKWebView) read alike. Geologica sets names, headings and figures. Instrument Sans sets everything read as text. The page stays dense enough to scan a squad: rows of 40px, small print at the foot, figures that line up down every column.

Colour other than green means something. FM's four attribute bands rate every 1 to 20 value and every position on the pitch. Amber marks an edit not yet applied, and green one that was. Red is danger. Blue is the keyboard's focus. Light and dark are the same layout in two lightings.

Two earlier looks are gone: the season almanac under an ink masthead, and the plum masthead with violet for the main action. Nothing of either should come back: no masthead across the top, no violet, no condensed type.

**Key Characteristics:**
- An ink side rail in both lightings; light and dark pages beside it.
- White rounded cards on a cool grey page, with no shadow.
- Green is a fill with ink on it, never a line or text on a light surface.
- The open row of a list is an ink slab with the green blade at its edge.
- Two families: Geologica for names, headings and figures, Instrument Sans for text.
- Colour by meaning: four bands, amber pending, green applied, red danger, blue focus.

## Colors

Every token has a light value and a dark value. The dark set is applied through `:root[data-appearance="dark"]`, which `appearance.ts` sets from the Theme choice (System follows the OS). It swaps the same custom properties; it is never a second stylesheet.

### Primary
- **Green** (accent / accent-hover / on-accent): `#45d50b`, the green of the mark, the same in both lightings. It fills the main action (Edit, Apply, Connect), the blade beside the open section and the open row, the count of changes, the "you" tag and the current-ability arc of the ring. What sits on it is on-accent, ink `#0e1020`. Hover is a shade darker by day and a shade brighter by night.
- **Green washes** (accent-soft, accent-faint): a pressed secondary control, a filter chip, an update notice.
- **Accent line** (accent-line): where the accent has to be a line and not a fill (a field in use, the best value of a comparison, the edge of a pressed Compare). Ink by day, because green on white does not reach 3:1; green by night.
- **Ink** (strip, slab): the side rail, `#0e1020` by day and `#04050b` by night. The open row of a list is the slab: the same ink by day, a step up from the panel (`#2b3150`) by night. Text on both is on-strip.

### Secondary
- **Pending** (pending-soft, pending, on-pending): an edit not yet applied. It fills a changed input, the review list, the swatch before the change count, and draws the 4px rule under a profile head while Edit is on. `pending` is the edge and the words on the page.
- **Danger** (danger, danger-soft): invalid inputs, refusals, the error banner, Delete and Clear actions, negative amounts, the injury tag and a "bad" status chip.
- **OK** (ok): the connected dot in the colophon, and an input or move the game accepted.

### Tertiary
- **Focus** (accent-text): the 2px focus ring, offset 2px, inset where the control sits flush. On the rail and on the open row the ring is strip-focus (`#8fb1ff`) in both lightings. Blue is for focus only.
- **The Four Bands** (tier-1 to tier-4): brick, ochre, olive and pitch green. They colour a rating's digits by value (1 to 5, 6 to 10, 11 to 15, 16 to 20) and the pitch map's markers. Text on a band's fill is on-tier. A status chip's dot reuses them for good (tier-4) and warn (tier-2). On the open row they take their dark values, so they keep their contrast on ink; by night tier-1 is a step lighter there (`#f09480`).
- **Supporter Mix** (mix-1 to mix-6): six hues for the supporter-mix bar only, in a fixed order.

### Neutral
- **Bg / Panel**: the page and the cards on it. The page is a cool grey (`#edefee`) by day and near-black ink (`#090b14`) by night; cards are white by day and `#141726` by night.
- **Raised**: one step off a card: a row under the pointer, status chips, a pressed control.
- **Hover**: the button hover and the track of the ability ring.
- **Zebra**: alternate stat rows, faintly.
- **Field**: inputs; deeper than the card by night.
- **Border / Border strong**: hairlines between rows and under headings; outlines of buttons, inputs, tags and menus.
- **Muted**: small print, labels, column heads, the sub-line of a row.
- **Scrim**: dims the app behind a dialog.

### Named Rules
**The One Meaning Rule.** Every colour other than green, ink and the neutrals means one thing. Amber is pending, green `ok` is applied, red is danger, blue is focus, the bands rate. A new element that needs colour for another reason gets none.

**The Fill Rule.** Green is a fill with ink on it. It is never text, an underline, an outline or an icon on a light surface: there it fails contrast, so `accent-line` (ink) does that job. On ink (the rail, the open row) green may be a shape of its own, the blade.

**The Ink Rule.** What is open or picked is ink: the open row is a slab, an open profile tab and a picked filter section are ink pills, a choice picked inside a control (a segment, a position, a day, a filled star) is the text colour as the fill with the panel colour on it.

## Typography

**Display Font:** Geologica Variable (with system-ui, -apple-system, Segoe UI, sans-serif), `--display`
**Body Font:** Instrument Sans Variable (same fallbacks), `--body`
**Mono Font:** Cascadia Mono, SF Mono, Menlo, Consolas, monospace, only for the launch option string in the macOS bridge setup

**Character:** Geologica is round and wide, set heavy for the few things that name a screen or a person: section titles, names, group heads, abilities, tags, counts. Instrument Sans is the quiet text face for rows, labels, buttons and notes. The files come from `@fontsource-variable/geologica` and `@fontsource-variable/instrument-sans`, imported in `main.tsx`.

### Scale
Every font size is one of seven tokens: `--type-sm` 12, `--type-base` 13, `--type-md` 14, `--type-lg` 16, `--type-xl` 20, `--type-2xl` 24, `--type-3xl` 28. 12px is the floor. The root is 14px at 1.45. Weight is one of four tokens: `--weight-regular` 400, `--weight-medium` 600, `--weight-bold` 700, `--weight-black` 800.

### Hierarchy
- **Title** (Geologica 800, 24px, -0.02em): the name of the open section in the strip over the page.
- **Display** (Geologica 700): a person's or club's name at the head of a profile, and current and potential ability beside the ring at 24px.
- **Group Head** (Geologica 700, 14px, sentence case): the heading of a profile group, over a hairline.
- **Label** (Geologica 700, 12px): tags, the CA and PA labels, the count of changes.
- **Body** (Instrument Sans 400, 14px, 1.45): running text. Stat rows and notes step down to 13px at 1.3.
- **Button** (Instrument Sans 600, 13px, 1.3). Rail sections and tabs are 600 too.
- **Column Head** (Instrument Sans 600, 12px, 0.5px tracking, uppercase): table headers in muted text.
- **Small Print** (Instrument Sans 400, 12px, 27px line): the colophon, a row's sub-line, legends.

### Named Rules
**The Lined Figures Rule.** Every number sits in tabular figures: tables, definition values, abilities, ratings and deltas.

**The Two Families Rule.** Geologica names things, Instrument Sans says things. No third face, and no system face for a heading.

## Layout

The window opens at 1280×800 and holds down to 960×600. The shell is a grid: the side rail down the left edge (88px), and beside it the strip, the page and the colophon. Zoom (80 to 150%) scales the whole UI; heights follow `--ui-scale`.

A list workspace is a card with the search, the toolbar, the filters and the table. A picked row opens its profile as a second card beside it (`flex: 0 1 560px`, at least 440px; a club's squad widens it), 12px away, with a drag handle between them. Below 800px of workspace the profile takes the list's place, and closing it brings the list back. The table sits in a size container and sheds columns as its own width falls, down to name, CA and PA beside a profile in the smallest window. Text cut short keeps its whole value in the hover. A list whose rows hold little more than their cells opens no profile: a competition's short name and rules open in a row under it.

A profile is a head, tabs, then a body with 16px padding that scrolls. Dialogs centre over a scrim.

### Spacing
The scale is 4, 8, 12, 16, 24, 32px (`--space-1` to `--space-6`). Every margin, padding and gap is one of these tokens. Under 4px (1, 2, 3px) is an optical nudge inside a control, such as a chip, a table cell or a border's width, not spacing.

Rows are 40px in tables under a 34px head, and 29px in stat lists.

## Elevation & Depth

Cards are flat: a card is told from the page by its colour and its corners, not by a shadow. Only what floats casts one.

### Shadow Vocabulary
- **Dialog** (`0 18px 48px rgb(0 0 0 / 0.3)`): a modal over the scrim.
- **Popover** (`0 10px 28px rgb(0 0 0 / 0.25)`, `--shadow-popover`): the Lists menu, More, Actions, the captain menu and the date calendar.
- **Hover note** (`0 8px 24px rgb(0 0 0 / 0.28)`, `--shadow-menu`): the note over what the pointer is on.
- **Tour card** (`0 12px 32px rgb(0 0 0 / 0.28)`): the guided tour.
- **Ring** (`0 0 0 1px` text colour, or `inset 0 0 0 1px`): a doubled line, not depth: the focused search box, the pressed Edit toggle, an invalid or changed input.

### Rule Weights
- **Hairline** (1px, border): between rows, under heads and group headings, under the profile tabs, over the edit footer.
- **Frame** (1px, border-strong): buttons, inputs, tags, segmented switches, menus.
- **Pending rule** (4px, pending-soft): under a profile head while Edit is on.

## Shapes

Corners are round, on four steps. Tags, sort buttons, swatches and other small marks take 6px (`--radius-sm`). Buttons, inputs, the search box, menus, a row under the pointer and the open row take 10px (`--radius`). Cards, profiles and dialogs take 16px (`--radius-lg`). Profile tabs, filter sections, status chips and counts are pills (`--radius-pill`). The mark sits on a white tile with 12px corners. Circles are kept for dots and the ability ring. The stand-in club badge is initials on a muted hue taken from the club's name (saturation 28%, lightness 32%).

The blade is the one shape that is not a rounded rectangle: a green wedge cut with `clip-path`, 9px wide beside the open section and 8px wide at the head of the open row. It is the shutter blade of the mark.

Icons are inline SVG line drawings, stroke 1.6 to 1.8, round caps, in currentColor. The rail's are 22px.

## Components

### Side Rail
A column 88px wide, ink in both lightings. It follows `.rail` and `App.tsx`.
- **Head:** the mark on a white 44px tile.
- **Sections:** Players, Staff, Clubs, a Lists menu, and Changes, each a 22px drawing over its name in 12px. They only show once a game is connected. A section is white at 64%; hover adds a 7% white wash; the open one is full white with the green blade at the rail's edge.
- **Lists:** opens a menu beside the rail of Nations, Officials, Stadiums and the other reference lists, each with its shortcut at the right; Top players has none. It is the open section when one of them is showing.
- **Changes:** carries a green count with ink digits at the drawing's shoulder when changes stand.
- **Foot:** the settings gear.
- **Focus:** the ring is strip-focus, inset.

### Strip
One row over the page, 60px at least, on the page colour. The name of the open section is at the left in Title type. At the right: the busy message, your manager and club (two quiet links that open your profile and your squad), the save, the game date and Reload. The manager and the save give way when the strip is short of room; the club keeps its whole name.

### List Workspace
- **Toolbar:** the search (36px, 200 to 440px), then a Filters button. Players and Staff have Best for, which ranks the list for a recipe. Players has a More menu at the right, which holds Mass edit; Staff and Clubs have a Mass edit button.
- **Filters:** each filter in effect is a removable chip (green 10% fill, an ink-tinted edge, an x to remove it), with Clear at the end as a text action. The form of fields opens under it; its sections are pills, the open one ink.
- **Table:** a sticky 34px head on the card colour over a hairline, column heads in muted uppercase. Rows are 40px on hairlines. A sortable head is a button that looks like the head; its arrow shows once it is the sort.
- **Hover:** the raised tone, clipped to 10px corners.
- **Selected:** the row whose profile or detail is open is the ink slab, with white text, the green blade at its head and the bands in their dark values. A row that opens nothing keeps the default cursor.
- **Empty:** a list with no rows says so under its head.
- **Focus:** a 2px blue ring inset by 2px.

### Profile
A card that opens beside the row.
- **Head:** the toolbar on its own line at the top right (Compare, Share on a player, Actions, Edit as the green main action, panel width and close as 30px icon buttons). Under it the picture, with the name on a line of its own so it is never cut short, then what the person is and the vitals. CA and PA follow their labels beside the ability ring: a 40px ring whose track is the hover tone, potential an ink arc and current a green arc.
- **Status row:** a player's status chips, 24px pills on the raised tone with a dot for how good the news is (tier-4, tier-2, danger), each a button that opens the tab holding it.
- **Tabs:** a row of pills, 14px at 600, muted, over a hairline. The open tab is an ink pill, and stays ink under the pointer. A player has Attributes, Mood, Contract, Medical, Career and Scout. A member of staff has Attributes, Contract and Career. A club has Overview, Squad and Staff.
- **Groups:** a Group Head over a hairline, then label and value rows (29px, muted label, value right-aligned). A 1 to 20 value is coloured by its band. A group's own actions sit at the right of its heading.
- **Other parts:** the pitch map (band-coloured markers), the legend, the supporter-mix bar, progress bars.
- **Edit mode:** every value that can be edited is shown while the profile is read, and Edit turns it into an input where it is. A 4px pending rule appears under the head. Inputs are right-aligned, tabular, with no spin buttons. A changed input fills with pending-soft inside an ink frame; an invalid one turns danger-soft; an applied one takes a green `ok` edge, kept while its change stands in Changes. The footer sits over a hairline: the change count led by a pending swatch, then Review, Discard, Apply (green) and Done.

### Dialogs
- **Box:** 16px corners, the panel colour, the Dialog shadow, over the scrim. Up to 960px wide; narrower for export, move and confirm.
- **Head:** the title with a muted sub-line, a hairline under it. The body scrolls; tables inside scroll on their own with sticky heads.
- **Foot:** a note at the left, actions at the right; failures show as a danger bar across the foot.
- **Focus:** the box takes focus on open, with no ring. `useModal.ts` keeps Tab inside and closes on Escape; focus goes back to what opened the dialog.

### Settings Window
The gear at the foot of the rail, or Cmd+, (Ctrl+, off a Mac), opens a Settings dialog.
- **Sections:** General (Language as a segmented switch, each segment with its flag and its own name; Currency as a select; a checkbox for the scout card in FM), Appearance (Theme: System, Light, Dark; Zoom: 80 to 150%), Privacy (a checkbox for sharing anonymous usage) and About (the app version and the game build, a star on GitHub, Support FM Lens and, off a Mac, Check for Updates).
- **Behaviour:** changes apply at once. Language and currency reload the window, and the dialog reopens after the reload. With edits pending in a profile, the dialog closes so the profile can ask first. Done, Escape or a click beside it closes it.

### Colophon
Small print along the foot of the page, 27px a line: "FM Lens" with the version, the connection status with its dot (green when connected), then Report a problem, Wishlist, the support button and Check for updates, which becomes Relaunch to update once one is ready. While editing is off, a note says why; where it does not fit beside them, it wraps to a second line.

### Buttons
- **Shape:** 10px radius, 30px tall, Button type. Compact variants inside rows and headings run 24 to 28px.
- **Default:** transparent with a border-strong outline. Hover: text-colour outline on the hover tone. Active: raised tone.
- **Primary:** green fill, ink text; hover accent-hover. One main action per surface (Connect, Edit, Apply).
- **Danger:** danger outline and text; hover danger-soft.
- **Text action:** underlined text with no frame (Clear).
- **Icon button:** 30px square, transparent; hover tone on hover.
- **Segmented switch:** buttons in one frame; the pressed one is ink-filled with the panel colour as its text.
- **Disabled:** dimmed. Controls that must stay Tab stops use `aria-disabled`.

### Menus
A menu is the panel colour, a border-strong frame, 10px radius, 4px padding, the Popover shadow, `min-width: 12rem`. Items are transparent; hover and focus take the hover tone. A drop button ends with a chevron that turns when open. An item may end with a tag or a shortcut in muted 12px. A checked item is bold with a tick before it.

### Tags and Badges
- **Tag:** Label type in a 6px-cornered frame, muted. "You" is green-filled with ink text; injured is danger; loan is tier-2.
- **Captain badges:** C filled, VC outlined, in the text colour.

### Motion
- **State changes:** buttons fade background, border and colour over 120ms ease-out.
- **Entry open:** the profile slides in and fades over 200ms, `cubic-bezier(0.2, 0.7, 0.2, 1)`.
- **Reduced motion:** under `prefers-reduced-motion: reduce` the entry and the pulse are off, and all transitions drop to 0s.

### The Mark and the Icon
- **The mark:** the camera shutter with a football at its centre and one green blade, in `app/src/assets/brand/` (see `docs/brand/FM-LENS.md`). The rail shows it on a white tile. The interface takes its ink, its white and its green from it, and the blade from its shutter.
- **The app icon:** the mark on an ink tile, as the rail is ink. The disc joins the tile and keeps a white rim, the lines and the ball are white, and the one blade keeps the green. macOS gets the tile with its margin; Windows and the plain images get it edge to edge. At 48 pixels and under, a small cut drops the rim and draws the mark larger with heavier lines. `app/src-tauri/icons/make-icon.py` draws every size into `app/src-tauri/icons/fm-lens/` from the mark's master.

## The website

getfmlens.com (`site/styles.css`) wears the same look with its own, smaller set of tokens: an ink masthead with the mark on a white tile, the cool grey page, white 16px cards for what the app does, green buttons with ink text, and step numbers as green circles with ink digits. Links are underlined ink by day and green by night. It self-hosts the same two typefaces from `site/fonts/`.

## Do's and Don'ts

### Do:
- **Do** keep the rail ink in both lightings, and the page cool grey by day and near-black by night.
- **Do** use green as a fill with ink on it, for the main action and for what marks the open thing.
- **Do** use ink for what is open or picked: the slab, the pills, a choice inside a control.
- **Do** use blue only for focus.
- **Do** use amber only for an edit not yet applied, green `ok` for one that was, and red only for danger.
- **Do** colour 1 to 20 values and pitch positions by FM's four bands, and nothing else by them.
- **Do** put one main action on a surface, and the data before the tools.
- **Do** set every number in tabular figures, names, headings and figures in Geologica, and text in Instrument Sans.
- **Do** define every colour as a custom property with a dark value; dark is a swap of tokens.
- **Do** use the spacing scale (4, 8, 12, 16, 24, 32px) for every margin, padding and gap, and every font size from the `--type-*` scale.
- **Do** switch off the entry slide and the pulse under reduced motion.

### Don't:
- **Don't** set green text, a green underline or a green outline on a light surface. Use `--accent-line`.
- **Don't** put white on green. What sits on green is ink.
- **Don't** bring back violet, plum, a masthead across the top or condensed type.
- **Don't** use blue for a tag, a link, a selection or a brand accent.
- **Don't** use amber for a warning, a highlight of interest or a selection.
- **Don't** use red for anything but danger.
- **Don't** put a shadow on a card, or a second accent beside green.
- **Don't** add a third typeface or fall back to a system face for headings.
- **Don't** use glyph characters as icons; icons are inline SVG line drawings.
- **Don't** add off-scale spacing or a font size outside `--type-*`.
- **Don't** use em dashes in user-facing text.
