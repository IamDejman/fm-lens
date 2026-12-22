// Editing: the Rust commands that change the game, and how stored values are shown.

import { call, watchCommands } from "./api";
import { converts, fromCurrency, inCurrency, toPounds, toShown } from "./currency";
import type {
  ApplyReport,
  BatchUndo,
  BoardMember,
  BonusCondition,
  BonusTarget,
  CaptainRole,
  Clause,
  CompetitionBonus,
  ClubTeam,
  EditField,
  EditLogStatus,
  Entity,
  FieldEdit,
  FieldValues,
  FmDate,
  InjuryKind,
  LoggedChange,
  MassEntity,
  MassFilters,
  MassOperation,
  MassPreview,
  MassReport,
  ManagerPreview,
  LoanEndPreview,
  MovePreview,
  CancelPreview,
  Offer,
  MoveTerms,
  Nation,
  PersonTie,
  PreferenceKind,
  ReleasePreview,
  Promise as PlayerPromise,
  SelectionFreeze,
  TeamAction,
  TieKind,
} from "./types";

/** The fields of players or of staff the editor can change, in display order. */
export const editFields = (entity: Entity) => call<EditField[]>("edit_fields", { entity });

/** Freezes the money of the club `club`, or unfreezes it; the clubs whose money is frozen now. */
export const freezeMoney = (club: number, frozen: boolean) => call<number[]>("freeze_money", { club, frozen });

/** Protects the players of the club `club`, or stops; the clubs whose players are protected now. */
export const protectSquad = (club: number, on: boolean) => call<number[]>("protect_squad", { club, protected: on });

/** The clubs whose players are protected: healed, unbanned and their unhappiness removed while the app is connected. */
export const protectedClubs = () => call<number[]>("protected_clubs");

/** The clubs whose money is frozen: while the app is connected, their balance does not go down. */
export const frozenClubs = () => call<number[]>("frozen_clubs");

/** Freezes the attributes of the player `uid`, or unfreezes them; the players whose attributes are frozen now. */
export const freezeAttributes = (uid: number, frozen: boolean) => call<number[]>("freeze_attributes", { uid, frozen });

/** The players whose attributes are frozen: while the app is connected, they do not get worse. */
export const frozenPlayers = () => call<number[]>("frozen_players");

/**
 * How much of what `query` and the entity's filter in `filters` select is frozen, or of those of them with the
 * `selected` UIDs (the rows ticked in the list).
 */
export const frozenSelection = (
  entity: MassEntity,
  query: string,
  filters: MassFilters,
  selected?: readonly number[],
) => call<SelectionFreeze>("frozen_selection", { entity, query, filters, selected });

/**
 * Whether the mass edit or the undo that `command` answered `result` to froze (true) or unfroze anything; null when it
 * did neither, or `command` is another.
 */
export const massFreeze = (command: string, result: unknown): boolean | null => {
  if (command !== "apply_mass_edit" && command !== "undo_batch") {
    return null;
  }
  const { freeze } = result as MassReport | BatchUndo;
  return freeze !== null && freeze.count > 0 ? freeze.frozen : null;
};

/**
 * Hears a mass edit that froze or unfroze, and its undo, after which a profile's freeze box reads again what is
 * frozen. Returns what stops hearing.
 */
export const watchMassFreeze = (next: () => void) =>
  watchCommands((command, _args, result) => {
    if (massFreeze(command, result) !== null) {
      next();
    }
  });

/**
 * Sets every attribute of the player `uid` to its best: 20, and 1 for injury proneness and dirtiness. The changes are
 * logged as one batch, undone with `undoBatch`; `applied` counts them.
 */
/** Sets every attribute of the player to `level` (1 to 20); injury proneness and dirtiness, lower being better, to 21 - `level`. */
export const setAttributes = (uid: number, level: number) => call<MassReport>("set_attributes", { uid, level });

/** The nations of the people in the lists, by name: what a nation field can be set to. */
export const listNations = () => call<Nation[]>("list_nations");

/** Every editable field of one player or member of staff, as stored, read from the game now. */
export const readValues = (entity: Entity, uid: number) => call<FieldValues>("read_values", { entity, uid });

