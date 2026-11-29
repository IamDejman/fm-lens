// Whether this computer gave its email address on the first screen (EmailGate.tsx). Kept apart from that screen so
// `usage.ts` can read it: nothing is shared before the screen, which holds the switch for sharing, is passed.

/** Set once this computer gave an address, so the app asks once. */
const GIVEN_KEY = "fmlens.email";

/** Whether this computer gave an address before. Without storage the app asks at every start. */
export function emailGiven(): boolean {
  try {
    return window.localStorage.getItem(GIVEN_KEY) === "given";
  } catch {
    return false;
  }
}

export function rememberEmail(): void {
  try {
    window.localStorage.setItem(GIVEN_KEY, "given");
  } catch {
    // Asked again at the next start.
  }
}
