// The notice at the head of the page after connecting to a save in which attributes or clubs' money were frozen
// before: what is frozen again, and what waits until FM Lens can write to this version of the game.

import { appText, profileText } from "./labels";
import type { Refrozen } from "./types";
import { IconButton } from "./ui";

const text = appText.refrozen;

/** Most names the notice lists of each kind; it counts the rest. */
const NAMES_SHOWN = 5;

const names = (all: string[]) => {
  const list = all.map((name) => name || profileText.unknownName);
  return list.length > NAMES_SHOWN
    ? `${list.slice(0, NAMES_SHOWN).join(", ")} ${text.more(list.length - NAMES_SHOWN)}`
    : list.join(", ");
};

/** What connecting froze again, by name, and how many wait; it stays until it is dismissed. */
export function FrozenNotice({ refrozen, onDismiss }: { refrozen: Refrozen; onDismiss: () => void }) {
  const people = [...refrozen.players, ...refrozen.staff];
  const guarded = refrozen.protected ?? [];
  const again = people.length + refrozen.clubs.length + guarded.length > 0;
  return (
    <div className="frozen-notice">
      <div className="compatibility-text">
        <strong>{again ? text.title : text.waitingTitle}</strong>
        {people.length > 0 && <p>{text.players(names(people))}</p>}
        {refrozen.clubs.length > 0 && <p>{text.clubs(names(refrozen.clubs))}</p>}
        {guarded.length > 0 && <p>{text.protected(names(guarded))}</p>}
        {refrozen.waiting > 0 && <p>{text.waiting(refrozen.waiting)}</p>}
      </div>
      <IconButton label={text.dismiss} title={text.dismiss} onClick={onDismiss}>
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <path d="m5 5 10 10M15 5 5 15" />
        </svg>
      </IconButton>
    </div>
  );
}