/** Writes `edits` (values as stored). Each one is checked and written on its own; refused ones change nothing. */
export const applyEdits = (entity: Entity, uid: number, edits: FieldEdit[]) =>
  call<ApplyReport>("apply_edits", { entity, uid, edits });

/** Every change written this session, newest first. */
export const changeLog = () => call<LoggedChange[]>("change_log");

/** What the log on disk of every session's changes holds, checked entry by entry; null when there is no log. */
export const editLogStatus = () => call<EditLogStatus | null>("edit_log_status");

/** Copies that log to the exports folder and shows the copy there. */
export const exportEditLog = async () => {
  const path = await call<string>("export_edit_log");
  await call("show_export", { path });
};

/** Writes back the old value of a logged change; fails if the game has changed the value since. */
export const undoChange = (id: number) => call<LoggedChange>("undo_change", { id });

/** Whether a logged change stands: written to the game that is loaded, and not undone. */
export const stands = (change: LoggedChange) => change.undoneAt === null && change.earlierGame !== true;

/**
 * Whether a change newer than `change`, to the same field of the same profile, still stands in `log` (newest first, as
 * the log is). The field then holds what the newer one wrote, so that one has to be undone first.
 */
export function changedLater(change: LoggedChange, log: readonly LoggedChange[]): boolean {
  for (const other of log) {
    if (other.id === change.id) {
      return false;
    }
    if (stands(other) && other.entity === change.entity && other.uid === change.uid && other.field === change.field) {
      return true;
    }
  }
  return false;
}

/** What a profile's standing fields are kept under: `player:1009102`. */
export const profileKey = (entity: Entity, uid: number) => `${entity}:${uid}`;

/**
 * The fields with a change in `log` that stands, by profile (see `profileKey`): what the profiles mark as applied.
 * A field stays in while any change to it stands, and goes once they are all undone.
 */
export function standingFields(log: readonly LoggedChange[]): ReadonlyMap<string, ReadonlySet<string>> {
  const byProfile = new Map<string, Set<string>>();
  for (const change of log) {
    if (!stands(change)) {
      continue;
    }
    const key = profileKey(change.entity, change.uid);
    const fields = byProfile.get(key);
    if (fields === undefined) {
      byProfile.set(key, new Set([change.field]));
    } else {
      fields.add(change.field);
    }
  }
  return byProfile;
}

/**
 * What each field held before the first change in `log` (newest first) that stands, as stored, by profile and field:
 * the game's own values of a profile that was edited.
 */
export function valuesBefore(log: readonly LoggedChange[]): ReadonlyMap<string, ReadonlyMap<string, number>> {
  const byProfile = new Map<string, Map<string, number>>();
  for (const change of log) {
    if (!stands(change)) {
      continue;
    }
    const key = profileKey(change.entity, change.uid);
    const fields = byProfile.get(key) ?? new Map<string, number>();
    // An older change of the field comes later, and takes the place of a newer one.
    byProfile.set(key, fields.set(change.field, change.old));
  }
  return byProfile;
}

/** The whole percentage the game shows (0–100) for a stored one (0–10000), for a profile that has no field table. */
export const wholePercent = (stored: number): number => Math.floor((stored + 50) / 100);

const floatBits = new DataView(new ArrayBuffer(4));

/** The float whose bits are `bits`, as an "f32" field stores it. */
function floatOf(bits: number): number {
  floatBits.setUint32(0, bits);
  return floatBits.getFloat32(0);
}

/** The bits of `value` as a 32-bit float. */
function bitsOf(value: number): number {
  floatBits.setFloat32(0, value);
  return floatBits.getUint32(0);
}

/**
 * The value the game shows for a stored one: attributes are stored 0–100 and shown 1–20, percentages are stored
 * 0–10000 and shown 0–100, money is stored in pounds and shown in the chosen currency (see `currency.ts`), and a
 * float is shown in hundredths (1922.83 as 192283). A blank, such as an asking price that is not set, is shown as it
 * is stored.
 */
