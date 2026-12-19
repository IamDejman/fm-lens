// Transferring a player to another club: the button in the header of his profile, and the dialog it opens. The dialog
// picks the club (and, if wanted, a fee and a new wage and contract end), asks the game whether the move can be made
// before it offers it, and makes it: the buying club pays the fee to the selling one. The transfer is logged like any
// change, and one undo from the Changes view takes back the move and the fee.
//
// A switch at the top of the dialog makes it a swap instead: after the club it picks one of the club's players, who
// goes the other way, and each keeps his own contract. Where the game starts loans itself on this version, the switch
// also makes it a loan: after the club, the day the loan ends, and the game makes the loan.
//
// For a board member the dialog only swaps: after the club it picks one of the club's board, and each takes the
// other's seat, with its job and wage.
//
// For a free agent, where the game signs players itself on this version, the dialog signs him instead: the club, and
// the wage and contract end to replace the game's, if any. Where it also signs players for a later day, the day he
// joins: after today, the game agrees the signing now and makes it on that day, on its own terms.

import { useContext, useEffect, useId, useRef, useState, type KeyboardEvent, type RefObject } from "react";
import { useDialogReturn } from "./MoreMenu";
import { createPortal } from "react-dom";
import { Ability } from "./Ability";
import { call } from "./api";
import {
  boardMembers,
  isoFromNumber,
  movePlayer,
  moveManager,
  moveStaff,
  moveToNation,
  numberFromDate,
  numberFromIso,
  planClubMove,
  planBoardSwap,
  planClubSwap,
  planManagerMove,
  planNationalMove,
  planStaffMove,
  staffJobs,
  signFreeAgent,
  signFreeAgentLater,
  startLoan,
  swapBoard,
  swapPlayers,
} from "./editing";
import { toPounds, toShown } from "./currency";
import { DateInput } from "./DateInput";
import { currencySymbol, describeError, formatAmount, formatDate, formatMoney } from "./format";
import {
  clubListText,
  editText,
  fieldLabel,
  jobLabel,
  moveText as text,
  nationListText,
  positionLabel,
  profileText,
} from "./labels";
import { ClubLogo, NationFlag, PersonFace, PICTURE_SIZE, WithPicture } from "./Picture";
import { ReputationMeter } from "./ProfileParts";
import type {
  BoardMember,
  ClubMoney,
  ClubPage,
  ClubSummary,
  Contract,
  FmDate,
  FutureTransfer,
  ManagerPreview,
  MovePreview,
  MoveTerms,
  NationalSide,
  NationalSidePage,
  PlayerPage,
  PlayerSummary,
} from "./types";
import { useModal } from "./useModal";
import { EditorContext } from "./useProfileEditing";

/** The player the dialog moves, and the club he is at. */
interface MovingPlayer {
  uid: number;
  name: string;
  /** Null for a free agent, whom the dialog signs. */
  club: string | null;
  /** The club's UID, for its logo. */
  clubUid: number | null;
  /** The national team he manages now, which taking another has him leave. */
  national?: string;
  /** A member of staff's job, by contract code: the dialog can give him another at the club he moves to. */
  job?: number | null;
}

/**
 * Who the dialog moves: a player, a member of staff, who keeps his contract's terms, the human manager,
 * whom the game makes the manager of a club or of a national team, or a board member, who swaps seats with another.
 */
type Kind = "player" | "staff" | "manager" | "national" | "board";

interface MoveButtonProps {
  player: MovingPlayer;
  /** A player unless said otherwise. */
  kind?: Kind;
  /** His contract as the profile has read it: the inputs of the dialog start from it. Null when he has none. */
  contract: Contract | null;
  /** Whether the profile has been read: until then there is no contract for the dialog to start from. */
  ready: boolean;
  /** A move FM agreed for him on a later day, which signing him replaces. */
  agreed?: FutureTransfer;
}

/** The player and the contract the dialog was opened for: the profile behind it cannot change while it is up. */
interface Opened {
  player: MovingPlayer;
  contract: Contract | null;
  agreed?: FutureTransfer;
}

/**
 * The Transfer button of a player's profile, and the dialog it opens. The profile decides when the button
 * is there (see `PlayerProfile`).
 */
export function MoveButton({ player, kind = "player", contract, ready, agreed }: MoveButtonProps) {
  const { onEdited } = useContext(EditorContext);
  const [opened, setOpened] = useState<Opened | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  // In the Actions menu, the menu goes as the dialog opens; once the dialog is gone, focus goes back to the menu's
  // button, or else to this one.
  useDialogReturn(opened !== null, button);

  return (
    <>
      <button
        ref={button}
        type="button"
        className="move-toggle"
        aria-haspopup="dialog"
        disabled={!ready}
        title={
          kind === "board"
            ? text.boardButtonTitle
            : kind === "manager"
              ? text.managerButtonTitle
              : kind === "national"
                ? text.nationalButtonTitle
                : kind === "staff"
                ? text.staffButtonTitle
                : player.club === null
                  ? text.signButtonTitle
                  : text.buttonTitle
        }
        onClick={() => setOpened({ player, contract, agreed })}
      >
        {kind === "board"
          ? text.boardButton
          : kind === "manager"
            ? text.managerButton
            : kind === "national"
              ? text.nationalButton
              : player.club === null
              ? text.signButton
              : text.button}
      </button>
      {opened && (
        <MoveDialog
          player={opened.player}
          kind={kind}
          contract={opened.contract}
          agreed={opened.agreed}
          onMoved={onEdited}
          onClose={() => setOpened(null)}
        />
      )}
    </>
  );
}

/** How many clubs the search lists: the best by reputation, or the best matches of what was typed. */
const RESULT_LIMIT = 8;

/**
 * The same for the players of a club in a swap. A squad is long, so this is more than the list has room for: it
 * scrolls.
 */
const PARTNER_LIMIT = 50;

/** How long the search waits after the last key, so that a burst of keys asks the game once. */
const SEARCH_DELAY = 150;

/** The same for the plan, after the last change of the club or the terms (of a swap: of the player picked). */
const PLAN_DELAY = 200;

/** What the dialog makes: a move to a club, a swap with one of its players, or a loan to it. */
type Mode = "move" | "swap" | "loan";

/** The ends of the switch at the top of the dialog; a loan only where the game starts loans itself. */
const MODES: readonly { id: Mode; label: string }[] = [
  { id: "move", label: text.modeMove },
  { id: "swap", label: text.modeSwap },
];
const MODES_WITH_LOAN: readonly { id: Mode; label: string }[] = [...MODES, { id: "loan", label: text.modeLoan }];

/** The loan end the dialog starts from: the next 30 June after the game's date, or nothing while it is unknown. */
function seasonEnd(today: FmDate | null): string {
  if (today === null) {
    return "";
  }
  const past = today.month > 6 || (today.month === 6 && today.day >= 30);
  return isoFromNumber((today.year + (past ? 1 : 0)) * 10_000 + 630);
}

