// The bonuses and clauses of a player's contract, in the Contract group of his profile: each by name with what it
// depends on and its amount. The button under them opens the dialog that changes them: an amount, a condition or the
// day a release clause runs out, Remove, and a clause added where the contract's list has room. Each change is written at once, logged like
// any change and undone from the Changes view.

import { useContext, useEffect, useId, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  ADDABLE_CLAUSES,
  clauseExpiry,
  conditionMaximum,
  daysBetween,
  editableClause,
  NO_CONDITION,
  RELEASE_CLAUSES,
  runsOut as clauseRunsOut,
} from "./clauseKinds";
import { toPounds, toShown } from "./currency";
import { addClause, bonusTargets, changeBonus, changeBonusCondition, changeClause, removeClause } from "./editing";
import { describeError, formatAmount, formatDate, formatMoney, formatNumber } from "./format";
import { clauseText as text, profileText } from "./labels";
import { Fact, GroupHead } from "./ProfileParts";
import type { BonusCondition, BonusTarget, Clause, CompetitionBonus, FmDate } from "./types";
import { useModal } from "./useModal";
import { EditorContext } from "./useProfileEditing";

/**
 * The amount limit in pounds matches the editor guard in `clauses.rs`. The amount
 * inputs hold the chosen currency, so they take up to `MOST_AMOUNT_SHOWN`.
 */
const MOST_AMOUNT = 2_000_000_000;
const MOST_AMOUNT_SHOWN = toShown(MOST_AMOUNT);

const pad = (n: number) => String(n).padStart(2, "0");
const isoOf = (date: FmDate) => `${date.year}-${pad(date.month)}-${pad(date.day)}`;

function dateOf(iso: string): FmDate | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
  return match ? { year: Number(match[1]), month: Number(match[2]), day: Number(match[3]) } : null;
}

/**
 * What a clause depends on and its amount, as one line: "10 goals, £848,768"; ✓ for one with neither. `start` is the
 * contract's start date, which says when a release clause runs out.
 */
export function clauseDetail(clause: Clause, start: FmDate | null = null): string {
  const expiry = clauseExpiry(clause.kind, clause.condition, start);
  const runsOut = clauseRunsOut(clause.kind) && clause.condition !== null && clause.condition < 0x8000;
  return (
    [
      clause.amount !== null && runsOut ? formatMoney(clause.amount) : null,
      expiry !== null
        ? profileText.clauseExpires(formatDate(expiry))
        : clause.condition === null
          ? null
          : runsOut
            ? profileText.clauseExpiresAfter(clause.condition)
            : profileText.clauseCondition(clause.kind, clause.condition),
      clause.amount === null || runsOut ? null : formatMoney(clause.amount),
    ]
      .filter((part) => part !== null)
      .join(", ") || "✓"
  );
}

/** A clause as the change log names it: its name, what it depends on and its amount. */
export function clauseLine(clause: Clause): string {
  return `${profileText.clauseName(clause.kind)}: ${clauseDetail(clause)}`;
}

/** A whole number typed in an input, when it lies from 0 to `max`; null otherwise. */
function wholeNumber(typed: string, max: number): number | null {
  if (!/^\d+$/.test(typed.trim())) return null;
  const value = Number(typed.trim());
  return value <= max ? value : null;
}

/** The game's codes for what a competition bonus is paid for, as the change log keeps them. */
const BONUS_CONDITION_CODES: Record<number, BonusCondition> = {
  0: "win",
  1: "leaguePhase",
  3: "promotion",
  6: "avoidRelegation",
  10: "qualify",
};

/** What a competition bonus is paid for, by the game's code. */
export function bonusConditionName(code: number): string {
  const condition = BONUS_CONDITION_CODES[code];
  return condition ? profileText.bonusConditions[condition] : "-";
}

function bonusLabel({ competition, condition, qualification }: CompetitionBonus) {
  if (competition) {
    if (condition === "promotion") return profileText.bonusPromotion(competition);
    if (condition === "leaguePhase") return profileText.bonusLeaguePhase(competition);
    if (condition === "win") return profileText.bonusWin(competition);
    if (condition === "avoidRelegation") return profileText.bonusStay(competition);
    if (condition === "qualify" && qualification) return profileText.bonusQualify(qualification, competition);
  }
  return profileText.competitionBonus(competition);
}