export function shownValue(field: EditField, stored: number): number {
  if (field.kind === "i32") {
    return stored === field.blank ? stored : toShown(stored);
  }
  if (field.kind === "f32") {
    const value = floatOf(stored);
    return Math.round((field.scale === "price" ? inCurrency(value) : value) * 100);
  }
  switch (field.scale) {
    case "attribute":
      return Math.min(20, Math.max(1, Math.floor((stored + 2) / 5)));
    case "percent":
      return wholePercent(stored);
    default:
      return stored;
  }
}

/**
 * Whether `field` is stored otherwise than it is shown, as attributes, percentages and money in another currency than
 * pounds are: what is shown is rounded or converted, so a list of changes has the values as stored in a hover text.
 * False for a field the table lacks.
 */
export const isStoredFiner = (field: EditField | undefined): boolean =>
  field !== undefined &&
  field.scale !== "price" &&
  (field.scale !== "plain" || (field.kind === "i32" && converts));

/**
 * The stored value to write for a value typed as shown: the middle of the stored values the game shows as it; for
 * money, the nearest whole pound; for a float, its bits.
 */
export function storedValue(field: EditField, shown: number): number {
  if (field.kind === "i32") {
    return shown === field.blank ? shown : toPounds(shown);
  }
  if (field.kind === "f32") {
    // A price converted back from another currency may land a hair outside the range: the bits of a float that is
    // not negative run in the order of the values, so the range holds it in.
    return field.scale === "price"
      ? Math.min(field.max, Math.max(field.min, bitsOf(fromCurrency(shown / 100))))
      : bitsOf(shown / 100);
  }
  switch (field.scale) {
    case "attribute":
      return shown * 5;
    case "percent":
      return shown * 100;
    default:
      return shown;
  }
}

/** The values an input for `field` takes, as shown. */
export function shownRange(field: EditField): { min: number; max: number } {
  return { min: shownValue(field, field.min), max: shownValue(field, field.max) };
}

/**
 * The edit to send when the input of `field` holds `shown`, given the stored value it started from: null when
 * the game would show the same value as before, so an attribute's stored value is not rounded for nothing.
 */
export function editFor(field: EditField, stored: number, shown: number): FieldEdit | null {
  return shownValue(field, stored) === shown ? null : { field: field.key, expected: stored, value: storedValue(field, shown) };
}

/** The date a stored date value (a number like 20290630) stands for; null for 0 or anything that is not a date. */
export function dateFromNumber(value: number): FmDate | null {
  const year = Math.floor(value / 10_000);
  const month = Math.floor(value / 100) % 100;
  const day = value % 100;
  const days = new Date(Date.UTC(year, month, 0)).getUTCDate(); // days in that month
  return value > 0 && month >= 1 && month <= 12 && day >= 1 && day <= days ? { year, month, day } : null;
}

/** The stored value of a date: a number like 20290630. */
export const numberFromDate = (date: FmDate): number => date.year * 10_000 + date.month * 100 + date.day;

/** A stored date value as a date input holds it (`YYYY-MM-DD`); "" for 0 or anything that is not a date. */
export function isoFromNumber(value: number): string {
  const date = dateFromNumber(value);
  const pad = (n: number, width = 2) => String(n).padStart(width, "0");
  return date ? `${pad(date.year, 4)}-${pad(date.month)}-${pad(date.day)}` : "";
}

/** The stored date value of a date input's `YYYY-MM-DD`; null until it holds a whole, real date. */
export function numberFromIso(text: string): number | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(text.trim());
  if (!match) {
    return null;
  }
  const value = Number(match[1]) * 10_000 + Number(match[2]) * 100 + Number(match[3]);
  return dateFromNumber(value) ? value : null;
}

/**
 * Works out a mass edit: `operations` on every player, member of staff or club that `query` and the entity's
 * filter in `filters` select, or only on those of them with the `selected` UIDs (the rows ticked in the list), from
 * the values the game holds now, and with `freeze` their attributes or money frozen (true) or unfrozen, which needs
 * no operations. Nothing is written until `applyMassEdit`.
 */
export const planMassEdit = (
  entity: Entity,
  query: string,
  filters: MassFilters,
  operations: MassOperation[],
  freeze: boolean | null = null,
  selected?: readonly number[],
) => call<MassPreview>("plan_mass_edit", { entity, query, filters, operations, freeze, selected });

