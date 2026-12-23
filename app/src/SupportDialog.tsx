// Support FM Lens: the window the foot of the app, Settings and the Help menu open. It shows Ko-fi's own panel, so
// saying thanks never leaves the app. Ko-fi takes the payment: FM Lens sees none of it.

import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useId, useRef } from "react";
import { appText, supportText } from "./labels";
import { Button, Dialog, DialogBody, DialogFoot, DialogHead } from "./ui";

const text = supportText;

/** FM Lens's page on Ko-fi (allowed in capabilities/default.json, and framed under tauri.conf.json's frame-src). */
const PAGE = "https://ko-fi.com/dejman";
/** The page's panel alone, which Ko-fi makes to be framed. */
const PANEL = `${PAGE}/?hidefeed=true&widget=true&embed=true&preview=true`;

/** Which button opened the window. */
export type SupportSource = "footer" | "settings" | "menu";

export function SupportDialog({ onClose }: { onClose: () => void }) {
  const id = useId();
  const dialog = useRef<HTMLDivElement>(null);

  useEffect(() => {
    dialog.current?.focus();
  }, []);

  return (
    <Dialog labelledBy={id} onClose={onClose} closeOnBackdrop className="support-dialog" boxRef={dialog}>
      <DialogHead>
        <h2 id={id}>{text.title}</h2>
      </DialogHead>
      <DialogBody>
        <iframe
          className="support-panel"
          src={PANEL}
          title={text.title}
          tabIndex={0}
          // What a payment form needs, and no more: the panel cannot take over this window, save a file or raise a dialog.
          sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox"
        />
      </DialogBody>
      <DialogFoot>
        <Button
          onClick={() => {
            openUrl(PAGE).catch(() => {
              // Nothing to fall back on: the panel stays where it is.
            });
          }}
        >
          {text.browser}
        </Button>
        <Button variant="primary" onClick={onClose}>
          {appText.done}
        </Button>
      </DialogFoot>
    </Dialog>
  );
}
