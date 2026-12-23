// The tabs that switch what a panel shows: the parts of a profile, under its header.

import { useRef, type KeyboardEvent, type ReactNode } from "react";
import { Button } from "./Button";

export interface TabsProps<T extends string> {
  tabs: readonly T[];
  tab: T;
  /** The start of the ids of the tabs, which the panel they open names itself by (see `PanelIds` in ProfileParts). */
  base: string;
  label: string;
  names: Record<T, string>;
  /** Why a tab can't be opened now, as its hover text; undefined while it can. */
  locked?: (tab: T) => string | undefined;
  onSelect: (tab: T) => void;
  /** At the end of the row: a tool for the open tab. */
  end?: ReactNode;
}

/** A row of tabs, one of them open. The arrow keys move between them. */
export function Tabs<T extends string>({
  tabs,
  tab,
  base,
  label,
  names,
  locked,
  onSelect,
  end,
}: TabsProps<T>) {
  const buttons = useRef<Partial<Record<T, HTMLButtonElement | null>>>({});
  const offered = tabs.filter((id) => locked?.(id) === undefined);

  const keyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const at = offered.indexOf(tab);
    const target =
      event.key === "ArrowRight"
        ? offered[(at + 1) % offered.length]
        : event.key === "ArrowLeft"
          ? offered[(at - 1 + offered.length) % offered.length]
          : event.key === "Home"
            ? offered[0]
            : event.key === "End"
              ? offered[offered.length - 1]
              : undefined;
    if (target !== undefined) {
      event.preventDefault();
      onSelect(target);
      buttons.current[target]?.focus();
    }
  };

  return (
    <div className="tab-bar">
      <div className="tab-list" role="tablist" aria-label={label} onKeyDown={keyDown}>
        {tabs.map((id) => {
          const lockedTitle = locked?.(id);
          return (
            <Button
              key={id}
              ref={(button) => {
                buttons.current[id] = button;
              }}
              role="tab"
              id={`${base}-${id}`}
              className="tab-pill"
              aria-selected={id === tab}
              aria-controls={`${base}-panel`}
              // Only the tab that is open is a Tab stop; the arrow keys reach the others.
              tabIndex={id === tab ? 0 : -1}
              disabled={lockedTitle !== undefined}
              title={lockedTitle}
              onClick={() => onSelect(id)}
            >
              {names[id]}
            </Button>
          );
        })}
      </div>
      {end}
    </div>
  );
}