/** Writes the mass edit previewed as `id`, exactly as shown; each change only if the value is still the one previewed. */
export const applyMassEdit = (id: number) => call<MassReport>("apply_mass_edit", { id });

/** Undoes every change of a mass edit that is not undone yet, and what it froze or unfroze. */
export const undoBatch = (batch: number) => call<BatchUndo>("undo_batch", { batch });

/**
 * Checks that the player `uid` can move to the club `club` on `terms`, and names both clubs. Nothing is written;
 * when he cannot move, the error says why (a loan, a squad list with no room, ...).
 */
export const planClubMove = (uid: number, club: number, terms: MoveTerms, fee?: number) =>
  call<MovePreview>("plan_club_move", { uid, club, terms, fee });

/**
 * Checks that the player `uid` can be released from his club, and names it. Nothing is written; when he cannot be
 * released, the error says why (a loan, ...).
 */
export const planRelease = (uid: number) => call<ReleasePreview>("plan_release", { uid });

/**
 * Releases the player from his club, which leaves him a free agent: logged as a change of his `club` to 0, and undone
 * like a move.
 */
export const releasePlayer = (uid: number) => call<LoggedChange>("release_player", { uid });

/**
 * Points the player's tie `index` at another nation or club (by UID), and gives a training another homegrown rule;
 * what is left out stays. Logged and undone like any change.
 */
export const changeTie = (uid: number, index: number, change: { nation?: number; club?: number; rule?: number }) =>
  call<LoggedChange>("change_tie", { uid, index, ...change });

/**
 * Gives the clause shown as `expected` of the player's contract another amount (pounds) or condition; what is left out stays, and
 * only what the clause has can be changed. Logged and undone like any change.
 */
export const changeClause = (uid: number, expected: Clause, change: { amount?: number; condition?: number }) =>
  call<LoggedChange>("change_clause", { uid, expected, ...change });

/**
 * Pays `amount` pounds for the contract bonus shown as `expected`, which keeps its competition or award and its
 * condition. Logged and undone like any change.
 */
export const changeBonus = (uid: number, expected: CompetitionBonus, amount: number) =>
  call<LoggedChange>("change_bonus", { uid, index: expected.index, key: expected.key, expected: expected.amount, amount });

/**
 * Pays the competition bonus shown as `expected` for `to`, one of its `choices`; `target` is the competition a
 * qualification bonus is for, one of `bonusTargets`. Logged and undone like any change.
 */
export const changeBonusCondition = (uid: number, expected: CompetitionBonus, to: BonusCondition, target: number | null) =>
  call<LoggedChange>("change_bonus_condition", {
    uid,
    index: expected.index,
    key: expected.key,
    expected: expected.condition,
    to,
    target,
  });

/** The competitions a qualification bonus of the competition at `key` can be for, the best known first. */
export const bonusTargets = (key: number) => call<BonusTarget[]>("bonus_targets", { key });

/** Takes the clause shown as `expected` out of the player's contract. Logged and undone like any change. */
export const removeClause = (uid: number, expected: Clause) => call<LoggedChange>("remove_clause", { uid, expected });

/**
 * Gives the player's contract a clause of `kind` (see `ADDABLE_CLAUSES`) of `amount` pounds, where it has none of that
 * kind and its list has room (see `PlayerDetails.clauseRoom`). Logged and undone like any change.
 */
export const addClause = (uid: number, kind: number, amount: number) =>
  call<LoggedChange>("add_clause", { uid, kind, amount });

/** Takes the player's tie `index` out of his list. Logged and undone like any change. */
export const removeTie = (uid: number, index: number) => call<LoggedChange>("remove_tie", { uid, index });

/**
 * Gives the player a tie to the nation or club with the UID `target`, under the homegrown rule `rule` for a training,
 * where his list has room (see `PlayerDetails.tieRoom`). Logged and undone like any change.
 */
export const addTie = (uid: number, tie: TieKind, target: number, rule?: number) =>
  call<LoggedChange>("add_tie", { uid, tie, target, rule });

/**
 * Gives the preference `index` of the player `uid`, or of the member of staff `uid` for `staff`, the strength
 * `strength`, 1 to 100.
 */
