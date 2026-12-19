# Native validation procedure

- Use the installed computer-use API for UI interaction. FM exposes almost no
  in-game accessibility tree; use screenshots and observed coordinates. Re-read
  the UI after each action and after switching apps. Coordinates vary with the
  window; do not copy stale coordinates from logs.
- A 500 ms mouse press worked more reliably in FM than short presses. If it does
  not activate, inspect again and try another observed control. FM Lens exposes
  usable accessibility controls.
- Select FM Lens by its full app path when installed and development bundles
  share a bundle ID. Raise the target window before inspecting it.
- Confirm the copied filename explicitly in FM's Load Game dialog. Record the
  UID and initial value, apply one bounded change, inspect readback, exercise undo
  and stale-value refusal, then save the intended test value to a named copy.
- Fully quit FM, confirm the process exited, relaunch through Steam so the bridge
  loads, explicitly reload that copy, and inspect the field in FM. Advance where
  relevant and inspect again. FM can cache displayed values until Continue or
  reload; navigating back and forward alone may not refresh them.
- Save through FM's own menu when keyboard shortcuts do not work. Never silently
  quit or restart a main career with unknown unsaved progress.
- UI changes need native interaction, including pending/applied fields, Changes,
  template preview/apply/undo and appearance/zoom as applicable. At non-100% zoom,
  convert viewport measurements with appearance.layoutPixels for positioned
  menus and dragging; keep the app and menus within the scaled viewport.
