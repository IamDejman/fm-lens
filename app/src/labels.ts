// Text of the player, staff and club profiles and lists, as the components import it. The wording is in i18n/en.ts,
// i18n/tr.ts and i18n/es.ts (one shape, one file per language); this file hands out the language chosen at startup (see
// i18n/index.ts) under the names the components use. Keys of the game data map to the names FM uses; every other
// string of the panels is in `profileText` (those only the club panel has, in `clubProfileText`), and those of the
// player, staff and club lists in `playerListText`, `staffListText` and `clubListText`. Editing has `editText` (and
// `fieldLabel` for the names of the fields), the Changes view `changesText`, mass editing `massEditText`, comparing
// players `comparisonText`, moving a player to another club (or swapping him with one) `moveText`, releasing him
// `releaseText`, ending his loan `endLoanText`, cancelling a transfer agreed for a later day `cancelTransferText`, his
// nationalities and homegrown status `tieText`, a club's squad `squadText`, the sidebar and the connect panel
// `appText`, and new versions of the app `updateText`.
// A new language only has to provide a dictionary of the same shape (and be added to i18n/index.ts, with a flag in
// SettingsMenu.tsx).

import { formatNumber } from "./format";
import { intlLocale, strings } from "./i18n";
import type { Strings } from "./i18n/en";
import type { CaptainRole, Entity, Nation } from "./types";

export const ATTRIBUTE_LABELS = strings.attributes;

export type AttributeKey = keyof Strings["attributes"];

/** What each attribute of a player measures, for the box over its row. */
export const ATTRIBUTE_NOTES: Record<AttributeKey, string> = strings.attributeNotes;

export const STAFF_ATTRIBUTE_LABELS = strings.staffAttributes;

export type StaffAttributeKey = keyof Strings["staffAttributes"];

export const STAFF_ATTRIBUTE_NOTES: Record<StaffAttributeKey, string> = strings.staffAttributeNotes;

export const PERSONALITY_LABELS = strings.personality;

export type PersonalityKey = keyof Strings["personality"];

export const PERSONALITY_NOTES: Record<PersonalityKey, string> = strings.personalityNotes;

export const POSITION_LABELS = strings.positions;

export type PositionKey = keyof Strings["positions"];

/** The abbreviation of a position by its key ("st" is "ST"); a key the table lacks is shown upper-cased. */
export function positionLabel(key: string): string {
  return labelIn(POSITION_LABELS, key) ?? key.toUpperCase();
}

export const CLUB_FACILITY_LABELS = strings.clubFacilities;

export const NATION_STYLE_LABELS = strings.nationStyle;

export const SUPPORTER_TRAIT_LABELS = strings.supporterTraits;

/** The kinds of supporters, in the order of the supporter-mix bar. */
export const SUPPORTER_MIX_LABELS = strings.supporterMix;

export type SupporterMixKey = keyof Strings["supporterMix"];

/** FM's job codes as stored in contracts, with their names. */
const JOB_LABELS: Partial<Record<number, string>> = strings.jobs;

export const profileText = strings.profile;

/**
 * The name of a job code from a contract. An odd code above 1 is the player-coach variant of the
 * code below it. A person without a contract (`null`) has no job; codes the table does not know
 * are shown as they are.
 */
export function jobLabel(code: number | null): string {
  if (code === null) {
    return profileText.none;
  }
  const label = JOB_LABELS[code];
  if (label !== undefined) {
    return label;
  }
  const coach = code > 1 && code % 2 === 1 ? JOB_LABELS[code - 1] : undefined;
  return coach !== undefined ? profileText.playerCoach(coach) : profileText.unknownJob;
}

/** The names of the nations a nation field can be set to, by address, once they have been read (see `fieldTable`). */
const NATION_UID_NAMES = new Map<number, string>();
const NATION_NAMES = new Map<number, string>();