export const changePreference = (uid: number, staff: boolean, index: number, strength: number) =>
  call<LoggedChange>("change_preference", { uid, staff, index, strength });

/** Gives the rivalry of the club `club` with the club `rival` the strength `strength`, 1 to 100; without one, ends it. */
export const changeRival = (club: number, rival: number, strength: number | null) =>
  call<LoggedChange>("change_rival", { club, rival, strength });

/** Gives a part of a kit of the club `club` the colour `colour` ("#RRGGBB"): its main colour, or for `trim` its trim. */
export const setKitColour = (club: number, kit: string, part: string, trim: boolean, colour: string) =>
  call<LoggedChange>("set_kit_colour", { club, kit, part, trim, colour });

/**
 * Sets `field` of the debt at `index` in the list of the club `club` to `value`, pounds or for `ends` a date as a
 * number; `from` is the value shown, and a debt that holds another by now is refused.
 */
export const setClubDebt = (
  club: number,
  index: number,
  field: "amount" | "monthly" | "interest" | "ends",
  from: number,
  value: number,
) => call<LoggedChange>("set_club_debt", { club, index, field, from, value });

/**
 * Sets `field` of the sponsorship at `index` in the list of the club `club` to `value`, pounds or for `expires` a
 * date as a number; `from` is the value shown, and an agreement that holds another by now is refused.
 */
export const setClubSponsorship = (
  club: number,
  index: number,
  field: "annual" | "total" | "expires",
  from: number,
  value: number,
) => call<LoggedChange>("set_club_sponsorship", { club, index, field, from, value });

/** Has FM add a sponsorship of `kind` to the club, on starting terms for the profile's inputs to change. */
export const addSponsorship = (club: number, kind: number) => call<LoggedChange>("add_sponsorship", { club, kind });

/** Has FM remove the sponsorship at `index` in the club's list, shown as worth `annual` a season and `total`. */
export const removeSponsorship = (club: number, index: number, annual: number, total: number) =>
  call<LoggedChange>("remove_sponsorship", { club, index, annual, total });

/** Has FM add an affiliation between the clubs, with `club` as the senior club or the feeder. */
export const addClubLink = (club: number, other: number, senior: boolean) =>
  call<LoggedChange>("add_club_link", { club, other, senior });

/** Has FM remove the affiliation between the clubs. */
export const removeClubLink = (club: number, other: number) =>
  call<LoggedChange>("remove_club_link", { club, other });

/**
 * Sets a term of the affiliation between the clubs: `fee` in pounds a year, `loans` and `firstOption` as 0 or 1, and
 * `ends` as a date number, 0 for none. `from` is the value shown; a link that holds another by now is refused.
 */
export const setClubLink = (
  club: number,
  other: number,
  field: "fee" | "loans" | "firstOption" | "ends",
  from: number,
  value: number,
) => call<LoggedChange>("set_club_link", { club, other, field, from, value });

/** Gives the stadium the club `club` plays at the name `name`. */
/** Has FM move the club to the ground the club `host` plays at, as a tenant. */
export const shareGround = (club: number, host: number) => call<LoggedChange>("share_ground", { club, host });

export const renameStadium = (club: number, name: string) => call<LoggedChange>("rename_stadium", { club, name });

/** Has the club `club` play at the stadium the club `host` plays at. */

/** Makes the club `rival` a rival of the club `club`, at `strength`, 1 to 100. */
export const addRival = (club: number, rival: number, strength: number) =>
  call<LoggedChange>("add_rival", { club, rival, strength });

/** What a preference can be pointed at: a club, for a club one, or a player or member of staff, for a person one. */
export type PreferenceTargetKind = "club" | "player" | "staff";

/**
 * Points the preference `index` of the player `uid`, or of the member of staff `uid` for `staff`, at the club, player
 * or member of staff `targetUid`, keeping its strength.
 */
export const pointPreference = (
  uid: number,
  staff: boolean,
  index: number,
  targetKind: PreferenceTargetKind,
  targetUid: number,
) => call<LoggedChange>("point_preference", { uid, staff, index, targetKind, targetUid });

