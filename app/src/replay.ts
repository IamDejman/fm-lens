import type { PostHog } from "posthog-js/dist/module.no-external";
import { strings } from "./i18n";

/**
 * Recordings of FM Lens's own window, sent to PostHog: its layout and where it is clicked, to see where it is hard to
 * use. What is typed is masked, and so is every text that is not the app's own: a name from the save, a file path or
 * an address may say who the user is, and nothing here can tell which does.
 * `usage.ts` starts it, so the same rules and the same switch decide whether anything is sent.
 */

const API_HOST = "https://us.i.posthog.com";
const MASK = "***";
/** The user's own folder in a path, on macOS, Windows and Linux. */
const HOME = /([/\\](?:Users|home)[/\\])[^/\\\s]+/gi;
const LETTER = /\p{L}/u;
/** The attributes that hold text a person reads. The others draw the page, and only a path is masked in them. */
const READ = new Set(["title", "aria-label", "alt", "placeholder"]);

/** The app's own words in the language in use: every text of `tree` that is not built from a value. */
function ownWords(tree: unknown, words = new Set<string>()): Set<string> {
  if (typeof tree === "string") {
    words.add(tree.trim());
  } else if (tree !== null && typeof tree === "object") {
    for (const value of Object.values(tree)) {
      ownWords(value, words);
    }
  }
  return words;
}

const OWN = ownWords(strings);

let recorder: PostHog | null = null;
let loading: Promise<void> | null = null;
/** Whether a recording is wanted now: the switch can be turned while the recorder is still loading. */
let wanted = false;

function maskPaths(text: string): string {
  return text.replace(HOME, `$1${MASK}`);
}

/**
 * `text` as a recording holds it: kept when it is one of the app's own labels or has no letters, as a number or a
 * date has none. Any other text has each character masked, so the page keeps its shape.
 */
export function maskText(text: string): string {
  const shown = text.trim();
  return !LETTER.test(shown) || OWN.has(shown) ? text : text.replace(/\S/g, "*");
}

async function load(key: string, distinctId: string): Promise<PostHog> {
  const [{ PostHog }] = await Promise.all([
    import("posthog-js/dist/module.no-external"),
    // The recorder is built into the app: its content security policy lets no script in from outside.
    import("posthog-js/dist/posthog-recorder"),
  ]);
  const posthog = new PostHog();
  posthog.init(key, {
    api_host: API_HOST,
    // The install id the events carry, so a recording and its events are one install's.
    bootstrap: { distinctID: distinctId },
    // For the life of the window, as a launch is counted: a reload carries on the same recording.
    persistence: "sessionStorage",
    disable_external_dependency_loading: true,
    disable_session_recording: !wanted,
    // Only the recording. `usage.ts` sends the events, and nothing else is collected, whatever the project turns on.
    autocapture: false,
    rageclick: false,
    capture_pageview: false,
    capture_pageleave: false,
    capture_dead_clicks: false,
    capture_heatmaps: false,
    capture_performance: false,
    capture_exceptions: false,
    enable_recording_console_log: false,
    advanced_disable_feature_flags: true,
    disable_surveys: true,
    disable_conversations: true,
    disable_product_tours: true,
    save_referrer: false,
    save_campaign_params: false,
    session_recording: {
      // Every text goes through `maskText`, which keeps only the app's own labels and numbers.
      maskTextSelector: "*",
      maskTextFn: maskText,
      maskAttributeFn: (name, value) => (READ.has(name) ? maskText(value) : maskPaths(value)),
    },
  });
  return posthog;
}

/** Starts recording the window, or carries on after `stopReplay`. A recorder that fails to load records nothing. */
export function startReplay(key: string, distinctId: string): void {
  wanted = true;
  if (recorder) {
    recorder.startSessionRecording();
    return;
  }
  loading ??= load(key, distinctId).then(
    (posthog) => {
      recorder = posthog;
    },
    () => {
      loading = null;
    },
  );
}

export function stopReplay(): void {
  wanted = false;
  recorder?.stopSessionRecording();
}

/** What ties an event to the recording it happened in, while one is running. */
export function replaySession(): Record<string, string> {
  return recorder?.sessionRecordingStarted() ? { $session_id: recorder.get_session_id() } : {};
}
