import { Fragment, memo, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from "react";
import { changesText as pagingText, listFeedbackText as feedback } from "./labels";
import { call } from "./api";
import { layoutPixels, watchZoom } from "./appearance";
import { describeError } from "./format";
import { isShortcut, shortcutAria } from "./keys";
import { ProfilePlaceContext, type ProfilePlace } from "./profilePlace";
import { isRecord, noteChange, restored, useSnapshot } from "./restore";
import type { Yours } from "./types";
import { askToLeave } from "./useProfileEditing";
import type { Ticks } from "./useTicks";

/** Rows shown at once; the best come first. */
const ROW_LIMIT = 200;

/** Under this width the profile takes the list's place: the list's minimum beside the profile's (see PanelResizer.tsx). */
const PROFILE_ALONE_BELOW = 800;

/** Saved search, page, place and selection; older or invalid snapshots fall back to the top of the first page. */
function readList(value: unknown): { query: string; selected: number | null; offset: number; argsKey: string | null; scroll: number } {
  const given = isRecord(value) ? value : {};
  return {
    scroll: typeof given.scroll === "number" && Number.isFinite(given.scroll) && given.scroll > 0 ? given.scroll : 0,
    query: typeof given.query === "string" ? given.query : "",
    offset: Number.isSafeInteger(given.offset) && Number(given.offset) >= 0 && Number(given.offset) % ROW_LIMIT === 0 ? Number(given.offset) : 0,
    argsKey: typeof given.argsKey === "string" ? given.argsKey : null,
    selected: typeof given.selected === "number" && Number.isInteger(given.selected) ? given.selected : null,
  };
}

interface Page<Row> {
  total: number;
  rows: Row[];
  yours?: Yours;
}

/**
 * The page as read, with the rows that came back as they were kept as the objects they were: a list read again on
 * coming back to it, or after an edit, then draws only the rows that changed.
 */
function keepUnchanged<Row extends { uid: number }>(shown: Page<Row> | null, read: Page<Row>): Page<Row> {
  if (shown === null) {
    return read;
  }
  const same = (before: unknown, after: unknown) => JSON.stringify(before) === JSON.stringify(after);
  const kept = new Map(shown.rows.map((row) => [row.uid, row]));
  return {
    total: read.total,
    rows: read.rows.map((row) => {
      const before = kept.get(row.uid);
      return before !== undefined && same(before, row) ? before : row;
    }),
    yours: same(shown.yours, read.yours) ? shown.yours : read.yours,
  };
}

/** A row to show from elsewhere in the app: the list searches for `query` and opens the row with this UID. */
export interface Reveal {
  uid: number;
  query: string;
}

/** What a list tells the actions in its toolbar about itself. */
export interface ListState {
  /** The text in the search box. */
  query: string;
  /**
   * How many rows the search and the filters select: the total of the rows on show. Null until the list has them,
   * and while it is asking again after the search or the filters changed.
   */
  total: number | null;
  /** How many of them the list has rows for: the best ones (see `summary`). */
  shown: number;
  /** The best fit at your club, while the list is ranked for something and has one. */
  yours: Yours | null;
}

interface ListBrowserProps<Row extends { uid: number }> {
  /**
   * What the list is called in what is kept of the window for when it starts again (see `restore.ts`), which gives it
   * back its search text, its page, its place and its selected row: no other list has the same name.
   */
  name: string;
  /**
   * The Rust command that searches, e.g. "search_players". It takes `{ query, limit, offset, ...requestArgs }` and
   * returns a page.
   */
  command: string;
  /**
   * Arguments for the command besides `query`, `limit` and `offset`, e.g. `{ filter, order }`. They are compared by
   * value, so the list is asked again when they change however often the object is built anew.
   */
  requestArgs?: Record<string, unknown>;
  /** Changes when the game data is read again, so the list and the open profile are too. */
  version: number;
  /**
   * Every list stays mounted while another one is shown, so it keeps its query, rows and selection.
   * Only the active one is visible, takes focus when it becomes active, and shows its profile.
   */
  active: boolean;
  placeholder: string;
  /** The line beside the search box. */
  summary: (total: number, shown: number) => string;
  /** The message under an empty table. */
  empty: (query: string) => string;
  /** The filters of the list, between the search box and the table. */
  filterBar?: ReactNode;
  /** Buttons at the end of the toolbar, e.g. Mass edit; they get the search text and the total. */
  toolbarActions?: (list: ListState) => ReactNode;
  /** Under the table, e.g. the tray of the players picked for a comparison; it takes no room while it is empty. */
  footer?: ReactNode;
  /** An extra class of the table, for column rules of that list. */
  tableClass?: string;
  /** The header cells. */
  header: ReactNode;
  /** The cells of one row, with the best fit at your club while the list has one. */
  cells: (row: Row, yours: Yours | null) => ReactNode;
  /** The profile panel of the selected row, beside the table. */
  profile?: (row: Row, panel: { version: number; onClose: () => void }) => ReactNode;
  /**
   * In place of a profile, what a row holds besides its cells, in a row of its own under it: the table keeps its whole
   * width, and picking the row again folds it away. Without either, picking a row does nothing.
   */
  detail?: (row: Row) => ReactNode;
  /** A row to open, asked for elsewhere in the app; each new object is a new request. */
  reveal?: Reveal | null;
  /** Each new object empties the search box, e.g. when the list starts being compared with one player. */
  clearSearch?: object | null;
  /**
   * Ticking rows, for the toolbar's actions that take the ticked ones (see `useTicks`): a column of boxes before the
   * others, one in the header for the rows on show, and how many are ticked beside the search box. `name` is what a
   * row's box is called for assistive technology. Ticking a row does not open it.
   */
  ticking?: { ticks: Ticks; name: (row: Row) => string };
}

interface ListRowProps<Row extends { uid: number }> {
  row: Row;
  index: number;
  isSelected: boolean;
  /** One row is a Tab stop, the selected one or else the first; the arrow keys reach the others. */
  isTabStop: boolean;
  /** What picking a row opens, if anything: the profile beside the table, or the row's detail under it. */
  opens: "profile" | "detail" | null;
  rowRef: RefObject<HTMLTableRowElement | null> | undefined;
  ticks: Ticks | undefined;
  tickName: ((row: Row) => string) | undefined;
  cells: (row: Row, yours: Yours | null) => ReactNode;
  yours: Yours | null;
  /** The list is not on show. */
  hidden: boolean;
  onPick: (row: Row) => void;
  onFold: () => void;
}

function ListRowCells<Row extends { uid: number }>(props: ListRowProps<Row>) {
  const { row, index, isSelected, isTabStop, opens, rowRef, ticks, tickName, cells, yours, onPick, onFold } = props;
  return (
    <tr
      ref={rowRef}
      className={isSelected ? "selected" : undefined}
      aria-selected={opens ? isSelected : undefined}
      aria-expanded={opens === "detail" ? isSelected : undefined}
      tabIndex={isTabStop ? 0 : -1}
      onClick={() => onPick(row)}
      onKeyDown={(e) => {
        // Shift+Space ticks the row the keyboard is on, as its box does.
        if (ticks && e.key === " " && e.shiftKey) {
          e.preventDefault();
          ticks.toggle(row.uid);
          return;
        }
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onPick(row);
          return;
        }
        if (e.key === "Escape" && opens === "detail" && isSelected) {
          e.preventDefault();
          onFold();
          return;
        }
        // The rows of the list, not the detail under one.
        const rows = e.currentTarget.parentElement?.querySelectorAll(":scope > tr:not(.row-detail)");
        const to =
          e.key === "ArrowDown" ? index + 1
          : e.key === "ArrowUp" ? index - 1
          : e.key === "Home" ? 0
          : e.key === "End" ? (rows?.length ?? 0) - 1
          : null;
        const target = to === null ? null : rows?.item(to);
        if (target instanceof HTMLElement) {
          e.preventDefault();
          target.focus();
        }
      }}
    >
      {ticks && tickName && (
        // The whole cell ticks, and none of it opens the row.
        <td
          className="col-tick"
          onClick={(e) => {
            e.stopPropagation();
            if (e.target === e.currentTarget) {
              ticks.toggle(row.uid);
            }
          }}
        >
          <input
            type="checkbox"
            aria-label={feedback.tickRow(tickName(row))}
            aria-keyshortcuts="Shift+Space"
            // The table is one Tab stop: Shift+Space on a row is how the keyboard ticks it.
            tabIndex={-1}
            checked={ticks.has(row.uid)}
            onChange={() => ticks.toggle(row.uid)}
            // Space is the box's own key here, not the row's; Enter and the arrow keys stay the row's.
            onKeyDown={(e) => {
              if (e.key === " ") {
                e.stopPropagation();
              }
            }}
          />
        </td>
      )}
      {cells(row, yours)}
    </tr>
  );
}