/**
 * Adds the club, player or member of staff `targetUid` to the list of the player `uid`, or of the member of staff
 * `uid` for `staff`, as one he favours or dislikes (`kind`) with the strength `strength`, 1 to 100; a favoured
 * person as his father, brother, son or relative for `tie`.
 */
export const addPreference = (
  uid: number,
  staff: boolean,
  kind: PreferenceKind,
  targetKind: PreferenceTargetKind,
  targetUid: number,
  strength: number,
  tie: PersonTie | null = null,
) => call<LoggedChange>("add_preference", { uid, staff, kind, targetKind, targetUid, strength, tie });

/** Takes the preference `index` out of the list of the player `uid`, or of the member of staff `uid` for `staff`. */
export const removePreference = (uid: number, staff: boolean, index: number) =>
  call<LoggedChange>("remove_preference", { uid, staff, index });

/** Gives the language `index` of the player `uid`, or of the member of staff `uid` for `staff`, the level `level`, 1 to 10. */
export const changeLanguage = (uid: number, staff: boolean, index: number, level: number) =>
  call<LoggedChange>("change_language", { uid, staff, index, level });

/** The names of the languages a person can be given, in order. Only reads the game. */
export const languageChoices = () => call<string[]>("language_choices");

/**
 * Has the game give the player `uid`, or the member of staff `uid` for `staff`, the language `name`, one of
 * `languageChoices`, at `level`, 1 to 10. Logged and undone like any change.
 */
export const addLanguage = (uid: number, staff: boolean, name: string, level: number) =>
  call<LoggedChange>("add_language", { uid, staff, name, level });

/** Takes the language `index` out of the list of the player `uid`, or of the member of staff `uid` for `staff`. */
export const removeLanguage = (uid: number, staff: boolean, index: number) =>
  call<LoggedChange>("remove_language", { uid, staff, index });

/** The homegrown rules `changeTie` and `addTie` write, by the game's code. */
export const homegrownRules = () => call<number[]>("homegrown_rules");

/** Checks that the member of staff can move to the club, and names the clubs; the error says why he cannot. */
export const planStaffMove = (uid: number, club: number, job?: number) =>
  call<ManagerPreview>("plan_staff_move", { uid, club, job });

/** Moves the member of staff to the club, in the departments he works in; logged and undone like any change. */
export const moveStaff = (uid: number, club: number, job?: number) =>
  call<LoggedChange>("move_staff", { uid, club, job });

/** The board of the club, the most senior seats first. Only reads the game. */
export const boardMembers = (club: number) => call<BoardMember[]>("board_members", { club });

/** Checks the two board members can swap seats, and names their clubs and jobs. Nothing is written. */
export const planBoardSwap = (uid: number, other: number) => call<MovePreview>("plan_board_swap", { uid, other });

/** Swaps the seats of two board members, each taking the other's club, job and wage; logged and undone as one. */
export const swapBoard = (uid: number, other: number) => call<LoggedChange>("swap_board", { uid, other });

/** Checks the human manager can be made the manager of the club, and names who it dismisses. Nothing is written. */
export const planManagerMove = (uid: number, club: number) => call<ManagerPreview>("plan_manager_move", { uid, club });

/** Has the game make the human manager the club's manager, as its own editor does; logged, with no undo. */
export const moveManager = (uid: number, club: number) => call<LoggedChange>("move_manager", { uid, club });

/** Checks the human manager can be given the nation's senior team, and names who it dismisses. Nothing is written. */
export const planNationalMove = (uid: number, nation: number, women: boolean) =>
  call<ManagerPreview>("plan_national_move", { uid, nation, women });

/** Has the game make the human manager the manager of the nation's senior team; logged, with no undo. */
export const moveToNation = (uid: number, nation: number, women: boolean) =>
  call<LoggedChange>("move_to_nation", { uid, nation, women });

/** Gives the member of staff another job at his club (a contract code); logged and undone like any change. */
export const changeStaffJob = (uid: number, job: number) => call<LoggedChange>("change_staff_job", { uid, job });

/** Whether FM makes the job change itself, which can't be undone. Nothing is written; the error says why not. */
export const planStaffJob = (uid: number, job: number) => call<boolean>("plan_staff_job", { uid, job });