interface ClauseListProps {
  uid: number;
  /** The player's name, for the dialog's heading. */
  name: string;
  clauses: Clause[];
  /** How many more clauses the contract's list has room for. */
  room: number;
  /** The contract's start and end dates: a release clause runs out on a day between them. */
  start: FmDate | null;
  end: FmDate | null;
}

interface ClauseGroupProps extends ClauseListProps {
  /** What the contract pays for competitions: shown under the clauses, never changed here. */
  bonuses: CompetitionBonus[];
}

/** The group in the profile, with the button on its heading that opens the dialog while the game can be written to. */
export function ClauseList({ uid, name, clauses, room, start, end, bonuses }: ClauseGroupProps) {
  const { editable, readOnlyNote } = useContext(EditorContext);
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const wasOpen = useRef(false);

  // Once the dialog is gone, focus goes back to the button that opened it.
  useEffect(() => {
    if (wasOpen.current && !open) {
      button.current?.focus();
    }
    wasOpen.current = open;
  }, [open]);

  return (
    <section className="profile-group">
      <GroupHead title={profileText.clauses}>
        <button
          ref={button}
          type="button"
          className="heal-toggle"
          aria-haspopup="dialog"
          disabled={!editable}
          title={editable ? text.changeTitle : readOnlyNote}
          onClick={() => setOpen(true)}
        >
          {text.change}
        </button>
      </GroupHead>
      {clauses.length === 0 && bonuses.length === 0 ? (
        <p className="note">{profileText.noClauses}</p>
      ) : (
        <dl className="stats">
          {clauses.map((clause) => (
            <Fact key={clause.index} label={profileText.clauseName(clause.kind)}>
              {clauseDetail(clause, start)}
            </Fact>
          ))}
          {bonuses.map((bonus) => (
            <Fact key={`competition-${bonus.index}`} label={bonusLabel(bonus)}>
              {bonus.amount === null ? "✓" : formatMoney(bonus.amount)}
            </Fact>
          ))}
        </dl>
      )}
      {open && (
        <ClauseDialog
          uid={uid}
          name={name}
          clauses={clauses}
          room={room}
          start={start}
          end={end}
          bonuses={bonuses}
          onClose={() => setOpen(false)}
        />
      )}
    </section>
  );
}

interface ClauseDialogProps extends ClauseGroupProps {
  onClose: () => void;
}

/**
 * The clauses with the controls that change them: the amount and, for a kind whose condition is known, the
 * condition (for a release clause, the day it runs out), with Save and Remove; and the row that adds a clause where
 * the list has room. A write keeps every
 * control busy until the profile has read the game again; then the dialog shows the clauses the game holds.
 */
