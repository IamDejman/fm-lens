// The dialog that changes the entries of one of a person's lists, each a name and a number: how strongly he favours or
// dislikes each person and club, or how well he speaks each language. Each row's number can be saved, or the row
// removed, or, where the list allows it, the row pointed at another club or person found by a search, or another row
// added the same way. Each change is written at once, logged like any change and undone from the Changes view.

import { Fragment, useCallback, useContext, useEffect, useId, useRef, useState, type ReactNode } from "react";
import { RangeHint } from "./EditControls";
import { describeError, formatNumber } from "./format";
import { editText, listText, tieText } from "./labels";
import {
  Banner,
  Button,
  Dialog,
  DialogBody,
  DialogFoot,
  DialogHead,
  Input,
  SearchList,
  useSearch,
  type PickListText,
} from "./ui";
import { EditorContext } from "./useProfileEditing";

/** One entry of the list: its place in the list as the game holds it, its name, and its number. */
export interface ValueRow {
  index: number;
  name: string;
  /** What the row shows for the name, where that is more than the name: a club's logo beside it, say. */
  label?: ReactNode;
  /** A line under the name, where the game treats the row's number in its own way. */
  note?: string;
  value: number;
  /** How the row is pointed at another club or person, where the list allows it. */
  replace?: Replacement;
}

/** One club or person a row can be pointed at, as the search found it. */
export interface ReplacementOption {
  key: string;
  label: ReactNode;
  /** Points the row at this one. */
  choose: () => Promise<unknown>;
}

/** The search that finds what a row can be pointed at. */
export interface Replacement {
  /** The search box's placeholder, and its name for assistive technology. */
  label: string;
  /** What `query` finds; for an empty one, a first few to pick from. */
  search: (query: string) => Promise<ReplacementOption[]>;
}

/** The rows under one heading; no heading for a list of one kind. */
export interface ValueSection {
  key: string;
  heading: string | null;
  rows: ValueRow[];
  /** How another row is added under the heading, where the list allows it; the section then shows without rows too. */
  add?: Replacement;
}

/**
 * The search on show in place of the rows: what it finds, the heading over it, none for a list of one kind, and the
 * button it was opened from.
 */
interface Search {
  heading: string | null;
  replacement: Replacement;
  from: string;
}

interface ValueListDialogProps {
  title: string;
  /** Whose list: the person's name. */
  who: string;
  sections: ValueSection[];
  /** The numbers the editor writes. */
  least: number;
  most: number;
  /** The number input of a row, for assistive technology. */
  inputLabel: (name: string) => string;
  /** Writes the number `value` to the row at `index`, or takes the row out. */
  save: (index: number, value: number) => Promise<unknown>;
  remove: (index: number) => Promise<unknown>;
  /** The list as last read: a new one, read after a write, ends that write. */
  list: unknown;
  onClose: () => void;
}

const SEARCH_TEXT: PickListText = {
  searching: listText.searching,
  failed: listText.searchFailed,
  empty: listText.noMatch,
};

/**
 * The search box that finds what a row can be pointed at, and its results: the arrows move through them, and Enter or
 * a click picks one.
 */