/** Keeps the names of `nations`, for the nation field's select and for the change log. */
export function nameNations(nations: readonly Nation[]): void {
  for (const nation of nations) {
    NATION_NAMES.set(nation.address, nation.name);
    if (nation.uid != null) NATION_UID_NAMES.set(nation.uid, nation.name);
  }
}

/** How the codes of a field that holds codes from a list (see `EditField.choices`) are named, by the field's key. */
/**
 * The substitution rules a competition can be given, by the game's number for each: how many substitutions it
 * allows, from how many named, and the stoppages it keeps them to (0 for any).
 */
const SUBSTITUTIONS = new Map<number, [allowed: number, named: number, stoppages: number]>(
  (
    [
      [2, 3, 3, 0], [6, 3, 4, 0], [1, 3, 5, 0], [7, 3, 6, 0], [0, 3, 7, 0], [10, 3, 9, 0], [41, 3, 10, 0], [25, 3, 11, 0], [8, 3, 12, 0], [21, 4, 7, 0], [26, 4, 9, 0], [50, 4, 12, 0], [23, 5, 5, 0], [72, 5, 6, 0], [20, 5, 7, 0], [16, 5, 8, 0], [17, 5, 9, 0], [66, 5, 10, 0], [64, 5, 11, 0], [48, 5, 12, 0], [74, 5, 15, 0], [30, 6, 7, 0], [24, 6, 9, 0], [46, 6, 11, 0], [33, 6, 12, 0], [84, 6, 15, 0], [9, 7, 7, 0], [47, 7, 9, 0], [35, 7, 12, 0], [36, 8, 12, 0], [89, 9, 9, 0], [37, 9, 12, 0], [86, 10, 10, 0], [65, 10, 11, 0], [38, 10, 12, 0], [39, 11, 12, 0], [40, 12, 12, 0], [18, 15, 15, 0], [77, 3, 7, 3], [54, 4, 12, 3], [78, 5, 5, 3], [71, 5, 6, 3], [56, 5, 7, 3], [58, 5, 9, 3], [59, 5, 10, 3], [69, 5, 11, 3], [61, 5, 12, 3], [73, 5, 15, 3], [83, 6, 12, 3], [82, 6, 15, 3], [88, 7, 7, 3], [85, 7, 9, 3], [81, 7, 12, 3], [90, 9, 9, 3],
    ] as const
  ).map(([rule, ...rest]) => [rule, rest]),
);

/** The name of a competition's substitution rule: "5 from 9", or what stands for no rule of its own (255). */
function substitutionsLabel(code: number): string | undefined {
  if (code === 255) {
    return editText.substitutionsUnset;
  }
  const rule = SUBSTITUTIONS.get(code);
  return rule && editText.substitutions(...rule);
}

const CHOICE_NAMES = new Map<string, (code: number) => string>([
  ["contract.squad_status", profileText.squadStatusName],
  ["coaching_licence", profileText.licenceName],
  ["formation.in_possession", profileText.formationName],
  ["formation.out_of_possession", profileText.formationName],
  // A nation's people may hold another nationality as well (0), or may not (2).
  ["dual_nationality", (code) => (code === 0 ? strings.nationList.allowed : strings.nationList.notAllowed)],
  ["finance.benefactor", (code) => strings.clubProfile.benefactorKinds[code] ?? formatNumber(code)],
  ["info.ownership", (code) => strings.clubProfile.ownershipKinds[code - 1] ?? formatNumber(code)],
  // A loan's future fee: one the borrower must pay when the loan ends (100), or one it may (254).
  ["loan.fee_condition", (code) => (code === 100 ? profileText.agreement.mandatory : profileText.agreement.optional)],
  // A competition's video referee: none (4), or one of the three ways the game runs it. Goal-line technology: on (100).
  ["var", (code) => (code >= 1 && code <= 3 ? `${editText.yes} (${code})` : editText.no)],
  ["goal_line", (code) => (code === 100 ? editText.yes : editText.no)],
  ["substitutions", (code) => substitutionsLabel(code) ?? formatNumber(code)],
  ["nation", (address) => NATION_NAMES.get(address) ?? editText.unknownNation],
]);