/** The jobs `changeStaffJob` gives, by contract code. */
export const staffJobs = () => call<number[]>("staff_jobs");

/** Moves the player to the senior team of the club on `terms`; the move is logged and undone like any change. */
export const movePlayer = (uid: number, club: number, terms: MoveTerms, fee?: number) =>
  call<LoggedChange>("move_player", { uid, club, terms, fee });

/**
 * Checks that the players `uid` and `other` can swap clubs, each joining the other's senior team on his own contract,
 * and names the clubs (`from` is the club of `uid`). Nothing is written; when they cannot, the error says why.
 */
export const planClubSwap = (uid: number, other: number) => call<MovePreview>("plan_club_swap", { uid, other });

/** Swaps the clubs of two players; logged as one change of the first player's club, undone as one. */
export const swapPlayers = (uid: number, other: number) => call<LoggedChange>("swap_players", { uid, other });

/**
 * Heals every current injury of the player, as the game does when he gets over them. Logged as one change of his
 * field `injuries` from how many he had to 0, and undone as one; fails when he has none.
 */
export const healPlayer = (uid: number) => call<LoggedChange>("heal_player", { uid });
/** Makes the injury `index` of the player `uid` last `days` days from when it began, at the most: 1 to 730. */
export const changeInjury = (uid: number, index: number, days: number) =>
  call<LoggedChange>("change_injury", { uid, index, days });
/** Takes the injury `index` out of the list of the player `uid`; his others stay. */
export const removeInjury = (uid: number, index: number) => call<LoggedChange>("remove_injury", { uid, index });

/** Closes the open promise at `index` in the promises of the player `uid`. */
export const closePromise = (uid: number, index: number, promise: PlayerPromise) =>
  call<LoggedChange>("close_promise", { uid, index, promise });

/** The kinds of injury the game knows, in its order. */
export const injuryKinds = () => call<InjuryKind[]>("injury_kinds");

/** Has the game give the player an injury of the kind with UID `kind`; it picks how long it lasts. */
export const addInjury = (uid: number, kind: number) => call<LoggedChange>("add_injury", { uid, kind });

/** Has FM remove the objective `id` from the club's vision; `name` is what the change is listed under. */
export const removeObjective = (uid: number, id: string, name: string) =>
  call<LoggedChange>("remove_objective", { uid, id, name });

/** Has FM add the age or contract policy `kind` to the club's vision. */
export const addObjective = (uid: number, kind: number, value: number, priority: number, name: string) =>
  call<LoggedChange>("add_objective", { uid, kind, value, priority, name });

/** Has FM mark the open objective `id` achieved (1) or failed (2). */
export const settleObjective = (uid: number, id: string, status: 1 | 2, name: string) =>
  call<LoggedChange>("settle_objective", { uid, id, status, name });

/** Gives the club `uid` another name, another short name, or both; null leaves one as it is. */
export const renameClub = (uid: number, name: string | null, shortName: string | null) =>
  call<LoggedChange>("rename_club", { uid, name, shortName });

/** The names the game gives the club `uid` without FM Lens's file of club names, where the file gives it others. */
export const gameClubNames = (uid: number) =>
  call<{ name: string | null; shortName: string | null } | null>("game_club_names", { uid });

/** Has the game grant the player a work permit for his club's country, or take it away. */
export const setWorkPermit = (uid: number, granted: boolean) =>
  call<LoggedChange>("set_work_permit", { uid, granted });
/** Whether FM's rules say the player needs a work permit for his club; null where FM Lens cannot ask. */
export const workPermitNeeded = (uid: number) => call<boolean | null>("work_permit_needed", { uid });

/** Has the game loan the player to the senior team of `club` from today until `ends` (a number like 20270630). */
export const startLoan = (uid: number, club: number, ends: number) =>
  call<LoggedChange>("start_loan", { uid, club, ends });

/** The clubs the player's loan would end between: the one he is loaned to, then his own. Only reads. */
export const planEndLoan = (uid: number) => call<LoanEndPreview>("plan_end_loan", { uid });