/** A row is drawn again when what it shows changed, and not while its list is behind another: it is when it comes back. */
function sameRow<Row extends { uid: number }>(before: ListRowProps<Row>, after: ListRowProps<Row>) {
  if (after.hidden) {
    return true;
  }
  const keys = Object.keys(after) as (keyof ListRowProps<Row>)[];
  return keys.every((key) => key === "hidden" || Object.is(before[key], after[key]));
}

/** One row of the table. Picking a row draws only the rows it changes, not all of them. */
const ListRow = memo(ListRowCells, sameRow) as typeof ListRowCells;

/** A searchable table with the profile of the selected row beside it, or its detail under it. */
export function ListBrowser<Row extends { uid: number }>(props: ListBrowserProps<Row>) {
  const { command, requestArgs, version, active, placeholder, summary, empty, filterBar, toolbarActions } = props;
  const { name, footer, tableClass, header, cells, profile, detail, reveal, clearSearch = null, ticking } = props;
  // What the list held before the window started again, if it did: the search text, the UID of the row to select as
  // soon as the rows are there again, and how far down it was scrolled.
  const [start] = useState(() => restored(name, readList));
  const place = useRef(start.scroll);
  const [query, setQuery] = useState(start.query);
  const [cleared, setCleared] = useState(clearSearch);
  if (cleared !== clearSearch) {
    setCleared(clearSearch);
    if (clearSearch) {
      setQuery("");
    }
  }
  const argsKey = JSON.stringify(requestArgs ?? {});
  const [position, setPosition] = useState(() => ({ key: JSON.stringify([start.query, start.argsKey ?? argsKey]), offset: start.offset }));
  const [loading, setLoading] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const wanted = useRef(start.selected);
  const [page, setPage] = useState<Page<Row> | null>(null);
  const shownPage = useRef<Page<Row> | null>(null);
  // The search text and arguments the rows on show were asked for: their total is the list's only while those are
  // the ones in the search box and the filters now.
  const [shownFor, setShownFor] = useState<{ query: string; argsKey: string; offset: number; requestKey: string } | null>(null);
  const [failure, setFailure] = useState<{ requestKey: string; message: string } | null>(null);
  const [selected, setSelected] = useState<Row | null>(null);
  const searchInput = useRef<HTMLInputElement>(null);
  const tickShown = useRef<HTMLInputElement>(null);
  const tableWrap = useRef<HTMLDivElement>(null);
  const selectedRow = useRef<HTMLTableRowElement>(null);
  const headRow = useRef<HTMLTableRowElement>(null);
  const [availableWidth, setAvailableWidth] = useState<number | null>(null);
  const workspace = useRef<HTMLDivElement>(null);
  // Too narrow for the list beside the profile. Measured: a container query on the workspace has WebKit style the
  // whole list again each time the profile beside it changes.
  const [narrow, setNarrow] = useState(false);
  useLayoutEffect(() => {
    const box = tableWrap.current;
    const space = workspace.current;
    if (!box || !space) return;
    // WebKit container queries can retain the unscaled width under root CSS zoom.
    const measure = () => {
      setAvailableWidth(Math.floor(layoutPixels(box.getBoundingClientRect().width)));
      const style = getComputedStyle(space);
      const padding = (parseFloat(style.paddingLeft) || 0) + (parseFloat(style.paddingRight) || 0);
      const width = layoutPixels(space.getBoundingClientRect().width);
      setNarrow(width > 0 && width - padding < PROFILE_ALONE_BELOW);
    };
    measure();
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    observer?.observe(box);
    observer?.observe(space);
    const unwatch = watchZoom(measure);
    return () => { observer?.disconnect(); unwatch(); };
  }, []);
  const listWidth = availableWidth === null ? undefined
    : availableWidth > 1200 ? "wide" : availableWidth > 960 ? "medium"
    : availableWidth > 880 ? "compact" : availableWidth > 560 ? "narrow" : "small";


  // The arguments as JSON, which is how they reach the command: the effect below depends on their value.
  const pageKey = JSON.stringify([query, argsKey]);
  const offset = position.key === pageKey ? position.offset : 0;
  const requestKey = JSON.stringify([command, pageKey, offset, version, attempt]);
  const error = failure?.requestKey === requestKey ? failure.message : null;
  useSnapshot(name, () => ({
    query,
    selected: selected?.uid ?? null,
    offset,
    argsKey,
    // A list that has not shown its rows yet is still where it was left.
    scroll: page === null ? place.current : Math.round(tableWrap.current?.scrollTop ?? 0),
  }));
  useEffect(() => setPosition((current) => current.key === pageKey ? current : { key: pageKey, offset: 0 }), [pageKey]);
  const goToPage = (next: number) => {
    setPosition({ key: pageKey, offset: next });
    setAttempt((value) => value + 1);
  };
  // The arguments of the rows on show, so a new sort or filter can start at the top.
  const shownArgs = useRef(argsKey);

  // Where the open profile is scrolled to, so that it is there again on coming back to this list from another
  // section, which builds it anew. Another row's profile, or the same one closed and opened again, starts at its top.
  const profilePlace = useRef<{ uid: number; top: number } | null>(null);
  const selectedUid = selected?.uid ?? null;
  useEffect(() => {
    if (profilePlace.current?.uid !== selectedUid) {
      profilePlace.current = null;
    }
  }, [selectedUid]);
  const profilePlaceOf = useMemo<ProfilePlace | null>(
    () =>
      selectedUid === null
        ? null
        : {
            top: () => (profilePlace.current?.uid === selectedUid ? profilePlace.current.top : 0),
            note: (top) => {
              profilePlace.current = { uid: selectedUid, top };
            },
          },
    [selectedUid],
  );

  const closeProfile = useCallback(() => {
    // The panel unmounts with the focused control inside it; keep keyboard focus in the table. In a narrow window the
    // profile hides the list, so the row can take focus only once the profile is gone.
    const row = document.activeElement?.closest(".profile") ? (selectedRow.current ?? searchInput.current) : null;
    setSelected(null);
    if (row) {
      requestAnimationFrame(() => row.focus());
    }
  }, []);

  // A row asked for from elsewhere: opened at once if it is on show for that search, else once the search finds it.
  useEffect(() => {
    if (!reveal) {
      return;
    }
    const row = page?.rows.find((candidate) => candidate.uid === reveal.uid);
    if (row !== undefined && query === reveal.query) {
      setSelected(row);
      return;
    }
    setPosition({ key: "", offset: 0 });
    wanted.current = reveal.uid;
    setQuery(reveal.query);
    // Only a new request counts: the rows and search it finds are read as they are then.
  }, [reveal]);

  // Another row replaces the profile, and with it the edits pending in it: the profile asks first. A detail has no edits,
  // and picking its row again folds it away.
  const pick = (row: Row) => {
    if (detail) {
      setSelected((open) => (open?.uid === row.uid ? null : row));
    } else if (profile) {
      if (row.uid === selected?.uid) {
        setSelected(row);
      } else {
        askToLeave(() => setSelected(row));
      }
    }
  };

  // The rows keep one handler each while the list is drawn again, so only the rows that changed are (see `ListRow`).
  const latestPick = useRef(pick);
  useLayoutEffect(() => {
    latestPick.current = pick;
  });
  const onPick = useCallback((row: Row) => latestPick.current(row), []);
  const onFold = useCallback(() => setSelected(null), []);

  useEffect(() => {
    // Keep hidden lists mounted for navigation state, but defer their reads until opened.
    // In particular, building the stadium index must not delay the first player search.
    if (!active) return;
    let cancelled = false;
    setLoading(true);
    const args: Record<string, unknown> = JSON.parse(argsKey);
    // Typing in the search box or a filter waits a little, so a burst of keys makes one request.
    // A list nobody has touched yet loads at once.
    const untouched = query === "" && argsKey === "{}";
    const timer = setTimeout(
      async () => {
        try {
          const read = await call<Page<Row>>(command, { ...args, query, limit: ROW_LIMIT, offset });
          if (!cancelled) {
            if (offset > 0 && offset >= read.total) {
              setPosition({ key: pageKey, offset: Math.max(0, Math.floor((read.total - 1) / ROW_LIMIT) * ROW_LIMIT) });
              return;
            }
            const result = keepUnchanged(shownPage.current, read);
            shownPage.current = result;
            setLoading(false);
            setPage(result);
            setShownFor({ query, argsKey, offset, requestKey });
            setFailure(null);
            // The open profile shows its row as read now: after an edit, the values written.
            setSelected((open) => (open === null ? null : (result.rows.find((row) => row.uid === open.uid) ?? open)));
            if (shownArgs.current !== `${argsKey}:${query}:${offset}`) {
              // A new sort or filter starts at the top; reading the same list again keeps its place.
              shownArgs.current = `${argsKey}:${query}:${offset}`;
              tableWrap.current?.scrollTo({ top: 0 });
            }
            // The first rows decide: the row that was selected before the language was switched is selected again if
            // they have it, and not later, when the user has moved on.
            const uid = wanted.current;
            if (uid !== null) {
              wanted.current = null;
              const row = result.rows.find((candidate) => candidate.uid === uid);
              if (row !== undefined) {
                setSelected(row);
              }
            }
          }
        } catch (e) {
          if (!cancelled) {
            setLoading(false);
            setFailure({ requestKey, message: describeError(e) });
          }
        }
      },
      untouched ? 0 : 150,
    );
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [command, query, argsKey, version, active, offset, pageKey, attempt, requestKey]);

  useEffect(() => {
    if (!active) {
      return;
    }
    searchInput.current?.focus();
    // ⌘F goes to the search box, with its text selected so that typing replaces it.
    const find = (event: KeyboardEvent) => {
      if (isShortcut(event, "f")) {
        event.preventDefault();
        searchInput.current?.focus();
        searchInput.current?.select();
      }
    };
    window.addEventListener("keydown", find);
    return () => window.removeEventListener("keydown", find);
  }, [active]);

  // The count names the table for assistive technology.
  const countId = useId();

  // The row Tab reaches in the table.
  const tabStop = page?.rows.some((row) => row.uid === selected?.uid) ? selected?.uid : page?.rows[0]?.uid;

  const settled = page !== null && shownFor?.requestKey === requestKey && !loading;
  const searching = !settled && error === null;
  // The same list read again, after an edit or on coming back to its section, keeps the rows it has until the new ones
  // are there, and with them its place: an empty table would scroll back to its top.
  const shownRows =
    page !== null &&
    (settled ||
      (error === null && shownFor?.query === query && shownFor.argsKey === argsKey && shownFor.offset === offset));
  const list: ListState = {
    query,
    total: settled ? page.total : null,
    shown: settled ? page.rows.length : 0,
    // The rows on show keep their mark while the list is read again.
    yours: (shownRows && page.yours) || null,
  };

  // Back where the list was scrolled to before the window started again, once the rows it had then are drawn.
  useLayoutEffect(() => {
    if (!shownRows || place.current === 0) {
      return;
    }
    if (query === start.query && offset === start.offset) {
      tableWrap.current?.scrollTo({ top: place.current });
    }
    place.current = 0;
  }, [shownRows, query, offset, start]);

  // The rows on show, for the box in the header: ticked when all of them are, and half-ticked when only some are.
  const ticks = ticking?.ticks;
  const shownUids = settled ? page.rows.map((row) => row.uid) : [];
  const tickedShown = ticks ? shownUids.filter((uid) => ticks.has(uid)).length : 0;
  const allTicked = shownUids.length > 0 && tickedShown === shownUids.length;
  const someTicked = tickedShown > 0 && !allTicked;
  // After every render: the box is there only while rows can be ticked.
  useEffect(() => {
    if (tickShown.current) {
      tickShown.current.indeterminate = someTicked;
    }
  });
  const ticked = ticks?.uids.length ?? 0;

  // A hidden list has no profile open: its window-wide Escape handler must not fire.
  const showProfile = active && selected !== null && profile !== undefined;
  const className = ["workspace", showProfile && "with-profile", narrow && "narrow", !active && "inactive"].filter(Boolean).join(" ");

  return (
    <div className={className} ref={workspace}>
      <section className="players">
        <div className="toolbar" data-tour={active ? "search" : undefined}>
          <label className="search">
            <svg viewBox="0 0 20 20" aria-hidden="true">
              <circle cx="8.5" cy="8.5" r="5.5" />
              <path d="m13 13 4.5 4.5" />
            </svg>
            <input
              ref={searchInput}
              value={query}
              onChange={(e) => setQuery(e.currentTarget.value)}
              placeholder={placeholder}
              aria-label={placeholder}
              aria-keyshortcuts={shortcutAria("f")}
              spellCheck={false}
            />
          </label>
          <span className="count" id={countId} role="status">{shownRows ? summary(page.total, page.total) : ""}</span>
          {ticks && (
            <span className="ticked">
              {/* A live region that is always there, so that the count is read out as rows are ticked. */}
              <span role="status">{ticked > 0 ? feedback.ticked(ticked) : ""}</span>
              {ticked > 0 && (
                <button
                  type="button"
                  onClick={() => {
                    ticks.clear();
                    // The button goes with the count: focus stays with the ticking, or goes to the search box where
                    // the list is too narrow to show its boxes.
                    const box = tickShown.current;
                    (box && box.getClientRects().length > 0 ? box : searchInput.current)?.focus();
                  }}
                >
                  {feedback.clearTicks}
                </button>
              )}
            </span>
          )}
          {toolbarActions?.(list)}
        </div>
        {filterBar}
        {error && <div className="banner" role="alert">{error} <button type="button" onClick={() => setAttempt((value) => value + 1)}>{feedback.retry}</button></div>}

        <div
          className="table-wrap"
          data-list-width={listWidth}
          aria-busy={searching}
          ref={tableWrap}
          data-tour={active ? "list" : undefined}
          // How far down the list is goes into what is kept for the next start.
          onScroll={noteChange}
        >
          {/* A grid: the rows are picked with the arrow keys and Enter, and the picked one is selected. */}
          <table
            className={["grid", tableClass, ticks && "ticking", !profile && !detail && "static"].filter(Boolean).join(" ")}
            role="grid"
            aria-label={shownRows ? summary(page.total, page.total) : error ? feedback.failed : feedback.searching}
          >
            <thead>
              <tr ref={headRow}>
                {ticks && (
                  <th className="col-tick">
                    <input
                      ref={tickShown}
                      type="checkbox"
                      aria-label={feedback.tickShown}
                      title={feedback.tickShown}
                      checked={allTicked}
                      disabled={shownUids.length === 0}
                      onChange={(e) => ticks.setAll(shownUids, e.currentTarget.checked)}
                    />
                  </th>
                )}
                {header}
              </tr>
            </thead>
            <tbody>
              {shownRows && page.rows.map((row, index) => {
                const isSelected = row.uid === selected?.uid;
                return (
                  <Fragment key={row.uid}>
                    <ListRow
                      row={row}
                      index={index}
                      isSelected={isSelected}
                      isTabStop={row.uid === tabStop}
                      opens={detail ? "detail" : profile ? "profile" : null}
                      rowRef={isSelected ? selectedRow : undefined}
                      ticks={ticks}
                      tickName={ticking?.name}
                      cells={cells}
                      yours={list.yours}
                      hidden={!active}
                      onPick={onPick}
                      onFold={onFold}
                    />
                    {detail && isSelected && (
                      <tr className="row-detail">
                        {/* Only a picked row has one, so the head is there to count the columns of. */}
                        <td colSpan={headRow.current?.cells.length ?? 1}>{detail(row)}</td>
                      </tr>
                    )}
                  </Fragment>
                );
              })}
            </tbody>
          </table>
          {searching && !shownRows && <p className="empty" role="status">{feedback.searching}</p>}
          {settled && page && page.rows.length === 0 && <p className="empty">{empty(query)}</p>}
        </div>
        {page && page.total > ROW_LIMIT && (
          <div className="pager-bar">
            <div className="pager" role="group" aria-label={pagingText.pages}>
              <button type="button" disabled={!settled || (shownFor?.offset ?? 0) === 0}
                onClick={() => goToPage(Math.max(0, (shownFor?.offset ?? 0) - ROW_LIMIT))}>
                {pagingText.previous}
              </button>
              <span className="pager-range" role="status">
                {settled ? pagingText.range((shownFor?.offset ?? 0) + 1, (shownFor?.offset ?? 0) + page.rows.length, page.total) : ""}
              </span>
              <button type="button" disabled={!settled || (shownFor?.offset ?? 0) + page.rows.length >= page.total}
                onClick={() => goToPage((shownFor?.offset ?? 0) + ROW_LIMIT)}>
                {pagingText.next}
              </button>
            </div>
          </div>
        )}
        {footer}
      </section>

      {showProfile && (
        <ProfilePlaceContext.Provider key={selected.uid} value={profilePlaceOf}>
          {profile?.(selected, { version, onClose: closeProfile })}
        </ProfilePlaceContext.Provider>
      )}
    </div>
  );
}