/** What the blank of the field `key` stands for (see `EditField.blank`): "Never" for a nation's years to naturalise. */
export function blankLabel(key: string): string {
  return key === "naturalisation" ? strings.nationList.never : editText.none;
}

/**
 * The name of `code`, a value of the field `key` that holds codes from a list; a field whose codes have no names
 * shows them as numbers. A code the game holds that the field does not offer is named the same way.
 */
/** The band FM shows for a board objective's importance (1 to 10). The edit menu adds the number, to tell them apart. */
export function importanceLevel(code: number): string {
  const v = clubProfileText.vision;
  return code >= 9 ? v.required : code >= 7 ? v.desired : code >= 4 ? v.preferred : v.favoured;
}

export function choiceLabel(key: string, code: number): string {
  const v = clubProfileText.vision;
  if (key.startsWith("goal.")) {
    const goals: Record<number, string> = {
      1: v.win, 7: v.topHalf, 9: key.startsWith("goal.1301426.") ? v.challengeFA : v.challenge, 10: v.latter,
      29: v.attempt, 32: v.midTable, 33: v.compete, 36: v.avoid,
    };
    return goals[code] ?? formatNumber(code);
  }
  if (key.startsWith("importance.") && code >= 1 && code <= 10) return `${importanceLevel(code)} (${code})`;
  return CHOICE_NAMES.get(key)?.(code) ?? formatNumber(code);
}

/**
 * The jobs the staff list can be filtered by, one entry each, in the order of their names (as the language
 * sorts them). The odd codes (player-coaches) are left out: a filter on a coaching job finds them too. So is
 * "Player" (code 1), which is no job of a member of staff and, with the next code added, would match the coaches.
 */
export const JOB_FILTER_OPTIONS: readonly { code: number; label: string }[] = Object.keys(JOB_LABELS)
  .map(Number)
  .filter((code) => code > 1)
  .map((code) => ({ code, label: jobLabel(code) }))
  .sort((a, b) => a.label.localeCompare(b.label, intlLocale));

/** The player list: search, filter bar and columns. */
export const playerListText = strings.playerList;

/** FM Lens's scouting estimates: roles, likeness, development, top players and other careers. */
export const scoutText = strings.scout;

/** The staff list. */
export const staffListText = strings.staffList;

/** Best for: the select that ranks the player and staff lists, and its column. */
export const bestForText = strings.bestFor;

/** The club profile: what the player and staff panels do not have. */
export const clubProfileText = strings.clubProfile;

/** The club list, with the sidebar entry and the status-line count that go with it. */
export const clubListText = strings.clubList;

/** Nations of the people in the save. */
export const nationListText = strings.nationList;

/** Senior stadiums, one per club. */
export const stadiumListText = strings.stadiumList;
export const officialListText = strings.officialList;

/** Competitions and awards, read-only. */
export const competitionListText = strings.competitionList;
export const awardListText = strings.awardList;

/**
 * The app around the lists: the sidebar (and the note at its foot, which depends on the connection, see
 * `ConnectionInfo.editable`), the status line and the connect panel.
 */
export const appText = strings.app;

/** New versions: the notice at the head of the page and Check for updates at the foot of the window. */
export const updateText = strings.update;

/** Asking for a star on GitHub. */
export const starText = strings.star;

/** Support FM Lens: the button and the window it opens. */
export const supportText = strings.support;

/** A version of the game the editor was not checked with, or whose data did not check out: the notice about it. */
export const compatibilityText = strings.compatibility;

/** What each of the checks the editor makes before it writes is about, as the notice and the errors name them. */
export const CHECK_NAMES = strings.checks;

/** Editing a person or a club: the Edit button, the inputs, and the footer under the profile. */
export const editText = strings.edit;

/** The Changes view: what was written to the game this session. */
export const changesText = strings.changes;