/** Has the game end the player's loan today: he goes back to his own club. */
export const endLoan = (uid: number) => call<LoggedChange>("end_loan", { uid });

/** The moves FM agreed for the player on a later day, as cancelling them finds them; rejects when they cannot be. */
export const planCancelFutureTransfers = (uid: number) =>
  call<CancelPreview>("plan_cancel_future_transfers", { uid });

/** Has the game cancel every move it agreed for the player on a later day. Nothing undoes it. */
export const cancelFutureTransfers = (uid: number, preview: number) =>
  call<LoggedChange[]>("cancel_future_transfers", { uid, preview });

/** The live offers for the player that withdrawing would withdraw; rejects when they cannot be. */
export const planWithdrawOffers = (uid: number) => call<Offer[]>("plan_withdraw_offers", { uid });

/** Has the game withdraw the offers made for the player: `offers` are the ids shown. Nothing undoes it. */
export const withdrawOffers = (uid: number, offers: number[]) =>
  call<LoggedChange[]>("withdraw_offers", { uid, offers });

/** Has the game end one offer for the player: withdrawn by the bidding club, or rejected. Nothing undoes it. */
export const endOffer = (uid: number, offer: number, reject: boolean) =>
  call<LoggedChange>("end_offer", { uid, offer, reject });

/** Has the game list the club as interested in the player, or take it out of that list. */
export const setInterest = (uid: number, club: number, interested: boolean) =>
  call<LoggedChange>("set_interest", { uid, club, interested });

/** Has the game sign the free agent for the senior team of `club` on its own terms; `terms` then replace them. */
export const signFreeAgent = (uid: number, club: number, terms: MoveTerms) =>
  call<LoggedChange>("sign_free_agent", { uid, club, terms });

/** Has the game agree the free agent's signing for the senior team of `club` today, to join it on `joins` (yyyymmdd). */
export const signFreeAgentLater = (uid: number, club: number, joins: number) =>
  call<LoggedChange>("sign_free_agent_later", { uid, club, joins });

/**
 * Lifts every current ban of the player, as the game does once he has served them; his other absences stay. Logged
 * as one change of his field `bans` from how many he had to 0, and undone as one; fails when he has none.
 */
export const liftBans = (uid: number) => call<LoggedChange>("lift_bans", { uid });

/**
 * Ends today every reason to be unhappy of the player that lasts, as the game's own "Remove unhappiness" does: they
 * stay listed as over, which keeps the game from raising them again the next day. Logged as one change of his field
 * `contract.unhappiness` from how many lasted to 0, and undone as one; fails when none lasts.
 */
export const removeUnhappiness = (uid: number) => call<ApplyReport>("remove_unhappiness", { uid });

/**
 * Keeps the player from retiring: the retirement the game has planned for him is taken out of its plans, and he gets
 * the trait "Will play football as long as possible" in place of "Will retire at top". Logged as one change of his
 * field `retirement` to 0, and undone as one; fails with "retirement.none" when there is nothing to change.
 */
export const keepPlaying = (uid: number) => call<LoggedChange>("keep_playing", { uid });

/** Keeps the member of staff from retiring: the retirement the game has planned is taken out of its plans. */
export const keepWorking = (uid: number) => call<LoggedChange>("keep_working", { uid });

/** The teams of a club, the senior team first, with their players and the live values a squad screen shows. */
export const clubSquads = (uid: number) => call<ClubTeam[]>("club_squads", { uid });

/**
 * Makes the player `uid` the captain or vice-captain of the club's team `team` (see `ClubTeam.index`); he must play
 * for that team. When he held the other role, the two captains swap. Logged with `captaincy` and undone as one change.
 * Fails with "captain.notInTeam" or "captain.unchanged".
 */
export const setCaptain = (club: number, team: number, role: CaptainRole, uid: number) =>
  call<LoggedChange>("set_captain", { club, team, role, uid });

/**
 * Does `action` to every player of the club's team `team`, those out on loan too. The changes are logged as one
 * batch, undone with `undoBatch`; `applied` counts the changes (an injured player healed counts once).
 */
export const teamAction = (club: number, team: number, action: TeamAction) =>
  call<MassReport>("team_action", { club, team, action });
