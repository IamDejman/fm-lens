// Settings: the gear at the foot of the side rail, or ⌘, (Ctrl+, off a Mac), opens a window of them in four parts.
// General holds the language, each with its flag and its own name, the currency money is shown in and the switch
// for the in-game scout card; Appearance the theme and the zoom; Privacy the switch for anonymous usage; About
// the app's version, the game's build and a link to star FM Lens on GitHub. Theme, zoom and the switches apply at once. Another language or currency reloads the window (see
// `setLocale` and `setCurrency`), which the app survives connected, and the window comes back with Settings open (see
// restore.ts).

import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { appearance, setAppearance, setZoom, zoom, ZOOMS, type Appearance } from "./appearance";
import { CURRENCIES, currency, setCurrency } from "./currency";
import { currencyName, currencySymbolOf } from "./format";
import { locale, setLocale, type Locale } from "./i18n";
import { isShortcut, shortcutAria, shortcutLabel } from "./keys";
import { appText, starText, supportText, updateText } from "./labels";
import { restored, useSnapshot } from "./restore";
import { scoutCardAvailable, scoutCardOn, setScoutCardOn } from "./scoutCardSetting";
import { openRepository } from "./StarNotice";
import { Button, Dialog, DialogBody, DialogFoot, DialogHead, Input, Segmented, Select } from "./ui";
import { askToLeave } from "./useProfileEditing";
import { setUsageOn, usageOn } from "./usage";

/**
 * The flag of each language, in a box of 3:2: the Union Jack for English, as FM is British (cut to 3:2 at the sides,
 * as flag sets do), and the flags of Turkey and Spain whole. Spain's is drawn without the coat of arms, as its civil
 * flag is: at this size the arms would be a smudge.
 */
const FLAGS: Record<Locale, ReactNode> = {
  en: (
    <svg className="language-flag" viewBox="7.5 0 45 30" aria-hidden="true">
      <rect width="60" height="30" fill="#012169" />
      <path d="M0 0l60 30M60 0L0 30" stroke="#fff" strokeWidth="6" />
      <path
        d="M30 15L0 0v2.236L25.528 15zm0 0l30 15v-2.236L34.472 15zm0 0L60 0h-4.472L30 12.764zm0 0L0 30h4.472L30 17.236z"
        fill="#c8102e"
      />
      <path d="M30 0v30M0 15h60" stroke="#fff" strokeWidth="10" />
      <path d="M30 0v30M0 15h60" stroke="#c8102e" strokeWidth="6" />
    </svg>
  ),
  tr: (
    <svg className="language-flag" viewBox="0 0 90 60" aria-hidden="true">
      <rect width="90" height="60" fill="#e30a17" />
      <g fill="#fff">
        <path d="M42.675 38.021a15 15 0 1 1 0-16.042 12 12 0 1 0 0 16.042z" />
        <path d="M41.75 30l13.568-4.408-8.386 11.541V22.867l8.386 11.541z" />
      </g>
    </svg>
  ),
  es: (
    <svg className="language-flag" viewBox="0 0 3 2" aria-hidden="true">
      <rect width="3" height="2" fill="#aa151b" />
      <rect y="0.5" width="3" height="1" fill="#f1bf00" shapeRendering="crispEdges" />
    </svg>
  ),
};

/** The languages on offer, in the order of the switch, each with its own name. */
const LANGUAGES: readonly { id: Locale; name: string }[] = [
  { id: "en", name: "English" },
  { id: "tr", name: "Türkçe" },
  { id: "es", name: "Español" },
];

const THEMES: readonly Appearance[] = ["system", "light", "dark"];

/** The gear's hover text, with its shortcut: "Settings (⌘,)". */
const BUTTON_TITLE = `${appText.settingsLabel} (${shortcutLabel(",")})`;

/**
 * The gear and the window it opens. While the app is `busy` neither opens, and an open window keeps the language and
 * the currency, which reload, as they are. `details` is what About shows: the app's version and the game's build.
 * `onCheckForUpdates`, where given, adds Check for Updates to About (Windows, which has no app menu to put it in): it
 * closes the window, and the notice at the head of the page says what it found. `onSupport` opens Support FM Lens,
 * which gives focus back to the gear.
 */
export function Settings({
  busy,
  details,
  onCheckForUpdates,
  onSupport,
}: {
  busy: boolean;
  details: ReactNode;
  onCheckForUpdates?: () => void;
  onSupport: (gear: HTMLButtonElement | null) => void;
}) {
  const [open, setOpen] = useState(() => restored("settings", (value) => value === true));
  // Set once another language or currency is on its way in, so that the window opens again after the reload.
  const reopen = useRef(false);
  // Only a reload brings the window back open: the app opens without it.
  useSnapshot("settings", () => open || reopen.current, false);
  const button = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    const openSettings = (event: KeyboardEvent) => {
      if (isShortcut(event, ",")) {
        event.preventDefault();
        if (!busy) {
          setOpen(true);
        }
      }
    };
    window.addEventListener("keydown", openSettings);
    return () => window.removeEventListener("keydown", openSettings);
  }, [busy]);

  // Focus goes back to the gear once the window is gone: while it is up, it keeps focus inside (see useModal).
  const refocus = useRef(false);
  useEffect(() => {
    if (!open && refocus.current) {
      refocus.current = false;
      button.current?.focus();
    }
  }, [open]);

  const close = () => {
    refocus.current = true;
    setOpen(false);
  };

  // With edits pending in an open profile, the profile asks first, in its own footer: the window makes way for it.
  const reload = (apply: () => void) => {
    let leaving = false;
    askToLeave(() => {
      leaving = true;
      reopen.current = true;
      apply();
    });
    if (!leaving) {
      setOpen(false);
    }
  };

  return (
    <>
      <Button
        ref={button}
        className="settings-toggle"
        data-tour="settings"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-keyshortcuts={shortcutAria(",")}
        aria-label={appText.settingsLabel}
        title={BUTTON_TITLE}
        // Only dimmed (aria-disabled) while the app is busy: a disabled gear could not take focus back from its window.
        aria-disabled={busy || undefined}
        onClick={() => !busy && setOpen(true)}
      >
        <svg className="settings-gear" viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="12" cy="12" r="3" />
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
        </svg>
      </Button>
      {open && (
        <SettingsDialog
          busy={busy}
          details={details}
          onCheckForUpdates={onCheckForUpdates}
          onSupport={() => onSupport(button.current)}
          onReload={reload}
          onClose={close}
        />
      )}
    </>
  );
}