export function ReplaceSearch({
  replacement,
  busy,
  onPick,
}: {
  replacement: Replacement;
  busy: boolean;
  onPick: (option: ReplacementOption) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const { search: find } = replacement;
  const search = useSearch(useCallback(async (query: string) => ({ rows: await find(query) }), [find]));

  useEffect(() => {
    input.current?.focus();
  }, []);

  return (
    <SearchList
      search={search}
      searchLabel={replacement.label}
      placeholder={replacement.label}
      inputRef={input}
      label={replacement.label}
      text={SEARCH_TEXT}
      optionKey={(option) => option.key}
      busy={busy}
      onPick={onPick}
    >
      {(option) => option.label}
    </SearchList>
  );
}

/**
 * The rows with the controls that change them: a number and its Save, Replace where the row takes it, and Remove, and
 * under a heading that takes it, Add. A write keeps every control busy until the profile has read the game again; then
 * the dialog shows the rows the game holds. Replace and Add swap the rows for a search, until one is picked or Back is
 * pressed.
 */
export function ValueListDialog({
  title,
  who,
  sections,
  least,
  most,
  inputLabel,
  save,
  remove,
  list,
  onClose,
}: ValueListDialogProps) {
  const { onEdited } = useContext(EditorContext);
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const dialog = useRef<HTMLDivElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  const alive = useRef(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The numbers typed, by the index of the row; the others show the game's.
  const [typed, setTyped] = useState<Partial<Record<number, string>>>({});
  // The search for what a row is pointed at, or for what is added, while it is on show.
  const [search, setSearch] = useState<Search | null>(null);

  const back = () => setSearch(null);

  useEffect(() => {
    alive.current = true;
    closeButton.current?.focus();
    return () => {
      alive.current = false;
    };
  }, []);

  // The control that had focus when a write began: it is disabled while the write runs, which takes focus away.
  const focused = useRef<HTMLElement | null>(null);

  // The profile has read the game again: the numbers are the game's, and the controls take changes again.
  useEffect(() => {
    setBusy(false);
    setTyped({});
    setSearch(null);
  }, [list]);

  // When the search goes, by Back or by the write of a pick, focus goes back to the button it was opened from. This
  // runs before the effect below, which then has nothing left to do.
  const openedFrom = useRef<string | null>(null);
  useEffect(() => {
    if (search !== null) {
      openedFrom.current = search.from;
      return;
    }
    const from = openedFrom.current;
    if (from === null) {
      return;
    }
    openedFrom.current = null;
    focused.current = null;
    (document.getElementById(from) ?? closeButton.current)?.focus();
  }, [search]);

  // Focus goes back to the control that had it, or to Close when that control went with the row it removed.
  useEffect(() => {
    const control = focused.current;
    if (busy || control === null) {
      return;
    }
    focused.current = null;
    (control.isConnected ? control : closeButton.current)?.focus();
  }, [busy]);

  /** The number typed, or null where it is not a whole number the editor writes. */
  const numberOf = (text: string): number | null => {
    const value = Number(text.trim());
    return text.trim() !== "" && Number.isInteger(value) && value >= least && value <= most ? value : null;
  };

  const write = async (change: () => Promise<unknown>) => {
    if (busy) {
      return;
    }
    focused.current = dialog.current?.contains(document.activeElement) ? (document.activeElement as HTMLElement) : null;
    setBusy(true);
    setError(null);
    try {
      await change();
      // The game has changed: the lists, the profile and the change log read it again.
      onEdited();
    } catch (e) {
      if (alive.current) {
        setError(describeError(e));
        setBusy(false);
      }
    }
  };

  const row = (entry: ValueRow) => {
    const { index, name, label, note, value, replace } = entry;
    const text = typed[index] ?? String(value);
    const next = numberOf(text);
    const changed = next !== null && next !== value;
    const saveRow = () => next !== null && void write(() => save(index, next));
    return (
      <li key={index} className="tie-row clause-row">
        <span className="tie-target">
          {label ?? name}
          {note !== undefined && (
            <span id={id(`note-${index}`)} className="tie-note">
              {note}
            </span>
          )}
        </span>
        <Input
          type="text"
          inputMode="numeric"
          autoComplete="off"
          className="clause-condition"
          aria-label={inputLabel(name)}
          aria-describedby={note === undefined ? id("range") : `${id("range")} ${id(`note-${index}`)}`}
          aria-invalid={next === null || undefined}
          title={next === null ? editText.invalid(least, most) : undefined}
          value={text}
          disabled={busy}
          onChange={(e) => {
            const typedText = e.currentTarget.value;
            setTyped((all) => ({ ...all, [index]: typedText }));
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && changed) {
              saveRow();
            }
          }}
        />
        <Button disabled={busy || !changed} onClick={saveRow}>
          {listText.save}
        </Button>
        {replace !== undefined && (
          <Button
            id={id(`replace-${index}`)}
            disabled={busy}
            title={listText.replaceTitle(name)}
            onClick={() =>
              setSearch({ heading: listText.insteadOf(name), replacement: replace, from: id(`replace-${index}`) })
            }
          >
            {listText.replace}
          </Button>
        )}
        <Button
          disabled={busy}
          title={tieText.removeTitle(name)}
          onClick={() => void write(() => remove(index))}
        >
          {tieText.remove}
        </Button>
      </li>
    );
  };

  // A click beside the dialog does nothing, and keeps focus where it is. Escape leaves the search before it closes the
  // dialog.
  return (
    <Dialog
      labelledBy={id("title")}
      describedBy={id("who")}
      onClose={search === null ? onClose : back}
      canClose={!busy}
      busy={busy}
      className="move-dialog ties-dialog"
      boxRef={dialog}
    >
      <DialogHead>
        <h2 id={id("title")}>{title}</h2>
        <p id={id("who")} className="move-player">
          {who}
        </p>
        {/* Every row takes the same numbers: one hint says them for all, while the rows are on show. */}
        {search === null && <RangeHint id={id("range")} min={formatNumber(least)} max={formatNumber(most)} />}
      </DialogHead>

      <DialogBody>
        {search !== null ? (
          <section
            className="move-section"
            aria-labelledby={search.heading === null ? undefined : id("search")}
            aria-label={search.heading === null ? search.replacement.label : undefined}
          >
            {search.heading !== null && <h3 id={id("search")}>{search.heading}</h3>}
            <ReplaceSearch
              replacement={search.replacement}
              busy={busy}
              onPick={(option) => void write(option.choose)}
            />
          </section>
        ) : (
          sections.map((section) => {
            const { key, heading, rows, add } = section;
            if (rows.length === 0 && add === undefined) {
              return null;
            }
            const list = rows.length > 0 && <ul className="tie-rows">{rows.map(row)}</ul>;
            const adder = add !== undefined && (
              <div className="tie-row">
                <Button
                  id={id(`add-${key}`)}
                  disabled={busy}
                  title={listText.addTo(heading ?? title)}
                  onClick={() => setSearch({ heading, replacement: add, from: id(`add-${key}`) })}
                >
                  {tieText.add}
                </Button>
              </div>
            );
            return heading === null ? (
              <Fragment key={key}>
                {list}
                {adder}
              </Fragment>
            ) : (
              <section key={key} className="move-section" aria-labelledby={id(key)}>
                <h3 id={id(key)}>{heading}</h3>
                {list}
                {adder}
              </section>
            );
          })
        )}
      </DialogBody>

      <div className="ties-status" role="status">
        {busy ? tieText.working : ""}
      </div>
      {error !== null && (
        <Banner className="move-error" role="alert">
          {error}
        </Banner>
      )}

      <DialogFoot>
        <Button ref={closeButton} disabled={busy} onClick={search === null ? onClose : back}>
          {search === null ? tieText.close : listText.back}
        </Button>
      </DialogFoot>
    </Dialog>
  );
}