/** The first day a loan can end: the day after the game's date, as the date input takes it. */
function dayAfter(today: FmDate): string {
  return new Date(Date.UTC(today.year, today.month - 1, today.day + 1)).toISOString().slice(0, 10);
}

/** What the search answered for the text it was asked with: a page of clubs, or why it failed. */
type Found = { query: string; page: ClubPage | NationalSidePage } | { query: string; error: string };

/** Where the dialog moves him: a club, or for the human manager a national team. */
type Destination = ClubSummary | NationalSide;

/** A club has a reputation; the row of a national team does not. */
const isNational = (to: Destination): to is NationalSide => !("reputation" in to);

/** The same for the players of a club. */
type FoundPlayers = { query: string; page: PlayerPage } | { query: string; error: string };

/** What the game said to the plan of a move or a swap, for the club and terms or the player it was asked about. */
interface Planned {
  key: string;
  outcome: { preview: MovePreview | ManagerPreview } | { error: string };
}

/** How the text of an input stands against the value the contract had when the dialog opened. */
type Verdict = { status: "same" } | { status: "changed"; value: number } | { status: "invalid" };

const SAME: Verdict = { status: "same" };
const INVALID: Verdict = { status: "invalid" };

/** The whole number `text` holds; null when it is empty or anything else (a fraction, words, too big to send). */
function wholeNumber(text: string): number | null {
  const trimmed = text.trim();
  const value = Number(trimmed);
  // Adding zero turns a typed "-0" into 0.
  return trimmed !== "" && Number.isSafeInteger(value) ? value + 0 : null;
}

/**
 * The wage input: a change to send, no change (also when the text is another way of writing what the contract had,
 * or the contract has none and nothing was typed), or unusable. Whether the game takes the number is for the plan
 * to say.
 */
function judgeWage(text: string, was: number | null): Verdict {
  if (text === (was === null ? "" : String(was))) {
    return SAME;
  }
  const value = wholeNumber(text);
  if (value === null || value < 0) {
    return INVALID;
  }
  return value === was ? SAME : { status: "changed", value };
}

/** The most a fee can be, in pounds: what the game's money fields hold; and as typed, in the chosen currency. */
const MAX_FEE = 2_000_000_000;
const MAX_FEE_SHOWN = toShown(MAX_FEE);

/**
 * The fee input: no fee while it is empty or 0, a whole amount of the chosen currency up to `MAX_FEE_SHOWN`, or
 * unusable. The value is as typed; the pounds to send are worked out from it.
 */
function judgeFee(text: string): Verdict {
  if (text.trim() === "") {
    return SAME;
  }
  const value = wholeNumber(text);
  if (value === null || value < 0 || value > MAX_FEE_SHOWN) {
    return INVALID;
  }
  return value === 0 ? SAME : { status: "changed", value };
}

/** The same for the contract end, which a date input holds as `YYYY-MM-DD`: unusable until it is a whole, real date. */
function judgeExpires(text: string, was: number | null): Verdict {
  if (text === (was === null ? "" : isoFromNumber(was))) {
    return SAME;
  }
  const value = numberFromIso(text);
  return value === null ? INVALID : value === was ? SAME : { status: "changed", value };
}

/** The terms to send: only what was changed, so that everything else stays as the contract has it. */
function termsOf(wage: number | undefined, expires: number | undefined): MoveTerms {
  return { ...(wage !== undefined && { wage }), ...(expires !== undefined && { expires }) };
}

/** The job a member of staff without a club is offered first: a coach's, by contract code. */
const COACH_JOB = 2;

/** What a plan is for. A plan is the dialog's only while the club, the terms and the fee are those it was asked about. */
const planKey = (club: number, terms: MoveTerms, fee: number | undefined, job?: number) =>
  `${club}:${terms.wage ?? ""}:${terms.expires ?? ""}:${fee ?? ""}:${job ?? ""}`;

/** What a fee does to one club's money, a line for the plan: what it pays or gets, and its money before and after. */
function moneyLine(money: ClubMoney | null, club: string, fee: string, paying: boolean): string {
  if (money === null) {
    return text.noFinances(club);
  }
  const change = ({ before, after }: { before: number; after: number }) =>
    `${formatMoney(before)} → ${formatMoney(after)}`;
  return paying
    ? text.pays(club, fee, change(money.balance), money.transferBudget && change(money.transferBudget))
    : text.receives(club, fee, change(money.balance));
}

/** The same for a swap, which depends on the player picked alone (his club is the club picked). */
const swapKey = (partner: number) => `swap:${partner}`;

/** An input's class: outlined in the accent colour once it holds a change, and as an error while it cannot be sent. */
const inputClass = (verdict: Verdict) => (verdict.status === "same" ? "move-input" : `move-input ${verdict.status}`);

/** What goes under an input: why it cannot be sent, or the value it started from once it holds another. */
function termNote(verdict: Verdict, invalid: string, was: string | null): { message: string; invalid: boolean } | null {
  if (verdict.status === "invalid") {
    return { message: invalid, invalid: true };
  }
  return verdict.status === "changed" && was !== null ? { message: editText.was(was), invalid: false } : null;
}

/** A club as one line: its logo, its name (cut short where it does not fit), and a tag if it is a women's club. */
export function ClubLine({ uid, name, women = false }: { uid: number | null; name: string; women?: boolean }) {
  return (
    <WithPicture picture={<ClubLogo uid={uid} name={name} size={PICTURE_SIZE.clubRowLogo} />}>
      <span className="move-club-text">
        <span className="move-club-name" title={name}>
          {name}
        </span>
        {women && <span className="tag women">{clubListText.women}</span>}
      </span>
    </WithPicture>
  );
}

/** A national team as one line: the nation's flag and name. */
function NationLine({ team }: { team: NationalSide }) {
  return (
    <WithPicture picture={<NationFlag uid={team.nationUid} />}>
      <span className="move-club-text">
        <span className="move-club-name" title={team.name}>
          {team.name}
        </span>
        {team.women && <span className="tag women">{clubListText.women}</span>}
      </span>
    </WithPicture>
  );
}

/** How many positions a player's line shows. */
const POSITIONS_SHOWN = 3;

/** A player as one line: his face, his name (cut short where it does not fit), and under it his positions and age. */
function PlayerLine({ player }: { player: PlayerSummary }) {
  const detail = [
    player.positions.length > 0 && player.positions.slice(0, POSITIONS_SHOWN).map(positionLabel).join(" "),
    player.age !== null && profileText.age(player.age),
  ]
    .filter(Boolean)
    .join(", ");
  return (
    <WithPicture picture={<PersonFace uid={player.uid} name={player.name} size={PICTURE_SIZE.rowFace} />}>
      <span className="move-player-text">
        <span className="move-club-name" title={player.name}>
          {player.name}
        </span>
        {detail && <span className="move-player-detail">{detail}</span>}
      </span>
    </WithPicture>
  );
}

