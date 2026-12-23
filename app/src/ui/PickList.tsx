// A list to pick one row from: the clubs a player can move to, the people a row can be pointed at, the board of a club.
// One row is highlighted; the arrow keys move the highlight and Enter picks it, as a click on a row does. SearchList
// has a search box over the rows, which keeps focus while the arrows move; PickList is the rows alone, and takes focus
// itself. Both show what `useSearch` holds, which lives in the screen, so that what was typed and found is still there
// when the list comes back after a pick.

import {
  useEffect,
  useId,
  useRef,
  useState,
  type Dispatch,
  type KeyboardEvent,
  type ReactNode,
  type RefObject,
  type SetStateAction,
} from "react";
import { describeError } from "../format";
import { cx } from "./cx";
import { SearchBox } from "./SearchBox";

/** How long a search waits after the last key, so that a burst of keys asks the game once. */
const SEARCH_DELAY = 150;

/** What a search came back with. */
export interface Found<T> {
  rows: T[];
  /** How many rows there are in all, where that can be more than `rows` holds. */
  total?: number;
}

export interface Search<T> {
  query: string;
  setQuery: (query: string) => void;
  /** The rows on show: until the search has answered for what is typed, the last ones. */
  rows: T[];
  /** How many more rows there are than those on show. */
  more: number;
  /** Why the search found nothing, if it failed. */
  error: string | null;
  /** Whether the search has answered at all, and whether it has for what is typed now. */
  answered: boolean;
  settled: boolean;
  /** The row Enter picks. */
  active: number;
  setActive: Dispatch<SetStateAction<number>>;
}

/**
 * Asks `read` for the rows a moment after the last key, while `searching`. An answer that comes after the text changed,
 * or once the search has stopped, is dropped. Keep `read` the same from render to render (`useCallback`): a new one
 * asks again.
 */
export function useSearch<T>(read: (query: string) => Promise<Found<T>>, searching = true): Search<T> {
  const [query, setQuery] = useState("");
  const [answer, setAnswer] = useState<{ query: string; found: Found<T>; error: string | null } | null>(null);
  const [active, setActive] = useState(0);

  useEffect(() => {
    if (!searching) {
      return;
    }
    let cancelled = false;
    const settle = (found: Found<T>, error: string | null) => {
      if (!cancelled) {
        setAnswer({ query, found, error });
        setActive(0);
      }
    };
    const timer = setTimeout(
      () => {
        read(query).then(
          (found) => settle(found, null),
          (e) => settle({ rows: [] }, describeError(e)),
        );
      },
      // The first look needs no wait.
      query === "" ? 0 : SEARCH_DELAY,
    );
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [read, searching, query]);

  const rows = answer?.found.rows ?? [];
  return {
    query,
    setQuery,
    rows,
    more: Math.max(0, (answer?.found.total ?? 0) - rows.length),
    error: answer?.error ?? null,
    answered: answer !== null,
    settled: answer !== null && answer.query === query,
    active,
    setActive,
  };
}

/** What the list says under its rows, in a live region. */
export interface PickListText {
  searching: string;
  failed: (error: string) => string;
  empty: (query: string) => string;
  more?: (count: number) => string;
}

export interface PickListProps<T> {
  search: Search<T>;
  /** The list's name for assistive technology. */
  label: string;
  text: PickListText;
  optionKey: (row: T) => string | number;
  /** Draws a row. */
  children: (row: T) => ReactNode;
  onPick: (row: T) => void;
  /** Whether a pick is being written: the rows are dimmed for assistive technology, and a search box is read-only. */
  busy?: boolean;
  /** Whether the list can be long: its box then keeps one height, and the rows scroll in it. */
  scrolls?: boolean;
}

/** The keys of a list: the arrows move the highlight and Enter picks, and Space too where nothing is typed. */
function useOptionKeys<T>(
  { rows, settled, active, setActive }: Search<T>,
  list: RefObject<HTMLUListElement | null>,
  onPick: (row: T) => void,
  typing: boolean,
) {
  // Set when a key moved the highlight, so that the row it reached scrolls into view; the mouse is not followed.
  const keyboardMoved = useRef(false);

  useEffect(() => {
    if (keyboardMoved.current) {
      keyboardMoved.current = false;
      list.current?.children[active]?.scrollIntoView?.({ block: "nearest" });
    }
  }, [active, list]);

  return (event: KeyboardEvent<HTMLElement>) => {
    if (event.nativeEvent.isComposing) {
      return;
    }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      // The arrows move through the rows, not the caret.
      event.preventDefault();
      if (rows.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        keyboardMoved.current = true;
        setActive((index) => (index + step + rows.length) % rows.length);
      }
    } else if (event.key === "Enter" || (event.key === " " && !typing)) {
      event.preventDefault();
      const row = rows[active];
      // Until the search has answered for what is typed the rows are the last ones: Enter leaves them alone.
      if (settled && row !== undefined) {
        onPick(row);
      }
    }
  };
}