function ClauseDialog({ uid, name, clauses, room, start, end, bonuses, onClose }: ClauseDialogProps) {
  const { onEdited } = useContext(EditorContext);
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const dialog = useRef<HTMLDivElement>(null);
  const closeButton = useRef<HTMLButtonElement>(null);
  const alive = useRef(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // What is typed in each row, by the clause's index, and in the row that adds a clause.
  const [amounts, setAmounts] = useState<Record<number, string>>({});
  const [conditions, setConditions] = useState<Record<number, string>>({});
  const [expiries, setExpiries] = useState<Record<number, string>>({});
  const [bonusAmounts, setBonusAmounts] = useState<Record<number, string>>({});
  // The condition chosen for a bonus and, for a qualification, the competition it is for, by the bonus's index.
  const [chosenConditions, setChosenConditions] = useState<Record<number, BonusCondition>>({});
  const [chosenTargets, setChosenTargets] = useState<Record<number, number>>({});
  // The competitions a qualification bonus can be for, by the bonus's competition.
  const [targets, setTargets] = useState<Record<number, BonusTarget[]>>({});
  const [newAmount, setNewAmount] = useState("");
  const [newKind, setNewKind] = useState<number | null>(null);

  useModal(dialog, !busy, onClose);

  useEffect(() => {
    alive.current = true;
    closeButton.current?.focus();
    return () => {
      alive.current = false;
    };
  }, []);

  // The control that had focus when a write began: it is disabled while the write runs, which takes focus away.
  const focused = useRef<HTMLElement | null>(null);

  // The profile has read the game again: the clauses are the game's, what was typed goes, and the controls take
  // changes again. Focus goes back to the control that had it, or to Close when it went with the clause it removed.
  useEffect(() => {
    setBusy(false);
    setAmounts({});
    setConditions({});
    setExpiries({});
    setBonusAmounts({});
    setChosenConditions({});
    setChosenTargets({});
    setNewAmount("");
    setNewKind(null);
  }, [clauses, bonuses]);

  const qualifying = [...new Set(bonuses.filter((bonus) => bonus.choices?.includes("qualify")).map((bonus) => bonus.key))].join();
  useEffect(() => {
    let live = true;
    for (const key of qualifying.split(",").filter(Boolean).map(Number)) {
      bonusTargets(key)
        .then((list) => {
          if (live) setTargets((all) => ({ ...all, [key]: list }));
        })
        .catch(() => {
          // Without the list, the bonus is not offered a qualification.
        });
    }
    return () => {
      live = false;
    };
  }, [qualifying]);

  useEffect(() => {
    const control = focused.current;
    if (busy || control === null) {
      return;
    }
    focused.current = null;
    (control.isConnected ? control : closeButton.current)?.focus();
  }, [busy]);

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

  const row = (clause: Clause) => {
    const label = profileText.clauseName(clause.kind);
    if (!editableClause(clause.kind)) {
      return (
        <li key={clause.index} className="tie-row clause-row">
          <span className="tie-target">{label}</span>
          <span>{clauseDetail(clause, start)}</span>
        </li>
      );
    }
    const maximum = conditionMaximum(clause.kind);
    const conditionChanges = clause.condition !== null && maximum !== null;
    const shownCondition =
      clause.condition === null ? null : profileText.clauseCondition(clause.kind, clause.condition);
    const shownAmount = clause.amount === null ? null : toShown(clause.amount);
    const typedAmount = amounts[clause.index] ?? (shownAmount === null ? "" : String(shownAmount));
    const typedCondition = conditions[clause.index] ?? (clause.condition === null ? "" : String(clause.condition));
    const amount = clause.amount === null ? null : wholeNumber(typedAmount, MOST_AMOUNT_SHOWN);
    const condition = conditionChanges ? wholeNumber(typedCondition, maximum) || null : null;
    // A release clause runs out on a day of the contract, or never: the condition is that day, counted from the start.
    const expires = RELEASE_CLAUSES.has(clause.kind) && start !== null && end !== null;
    const expiry = clauseExpiry(clause.kind, clause.condition, start);
    const shownExpiry = expiry === null ? "" : isoOf(expiry);
    const typedExpiry = expiries[clause.index] ?? shownExpiry;
    const chosen = dateOf(typedExpiry);
    const days = !expires || typedExpiry === "" ? NO_CONDITION : chosen === null ? null : daysBetween(start, chosen);
    const badExpiry = expires && (days === null || (days !== NO_CONDITION && (days < 1 || days > daysBetween(start, end))));
    const invalid =
      (clause.amount !== null && amount === null) || (conditionChanges && condition === null) || badExpiry;
    const change = {
      ...(amount !== null && amount !== shownAmount && { amount: toPounds(amount) }),
      ...(condition !== null && condition !== clause.condition && { condition }),
      ...(expires && !badExpiry && days !== null && typedExpiry !== shownExpiry && { condition: days }),
    };
    const changed = Object.keys(change).length > 0;
    return (
      <li key={clause.index} className="tie-row clause-row">
        <span className="tie-target">
          {label}
          {shownCondition !== null && !conditionChanges && <span className="tie-rule">{`, ${shownCondition}`}</span>}
        </span>
        {clause.amount !== null && (
          <input
            type="text"
            inputMode="numeric"
            className="clause-amount"
            aria-label={text.amountOf(label)}
            aria-invalid={amount === null || undefined}
            value={typedAmount}
            disabled={busy}
            onChange={(e) => {
              const typed = e.currentTarget.value;
              setAmounts((all) => ({ ...all, [clause.index]: typed }));
            }}
          />
        )}
        {conditionChanges && (
          <input
            type="text"
            inputMode="numeric"
            className="clause-condition"
            aria-label={text.conditionOf(label)}
            aria-invalid={condition === null || undefined}
            value={typedCondition}
            disabled={busy}
            onChange={(e) => {
              const typed = e.currentTarget.value;
              setConditions((all) => ({ ...all, [clause.index]: typed }));
            }}
          />
        )}
        {expires && (
          <input
            type="date"
            className="clause-expiry"
            aria-label={text.expiryOf(label)}
            aria-invalid={badExpiry || undefined}
            min={isoOf(start)}
            max={isoOf(end)}
            value={typedExpiry}
            disabled={busy}
            onChange={(e) => {
              const typed = e.currentTarget.value;
              setExpiries((all) => ({ ...all, [clause.index]: typed }));
            }}
          />
        )}
        {(clause.amount !== null || conditionChanges || expires) && (
          <button
            type="button"
            disabled={busy || invalid || !changed}
            title={
              invalid && !badExpiry
                ? amount === null && clause.amount !== null
                  ? text.outOfRange(formatAmount(MOST_AMOUNT_SHOWN))
                  : text.outOfRange(formatNumber(maximum ?? 0), 1)
                : undefined
            }
            onClick={() => void write(() => changeClause(uid, clause, change))}
          >
            {text.save}
          </button>
        )}
        <button
          type="button"
          disabled={busy}
          title={text.removeTitle(label)}
          onClick={() => void write(() => removeClause(uid, clause))}
        >
          {text.remove}
        </button>
      </li>
    );
  };

  // A bonus keeps its competition or award. What it pays changes, and what it is paid for where it has choices.
  const bonusRow = (bonus: CompetitionBonus) => {
    const label = bonusLabel(bonus);
    if (bonus.amount === null) {
      return (
        <li key={bonus.index} className="tie-row clause-row">
          <span className="tie-target">{label}</span>
          <span>✓</span>
        </li>
      );
    }
    const shown = toShown(bonus.amount);
    const typed = bonusAmounts[bonus.index] ?? String(shown);
    const amount = wholeNumber(typed, MOST_AMOUNT_SHOWN) || null;
    const places = targets[bonus.key] ?? [];
    const held = bonus.condition;
    // A qualification is offered where there is a competition to qualify for.
    const options =
      held === undefined || !bonus.choices?.length
        ? []
        : [...new Set([held, ...bonus.choices])].filter((option) => option !== "qualify" || option === held || places.length > 0);
    const condition = chosenConditions[bonus.index] ?? held;
    const heldTarget = places.find((place) => place.name === bonus.qualification)?.uid ?? null;
    const target = condition === "qualify" ? (chosenTargets[bonus.index] ?? heldTarget) : null;
    const conditionChanged =
      options.length > 0 && condition !== undefined && (condition !== held || target !== (held === "qualify" ? heldTarget : null));
    const noTarget = condition === "qualify" && target === null;
    const amountChanged = amount !== null && amount !== shown;
    return (
      <li key={bonus.index} className="tie-row clause-row">
        <span className="tie-target">{options.length > 0 ? bonus.competition : label}</span>
        {options.length > 0 && (
          <select
            className="clause-kind"
            aria-label={text.conditionOf(label)}
            value={condition}
            disabled={busy}
            onChange={(e) => {
              const value = e.currentTarget.value as BonusCondition;
              setChosenConditions((all) => ({ ...all, [bonus.index]: value }));
            }}
          >
            {options.map((option) => (
              <option key={option} value={option}>
                {profileText.bonusConditions[option]}
              </option>
            ))}
          </select>
        )}
        {options.length > 0 && condition === "qualify" && (
          <select
            className="clause-kind"
            aria-label={text.targetOf(label)}
            aria-invalid={noTarget || undefined}
            value={target ?? ""}
            disabled={busy}
            onChange={(e) => {
              const value = Number(e.currentTarget.value);
              setChosenTargets((all) => ({ ...all, [bonus.index]: value }));
            }}
          >
            {target === null && <option value="">{bonus.qualification ?? "-"}</option>}
            {places.map((place) => (
              <option key={place.uid} value={place.uid}>
                {place.name}
              </option>
            ))}
          </select>
        )}
        <input
          type="text"
          inputMode="numeric"
          className="clause-amount"
          aria-label={text.amountOf(label)}
          aria-invalid={amount === null || undefined}
          value={typed}
          disabled={busy}
          onChange={(e) => {
            const value = e.currentTarget.value;
            setBonusAmounts((all) => ({ ...all, [bonus.index]: value }));
          }}
        />
        <button
          type="button"
          disabled={busy || amount === null || noTarget || (!amountChanged && !conditionChanged)}
          title={amount === null ? text.outOfRange(formatAmount(MOST_AMOUNT_SHOWN), 1) : undefined}
          onClick={() =>
            amount !== null &&
            void write(async () => {
              if (conditionChanged && condition !== undefined) {
                await changeBonusCondition(uid, bonus, condition, target);
              }
              if (amountChanged) {
                await changeBonus(uid, bonus, toPounds(amount));
              }
            })
          }
        >
          {text.save}
        </button>
      </li>
    );
  };

  // A contract takes one clause of a kind: the kinds it can still be given.
  const kinds = ADDABLE_CLAUSES.filter((kind) => !clauses.some((clause) => clause.kind === kind));
  const canAdd = room > 0 && kinds.length > 0;
  const addKind = newKind !== null && kinds.includes(newKind) ? newKind : (kinds[0] ?? null);
  const addAmount = wholeNumber(newAmount, MOST_AMOUNT_SHOWN);

  return createPortal(
    // A click beside the dialog does nothing, and keeps focus where it is.
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          event.preventDefault();
        }
      }}
    >
      <div
        ref={dialog}
        className="modal move-dialog ties-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={id("title")}
        aria-describedby={id("player")}
        aria-busy={busy || undefined}
        tabIndex={-1}
      >
        <header className="modal-head">
          <h2 id={id("title")}>{text.title}</h2>
          <p id={id("player")} className="move-player">
            {name}
          </p>
        </header>

        <div className="modal-body">
          <p className="move-note">{room > 0 ? text.hint : `${text.hint} ${text.full}`}</p>
          <section className="move-section">
            {clauses.length === 0 && bonuses.length === 0 && <p className="muted tie-none">{profileText.noClauses}</p>}
            <ul className="tie-rows">
              {clauses.map(row)}
              {bonuses.map(bonusRow)}
            </ul>
            {canAdd && (
              <div className="tie-row clause-row">
                <select
                  className="tie-target clause-kind"
                  aria-label={text.addKind}
                  value={addKind ?? ""}
                  disabled={busy}
                  onChange={(e) => setNewKind(Number(e.currentTarget.value))}
                >
                  {kinds.map((kind) => (
                    <option key={kind} value={kind}>
                      {profileText.clauseName(kind)}
                    </option>
                  ))}
                </select>
                <input
                  type="text"
                  inputMode="numeric"
                  className="clause-amount"
                  aria-label={text.newAmount}
                  aria-invalid={(newAmount !== "" && addAmount === null) || undefined}
                  value={newAmount}
                  disabled={busy}
                  onChange={(e) => setNewAmount(e.currentTarget.value)}
                />
                <button
                  type="button"
                  disabled={busy || addAmount === null || addKind === null}
                  title={newAmount !== "" && addAmount === null ? text.outOfRange(formatAmount(MOST_AMOUNT_SHOWN)) : undefined}
                  onClick={() =>
                    addAmount !== null && addKind !== null && void write(() => addClause(uid, addKind, toPounds(addAmount)))
                  }
                >
                  {text.add}
                </button>
              </div>
            )}
          </section>
        </div>

        <div className="ties-status" role="status">
          {busy ? text.working : ""}
        </div>
        {error !== null && (
          <div className="banner move-error" role="alert">
            {error}
          </div>
        )}

        <footer className="modal-foot">
          <button ref={closeButton} type="button" disabled={busy} onClick={onClose}>
            {text.close}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