interface PartnerPickerProps {
  /** The club whose players are listed: the one the swap goes to. */
  club: ClubSummary;
  /** The player picked to go the other way; null while the list is on show. */
  partner: PlayerSummary | null;
  /** Whether the swap is being made: the picked player stays. */
  busy: boolean;
  /** The search box, which the dialog moves focus to once the club is picked. */
  inputRef: RefObject<HTMLInputElement | null>;
  onPick: (player: PlayerSummary) => void;
  /** Takes the picked player back, for the list to come up again. */
  onChange: () => void;
}

/**
 * The players of the club a swap goes to: a box that narrows them by name, and the list under it with one row
 * highlighted (the one Enter picks), as for the clubs. The player picked takes the place of the list. Mount it with
 * `key={club.uid}` so that another club starts from its own list.
 */
function PartnerPicker({ club, partner, busy, inputRef, onPick, onChange }: PartnerPickerProps) {
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const results = useRef<HTMLUListElement>(null);
  const changeButton = useRef<HTMLButtonElement>(null);
  // The control that takes focus once the next render is on screen: the one that takes the place of the one pressed.
  const pendingFocus = useRef<"search" | "change" | null>(null);
  // Set when a key moved the highlight, so that the row it reached scrolls into view; the mouse is not followed.
  const keyboardMoved = useRef(false);

  const [query, setQuery] = useState("");
  const [found, setFound] = useState<FoundPlayers | null>(null);
  // The row Enter picks.
  const [active, setActive] = useState(0);

  // Until the search has answered for what is typed the rows are the last ones: Enter leaves them alone.
  const rows = found !== null && "page" in found ? found.page.rows : [];
  const settled = found !== null && found.query === query;

  // The search asks for the club's players a moment after the last key, while none is picked. An answer that comes
  // after the text changed, or after a player was picked, is dropped: the cleanup says so.
  const choosing = partner === null;
  useEffect(() => {
    if (!choosing) {
      return;
    }
    let cancelled = false;
    const answer = (next: FoundPlayers) => {
      if (!cancelled) {
        setFound(next);
        setActive(0);
      }
    };
    const timer = setTimeout(
      () => {
        call<PlayerPage>("search_players", { query, limit: PARTNER_LIMIT, filter: { clubUid: club.uid } }).then(
          (page) => answer({ query, page }),
          (e) => answer({ query, error: describeError(e) }),
        );
      },
      // The first look, at the best players, needs no wait.
      query === "" ? 0 : SEARCH_DELAY,
    );
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [choosing, club.uid, query]);

  useEffect(() => {
    const target = pendingFocus.current;
    if (target === null) {
      return;
    }
    pendingFocus.current = null;
    if (target === "search") {
      inputRef.current?.focus();
      inputRef.current?.select();
    } else {
      changeButton.current?.focus();
    }
  });

  useEffect(() => {
    if (keyboardMoved.current) {
      keyboardMoved.current = false;
      results.current?.children[active]?.scrollIntoView?.({ block: "nearest" });
    }
  }, [active]);

  const pick = (chosen: PlayerSummary) => {
    onPick(chosen);
    pendingFocus.current = "change";
  };

  const searchAgain = () => {
    onChange();
    pendingFocus.current = "search";
  };

  const searchKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing) {
      return;
    }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      // The arrows move through the players, not the caret.
      event.preventDefault();
      if (rows.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        keyboardMoved.current = true;
        setActive((index) => (index + step + rows.length) % rows.length);
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      const row = rows[active];
      if (settled && row) {
        pick(row);
      }
    }
  };

  if (partner !== null) {
    return (
      <div className="move-club">
        <PlayerLine player={partner} />
        <button ref={changeButton} type="button" className="move-change" disabled={busy} onClick={searchAgain}>
          {text.changePlayer}
        </button>
      </div>
    );
  }

  // What the search says under its list: a live region that is always there, so that it is read out when it fills.
  const note =
    found === null
      ? text.playersSearching
      : !settled
        ? ""
        : "error" in found
          ? text.playersSearchFailed(found.error)
          : found.page.rows.length === 0
            ? text.playersEmpty(query)
            : found.page.total > found.page.rows.length
              ? text.more(found.page.total - found.page.rows.length)
              : "";
  const noteIsError = found !== null && settled && "error" in found;

  return (
    <>
      <label className="search move-search">
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <circle cx="8.5" cy="8.5" r="5.5" />
          <path d="m13 13 4.5 4.5" />
        </svg>
        <input
          ref={inputRef}
          role="combobox"
          aria-label={text.playerSearchLabel}
          aria-autocomplete="list"
          aria-expanded={rows.length > 0}
          aria-controls={id("players")}
          aria-activedescendant={rows.length > 0 ? id(`player-${active}`) : undefined}
          value={query}
          placeholder={text.playerSearch}
          spellCheck={false}
          autoComplete="off"
          onChange={(e) => setQuery(e.currentTarget.value)}
          onKeyDown={searchKeyDown}
        />
      </label>
      <div className="move-results-box move-partners" aria-busy={!settled || undefined}>
        <ul ref={results} id={id("players")} className="move-results" role="listbox" aria-label={text.playersLabel}>
          {rows.map((row, index) => (
            <li
              key={row.uid}
              id={id(`player-${index}`)}
              className={index === active ? "move-option active" : "move-option"}
              role="option"
              aria-selected={index === active}
              // Focus stays in the search box: a click only picks.
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => pick(row)}
            >
              <PlayerLine player={row} />
              <span className="move-abilities">
                <abbr title={profileText.currentAbility}>{profileText.currentAbilityShort}</abbr>
                <Ability value={row.currentAbility} />
                <abbr title={profileText.potentialAbility}>{profileText.potentialAbilityShort}</abbr>
                <Ability value={row.potentialAbility} />
              </span>
            </li>
          ))}
        </ul>
        <p className={noteIsError ? "move-results-note error" : "move-results-note"} role="status">
          {note}
        </p>
      </div>
    </>
  );
}

/** A board member as one line: his face, his name (cut short where it does not fit), and under it his seat's job. */
function SeatLine({ member }: { member: BoardMember }) {
  return (
    <WithPicture picture={<PersonFace uid={member.uid} name={member.name} size={PICTURE_SIZE.rowFace} />}>
      <span className="move-player-text">
        <span className="move-club-name" title={member.name}>
          {member.name}
        </span>
        <span className="move-player-detail">{jobLabel(member.job)}</span>
      </span>
    </WithPicture>
  );
}