/** Mass editing: the button in the toolbar of a list and the dialog it opens. */
export const massEditText = strings.massEdit;

/** Exporting players to a file: the button and the dialog. */
export const exportText = strings.export;

/** Sharing a card of a player: the button, the dialog and the card. */
export const shareText = strings.share;

/** Comparing players: the button in a profile, the tray under the player list and the dialog. */
export const comparisonText = strings.comparison;

/** Moving a player to another club, or swapping him with one: the button in his profile and the dialog it opens. */
export const moveText = strings.move;

/** Renaming a club: the button in its profile and the dialog it opens. */
export const renameText = strings.rename;

/** Releasing a player from his club: the button beside Transfer in his profile and the dialog it opens. */
export const releaseText = strings.release;
export const endLoanText = strings.endLoan;
export const cancelTransferText = strings.cancelTransfer;
export const withdrawOffersText = strings.withdrawOffers;

/** Report a problem: the dialog the button at the foot of the window opens. */
export const reportText = strings.report;
export const wishText = strings.wish;

/** Copying a player onto others, and saved player templates. */
export const templatesText = strings.templates;

/** A player's secondary nationalities and homegrown status: the group in his profile and its dialog. */
export const tieText = strings.ties;
export const listText = strings.lists;

/** A contract's bonuses and clauses: the button under them in the profile and its dialog. */
export const clauseText = strings.clauses;

/** A club's squad: the tab of its profile with its teams' players, the actions on a team and the captains. */
export const squadText = strings.squad;

/** The kinds of team the game calls a B team and your club's youth candidates (see `ClubTeam.kind`). */
const B_TEAM_KIND = 3;
export const YOUTH_CANDIDATES_KIND = 22;

/** What names a team: its place in the club's list, and where it is known the kind and age limit the game gives it. */
export interface TeamId {
  index: number;
  kind?: number;
  ageLimit?: number | null;
}

/**
 * The name of a club's team as its squad screen shows it: the first team, a team by its age limit ("U21"), a B team,
 * your club's youth candidates, and any other by its place in the club's list ("Team 3"). Where only the place is
 * known, as in the Changes view, a team other than the first is named by it alone.
 */
export function teamLabel({ index, kind, ageLimit }: TeamId): string {
  if (index === 0) {
    return squadText.teams.first;
  }
  if (ageLimit !== undefined && ageLimit !== null) {
    return squadText.teams.age(ageLimit);
  }
  if (kind === B_TEAM_KIND) {
    return squadText.teams.b;
  }
  return kind === YOUTH_CANDIDATES_KIND ? squadText.teams.youth : squadText.teams.other(index + 1);
}

/** Jadedness as FM shows it: jaded above 400 (Kvaratskhelia at 401 is, Kalvin André at 400 is not), else none. */
export function jadedText(stored: number): string {
  return stored > 400 ? profileText.jaded : profileText.none;
}

/**
 * What a captaincy that swapped the two captains says about the other player: `from` held `role`, which the new holder
 * has taken, and now holds the role the new holder left. When nobody held `role` (`from` is null) that one is empty now.
 */
export function swapNote(role: CaptainRole, from: string | null): string {
  if (role === "captain") {
    return from === null ? squadText.noViceCaptain : squadText.nowViceCaptain(from);
  }
  return from === null ? squadText.noCaptain : squadText.nowCaptain(from);
}

const asText = (value: number | string) => (typeof value === "number" ? formatNumber(value) : value);

/**
 * "17 → 20": a value before and after a change, as shown. A number gets the reader's thousands separators; text,
 * such as a date or an amount of money already written out (see `valueText` in editDraft.ts), is used as it is.
 */
export const valueChange = (from: number | string, to: number | string) => `${asText(from)} → ${asText(to)}`;

/** The text of `table` for `key`; nothing for a key the table lacks, however it is spelled (e.g. "constructor"). */
function labelIn(table: object, key: string): string | undefined {
  return Object.prototype.hasOwnProperty.call(table, key) ? (table as Record<string, string>)[key] : undefined;
}

