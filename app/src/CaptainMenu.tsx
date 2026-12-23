// The menu at the end of a row of the squad table: Make captain and Make vice-captain for the player of that row.

import { useContext } from "react";
import { squadText as text } from "./labels";
import type { CaptainRole } from "./types";
import { DropMenu, MenuItem } from "./ui";
import { EditorContext } from "./useProfileEditing";

interface CaptainMenuProps {
  /** The player's name, which names the button. */
  name: string;
  /** The role he holds, which the menu does not offer again. */
  holds: CaptainRole | null;
  /** Whether the game can be written to: without it the button is dimmed, and says why. */
  editable: boolean;
  /** Whether a change is under way: the menu waits for it. */
  busy: boolean;
  onPick: (role: CaptainRole) => void;
}

/** The button of a row and, once it is pressed, its menu. */
export function CaptainMenu({ name, holds, editable, busy, onPick }: CaptainMenuProps) {
  const { readOnlyNote } = useContext(EditorContext);

  return (
    <DropMenu
      icon
      align="end"
      className="squad-menu-toggle"
      label={
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <path d="M4 10h.01M10 10h.01M16 10h.01" />
        </svg>
      }
      menuLabel={text.menuLabel(name)}
      title={editable ? text.menuTitle : readOnlyNote}
      disabled={!editable}
      busy={busy}
    >
      {(close) => {
        const pick = (role: CaptainRole) => {
          close();
          onPick(role);
        };
        return (
          <>
            {holds !== "captain" && <MenuItem onClick={() => pick("captain")}>{text.makeCaptain}</MenuItem>}
            {holds !== "viceCaptain" && <MenuItem onClick={() => pick("viceCaptain")}>{text.makeViceCaptain}</MenuItem>}
          </>
        );
      }}
    </DropMenu>
  );
}