interface DialogProps {
  busy: boolean;
  details: ReactNode;
  onCheckForUpdates?: () => void;
  onSupport: () => void;
  /** Runs `apply`, which reloads the window, once leaving the open profile is settled. */
  onReload: (apply: () => void) => void;
  onClose: () => void;
}

function SettingsDialog({ busy, details, onCheckForUpdates, onSupport, onReload, onClose }: DialogProps) {
  const id = useId();
  const dialog = useRef<HTMLDivElement>(null);
  const [theme, updateTheme] = useState(appearance);
  const [scale, updateScale] = useState(zoom);
  const [sharing, updateSharing] = useState(usageOn);
  const [scoutCard, updateScoutCard] = useState(scoutCardOn);

  useEffect(() => {
    dialog.current?.focus();
  }, []);

  return (
    <Dialog labelledBy={id} onClose={onClose} closeOnBackdrop className="settings-dialog" boxRef={dialog}>
      <DialogHead>
        <h2 id={id}>{appText.settingsLabel}</h2>
      </DialogHead>

      <DialogBody>
        <section className="settings-section" aria-labelledby={`${id}-general`}>
          <h3 id={`${id}-general`}>{appText.general}</h3>
          <div className="settings-row">
            <span id={`${id}-language`}>{appText.languageLabel}</span>
            <Segmented
              className="settings-switch"
              aria-labelledby={`${id}-language`}
              segments={LANGUAGES.map(({ id: language, name }) => ({
                value: language,
                lang: language,
                label: (
                  <>
                    {FLAGS[language]}
                    {name}
                  </>
                ),
              }))}
              value={locale}
              disabled={busy}
              onPick={(language) => language !== locale && onReload(() => setLocale(language))}
            />
          </div>
          <div className="settings-row">
            <label htmlFor={`${id}-currency`}>{appText.currencyLabel}</label>
            <Select
              id={`${id}-currency`}
              className="edit-input"
              value={currency}
              disabled={busy}
              onChange={(event) => {
                const next = CURRENCIES.find((code) => code === event.target.value);
                if (next && next !== currency) {
                  onReload(() => setCurrency(next));
                }
              }}
            >
              {CURRENCIES.map((code) => (
                <option key={code} value={code}>
                  {`${currencySymbolOf(code)} ${currencyName(code)}`}
                </option>
              ))}
            </Select>
          </div>
          {scoutCardAvailable && (
            <label className="settings-usage">
              <Input
                type="checkbox"
                checked={scoutCard}
                onChange={(event) => {
                  setScoutCardOn(event.target.checked);
                  updateScoutCard(event.target.checked);
                }}
              />
              {appText.scoutCardLabel}
            </label>
          )}
        </section>

        <section className="settings-section" aria-labelledby={`${id}-appearance`}>
          <h3 id={`${id}-appearance`}>{appText.appearance}</h3>
          <div className="settings-row">
            <span id={`${id}-theme`}>{appText.theme}</span>
            <Segmented
              className="settings-switch"
              aria-labelledby={`${id}-theme`}
              segments={THEMES.map((value) => ({ value, label: appText.themes[value] }))}
              value={theme}
              onPick={(value) => {
                setAppearance(value);
                updateTheme(value);
              }}
            />
          </div>
          <div className="settings-row">
            <span id={`${id}-zoom`}>{appText.zoomLabel}</span>
            <Segmented
              className="settings-switch"
              aria-labelledby={`${id}-zoom`}
              segments={ZOOMS.map((value) => ({ value, label: `${value}%` }))}
              value={scale}
              onPick={(value) => {
                setZoom(value);
                updateScale(value);
              }}
            />
          </div>
        </section>

        <section className="settings-section" aria-labelledby={`${id}-privacy`}>
          <h3 id={`${id}-privacy`}>{appText.privacy}</h3>
          <label className="settings-usage">
            <Input
              type="checkbox"
              checked={sharing}
              onChange={(event) => {
                setUsageOn(event.target.checked);
                updateSharing(event.target.checked);
              }}
            />
            {appText.usageLabel}
          </label>
        </section>

        <section className="settings-section settings-about" aria-labelledby={`${id}-about`}>
          <h3 id={`${id}-about`}>{appText.about}</h3>
          {details}
          {onCheckForUpdates && (
            <Button
              onClick={() => {
                onClose();
                onCheckForUpdates();
              }}
            >
              {updateText.checkForUpdates}
            </Button>
          )}
          <Button onClick={() => openRepository("settings")}>{starText.button}</Button>
          <Button
            onClick={() => {
              onClose();
              onSupport();
            }}
          >
            {supportText.button}
          </Button>
        </section>
      </DialogBody>

      <DialogFoot>
        <Button variant="primary" onClick={onClose}>
          {appText.done}
        </Button>
      </DialogFoot>
    </Dialog>
  );
}