/** The names of the fields that are not attributes, personality or positions, by key. */
const FIELD_LABELS: Readonly<Record<string, string>> = strings.fields;

/**
 * The name of an editable field, from the key `edit_fields` gives it ("current_ability", "attribute.finishing",
 * "position.st", "contract.wage", "finance.balance", …). A key it does not know is returned as it is.
 */
export function fieldLabel(entity: Entity, key: string): string {
  const fixed = labelIn(FIELD_LABELS, key);
  if (fixed !== undefined) {
    return fixed;
  }
  const [group, name = ""] = key.split(".");
  switch (group) {
    case "attribute":
      if (entity === "official") {
        return labelIn(officialListText.attributeNames, name) ?? key;
      }
      return labelIn(entity === "staff" ? STAFF_ATTRIBUTE_LABELS : ATTRIBUTE_LABELS, name) ?? key;
    case "personality":
      return labelIn(PERSONALITY_LABELS, name) ?? key;
    case "trait":
      return profileText.traitName(Number(name));
    case "places":
      return labelIn(clubProfileText.staffPlaces.roles, name) ?? key;
    case "goal":
    case "importance": {
      const v = clubProfileText.vision;
      const subject = labelIn(v, name) ?? `#${name}`;
      return `${subject} · ${group === "goal" ? v.goal : v.priority}`;
    }
    case "vision":
      return labelIn(clubProfileText.vision, name) ?? key;
    case "objective":
    case "settled": {
      const subject = key.slice(group.length + 1);
      return labelIn(clubProfileText.vision, subject) ?? subject;
    }
    case "knowledge":
      return `${profileText.scoutingKnowledge}, ${NATION_UID_NAMES.get(Number(name)) ?? name}`;
    case "tendency":
      return profileText.tendencyName(Number(name));
    case "instalment":
      return labelIn(FIELD_LABELS, key.endsWith(".months") ? "instalment.months" : "instalment.amount") ?? key;
    case "position": {
      const position = labelIn(POSITION_LABELS, name);
      return position === undefined ? key : editText.positionRating(position);
    }
    case "style":
      return labelIn(NATION_STYLE_LABELS, name) ?? key;
    case "kit": {
      // "kit.home.shirt.trim"
      const [, kit = "", part = ""] = key.split(".");
      const names = [labelIn(clubProfileText.kitNames, kit), labelIn(clubProfileText.kitParts, part)];
      return names.every((found) => found !== undefined) ? names.join(", ") : key;
    }
    case "sponsorship": {
      // "sponsorship.0.annual"
      const [, way, name = way] = key.split(".");
      if (way === "added" || way === "removed") {
        // "sponsorship.added.19": the kind of agreement.
        return labelIn(clubProfileText.sponsorships.kinds, name) ?? clubProfileText.sponsorships.other;
      }
      return name === "annual" || name === "total" || name === "expires" ? clubProfileText.sponsorships[name] : key;
    }
    case "interest":
      // "interest.added", "interest.removed"
      return profileText.interest;
    case "link": {
      // "link.added", "link.fee"
      const terms = { fee: profileText.annualFee, ends: clubProfileText.links.ends };
      return name === "loans" || name === "firstOption"
        ? clubProfileText.links[name]
        : (labelIn(terms, name) ?? profileText.linkedClubs);
    }
    case "debt": {
      // "debt.0.monthly"
      return labelIn(clubProfileText.debtFields, key.split(".").pop() ?? "") ?? key;
    }
    case "women": {
      // "women.style.tempo"; the women's other fields are named in FIELD_LABELS.
      const [, part, style = ""] = key.split(".");
      const label = part === "style" ? labelIn(NATION_STYLE_LABELS, style) : undefined;
      return label === undefined ? key : editText.womenStyle(label);
    }
    default:
      return key;
  }
}

export const listFeedbackText = strings.listFeedback;