interface BoardPickerProps {
  /** The club whose board is listed. */
  club: ClubSummary;
  /** The member who swaps, left out of the list: his own board may be the one picked. */
  self: number;
  /** The member picked to swap with; null while the list is on show. */
  seat: BoardMember | null;
  /** Whether the swap is being made: the picked member stays. */
  busy: boolean;
  /** The list, which the dialog moves focus to once the club is picked. */
  listRef: RefObject<HTMLUListElement | null>;
  onPick: (member: BoardMember) => void;
  /** Takes the picked member back, for the list to come up again. */
  onChange: () => void;
}

/**
 * The board of the club a swap goes to, the most senior seats first: a list with one row highlighted, which the arrows
 * move and Enter picks. The member picked takes the place of the list. Mount it with `key={club.uid}` so that another
 * club starts from its own board.
 */
function BoardPicker({ club, self, seat, busy, listRef, onPick, onChange }: BoardPickerProps) {
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const changeButton = useRef<HTMLButtonElement>(null);
  // The control that takes focus once the next render is on screen: the one that takes the place of the one pressed.
  const pendingFocus = useRef<"list" | "change" | null>(null);
  // Set when a key moved the highlight, so that the row it reached scrolls into view; the mouse is not followed.
  const keyboardMoved = useRef(false);

  const [found, setFound] = useState<{ rows: BoardMember[] } | { error: string } | null>(null);
  // The row Enter picks.
  const [active, setActive] = useState(0);
  const rows = found !== null && "rows" in found ? found.rows : [];

  // The board is read once: an answer that comes after the picker has gone is dropped.
  useEffect(() => {
    let cancelled = false;
    boardMembers(club.uid).then(
      (members) => {
        if (!cancelled) {
          setFound({ rows: members.filter((member) => member.uid !== self) });
        }
      },
      (e) => {
        if (!cancelled) {
          setFound({ error: describeError(e) });
        }
      },
    );
    return () => {
      cancelled = true;
    };
  }, [club.uid, self]);

  useEffect(() => {
    const target = pendingFocus.current;
    if (target === null) {
      return;
    }
    pendingFocus.current = null;
    (target === "list" ? listRef : changeButton).current?.focus();
  });

  useEffect(() => {
    if (keyboardMoved.current) {
      keyboardMoved.current = false;
      listRef.current?.children[active]?.scrollIntoView?.({ block: "nearest" });
    }
  }, [active, listRef]);

  const pick = (chosen: BoardMember) => {
    onPick(chosen);
    pendingFocus.current = "change";
  };

  const chooseAgain = () => {
    onChange();
    pendingFocus.current = "list";
  };

  const listKeyDown = (event: KeyboardEvent<HTMLUListElement>) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (rows.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        keyboardMoved.current = true;
        setActive((index) => (index + step + rows.length) % rows.length);
      }
    } else if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      const row = rows[active];
      if (row) {
        pick(row);
      }
    }
  };

  if (seat !== null) {
    return (
      <div className="move-club">
        <SeatLine member={seat} />
        <button ref={changeButton} type="button" className="move-change" disabled={busy} onClick={chooseAgain}>
          {text.changeMember}
        </button>
      </div>
    );
  }

  // What the list says under itself: a live region that is always there, so that it is read out when it fills.
  const note =
    found === null
      ? text.boardReading
      : "error" in found
        ? text.boardFailed(found.error)
        : rows.length === 0
          ? text.boardEmpty
          : "";
  const noteIsError = found !== null && "error" in found;

  return (
    <div className="move-results-box move-partners" aria-busy={found === null || undefined}>
      <ul
        ref={listRef}
        className="move-results"
        role="listbox"
        tabIndex={0}
        aria-label={text.boardMembersLabel}
        aria-activedescendant={rows.length > 0 ? id(`seat-${active}`) : undefined}
        onKeyDown={listKeyDown}
      >
        {rows.map((row, index) => (
          <li
            key={row.uid}
            id={id(`seat-${index}`)}
            className={index === active ? "move-option active" : "move-option"}
            role="option"
            aria-selected={index === active}
            // Focus stays in the list: a click only picks.
            onMouseDown={(event) => event.preventDefault()}
            onClick={() => pick(row)}
          >
            <SeatLine member={row} />
          </li>
        ))}
      </ul>
      <p className={noteIsError ? "move-results-note error" : "move-results-note"} role="status">
        {note}
      </p>
    </div>
  );
}

interface MoveDialogProps {
  player: MovingPlayer;
  kind: Kind;
  /** His contract as it was when the dialog opened: the inputs start from it. Null when he has none. */
  contract: Contract | null;
  /** A move FM agreed for him on a later day, which signing him replaces. */
  agreed?: FutureTransfer;
  /** Called once the player has moved: the game has changed, so the lists and the profile read it again. */
  onMoved: () => void;
  onClose: () => void;
}