interface ResultsProps<T> extends PickListProps<T> {
  base: string;
  list: RefObject<HTMLUListElement | null>;
  /** The keys, where the list takes focus itself. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
}

/** The id of the highlighted row, or none while there are no rows. */
const activeId = <T,>(base: string, { rows, active }: Search<T>) => (rows.length > 0 ? `${base}-option-${active}` : undefined);

/** The rows in their box, which keeps the room of a full list so that a dialog does not jump as results come and go. */
function Results<T>({ search, label, text, optionKey, children, onPick, busy, scrolls, base, list, onKeyDown }: ResultsProps<T>) {
  const { query, rows, more, error, answered, settled, active } = search;
  const failed = settled && error !== null;
  const note = !answered
    ? text.searching
    : !settled
      ? ""
      : error !== null
        ? text.failed(error)
        : rows.length === 0
          ? text.empty(query)
          : more > 0 && text.more
            ? text.more(more)
            : "";

  return (
    <div className={cx("pick-list", scrolls && "scrolls")} aria-busy={!settled || undefined}>
      <ul
        ref={list}
        id={`${base}-options`}
        className="pick-options"
        role="listbox"
        aria-label={label}
        tabIndex={onKeyDown && 0}
        aria-activedescendant={onKeyDown && activeId(base, search)}
        onKeyDown={onKeyDown}
      >
        {rows.map((row, index) => (
          <li
            key={optionKey(row)}
            id={`${base}-option-${index}`}
            className={cx("pick-option", index === active && "active")}
            role="option"
            aria-selected={index === active}
            aria-disabled={busy || undefined}
            // Focus stays where it is: a click only picks.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => onPick(row)}
          >
            {children(row)}
          </li>
        ))}
      </ul>
      {/* Always there, so that it is read out when it fills. */}
      <p className={cx("pick-note", failed && "error")} role="status">
        {note}
      </p>
    </div>
  );
}

/** The rows alone. `listRef` is the list, for a screen that moves focus to it. */
export function PickList<T>({ listRef, ...props }: PickListProps<T> & { listRef?: RefObject<HTMLUListElement | null> }) {
  const base = useId();
  const own = useRef<HTMLUListElement>(null);
  const list = listRef ?? own;
  const onKeyDown = useOptionKeys(props.search, list, props.onPick, false);
  return <Results {...props} base={base} list={list} onKeyDown={onKeyDown} />;
}

export interface SearchListProps<T> extends PickListProps<T> {
  /** The search box: its name for assistive technology, and its placeholder. */
  searchLabel: string;
  placeholder: string;
  /** The search box, for a screen that moves focus to it. */
  inputRef?: RefObject<HTMLInputElement | null>;
}

/** A search box over the rows it finds. */
export function SearchList<T>({ searchLabel, placeholder, inputRef, ...props }: SearchListProps<T>) {
  const base = useId();
  const list = useRef<HTMLUListElement>(null);
  const { search, busy, onPick } = props;
  const onKeyDown = useOptionKeys(search, list, onPick, true);
  return (
    <>
      <SearchBox
        ref={inputRef}
        boxClassName="pick-search"
        role="combobox"
        aria-label={searchLabel}
        aria-autocomplete="list"
        aria-expanded={search.rows.length > 0}
        aria-controls={`${base}-options`}
        aria-activedescendant={activeId(base, search)}
        value={search.query}
        placeholder={placeholder}
        autoComplete="off"
        // Read-only, not disabled, while a pick is written: focus stays here for the next try if it fails.
        readOnly={busy}
        onChange={(event) => search.setQuery(event.currentTarget.value)}
        onKeyDown={onKeyDown}
      />
      <Results {...props} base={base} list={list} />
    </>
  );
}