function MoveDialog({ player, kind, contract, agreed, onMoved, onClose }: MoveDialogProps) {
  // A member of staff moves in the departments he works in, keeping his contract's terms: no fee, no terms and no
  // swap. The human manager neither: the game makes his contract. A board member only swaps seats.
  const staff = kind !== "player";
  const national = kind === "national";
  const manager = kind === "manager" || national;
  const board = kind === "board";
  // A member of staff without a club is given a job: FM makes the contract.
  const hire = kind === "staff" && player.club === null;
  const { gameActions, gameDate } = useContext(EditorContext);
  // One with a club can be given another job at the club he moves to, where FM can be asked to sign him.
  const had = kind === "staff" && !hire ? (player.job ?? null) : null;
  const jobPicked = hire || (kind === "staff" && gameActions.signStaff);
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const dialog = useRef<HTMLDivElement>(null);
  const searchInput = useRef<HTMLInputElement>(null);
  const partnerInput = useRef<HTMLInputElement>(null);
  const seatList = useRef<HTMLUListElement>(null);
  const results = useRef<HTMLUListElement>(null);
  const changeButton = useRef<HTMLButtonElement>(null);
  const moveButton = useRef<HTMLButtonElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const alive = useRef(true);
  const running = useRef(false);
  // The control that takes focus once the next render is on screen: one that is not there yet, or was disabled.
  const pendingFocus = useRef<"search" | "change" | "partner" | "move" | null>(null);
  // Set when a key moved the highlight, so that the row it reached scrolls into view; the mouse is not followed.
  const keyboardMoved = useRef(false);

  // The wage as the contract has it, in pounds; the input holds it in the chosen currency.
  const wasWage = contract?.wage ?? null;
  const wasWageShown = wasWage === null ? null : toShown(wasWage);
  const wasExpires = contract?.expires ? numberFromDate(contract.expires) : null;

  const [mode, setMode] = useState<Mode>("move");
  const [query, setQuery] = useState("");
  const [found, setFound] = useState<Found | null>(null);
  // The row Enter picks.
  const [active, setActive] = useState(0);
  const [club, setClub] = useState<Destination | null>(null);
  // The player a swap sends to the player's club: one of the club's players, once picked. A move has none.
  const [partner, setPartner] = useState<PlayerSummary | null>(null);
  // The board member a board member swaps seats with: one of the club's board, once picked.
  const [seat, setSeat] = useState<BoardMember | null>(null);
  const [wageText, setWageText] = useState(wasWageShown === null ? "" : String(wasWageShown));
  const [expiresText, setExpiresText] = useState(wasExpires === null ? "" : isoFromNumber(wasExpires));
  const [feeText, setFeeText] = useState("");
  const [loanEndsText, setLoanEndsText] = useState(() => seasonEnd(gameDate));
  const [joinsText, setJoinsText] = useState(() => (gameDate ? isoFromNumber(numberFromDate(gameDate)) : ""));
  // The jobs a member of staff can be given, and the one picked.
  const [jobs, setJobs] = useState<number[]>([]);
  const [job, setJob] = useState<number | null>(null);
  const [planned, setPlanned] = useState<Planned | null>(null);
  // How often the plan was asked again with nothing changed: after a move the game refused.
  const [replans, setReplans] = useState(0);
  const [moving, setMoving] = useState(false);
  const [moveError, setMoveError] = useState<{ key: string; message: string } | null>(null);

  useModal(dialog, !moving, onClose);

  useEffect(() => {
    if (!jobPicked) {
      return;
    }
    let cancelled = false;
    staffJobs().then(
      (codes) => {
        if (!cancelled) {
          // The job he has is listed too, and picked first: it is the move that keeps it.
          const offered = had === null || codes.includes(had) ? codes : [had, ...codes];
          setJobs([...offered].sort((a, b) => jobLabel(a).localeCompare(jobLabel(b))));
          setJob((picked) => picked ?? had ?? (codes.includes(COACH_JOB) ? COACH_JOB : (codes[0] ?? null)));
        }
      },
      // With no jobs to offer there is nothing to plan: the dialog stays on its club search.
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, [jobPicked, had]);

  // The inputs, and the terms they stand for.
  const wageVerdict = judgeWage(wageText, wasWageShown);
  const expiresVerdict = judgeExpires(expiresText, wasExpires);
  const feeVerdict = judgeFee(feeText);
  const valid = staff
    ? !hire || job !== null
    : wageVerdict.status !== "invalid" && expiresVerdict.status !== "invalid" && feeVerdict.status !== "invalid";
  // The job asked for: the one picked, but for the job he has, which the move keeps as it is.
  const hired = jobPicked && job !== null && job !== had ? job : undefined;
  const wage = !staff && wageVerdict.status === "changed" ? toPounds(wageVerdict.value) : undefined;
  const expires = !staff && expiresVerdict.status === "changed" ? expiresVerdict.value : undefined;
  const fee = !staff && feeVerdict.status === "changed" ? toPounds(feeVerdict.value) : undefined;
  const terms = termsOf(wage, expires);

  // A free agent is signed: there is no club to leave, no fee and nothing to swap.
  const sign = !staff && player.club === null;
  const swap = board || (!sign && mode === "swap");
  // Who goes the other way in a swap.
  const other = board ? seat : partner;
  const loan = !sign && mode === "loan";
  // The day the loan ends, once it is a real date after today.
  const loanEndsValue = numberFromIso(loanEndsText);
  const loanEnds =
    loanEndsValue !== null && (gameDate === null || loanEndsValue > numberFromDate(gameDate)) ? loanEndsValue : null;
  // The day a free agent joins, where the game signs for a later day: today signs him now, a later day agrees it for
  // then, on the game's own terms. Null while it is not a date from today on.
  const today = gameDate !== null ? numberFromDate(gameDate) : null;
  const dated = sign && gameActions.futureTransfer && today !== null;
  const joinsValue = dated ? numberFromIso(joinsText) : null;
  const joins = joinsValue !== null && today !== null && joinsValue >= today ? joinsValue : null;
  const later = joins !== null && today !== null && joins > today;
  const signable = !dated || joins !== null;

  // What the plan is for: for a move, null while there is no club, or an input cannot be sent; for a swap, null while
  // no player is picked. Move or Swap is offered only for a plan the game made for what is picked now, so a change
  // takes it back at once, before the new plan is asked.
  // A signing or a loan is not planned: the game checks it as it makes it, and says why it cannot.
  const key = sign
    ? club !== null && signable && (later || valid)
      ? later
        ? `sign:${club.uid}:on:${joins}`
        : `sign:${planKey(club.uid, terms, undefined)}`
      : null
    : loan
      ? club !== null && loanEnds !== null
        ? `loan:${club.uid}:${loanEnds}`
        : null
      : swap
        ? other !== null
          ? swapKey(other.uid)
          : null
        : club !== null && valid
          ? planKey(club.uid, terms, fee, hired)
          : null;
  const outcome = key !== null && planned?.key === key ? planned.outcome : null;
  const preview = outcome !== null && "preview" in outcome ? outcome.preview : null;
  const canMove = (sign || loan ? key !== null : preview !== null) && !moving;

  // What the button makes, for the plan it is offered for: the signing, the loan or the swap, or the move to the club.
  const make = sign
    ? club &&
      (later && joins !== null
        ? () => signFreeAgentLater(player.uid, club.uid, joins)
        : () => signFreeAgent(player.uid, club.uid, terms))
    : loan
      ? club !== null && loanEnds !== null
        ? () => startLoan(player.uid, club.uid, loanEnds)
        : null
      : swap
        ? other && (() => (board ? swapBoard : swapPlayers)(player.uid, other.uid))
        : club &&
          (() =>
            isNational(club)
              ? moveToNation(player.uid, club.nationUid, club.women)
              : manager
                ? moveManager(player.uid, club.uid)
                : staff
                ? moveStaff(player.uid, club.uid, hired)
                : movePlayer(player.uid, club.uid, terms, fee));

  // The clubs on show. Until the search has answered for what is typed they are the last ones: Enter leaves them alone.
  const rows = found !== null && "page" in found ? found.page.rows : [];
  const settled = found !== null && found.query === query;

  useEffect(() => {
    alive.current = true;
    searchInput.current?.focus();
    return () => {
      alive.current = false;
    };
  }, []);

  // The search asks for the clubs a moment after the last key, while no club is picked. An answer that comes after
  // the text changed, or after a club was picked, is dropped: the cleanup says so.
  const choosing = club === null;
  useEffect(() => {
    if (!choosing) {
      return;
    }
    let cancelled = false;
    const answer = (next: Found) => {
      if (!cancelled) {
        setFound(next);
        setActive(0);
      }
    };
    const timer = setTimeout(
      () => {
        // His own side of the game first: a man moves to a men's club, a woman to a women's.
        (national
          ? call<NationalSidePage>("search_national_teams", { query, limit: RESULT_LIMIT })
          : call<ClubPage>("search_clubs", {
              query,
              limit: RESULT_LIMIT,
              filter: {},
              pickedFor: { uid: player.uid, staff },
            })
        ).then(
          (page) => answer({ query, page }),
          (e) => answer({ query, error: describeError(e) }),
        );
      },
      // The first look, at the best clubs, needs no wait.
      query === "" ? 0 : SEARCH_DELAY,
    );
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [choosing, query]);

  // The game works out the move a moment after the club and the terms stop changing. An answer that comes after they
  // changed again is dropped: the cleanup says so.
  useEffect(() => {
    if (sign || swap || loan || club === null || !valid) {
      return;
    }
    let cancelled = false;
    const asked = termsOf(wage, expires);
    const answer = (result: Planned["outcome"]) => {
      if (!cancelled) {
        setPlanned({ key: planKey(club.uid, asked, fee, hired), outcome: result });
      }
    };
    const timer = setTimeout(() => {
      (isNational(club)
        ? planNationalMove(player.uid, club.nationUid, club.women)
        : manager
          ? planManagerMove(player.uid, club.uid)
          : staff
          ? planStaffMove(player.uid, club.uid, hired)
          : planClubMove(player.uid, club.uid, asked, fee)
      ).then(
        (made) => answer({ preview: made }),
        (e) => answer({ error: describeError(e) }),
      );
    }, PLAN_DELAY);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [sign, swap, loan, staff, manager, player.uid, club, valid, wage, expires, fee, hired, replans]);

  // The same for a swap, a moment after the player to swap with is picked.
  useEffect(() => {
    if (!swap || other === null) {
      return;
    }
    let cancelled = false;
    const answer = (result: Planned["outcome"]) => {
      if (!cancelled) {
        setPlanned({ key: swapKey(other.uid), outcome: result });
      }
    };
    const timer = setTimeout(() => {
      (board ? planBoardSwap : planClubSwap)(player.uid, other.uid).then(
        (made) => answer({ preview: made }),
        (e) => answer({ error: describeError(e) }),
      );
    }, PLAN_DELAY);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [swap, board, player.uid, other, replans]);

  // Focus that was asked for while the controls changed: the button that takes the place of the search, the search
  // that takes the place of the button, the search for the player of a swap that takes the place of the clubs, or Move
  // once a failed move is over (the buttons were disabled while it ran).
  useEffect(() => {
    const target = pendingFocus.current;
    if (target === null) {
      return;
    }
    pendingFocus.current = null;
    if (target === "search") {
      searchInput.current?.focus();
      searchInput.current?.select();
    } else if (target === "change") {
      changeButton.current?.focus();
    } else if (target === "partner") {
      (board ? seatList : partnerInput).current?.focus();
    } else {
      (moveButton.current && !moveButton.current.disabled ? moveButton : cancelButton).current?.focus();
    }
  });

  useEffect(() => {
    if (keyboardMoved.current) {
      keyboardMoved.current = false;
      results.current?.children[active]?.scrollIntoView?.({ block: "nearest" });
    }
  }, [active]);

  const pick = (chosen: Destination) => {
    setClub(chosen);
    // A swap goes on to the club's players; a move to its terms, from the button that brings the clubs back.
    pendingFocus.current = swap ? "partner" : "change";
  };

  const searchAgain = () => {
    setClub(null);
    // The player was one of the club's.
    setPartner(null);
    setSeat(null);
    pendingFocus.current = "search";
  };

  const searchKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing) {
      return;
    }
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      // The arrows move through the clubs, not the caret.
      event.preventDefault();
      if (rows.length > 0) {
        const step = event.key === "ArrowDown" ? 1 : -1;
        keyboardMoved.current = true;
        setActive((index) => (index + step + rows.length) % rows.length);
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      const row = rows[active];
      if (settled && row) {
        pick(row);
      }
    }
  };

  const move = async () => {
    if (!canMove || key === null || make === null || running.current) {
      return;
    }
    running.current = true;
    setMoving(true);
    setMoveError(null);
    try {
      await make();
      // The game has changed: the lists, the profile and the change log read it again.
      onMoved();
      onClose();
    } catch (e) {
      if (alive.current) {
        setMoveError({ key, message: describeError(e) });
        // The game may not be as the plan found it: the plan is worked out again, and Move waits for it if it must.
        setReplans((count) => count + 1);
        pendingFocus.current = "move";
      }
    } finally {
      running.current = false;
      if (alive.current) {
        setMoving(false);
      }
    }
  };

  // What the search says under its list: a live region that is always there, so that it is read out when it fills.
  const note =
    found === null
      ? national
        ? ""
        : text.searching
      : !settled
        ? ""
        : "error" in found
          ? national
            ? found.error
            : text.searchFailed(found.error)
          : found.page.rows.length === 0
            ? (national ? nationListText : clubListText).empty(query, false)
            : found.page.total > found.page.rows.length
              ? text.more(found.page.total - found.page.rows.length)
              : "";
  const noteIsError = found !== null && settled && "error" in found;

  const wageNote = termNote(wageVerdict, text.wageInvalid, wasWage === null ? null : formatMoney(wasWage));
  const expiresNote = termNote(
    expiresVerdict,
    text.expiresInvalid,
    contract?.expires ? formatDate(contract.expires) : null,
  );

  const feeNote =
    feeVerdict.status === "invalid" ? { message: text.feeInvalid(formatAmount(MAX_FEE_SHOWN)), invalid: true } : null;

  // The club he leaves, or what he is without one.
  const from = player.club ?? (staff ? profileText.unemployed : profileText.freeAgent);

  // Where the clubs of a move that can be made lead, and what its fee does to their money; for a swap, who goes where.
  // For the human manager, the manager the club loses.
  const route = (made: MovePreview | ManagerPreview) => {
    const leaves = made.from?.name ?? from;
    const lines = [
      swap && other !== null
        ? made.jobs
          ? text.boardRoute(
              player.name,
              jobLabel(made.jobs[1]),
              made.to.name,
              other.name,
              jobLabel(made.jobs[0]),
              leaves,
            )
          : text.swapRoute(player.name, leaves, made.to.name, other.name)
        : club !== null && isNational(club)
          ? profileText.nationalTeam(made.to.name, null, club.women)
          : !manager && made.displaced && !made.permanent
            ? // A Director of Football changes places with the new club's.
              text.swapRoute(player.name, leaves, made.to.name, made.displaced)
            : text.route(leaves, made.to.name),
    ];
    if (made.fee) {
      const amount = formatMoney(made.fee.fee);
      if ("permanent" in made && made.permanent) {
        // FM makes this transfer and moves the money by its own rules, so its balances can't be shown ahead.
        lines.push(text.gameFee(made.to.name, leaves, amount));
      } else {
        lines.push(moneyLine(made.fee.buyer, made.to.name, amount, true));
        lines.push(moneyLine(made.fee.seller, leaves, amount, false));
      }
    }
    if (manager && made.displaced) {
      lines.push(text.managerDisplaced(made.displaced));
    }
    if (!manager && made.displaced && made.permanent) {
      lines.push(text.staffReleased(made.displaced));
    }
    if (national && player.national) {
      lines.push(text.nationalLeaves(player.national));
    }
    if ("permanent" in made && made.permanent) {
      lines.push(text.permanent);
    }
    return lines.join("\n");
  };

  // The dialog's words for what it makes: the title, the prompt for a club, and the button as it is and while it works.
  const words = sign
    ? {
        title: text.signTitle,
        choose: text.signChooseClub,
        button: text.sign,
        busy: text.signing,
      }
    : loan
      ? {
          title: text.loanTitle,
          choose: text.loanChooseClub,
          button: text.loan,
          busy: text.loaning,
        }
      : swap
        ? {
            title: board ? text.boardTitle : text.swapTitle,
            choose: board ? text.boardChooseClub : text.swapChooseClub,
            button: text.swap,
            busy: text.swapping,
          }
        : national
          ? {
              title: text.nationalTitle,
              choose: text.nationalChoose,
              button: text.nationalMove,
              busy: text.nationalMoving,
            }
          : manager
            ? {
                title: text.managerTitle,
                choose: text.staffChooseClub,
                button: text.managerMove,
                busy: text.managerMoving,
              }
          : {
              title: hire ? text.signTitle : text.title,
              choose: staff ? text.staffChooseClub : text.chooseClub,
              button: hire ? text.sign : text.move,
              busy: hire ? text.signing : text.moving,
            };

  // What the move or the swap comes to, or why it cannot be made. The plan line is a live region that is always there.
  const plan: { tone: "pending" | "ok" | "refused"; message: string } =
    club === null
      ? { tone: "pending", message: words.choose }
      : sign
        ? !signable
          ? { tone: "pending", message: joinsValue === null ? text.expiresInvalid : text.joinsFromToday }
          : later || valid
            ? { tone: "ok", message: text.route(from, club.name) }
            : { tone: "pending", message: text.fixTerms }
        : loan
          ? loanEnds === null
            ? { tone: "pending", message: loanEndsValue === null ? text.expiresInvalid : text.loanEndsAfterToday }
            : { tone: "ok", message: text.route(from, club.name) }
          : swap && other === null
            ? { tone: "pending", message: board ? text.boardChooseMember : text.swapChoosePlayer }
            : !swap && !valid
              ? { tone: "pending", message: text.fixTerms }
              : outcome === null
                ? { tone: "pending", message: swap ? text.swapChecking : national ? text.nationalChecking : text.checking }
                : "error" in outcome
                  ? { tone: "refused", message: outcome.error }
                  : { tone: "ok", message: route(outcome.preview) };
  // A failed move is told for the club and terms it was tried with only (a swap: for the player picked).
  const failure = moveError !== null && moveError.key === key ? moveError.message : null;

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
        className="modal move-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={id("title")}
        aria-describedby={id("player")}
        aria-busy={moving || undefined}
        tabIndex={-1}
      >
        <header className="modal-head">
          <h2 id={id("title")}>{words.title}</h2>
          <p id={id("player")} className="move-player">
            {player.name}
          </p>
        </header>

        <div className="modal-body">
          {!staff && !sign && (
            <div className="move-mode" role="group" aria-label={text.modeLabel}>
              {(gameActions.startLoan ? MODES_WITH_LOAN : MODES).map(({ id: kindOfMove, label }) => (
                <button
                  key={kindOfMove}
                  type="button"
                  aria-pressed={kindOfMove === mode}
                  disabled={moving}
                  onClick={() => setMode(kindOfMove)}
                >
                  {label}
                </button>
              ))}
            </div>
          )}

          {/* A national team's job is taken with the club's: there is nothing he leaves. */}
          {!national && (
            <section className="move-section" aria-labelledby={id("from")}>
              <h3 id={id("from")}>{text.from}</h3>
              <div className="move-club">
                {player.club === null ? (
                  <span className="move-club-text">{from}</span>
                ) : (
                  <ClubLine uid={player.clubUid} name={player.club} />
                )}
              </div>
            </section>
          )}

          <section className="move-section" aria-labelledby={id("to")}>
            <h3 id={id("to")}>{text.to}</h3>
            {club === null ? (
              <>
                <label className="search move-search">
                  <svg viewBox="0 0 20 20" aria-hidden="true">
                    <circle cx="8.5" cy="8.5" r="5.5" />
                    <path d="m13 13 4.5 4.5" />
                  </svg>
                  <input
                    ref={searchInput}
                    role="combobox"
                    aria-label={national ? text.nationalSearchLabel : text.searchLabel}
                    aria-autocomplete="list"
                    aria-expanded={rows.length > 0}
                    aria-controls={id("clubs")}
                    aria-activedescendant={rows.length > 0 ? id(`club-${active}`) : undefined}
                    value={query}
                    placeholder={national ? nationListText.search : clubListText.search}
                    spellCheck={false}
                    autoComplete="off"
                    onChange={(e) => setQuery(e.currentTarget.value)}
                    onKeyDown={searchKeyDown}
                  />
                </label>
                {/* The box keeps the room of a full list, so that the dialog does not jump as results come and go. */}
                <div className="move-results-box" aria-busy={!settled || undefined}>
                  <ul
                    ref={results}
                    id={id("clubs")}
                    className="move-results"
                    role="listbox"
                    aria-label={national ? text.nationalResultsLabel : text.resultsLabel}
                  >
                    {rows.map((row, index) => (
                      <li
                        key={row.uid}
                        id={id(`club-${index}`)}
                        className={index === active ? "move-option active" : "move-option"}
                        role="option"
                        aria-selected={index === active}
                        // Focus stays in the search box: a click only picks.
                        onMouseDown={(event) => event.preventDefault()}
                        onClick={() => pick(row)}
                      >
                        {isNational(row) ? (
                          <NationLine team={row} />
                        ) : (
                          <>
                            <ClubLine uid={row.uid} name={row.name} women={row.women} />
                            <ReputationMeter value={row.reputation} />
                          </>
                        )}
                      </li>
                    ))}
                  </ul>
                  <p className={noteIsError ? "move-results-note error" : "move-results-note"} role="status">
                    {note}
                  </p>
                </div>
              </>
            ) : (
              <div className="move-club">
                {isNational(club) ? (
                  <NationLine team={club} />
                ) : (
                  <>
                    <ClubLine uid={club.uid} name={club.name} women={club.women} />
                    <ReputationMeter value={club.reputation} />
                  </>
                )}
                <button
                  ref={changeButton}
                  type="button"
                  className="move-change"
                  disabled={moving}
                  onClick={searchAgain}
                >
                  {national ? text.nationalChange : text.change}
                </button>
              </div>
            )}
          </section>

          {swap && club !== null && !isNational(club) && (
            <section className="move-section" aria-labelledby={id("swap-with")}>
              <h3 id={id("swap-with")}>{text.swapWith}</h3>
              {board ? (
                <BoardPicker
                  key={club.uid}
                  club={club}
                  self={player.uid}
                  seat={seat}
                  busy={moving}
                  listRef={seatList}
                  onPick={setSeat}
                  onChange={() => setSeat(null)}
                />
              ) : (
                <PartnerPicker
                  key={club.uid}
                  club={club}
                  partner={partner}
                  busy={moving}
                  inputRef={partnerInput}
                  onPick={setPartner}
                  onChange={() => setPartner(null)}
                />
              )}
            </section>
          )}

          {!sign && !swap && !loan && !staff && (
            <section className="move-section" aria-labelledby={id("fee-heading")}>
              <h3 id={id("fee-heading")}>{text.feeHeading}</h3>
              <div className="move-terms">
                <div className="move-term">
                  <label htmlFor={id("fee")}>{text.fee}</label>
                  <span className="move-money">
                    <span className="move-unit" aria-hidden="true">
                      {currencySymbol}
                    </span>
                    <input
                      id={id("fee")}
                      className={inputClass(feeVerdict)}
                      type="number"
                      min={0}
                      max={MAX_FEE_SHOWN}
                      step={1}
                      placeholder="0"
                      value={feeText}
                      readOnly={moving}
                      aria-invalid={feeVerdict.status === "invalid" || undefined}
                      aria-describedby={feeNote ? id("fee-note") : undefined}
                      onChange={(e) => setFeeText(e.currentTarget.value)}
                      onWheel={(e) => e.currentTarget.blur()}
                    />
                  </span>
                  {feeNote && (
                    <p id={id("fee-note")} className="move-note invalid">
                      {feeNote.message}
                    </p>
                  )}
                </div>
              </div>
            </section>
          )}

          {loan ? (
            <section className="move-section" aria-labelledby={id("loan-heading")}>
              <h3 id={id("loan-heading")}>{text.loanTitle}</h3>
              <div className="move-terms">
                <div className="move-term">
                  <label htmlFor={id("loan-ends")}>{fieldLabel("player", "loan.ends")}</label>
                  <DateInput
                    id={id("loan-ends")}
                    className={loanEnds === null ? "move-input invalid" : "move-input"}
                    value={loanEndsText}
                    min={gameDate ? dayAfter(gameDate) : undefined}
                    readOnly={moving}
                    aria-invalid={loanEnds === null || undefined}
                    onChange={setLoanEndsText}
                  />
                </div>
              </div>
            </section>
          ) : (
            <section className="move-section" aria-labelledby={id("contract")}>
              <h3 id={id("contract")}>{profileText.contract}</h3>
              {jobPicked ? (
                <div className="move-terms">
                  <div className="move-term">
                    <label htmlFor={id("job")}>{profileText.job}</label>
                    <select
                      id={id("job")}
                      className="move-input"
                      value={job ?? ""}
                      disabled={moving}
                      onChange={(e) => setJob(Number(e.currentTarget.value))}
                    >
                      {jobs.map((code) => (
                        <option key={code} value={code}>
                          {jobLabel(code)}
                        </option>
                      ))}
                    </select>
                    {(hire || hired === undefined) && (
                      <p className="move-note">{hire ? text.staffHireContract : text.staffContract}</p>
                    )}
                  </div>
                </div>
              ) : swap || staff ? (
                <p className="move-note">
                  {manager
                    ? text.managerContract
                    : board
                      ? text.boardContract
                      : staff
                        ? text.staffContract
                        : text.swapContract}
                </p>
              ) : (
                <div className="move-terms">
                  {dated && today !== null && (
                    <div className="move-term">
                      <label htmlFor={id("joins")}>{fieldLabel("player", "transfer.joins")}</label>
                      <DateInput
                        id={id("joins")}
                        className={joins === null ? "move-input invalid" : "move-input"}
                        value={joinsText}
                        min={isoFromNumber(today)}
                        readOnly={moving}
                        aria-invalid={joins === null || undefined}
                        onChange={setJoinsText}
                      />
                    </div>
                  )}
                  {/* On a later day the game makes the contract on its own terms. */}
                  {!later && (
                    <>
                      <div className="move-term">
                        <label htmlFor={id("wage")}>{fieldLabel("player", "contract.wage")}</label>
                        <span className="move-money">
                          <span className="move-unit" aria-hidden="true">
                            {currencySymbol}
                          </span>
                          <input
                            id={id("wage")}
                            className={inputClass(wageVerdict)}
                            type="number"
                            min={0}
                            step={1}
                            value={wageText}
                            readOnly={moving}
                            aria-invalid={wageVerdict.status === "invalid" || undefined}
                            aria-describedby={wageNote ? id("wage-note") : undefined}
                            onChange={(e) => setWageText(e.currentTarget.value)}
                            // A wheel turned over the focused input would change it: let go of it, so the dialog
                            // scrolls.
                            onWheel={(e) => e.currentTarget.blur()}
                          />
                        </span>
                        {wageNote && (
                          <p id={id("wage-note")} className={wageNote.invalid ? "move-note invalid" : "move-note"}>
                            {wageNote.message}
                          </p>
                        )}
                      </div>

                      <div className="move-term">
                        <label htmlFor={id("expires")}>{fieldLabel("player", "contract.expires")}</label>
                        <DateInput
                          id={id("expires")}
                          className={inputClass(expiresVerdict)}
                          value={expiresText}
                          readOnly={moving}
                          aria-invalid={expiresVerdict.status === "invalid" || undefined}
                          aria-describedby={expiresNote ? id("expires-note") : undefined}
                          onChange={setExpiresText}
                        />
                        {expiresNote && (
                          <p
                            id={id("expires-note")}
                            className={expiresNote.invalid ? "move-note invalid" : "move-note"}
                          >
                            {expiresNote.message}
                          </p>
                        )}
                      </div>
                    </>
                  )}
                </div>
              )}
            </section>
          )}

          {sign && agreed && (
            <p className="move-note">
              {text.replacesMove(
                agreed.club ?? profileText.none,
                agreed.joins ? formatDate(agreed.joins) : profileText.none,
              )}
            </p>
          )}

          <p className={`move-plan ${plan.tone}`} role="status">
            {plan.message}
          </p>
        </div>

        {failure !== null && (
          <div className="banner move-error" role="alert">
            {failure}
          </div>
        )}

        <footer className="modal-foot">
          <button ref={moveButton} type="button" className="primary" disabled={!canMove} onClick={() => void move()}>
            {moving ? words.busy : words.button}
          </button>
          <button ref={cancelButton} type="button" disabled={moving} onClick={onClose}>
            {text.cancel}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
