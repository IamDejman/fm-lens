// Shapes returned by the Rust commands in src-tauri/src/lib.rs.

export type Storefront = "gamePass" | "steam" | "epic" | "unknown";

export interface GameInfo {
  pid: number;
  exePath: string;
  storefront: Storefront;
  edition: number | null;
  packageFullName: string | null;
  /** Package version of a Game Pass install, e.g. "0.9.2355.0". */
  packageVersion: string | null;
  /** Steam's build id of a Steam install, e.g. "26227640". */
  steamBuild: string | null;
}

/**
 * How a Rust command fails: a code such as "edit.outOfRange", the values its message names, and the message in
 * English. `describeError` (format.ts) words it in the language of the window.
 */
export interface Failure {
  code: string;
  params: Record<string, string>;
  message: string;
}

export interface DetectedGame {
  pid: number;
  info: GameInfo | null;
  pluginLoaded: boolean;
  error: Failure | null;
}

export interface Detection {
  elevated: boolean;
  games: DetectedGame[];
  /** macOS: whether the game loads the bridge, without which the app cannot reach it; null elsewhere. */
  bridge: BridgeInfo | null;
}

/** How far the bridge is set up on macOS: the library FM27 loads so that the app can reach its memory. */
export interface BridgeInfo {
  /** Whether starting the game from Steam loads the bridge. */
  ready: boolean;
  installed: boolean;
  /** The launch option that loads the bridge, to set in Steam by hand. */
  launchOption: string;
  steamRunning: boolean;
  /** FM27's launch options in each Steam account on this Mac. */
  accounts: { id: string; launchOptions: string | null; loadsBridge: boolean }[];
}

export interface ArrayRef {
  pairRva: number;
  count: number;
  confidence: number;
}

export interface EntityArrays {
  players: ArrayRef | null;
  staff: ArrayRef | null;
  clubs: ArrayRef | null;
  fromProfile: boolean;
}

/** Who the user manages in the loaded career: what FM names a save after by default. */
export interface Career {
  /** The manager's staff UID. */
  uid: number;
  /** What tells this career from another: the store and its human managers, whom each new career makes afresh. */
  key: string;
  manager: string;
  club: string | null;
  clubUid: number | null;
  /** The loaded save's name as FM lists it; null where it cannot be read. */
  saveName: string | null;
}

export interface ConnectionInfo {
  game: GameInfo;
  profile: string | null;
  /** The game plugin's identity as one word, such as `179ad000-6af5c8c6`: the same on two stores means one file. */
  plugin: string;
  arrays: EntityArrays;
  players: number;
  staff: number;
  clubs: number;
  /** Current in-game date, when it could be read. */
  gameDate: FmDate | null;
  loadMs: number;
  /**
   * Whether edits can be written: the system let the app open the game for writing (`writable`), and the game is a
   * build the editor knows or editing it was allowed (`allow_editing`).
   */
  editable: boolean;
  /** Whether the system let the app open the game for writing; without it nothing can be edited. */
  writable: boolean;
  /** Whether the editor has a profile for this build of the game: one it was checked with. */
  knownBuild: boolean;
  /** What the checks the editor makes before it writes found on this game. */
  health: Health;
  /** The human manager and club of the loaded career; connecting fails without one. */
  career: Career | null;
  /** The edits the game makes itself on this build, through the bridge. */
  gameActions: GameActions;
  /** Only from `connect`: what it froze again of what was frozen in this save before, when there was any. */
  refrozen?: Refrozen;
}

/** Which edits the game can make itself on this connection (see `add_injury`, `set_work_permit` and `start_loan`). */
export interface GameActions {
  addInjury: boolean;
  workPermit: boolean;
  startLoan: boolean;
  signFreeAgent: boolean;
  /** Transfers a player from your club to another (`move_player`), as FM's editor does. */
  transfer: boolean;
  endLoan: boolean;
  /** Releases a player (`release_player`), as FM's editor does. */
  release: boolean;
  /**
   * Signs a free agent for a later day (`sign_free_agent_later`), cancelled on undo, and cancels any transfer agreed
   * for a later day (`cancel_future_transfers`).
   */
  futureTransfer: boolean;
  /** Withdraws the offers made for a player (`withdraw_offers`), as FM's editor does before a release. */
  withdrawOffers: boolean;
  /** Withdraws or rejects one offer for a player (`end_offer`). */
  endOffer: boolean;
  /** Adds a club to those interested in a player, and takes one out (`set_interest`). */
  interest: boolean;
  /** Makes every player of a team fully familiar with its tactic (`team_action` "maxTactics"), as FM's editor does. */
  maxTactics: boolean;
  /** Lowers every familiarity with a tactic a team's players hold to 0 (`team_action` "minTactics"). */
  minTactics: boolean;
  /** Makes the human manager the manager of a club (`move_manager`), as FM's editor does. */
  moveManager: boolean;
  /** Makes the human manager the manager of a senior national team (`move_to_nation`), as FM's editor does. */
  moveToNation: boolean;
  /** Signs staff for a club (`move_staff`) into a full department, or from no club, as FM's editor does. */
  signStaff: boolean;
  /** Adds a club or person to those a player or member of staff favours or dislikes (`add_preference`). */
  addPreference: boolean;
  /** Adds a language to those a player or member of staff speaks (`add_language`). */
  addLanguage: boolean;
  /** Renames a club (`rename_club`). */
  renameClub: boolean;
  /** Removes, adds and settles objectives of a club's vision (`remove_objective`, `add_objective`, `settle_objective`). */
  objectives: boolean;
  /** Adds and removes a club's sponsorships (`add_sponsorship`, `remove_sponsorship`). */
  sponsorships: boolean;
  /** Adds and removes a club's affiliations (`add_club_link`, `remove_club_link`). */
  clubLinks: boolean;
  /** Moves a club to the ground another club plays at (`share_ground`). */
  groundMoves: boolean;
}

/** A kind of injury the game knows, as a choice for `add_injury`. */
export interface InjuryKind {
  uid: number;
  name: string;
}

export interface ReloadInfo {
  editable: boolean;
  writable: boolean;
  knownBuild: boolean;
  players: number;
  staff: number;
  clubs: number;
  gameDate: FmDate | null;
  /** The checks, run again with the game as it is now. */
  health: Health;
  career: Career | null;
  /** Whether the game read is the one read before: no save loaded and no FM restart since. */
  sameGame: boolean;
  /**
   * Only when the game has loaded another save since: what was frozen in that one before and is frozen again, when
   * there was any. What was frozen in the save before is not held in this one.
   */
  refrozen?: Refrozen;
}

/**
 * How an export writes the players (`ExportFormat` in export.rs): CSV with commas or with semicolons (what Excel takes
 * where decimals are written with a comma), or JSON.
 */
export type ExportFormat = "csv" | "csvSemicolon" | "json";

/** What an export wrote, and where: the file, its name and its folder. */
export interface ExportReport {
  path: string;
  file: string;
  folder: string;
  players: number;
  /** Players whose objects changed while they were read: left out. */
  skipped: number;
}

/** Where a share card was saved: the file, and its name and folder apart. */
export interface SavedCard {
  path: string;
  file: string;
  folder: string;
}

/**
 * What connecting froze again of what the app remembers as frozen in this save: the players' and staff's attributes
 * and the clubs' money, by name, and how many it left for later, still remembered (FM Lens cannot write to this
 * version of the game yet, or a check did not pass).
 */
export interface Refrozen {
  players: string[];
  staff: string[];
  clubs: string[];
  /** The clubs whose players are protected again. */
  protected?: string[];
  waiting: number;
}

/**
 * What a check the editor makes before it writes looks at (`Check` in health.rs). One that does not pass leaves
 * what it covers read-only; without the in-game date, no ages are shown.
 */
export type CheckKey =
  | "gameDate"
  | "players"
  | "positions"
  | "attributes"
  | "personality"
  | "liveValues"
  | "contracts"
  | "teams"
  | "staff"
  | "clubs"
  | "nations"
  | "officials"
  | "awards"
  | "competitions";

/** What one check found: how many of the players, staff or clubs it looked at fit. */
export interface CheckResult {
  check: CheckKey;
  passed: boolean;
  fit: number;
  sampled: number;
  /** What else it measured, in a few words, in English: for problem reports. */
  note: string;
}

/** What the checks found on the running game, every check in a fixed order. */
export interface Health {
  results: CheckResult[];
}

export interface ClubSummary {
  uid: number;
  /** Full name, e.g. "Tottenham Hotspur". */
  name: string;
  shortName: string | null;
  /** A women's club. */
  women: boolean;
  /** 0–10000. */
  reputation: number | null;
  founded: number | null;
  /** The nation the club is from; null where the build does not place it. */
  nation: string | null;
  /** The nation's UID, for its flag (see pictures.ts). */
  nationUid: number | null;
}

/** A senior national team the human manager can be given: a row of `search_national_teams`. */
export interface NationalSide {
  /** Row id: the two teams of a nation have the same `nationUid`. */
  uid: number;
  nationUid: number;
  name: string;
  women: boolean;
}

export interface NationalSidePage {
  total: number;
  rows: NationalSide[];
}

export interface ClubPage {
  total: number;
  rows: ClubSummary[];
}

export interface Finances {
  /** Pounds. */
  balance: number;
  /** Pounds. */
  transferBudget: number;
  /** Pounds per week. */
  wageBudget: number;
  /** Pounds per week. */
  totalWageBudget: number;
  /** Average match ticket, pounds. */
  ticketPrice: number;
}

/** The colours of one part of a kit, as `#RRGGBB`. */
export interface KitPart {
  kit: "home" | "away" | "third";
  part: "shirt" | "shorts" | "socks";
  main: string;
  trim: string;
}

/** One source of a club's income, in pounds. */
export interface Income {
  source: string;
  thisSeason: number;
  lastSeason: number;
}

/** One of a club's debts: what it borrowed and how it pays it back. Amounts are in pounds. */
export interface Debt {
  /** Its place in the club's list, which names it in an edit. */
  index: number;
  /** FM's code: 1 is a bank loan. */
  kind: number;
  amount: number;
  monthly: number;
  /** The part of each monthly payment that is interest. */
  interest: number;
  starts: FmDate;
  ends: FmDate;
}

/** One sponsorship agreement. Amounts are in pounds. */
export interface Sponsorship {
  /** Its place in the club's list, which names it in an edit. */
  index: number;
  /** FM's code; 7 is the club membership record, which is not edited. */
  kind: number;
  annual: number;
  total: number;
  /** Not given for the club membership. */
  expires: FmDate | null;
}

export interface ClubDetails extends ClubSummary {
  seasonTickets: number | null;
  socialMedia: number | null;
  /** hardcore, core, family, fair_weather, casual, other → percent; empty when unknown. */
  supporterMix: Record<string, number>;
  /** loyalty, passion, patience, affluence, temperament, expectations → 1–20; empty when unknown. */
  supporterTraits: Record<string, number>;
  /** training, youth_facilities, youth_coaching, youth_recruitment and (with finances) corporate → 1–20. */
  facilities: Record<string, number>;
  /** How the club is owned, FM's code from 1; 0 when FM gives none, null when this build does not read it. */
  ownership: number | null;
  /** The club's benefactor: 0 none, 1 foreground, 2 background, 3 underwriter, 4 unnamed; null where not read. */
  benefactor: number | null;
  /** Only clubs in the leagues being played have finances. */
  finances: Finances | null;
  /** Its debts; null when this build does not read them. */
  debts: Debt[] | null;
  /** What the club earned by source, in FM's order; empty when this build does not read it. Read-only. */
  income: Income[];
  staffPlaces?: { key: string; extra: number }[] | null;
  board?: {
    name: string;
    priority: number;
    /** 1 once marked achieved, 2 failed: listed, no longer editable. */
    status?: number;
    priorityKey: string;
    goal: number | null;
    goalKey: string | null;
    expires: number | null;
    /** Names the objective to the game's own actions, where they can act on it. */
    objective?: string;
  }[] | null;
  vision: { kind: number; value: number; start: number; key?: string; objective?: string; status?: number }[] | null;
  /** The kinds of policy the vision can be given now. */
  visionAddable?: number[];
  loans: { kind: number; principal: number; monthly: number | null; start: FmDate; expires: FmDate }[] | null;
  sponsorships: Sponsorship[] | null;
  /** The colours of its outfield kits, home first; empty when this build does not read them. Read-only. */
  kits: KitPart[];
  /** The stadium the senior team plays at; null when it could not be read. */
  stadium: Stadium | null;
  /** Its rivals, strongest first. Read-only. */
  rivals: Related[];
  /** The clubs it is affiliated with. Read-only. */
  links: Affiliation[];
}

/** A stadium's name and capacities, as stored. */
export interface Stadium {
  name: string | null;
  capacity: number;
  seating: number;
  /** The capacity in use when the game limits it; 0 when it does not. */
  used: number;
  /** The most it can be expanded to. */
  expansion: number;
  /** The club that owns it; null when no club of the save does. */
  owner: StadiumClub | null;
}

/** A manager, coach, scout, director or other non-playing person. */
export interface StaffSummary {
  uid: number;
  name: string;
  fullName: string | null;
  dateOfBirth: FmDate | null;
  age: number | null;
  nation: string | null;
  /** The nation's UID, for its flag (see pictures.ts). */
  nationUid: number | null;
  /** The employer. */
  club: string | null;
  /** The employer's UID, for its logo (see pictures.ts). */
  clubUid: number | null;
  /**
   * Which of the employer's teams the contract is with, as `ClubTeam` gives it: 0 is the senior team. Named by
   * `teamLabel` in labels.ts; null without a club.
   */
  team: { index: number; kind: number; ageLimit: number | null } | null;
  /** FM job code from the contract; see `jobLabel` in labels.ts. */
  job: number | null;
  /** The national team they manage: a job with no club contract, so `job` and `club` say nothing of it. */
  national: NationalJob | null;
  currentAbility: number;
  potentialAbility: number;
  /** The manager the user controls in this save. */
  isHuman: boolean;
  /** How well they fit what the list is ranked for, when it is ranked. */
  fit?: Fit;
}

/** One of a member of staff's tendencies: the game's id for it (1 to 100) and how far he leans to it (1 to 20). */
export interface Tendency {
  id: number;
  value: number;
}

/** A national team, as its manager's row names it. */
export interface NationalJob {
  nation: string;
  /** The nation's UID, for its flag (see pictures.ts). */
  nationUid: number | null;
  /** The oldest its players may be; null for the senior team. */
  ageLimit: number | null;
  /** One of the women's national teams. */
  women: boolean;
}

export interface StaffPage {
  total: number;
  rows: StaffSummary[];
  /** Only while the list is ranked and someone on your staff fits. */
  yours?: Yours;
}

export interface StaffContract {
  /** Pounds per week. */
  wage: number;
  signed: FmDate | null;
  expires: FmDate | null;
  joined: FmDate | null;
  job: number;
}

export interface StaffDetails extends StaffSummary {
  reputation: Reputation;
  /** Same keys as a player's personality. */
  personality: Record<string, number>;
  /**
   * attacking, defending, fitness, goalkeeping, possession, set_pieces, tactical, technical,
   * working_with_youngsters, authority, determination, motivating, people_management,
   * data_analysis, judging_ability, judging_potential, judging_staff, negotiating,
   * tactical_knowledge, physiotherapy, sports_science → raw and shown value (1–20).
   */
  attributes: Record<string, Attribute>;
  contract: StaffContract | null;
  /** Whether a human manager is protected from the sack; null where the build or the object does not tell. */
  unsackable: boolean | null;
  /** Whether a human manager may register his squad outside the windows; null like `unsackable`. */
  registrationAnytime: boolean | null;
  /** The languages he speaks besides, usually, his native one. */
  languages: Language[];
  /** The people and clubs he favours and dislikes. Read-only. */
  preferences: Preference[];
  /** What he knows of each nation, the best known first; empty where the build does not place it. Read-only. */
  knowledge: NationKnowledge[];
  /** 1 to 8, or 0 for none; null where the build does not place it. */
  coachingLicence: number | null;
  /** His preferred formation ids in and out of possession, 0 for none; null where the build does not place them. */
  formations: [number, number] | null;
  /** The tendencies the game keeps a value for, in its order; null where the build does not place them. */
  tendencies: Tendency[] | null;
  /** Whether he holds a seat on a club's board that can be swapped for another's. */
  boardSeat: boolean;
  /** Whether the editor can read the retirements the game has planned in this version of the game. */
  retirementKnown: boolean;
  /** The date the game plans them to retire on; null when it has planned none (or `retirementKnown` is false). */
  retires: FmDate | null;
}

export interface FmDate {
  year: number;
  month: number;
  day: number;
}

export interface PlayerSummary {
  uid: number;
  name: string;
  fullName: string | null;
  dateOfBirth: FmDate | null;
  /** Age on the in-game date. */
  age: number | null;
  nation: string | null;
  /** The nation's UID, for its flag (see pictures.ts). */
  nationUid: number | null;
  club: string | null;
  /** The club's UID, for its logo (see pictures.ts). */
  clubUid: number | null;
  /** Position keys rated 15 or more, best first. */
  positions: string[];
  contractExpires: FmDate | null;
  currentAbility: number;
  potentialAbility: number;
  /** His stored base valuation in pounds; null where the build does not place it or the game has not set one. */
  value: number | null;
  /** Pounds a week; null without a contract. */
  wage: number | null;
  /** 0–10000. */
  currentReputation: number;
  /** In a list row: the attributes the list asked for (see `search_players`), as FM shows them, by key. */
  attributeValues?: Record<string, number>;
  /** How well he fits what the list is ranked for, when it is ranked. */
  fit?: Fit;
}

/**
 * What `search_players` and `search_staff` rank their list for: attributes of the list's entity and what a point of
 * each counts for. The best fit comes first unless an order is asked for.
 */
export interface BestFor {
  weights: { key: string; weight: number }[];
  /** Position keys: only the players who can play one of them are listed. */
  positions?: string[];
}

/** How well a row fits what its list is ranked for. */
export interface Fit {
  /** 0 to 100: 100 for 20 in every attribute of the recipe. */
  score: number;
  /** The rating (1–20) of each attribute of the recipe, in the recipe's order; 0 for one that is not known. */
  values: number[];
}

/** The best fit at your club for what a list is ranked for: what the fits of the list are read against. */
export interface Yours {
  uid: number;
  name: string;
  score: number;
}

/** A row of a player list: the player and the scores the list asked for (see `search_players`). */
export interface PlayerRow extends PlayerSummary {
  /** How like the player the list is compared with he is, 0 to 100. */
  similarity: number | null;
  /** The chance, in percent, that he comes within 7 of his potential; null without his age or potential. */
  development: number | null;
  /** His progress rate in half stars, 0 to 10. */
  progress: number | null;
  /** His rating, 0 to 100, in each role the list shows, by role id. */
  roles: Record<string, number>;
  /** His place in a list of top players. */
  rank: number | null;
}

export interface PlayerPage {
  total: number;
  rows: PlayerRow[];
  /** Only while the list is ranked and someone at your club fits. */
  yours?: Yours;
}

/** The player the list is compared with, as he is today or both at their peak. */
export interface SimilarTo {
  uid: number;
  peak: boolean;
}

/** A role the list rates players in, and the least rating they must have in it. */
export interface RoleBound {
  role: string;
  min?: number;
}

/** From `player_scout`: FM Lens's estimates for one player. */
export interface ScoutReport {
  /** His potential as the estimates take it: the middle of one of FM's ranges. */
  potential: number | null;
  /** His attributes at his potential (1 to 20), by key. */
  peak: Record<string, number>;
  development: { probability: number; gain: number; halfStars: number } | null;
  /** The roles he suits best, today or at his peak. */
  roles: { role: string; today: number; peak: number }[];
  /** How he developed in the user's other careers; null while they are being read. */
  careers: OtherCareer[] | null;
}

export interface OtherCareer {
  manager: string;
  club: string | null;
  points: { year: number; age: number; currentAbility: number; potentialAbility: number }[];
}

export type TopKind = "best" | "promising";

export interface TopScope {
  women?: boolean;
  continent?: string;
  /** The UID of the country. */
  nation?: number;
  /** The UID of the division. */
  division?: number;
}

/** From `top_places_list`: where the players play. */
export interface TopPlaces {
  continents: string[];
  nations: { uid: number; name: string; continent: string | null }[];
  /** The best known first; `nation` is the UID of the country its clubs are in. */
  divisions: { uid: number; name: string; nation: number | null; women: boolean }[];
}

/** A club whose senior team plays at a stadium. */
export interface StadiumClub {
  uid: number;
  name: string;
  women: boolean;
}

/** A senior-team stadium with the clubs that play there, from the same fields as the club profile. */
export interface StadiumSummary {
  /** Row id: the UID of the first of `clubs`, or one of its own for a stadium no club plays at. */
  uid: number;
  /** The clubs whose senior team plays there, highest reputation first; empty for a stadium no club plays at. */
  clubs: StadiumClub[];
  name: string | null;
  capacity: number;
  seating: number;
  /** The capacity in use when the game limits it; 0 when it does not. */
  used: number;
  expansion: number;
  /** The club that owns it; null when no club of the save does. */
  owner: StadiumClub | null;
}

export interface StadiumPage {
  total: number;
  rows: StadiumSummary[];
}

/** Filters for `search_stadiums`. */
export interface StadiumFilter {
  sharedOnly?: boolean;
  /** true: stadiums a women's club plays at; false: those a men's club plays at. */
  women?: boolean;
  minCapacity?: number;
  maxCapacity?: number;
}

/** A nation people in the loaded save or its competitions belong to. Rankings, rules and kits are not part of this row. */
export interface NationSummary {
  /** Row id. The nation's own UID when that was read. */
  uid: number;
  /** The nation's own UID, for its flag. Null when `uid` is only a row id. */
  nationUid: number | null;
  name: string;
  /** Null where this build does not place nations' details. */
  continent: string | null;
}

/** Filters for `search_nations`. */
export interface NationFilter {
  /** Part of the continent's name; accents and case ignored. */
  continent?: string;
}

/** Filters for `search_officials`. */
export interface OfficialFilter {
  minAge?: number;
  maxAge?: number;
  minCurrentAbility?: number;
  maxCurrentAbility?: number;
  minPotentialAbility?: number;
  maxPotentialAbility?: number;
  /** 0–10000. */
  minReputation?: number;
  maxReputation?: number;
  /** Part of the nation's name; accents and case ignored. */
  nation?: string;
}

/** Filters for `search_competitions`. */
export interface CompetitionFilter {
  /** true: women's competitions only; false: men's only. */
  women?: boolean;
  /** Part of the nation's name; accents and case ignored. An international competition has none. */
  nation?: string;
  /** Part of the continent's name; accents and case ignored. */
  continent?: string;
  /** 0–200. */
  minReputation?: number;
  maxReputation?: number;
}

/** Filters for `search_awards`. */
export interface AwardFilter {
  /** true: women's awards only; false: men's only. */
  women?: boolean;
  /** Part of the nation's name; accents and case ignored. */
  nation?: string;
  /** Who gets it, by FM's code: 1 a player, 2 a manager, 7 a team of players. */
  recipients?: number;
  /** 0–20. */
  minPrestige?: number;
  maxPrestige?: number;
}

/** A match official, read-only. */
export interface OfficialSummary {
  uid: number;
  name: string;
  nation: string | null;
  nationUid: number | null;
  dateOfBirth: FmDate | null;
  age: number | null;
  currentAbility: number;
  potentialAbility: number;
  /** 0 to 10000. */
  reputation: number;
  /**
   * The seven refereeing attributes, 1 to 20, in the game's order (see `OFFICIAL_ATTRIBUTES`); null where this
   * version of FM is not known to keep them.
   */
  attributes: number[] | null;
}

/** The keys of an official's refereeing attributes, in the order the game keeps them. */
export const OFFICIAL_ATTRIBUTES = [
  "allowing_flow",
  "discipline",
  "important_matches",
  "pressure",
  "refereeing",
  "running_line",
  "time_keeping",
] as const;

/** A competition, read-only. */
export interface CompetitionSummary {
  uid: number;
  name: string;
  shortName: string | null;
  /** Null for an international competition. */
  nation: string | null;
  nationUid: number | null;
  continent: string | null;
  /** 0 to 200. */
  reputation: number;
  women: boolean;
}

/** A competition's rule, as FM's own data for it holds it: a number, or yes or no. */
export interface CompetitionRule {
  /** e.g. "max_foreign_players"; a key of `competitionList.ruleNames`. */
  key: string;
  value: number | boolean;
}

export interface CompetitionPage {
  total: number;
  rows: CompetitionSummary[];
}

/** An award, read-only. */
export interface AwardSummary {
  uid: number;
  name: string;
  /** The competition it is given in; null for a nation's or the world's award. */
  competition: string | null;
  competitionUid: number | null;
  nation: string | null;
  nationUid: number | null;
  continent: string | null;
  /** 0 to 20. */
  prestige: number;
  /** FM's code for how often it is given (see `awardListText.periodName`). */
  period: number;
  /** FM's code for who gets it (see `awardListText.recipientName`). */
  recipients: number;
  women: boolean;
  goalkeepersOnly: boolean;
  /** The oldest a winner may be; null when any age may win. */
  maxAge: number | null;
  /** The youngest a winner may be; null when any age may win. */
  minAge: number | null;
  /** The share of the games a winner must have played, in percent; null where it is not read. */
  minGames: number | null;
  /** Whether the game gives the award in this save; only such an award can be edited. */
  given: boolean;
}

export interface AwardPage {
  total: number;
  rows: AwardSummary[];
}

export interface OfficialPage {
  total: number;
  rows: OfficialSummary[];
}

export interface NationPage {
  total: number;
  rows: NationSummary[];
}

/** A nation the nation field of a player or member of staff can be set to. */
export interface Nation {
  /** Where the game keeps it: the value of a nation field. */
  address: number;
  uid: number | null;
  name: string;
}

/** A bound on one attribute as FM shows it (1–20); either end may be left open. */
export interface AttributeBound {
  /** An attribute key of the list's entity: "finishing" for players, "tactical" for staff. */
  key: string;
  min?: number;
  max?: number;
}

/** Filters for `search_players`; omitted fields match everyone. */
export interface PlayerFilter {
  /** Position keys (gk, sw, dl, dc, dr, dm, ml, mc, mr, aml, amc, amr, st, wbl, wbr); rated 15+ in any of them. */
  positions?: string[];
  minAge?: number;
  maxAge?: number;
  minCurrentAbility?: number;
  maxCurrentAbility?: number;
  minPotentialAbility?: number;
  maxPotentialAbility?: number;
  /** Centimetres. A player whose height is not set keeps to no bound. */
  minHeight?: number;
  maxHeight?: number;
  /** Pounds per week. A player without a contract keeps to no bound. */
  minWage?: number;
  maxWage?: number;
  /** Pounds, the stored base valuation. A player the game has not valued keeps to no bound. */
  minValue?: number;
  maxValue?: number;
  /** 0–10000, of his current reputation. */
  minReputation?: number;
  maxReputation?: number;
  /** Part of the nation's name; accents and case ignored. */
  nation?: string;
  /** Part of the club's name; accents and case ignored. */
  club?: string;
  /** Only players of the club with this UID, e.g. those a player can swap with. */
  clubUid?: number;
  /** Only players without a club. */
  freeAgents?: boolean;
  /** Only contracts ending on or before this date. */
  contractExpiresBy?: FmDate;
  /** Only players their club has put on the transfer list, and on the loan list. */
  transferListed?: boolean;
  loanListed?: boolean;
  /** Bounds on attributes, every one of which must hold. */
  attributes?: AttributeBound[];
  /** Bounds on personality ratings, by their key ("ambition"), every one of which must hold. */
  personality?: AttributeBound[];
  /** Trait bits (0 to 63): only players who have every one of them. */
  traits?: number[];
  /** Bounds on his attributes at his potential, as FM Lens projects them. */
  potentialAttributes?: AttributeBound[];
  /** Roles the list rates players in; each with a least rating must hold. */
  roles?: RoleBound[];
  /** The least chance of development, in percent, and the least progress rate, in half stars. */
  minDevelopment?: number;
  minProgress?: number;
  /** Part of the name of the country his club is in. */
  basedIn?: string;
  division?: number;
}

/** The player columns that sort the list, but for the attributes. */
export type PlayerColumnSort =
  | "currentAbility"
  | "potentialAbility"
  | "age"
  | "name"
  | "nation"
  | "club"
  | "contractExpires"
  | "value"
  | "wage"
  | "reputation";

/**
 * What the player list is sorted by: a column, a score ("development", "progress"), an attribute ("attribute.finishing")
 * or a role ("role.anchor.defend").
 */
export type PlayerSort = PlayerColumnSort | "development" | "progress" | `attribute.${string}` | `role.${string}`;

/** Sort order for `search_players`; without one, results are by current ability, highest first. */
export interface PlayerOrder {
  by: PlayerSort;
  ascending: boolean;
}

/** How a list is sorted: by one of its columns, upwards or downwards. Without one, a search answers best first. */
export interface ListOrder<Sort extends string> {
  by: Sort;
  ascending: boolean;
}

/** The columns each of the other lists can be sorted by, as its search command takes them. */
export type StaffSort = "name" | "age" | "club" | "nation" | "currentAbility" | "potentialAbility";
export type ClubSort = "name" | "nation" | "reputation" | "founded";
export type StadiumSort = "name" | "capacity" | "seating" | "expansion";
export type NationSort = "name" | "continent";
export type OfficialSort = "name" | "age" | "nation" | "reputation" | "currentAbility" | "potentialAbility";
export type CompetitionSort = "name" | "nation" | "continent" | "reputation";
export type AwardSort = "name" | "competition" | "nation" | "prestige";

/** Filters for `search_staff`. */
export interface StaffFilter {
  /** Job code (see `jobLabel`); its player-coach variant matches too. */
  job?: number;
  /** Only staff without a contract. */
  unemployed?: boolean;
  /** Only the career's human managers. */
  humanOnly?: boolean;
  minAge?: number;
  maxAge?: number;
  minCurrentAbility?: number;
  maxCurrentAbility?: number;
  minPotentialAbility?: number;
  maxPotentialAbility?: number;
  /** Part of the nation's name; accents and case ignored. */
  nation?: string;
  /** Part of the employer's name; accents and case ignored. */
  club?: string;
  /** Bounds on attributes, every one of which must hold. */
  attributes?: AttributeBound[];
}

/** Filters for `search_clubs`. */
export interface ClubFilter {
  /** true: women's clubs only; false: men's clubs only. */
  women?: boolean;
  /** 0–10000. A club with no reputation keeps to no bound. */
  minReputation?: number;
  maxReputation?: number;
  /** A club with no founded year keeps to no bound. */
  foundedFrom?: number;
  foundedTo?: number;
  /** Part of the name of the nation the club is from; accents and case ignored. */
  nation?: string;
}

/** An attribute as stored (`raw`, 0–100) and as FM shows it (`value`, 1–20). */
export interface Attribute {
  raw: number;
  value: number;
}

export interface Reputation {
  home: number;
  current: number;
  world: number;
}

export interface International {
  caps: number;
  goals: number;
  u21Caps: number;
  u21Goals: number;
}

export interface Contract {
  /** Pounds per week. */
  wage: number;
  signed: FmDate | null;
  expires: FmDate | null;
  joined: FmDate | null;
  squadStatus: number;
  squadNumber: number | null;
  transferListed: boolean;
  loanListed: boolean;
  /** Pounds per week. */
  loyaltyBonus: number;
  /** How happy he is, and how happy with his playing time, as FMRTE shows them (-100..100). */
  happiness: number;
  playingTimeHappiness: number;
  /** His clauses and bonuses, in the contract's order. */
  clauses: Clause[];
  /** What the contract pays for competitions, from its own list; read-only. */
  competitionBonuses: CompetitionBonus[];
  /** His reasons to be unhappy, over ones too (`ended` set), in the order the game keeps them. */
  concerns: Concern[];
  /** A player-coach's contract: he works as staff too, and does not move. */
  playerCoach?: boolean;
}

/** One of a player's reasons to be unhappy. */
export interface Concern {
  started: FmDate | null;
  /** When it was over; null while it lasts. */
  ended: FmDate | null;
  /** The game's code for what it is about; `concernMotive` names the known ones. */
  motive: number;
  /** 1 concerned, 2 internal. */
  kind: number;
}

/** One of a contract's clauses or bonuses: a release clause, an appearance fee, a yearly wage rise... */
/** A youth candidate's trial with the club whose intake he came in. */
export interface YouthTrial {
  club: string | null;
  clubUid: number | null;
  /** The day of the intake. */
  started: FmDate | null;
  /** The day the trial ends: unsigned by then, he leaves. */
  decideBy: FmDate | null;
}

/** What a competition bonus is paid for. */
export type BonusCondition = "win" | "avoidRelegation" | "leaguePhase" | "promotion" | "qualify";

/** A competition a qualification bonus can be for. */
export interface BonusTarget {
  uid: number;
  name: string;
}

/**
 * A contract's bonus for a competition or an award. Qualification can name a different competition from the league.
 */
export interface CompetitionBonus {
  condition?: BonusCondition;
  qualification?: string;
  /** The conditions it can be given; left out where the condition does not change. */
  choices?: BonusCondition[];
  /** Its place in the contract's list. */
  index: number;
  /** What it names: the competition's place in the game's table, or the award's UID for an award bonus. */
  key: number;
  /** The competition's (or award's) name; null where none is found. */
  competition: string | null;
  /** Pounds; null where the bonus holds none. */
  amount: number | null;
}

export interface Clause {
  /** Its place in the contract's list. */
  index: number;
  /** The game's code for what it is; `clauseText` names the known ones. */
  kind: number;
  /** Pounds; null for a clause without an amount. */
  amount: number | null;
  /** Goals, assists, matches, years or a percentage, by kind; null for most. */
  condition: number | null;
}

/** A row of the list and more. */
export interface PlayerDetails extends PlayerSummary {
  heightCm: number;
  /** Pounds; null when the club has not set one. */
  askingPrice: number | null;
  /** Stored base valuation in pounds; null if unmapped, invalid or not calculated. */
  transferValue: number | null;
  reputation: Reputation;
  international: International;
  /** gk, sw, dl, dc, dr, dm, ml, mc, mr, aml, amc, amr, st, wbl, wbr → 1–20 */
  positionRatings: Record<string, number>;
  /** adaptability, ambition, loyalty, pressure, professionalism, sportsmanship, temperament, controversy → 1–20 */
  personality: Record<string, number>;
  /** Attribute key (e.g. "first_touch") → raw and shown value. */
  attributes: Record<string, Attribute>;
  contract: Contract | null;
  /** Energy ("condition") and match sharpness, 0–10000 for 0–100%: what the game changes every day. */
  condition: number;
  matchSharpness: number;
  /** How worn out he is by playing, as stored: -500 when fully rested, higher the more he needs a rest. */
  jadedness: number;
  /** His traits (preferred moves), by their bit: `trait.n` edits bit n; `traitName` names them. */
  traits: number[];
  /**
   * 1–20: his morale, which the game shows as his overall happiness ("Memnun" at 10, "Biraz Mutlu" at 11, "Aşırı
   * Mutlu" at 15 and 20 in the Turkish game) and FM Live Editor as morale ("Okay" at 10, "Very Good" at 15).
   */
  morale: number;
  /** His current injuries; empty when he has none. */
  injuries: Injury[];
  /** His current bans; empty when he has none. */
  bans: Ban[];
  /**
   * The promises made to him, open and recently closed; FM drops a closed one 31 days after it ends. Null where the editor
   * cannot read them (Windows, so far).
   */
  promises: Promise[] | null;
  /** His secondary nationalities, and the nations and clubs he was trained in (his homegrown status). */
  ties: Tie[];
  /** How many more ties his list has room for: the game sizes it to what it holds, and the editor allocates nothing. */
  tieRoom: number;
  /** The people and clubs he favours and dislikes. Read-only. */
  preferences: Preference[];
  /** The languages he speaks besides, usually, his native one. */
  languages: Language[];
  /** Whether he is registered to play in his team's league; null where the editor cannot tell. Read-only. */
  registered: boolean | null;
  /** What the game has him aim for; empty for most players, or where the build does not place them. Read-only. */
  plans: CareerPlan[];
  /** Whether the editor can read the retirements the game has planned in this version of the game. */
  retirementKnown: boolean;
  /** The date the game plans him to retire on; null when it has planned none (or `retirementKnown` is false). */
  retires: FmDate | null;
  /**
   * How many more clauses the list of his contract has room for: the game sizes it to what it holds, and the editor
   * allocates nothing, so a release clause can be added to few contracts.
   */
  clauseRoom: number;
  /** The terms of the loan he is on; null when he is on none, or the build does not place loans. */
  loan: LoanTerms | null;
  /** The trial he is on as a youth candidate; null for anyone else, or where the build does not place it. */
  youthTrial: YouthTrial | null;
  /** One for each nation he holds a work permit for; empty for most players. */
  workPermits: WorkPermit[];
  /** The moves FM agreed for him on a later day; empty for most players, or where the build does not place them. */
  futureTransfers: FutureTransfer[];
  /** The live offers for him that are not yet agreed for a later day; empty where the build does not place them. */
  offers: Offer[];
  /** The clubs interested in him with no live offer in. */
  interest: InterestedClub[];
  /** The fees still being paid for him; empty for most players, or where the build does not place them. */
  instalments: Instalment[];
  /** The buy-back clause a club holds on him; null for most players. */
  buyBack: BuyBack | null;
}

/** A fee still being paid for a player: who pays whom, pounds for each month, and the months left. */
export interface Instalment {
  payer: string | null;
  payerUid: number | null;
  receiver: string | null;
  receiverUid: number | null;
  agreed: FmDate | null;
  amount: number;
  /** Months between payments. */
  period: number;
  monthsLeft: number;
}

/** A club's right to buy a player back: the fee, and the days it runs between. */
export interface BuyBack {
  club: string | null;
  clubUid: number | null;
  fee: number;
  starts: FmDate | null;
  ends: FmDate | null;
}

/** A move FM agreed for a player on a later day: the club he joins (null where FM names none yet) and the day. */
export interface FutureTransfer {
  /** The id of FM's offer, which waits for that day. */
  offer: number;
  club: string | null;
  clubUid: number | null;
  joins: FmDate | null;
}

/** A live offer for a player: who made it, for what, and the fee. FM shows `fee + instalments`, with a plus for add-ons. */
export interface Offer {
  /** The id of FM's offer. */
  offer: number;
  kind: "transfer" | "loan" | "enquiry" | "trial" | "other";
  club: string | null;
  clubUid: number | null;
  /** The fee up front, in pounds. */
  fee: number;
  instalments: number;
  addOns: boolean;
  made: FmDate | null;
}

/** A club interested in a player. */
export interface InterestedClub {
  club: string;
  clubUid: number;
}

/** A move that Cancel transfer would cancel, and whether undoing brings it back: only a signing FM Lens agreed does. */
export interface CancelPreview {
  id: number;
  uid: number;
  transfers: PlannedCancel[];
}

export interface PlannedCancel extends FutureTransfer {
  undoable: boolean;
}

/** One career plan of a player: the club, nation, competition or continent the game has him aim for. */
export interface CareerPlan {
  target: "club" | "continent" | "nation" | "competition";
  /** Null for a target the editor cannot name. */
  name: string | null;
  /** The UID of a club, nation or competition. */
  uid: number | null;
}

/** What a member of staff knows of one nation, 0 to 100. */
export interface NationKnowledge {
  nation: string | null;
  nationUid: number;
  level: number;
}

/** A player's work permit for one nation: an active work permit, or an ESC slot from a day. */
export interface WorkPermit {
  nation: string | null;
  nationUid: number | null;
  esc: boolean;
  escSince: FmDate | null;
}

/** A loan's terms; the club the player plays for is the borrower. */
export type LoanCondition =
  | { kind: "optional" | "mandatory" }
  | { kind: "matches"; required: number; played: number }
  | { kind: "win" | "avoidRelegation" | "qualify"; competition: { name: string | null } };

export interface LoanAgreement {
  monthlyPlaying: number;
  monthlyUnused: number;
  position: string | null;
  role: number | null;
  recall: boolean | null;
  cups: boolean | null;
  againstParent: boolean | null;
  againstReserves: boolean;
  barredAgainstParentInCups: boolean | null;
  cannotTerminate: boolean;
  condition: LoanCondition | null;
}

export interface LoanTerms {
  /** The club he is on loan from: the one his own contract is with. */
  parent: string | null;
  parentUid: number | null;
  /** Pounds per week the borrowing club pays of his wage. */
  wage: number;
  starts: FmDate | null;
  ends: FmDate | null;
  /** The fee agreed for a permanent move when the loan ends, mandatory or an option. */
  futureFee: number | null;
  agreement: LoanAgreement | null;
}

/** A person or club a player favours or dislikes. */
export type PreferenceKind = "favouredPerson" | "dislikedPerson" | "favouredClub" | "dislikedClub";

/** One of a player's favoured or disliked people and clubs. */
/** One side of a logged change to a tie, a preference or a language: none for one added or taken out. */
export interface TieEnd {
  name: string;
  /** A training's homegrown rule. */
  rule: number | null;
  /** A preference's strength, or a language's level. */
  value?: number;
}

/** A person whose likes and dislikes or languages are changed: a player, or a member of staff for `staff`. */
export interface PersonRef {
  uid: number;
  staff: boolean;
  name: string;
}

export interface Preference {
  /** Where it is in his list of relations. */
  index: number;
  kind: PreferenceKind;
  /** The UID of the person or club. */
  targetUid: number;
  /** Null when the app could not name it. */
  name: string | null;
  /** How strongly, as the game stores it. */
  strength: number;
  /** For a favoured person, how he is family, where he is. */
  tie: PersonTie | null;
}

/** How a favoured person is family. */
export type PersonTie = "father" | "brother" | "son" | "relative";

/** A language a person speaks, and how well: FM's 0 to 10. */
export interface Language {
  name: string | null;
  level: number;
  /** A main language of the country his club is in: FM raises a level set lower back on its own, within days. */
  local: boolean;
}

/** A club another club is tied to: a rival, with how strong the rivalry is (0 to 100), or an affiliate. */
/** A nation's profile, read-only. */
export interface NationDetails {
  code: string | null;
  continent: string | null;
  capital: string | null;
  population: number | null;
  /** Whether its people may hold another nationality as well; null when unknown. */
  dualNationality: boolean | null;
  /** Years of residence that gain its nationality; null when unknown or never. */
  naturalisationYears: number | null;
  naturalisationNever: boolean;
  languages: NationLanguage[];
  /** FIFA ranking; null when unranked. */
  ranking: number | null;
  points: number | null;
  founded: number | null;
  joinedFifa: number | null;
  joinedContinental: number | null;
  /** 0 to 165. */
  youthRating: number | null;
  /** FM's game importance, 0 to 4, and attendance, 0 to 16, of its men's football. */
  gameImportance: number | null;
  attendance: number | null;
  /** Its men's style ratings, 0 to 20, by key ("depth", "tempo", …); null where the build does not place them. */
  style: Record<string, number> | null;
  /** Strongest first. */
  rivals: Related[];
  /** The senior team first. */
  teams: NationalTeam[];
  /** Null where the nation has no women's container. */
  women: WomenFootball | null;
}

export interface WomenFootball {
  /** Its place in the women's FIFA ranking; null when unranked. */
  ranking: number | null;
  points: number | null;
  joinedFifa: number | null;
  joinedContinental: number | null;
  youthRating: number | null;
  gameImportance: number | null;
  attendance: number | null;
  style: Record<string, number> | null;
  /** The senior team first. */
  teams: NationalTeam[];
}

export interface NationLanguage {
  name: string | null;
  percent: number;
}

export interface NationalTeam {
  kind: number;
  /** Null for the senior team. */
  ageLimit: number | null;
  reputation: number;
  manager: NamedPerson | null;
  captain: NamedPerson | null;
  viceCaptain: NamedPerson | null;
  squad: NamedPerson[];
}

export interface NamedPerson {
  uid: number;
  name: string;
}

export interface Affiliation {
  uid: number;
  name: string | null;
  women: boolean;
  annualFee: number | null;
  start: FmDate | null;
  /** Whether the club whose list this is in is the senior end. */
  senior: boolean;
  loans: boolean;
  firstOption: boolean;
  ends: FmDate | null;
  /** A plain affiliation whose terms can change and which can be removed. */
  editable: boolean;
}

export interface Related {
  uid: number;
  name: string | null;
  /** Null for an affiliate. */
  strength: number | null;
}

/** What ties a player to a nation or club: a secondary nationality, or a nation or club he was trained in. */
export type TieKind = "nationality" | "trainedInNation" | "trainedAtClub";

/** One of a player's ties. */
export interface Tie {
  /** Where it is in his list: what changing or removing it names. */
  index: number;
  tie: TieKind;
  /** The UID of the nation or club, for its flag or logo. */
  targetUid: number;
  name: string | null;
  /** For a training, the homegrown rule it meets, by the game's code (see `homegrownRules`). */
  rule: number | null;
}

/** One current injury of a player. */
export interface Injury {
  /** The game's name for it, in the game's language; null when it could not be read. */
  name: string | null;
  started: FmDate | null;
  /** When he is expected back, at the soonest and at the latest. */
  backSoonest: FmDate | null;
  backLatest: FmDate | null;
  /** How many days from when it began he is out at the most. */
  days: number;
}

/** One current ban of a player. */
/** A promise made to a player. FM names promises in its language files only, so `id` is FM's number for it. */
export interface Promise {
  id: number;
  /** FM's status code: 0 while open. */
  status: number;
  closed: boolean;
  made: FmDate | null;
  /** When it is due while open; once closed, when it ended. */
  due: FmDate | null;
}

export interface Ban {
  started: FmDate | null;
  /** How many matches he still has to miss. */
  matches: number;
}

/** What an edit is for. */
export type Entity = "player" | "staff" | "club" | "nation" | "official" | "award" | "competition";

/** What a mass edit is for: a nation, an official or an award is edited one at a time. */
export type MassEntity = Exclude<Entity, "nation" | "official" | "award" | "competition">;

/** A value of a player, member of staff, club, nation or official that the editor can change, from `edit_fields`. */
export interface EditField {
  /**
   * People: "current_ability", "potential_ability", "height", "reputation.home", "international.caps",
   * "attribute.finishing", "position.st", "personality.ambition", "contract.wage", "contract.expires".
   * Players only: "contract.squad_number", "contract.squad_status", "contract.transfer_listed",
   * "contract.loan_listed".
   * Clubs: "reputation", "facilities.training", "facilities.youth_facilities", "facilities.youth_coaching",
   * "facilities.youth_recruitment", "facilities.corporate", "finance.balance", "finance.transfer_budget",
   * "finance.total_wage_budget".
   * Nations: "reputation" (the senior team's), "youth_rating", "game_importance", "attendance", the same four with
   * "women.", "points" and "women.points" (FIFA), "population", "dual_nationality", "naturalisation".
   */
  key: string;
  entity: Entity;
  /**
   * "date": values are numbers like 20290630 (see `dateFromNumber` in editing.ts); "i32": money in pounds; "u32": a
   * count, such as a stadium's capacity; "flag": 0 or 1, a yes-or-no such as being on the transfer list; "pointer":
   * the address of another of the game's objects, such as a person's nation, picked from the ones the game has (see
   * `Nation`); "f32": a number with a fraction, such as FIFA points, stored as the bits of the float and shown to two
   * decimal places (see `shownValue` in editing.ts).
   */
  kind: "u8" | "i8" | "u16" | "i16" | "i32" | "u32" | "date" | "flag" | "pointer" | "f32";
  /**
   * "attribute": stored 0–100, shown 1–20 (see `shownValue` in editing.ts); "percent": stored 0–10000, shown as a
   * percentage 0–100; "price": a float of money, stored in pounds and shown in the chosen currency; "plain": shown
   * as stored.
   */
  scale: "plain" | "attribute" | "percent" | "price";
  /** Smallest stored value the editor writes. */
  min: number;
  /** Largest stored value the editor writes. */
  max: number;
  /** A stored value meaning "none" that the field may also be set to, such as 255 for no squad number. */
  blank: number | null;
  /**
   * The only values the field takes, in the order to offer them, when it holds a code from a list (a squad status,
   * named by `squadStatusName`); null for any value of its range.
   */
  choices: number[] | null;
  /** Whether a mass edit may change the field; some are changed one person at a time. */
  mass: boolean;
}

/**
 * Field key → value as stored, from `read_values`. Only fields that can be edited now are there: no contract
 * fields without a contract, no contract end the game has not set, no finances for a club without full finances.
 */
export type FieldValues = Record<string, number>;

/** One value to write, as stored. */
export interface FieldEdit {
  field: string;
  expected: number;
  value: number;
}

/** What the log of every change, kept on disk across sessions, holds, from `edit_log_status`. */
export interface EditLogStatus {
  entries: number;
  /** The first entry, from 0, that was altered or is missing; null when the whole log checks. */
  brokenAt: number | null;
  /** How many changes made since FM Lens started could not be added to it. */
  failedWrites: number;
}

/** A change written to the game this session, from `apply_edits` and `change_log`. */
export interface LoggedChange {
  id: number;
  /** When it was written, in milliseconds since 1970. */
  at: number;
  /** The person's name when it was written. */
  name: string;
  entity: Entity;
  uid: number;
  /** The field's key. */
  field: string;
  /** The value before, as stored. */
  old: number;
  /** The value written, as stored. */
  new: number;
  /** When it was undone, if it was. */
  undoneAt: number | null;
  /** Written to a game FM has since closed or loaded a save into: still listed, but no longer undone. */
  earlierGame?: boolean;
  /** The mass edit it was part of (see `undo_batch`); null for an edit made in a profile. */
  batch: number | null;
  /** For a change a squad's team action made (`team_action`): the action, and the club and team it was done to. */
  team?: {
    action: TeamAction;
    club: string;
    /** Where the team is in the club's list of teams, and its kind and age limit, to name it by like a `ClubTeam`. */
    team: number;
    kind: number;
    ageLimit: number | null;
  };
  /** Set when Undo is unavailable: a cancelled future transfer, or the original signing whose offer was cancelled. */
  permanent?: boolean;
  // Healing (`heal_player`) is logged as a change of the player's field "injuries" from how many he had to 0 (adding
  // one, `add_injury`, from 0 to 1), granting or taking away a work permit (`set_work_permit`) as one of his field
  // "work_permit" (0 none, 1 a work permit, or the day an ESC slot began, like 20270203), lifting his bans
  // (`lift_bans`) as a change of his field "bans", closing a promise (`close_promise`) as a change of his field "promise"
  // from FM's number for it to 0, and keeping him from retiring (`keep_playing`) as a change of his
  // field "retirement" from the date he was to retire on (a number like 20270630; 0 for none) to 0.
  /**
   * Set for a move to another club, which is logged as a change of the player's field `club` whose old and new
   * values are the clubs' UIDs: the clubs' names. A release (`release_player`) is logged the same way, with 0 for
   * its new value. A cancelled transfer agreed for a later day is logged as a change of his field `future_transfer`
   * from the club's UID to 0, with that club as `to` and the day as `joins`.
   */
  moved?: {
    /** Absent for a free agent's signing (`sign_free_agent`), before which the player had no club. */
    from?: string;
    /** Absent for a release, after which the player has no club. */
    to?: string;
    /** For a swap of two players, logged as one change, the player who went the other way. */
    with?: string;
    /** The fee the buying club paid the selling one, in pounds, if any. */
    fee?: number;
    /** For a signing the game makes on a later day (`sign_free_agent_later`), that day as yyyymmdd. */
    joins?: number;
  };
  /**
   * Set for a change to a player's ties, which is logged as a change of his field `tie.nationality`,
   * `tie.trainedInNation` or `tie.trainedAtClub` from one nation's or club's UID to the other's (0 for none): the
   * names and homegrown rules on either side. Set too for a change to a person's likes and dislikes, logged as a change
   * of his field `preference.favouredClub` (or `dislikedClub`, `favouredPerson`, `dislikedPerson`) from one strength to
   * the other (0 for one taken out): the names and strengths on either side. And for a change to his languages, logged
   * as a change of his field `language` from one level to the other (0 for one taken out).
   */
  tie?: {
    from: TieEnd | null;
    to: TieEnd | null;
  };
  /**
   * Set for a change to a player's contract clauses (`change_clause`, `remove_clause`, `add_clause`), which is
   * logged as a change of his field `clause` from one amount to the other (0 for none): the clause before and after,
   * null before for one added and after for one taken out.
   */
  clause?: {
    from: Clause | null;
    to: Clause | null;
  };
  /**
   * Set for a club's rename (`rename_club`), which is logged as a change of the club's field `name` (or `short_name`
   * when only that changed): its names before and after, each where it changed; `name` is the one it had.
   */
  renamed?: {
    name?: { from: string; to: string };
    shortName?: { from: string; to: string };
  };
  /**
   * Set for a captaincy (`set_captain`), which is logged as a change of the club's field `captain` or
   * `vice_captain` whose old and new values are the players' UIDs (0 for nobody); `name` is the club's.
   */
  captaincy?: {
    /** Where the team is in the club's list of teams (see `ClubTeam.index`). */
    team: number;
    /** The team's kind and age limit, to name it by like a `ClubTeam`. */
    kind: number;
    ageLimit: number | null;
    /** Who held the role (null for nobody), and who took it. */
    from: string | null;
    to: string;
    /** Whether the player who took the role held the other one, which `from` now holds. */
    swapped: boolean;
  };
}

/** One of a club's teams as its squad screen shows it, from `club_squads`; the senior team comes first. */
export interface ClubTeam {
  /** Where it is in the club's list of teams; 0 is the senior team. */
  index: number;
  /**
   * The game's code for the kind of team. Seen on the test save: 0 the first team, 3 a B team (Juventus Next Gen),
   * 10 under-21s, 18 under-20s, 12 under-18s. Name a team by its `ageLimit` where it has one.
   */
  kind: number;
  /** The oldest its players may be, e.g. 21; null for a team without a limit. */
  ageLimit: number | null;
  /** UIDs of the captain and the vice-captain; null when the team has none. */
  captain: number | null;
  viceCaptain: number | null;
  players: SquadPlayer[];
}

/** A player in a team's list: his list row and the live values a squad screen shows. */
export interface SquadPlayer extends PlayerSummary {
  /** Whether he plays for this team; one under contract with it may play for another team of the club, or on loan. */
  playsHere: boolean;
  /** "in": here on loan from another club; "out": on loan to another club; null when he is not on loan. */
  loan: "in" | "out" | null;
  /** As stored, like `PlayerDetails`: energy and match sharpness 0–10000, jadedness from -500, morale 1–20. */
  condition: number;
  matchSharpness: number;
  jadedness: number;
  morale: number;
  /** How many current injuries he has. */
  injuries: number;
  /** How many current bans he has. */
  bans: number;
  /** Whether he has a reason to be unhappy that lasts. */
  unhappy: boolean;
}

/** A team's two captaincies. */
export type CaptainRole = "captain" | "viceCaptain";

/**
 * What a team-wide action does to every player of the team, those out on loan too: "heal" heals every injury,
 * "liftBans" lifts every ban, "maxMorale" sets morale to 20, "removeUnhappiness" clears every reason to be unhappy,
 * "refresh" sets energy and match sharpness to 100%. Each "max" action has a "min" that does the opposite;
 * "minHappiness" sets morale and happiness to the bottom and "minFitness" energy and match sharpness to 0%.
 */
export type TeamAction =
  | "heal"
  | "liftBans"
  | "maxMorale"
  | "removeUnhappiness"
  | "refresh"
  | "maxAttributes"
  | "maxCohesion"
  | "maxTactics"
  | "minMorale"
  | "minHappiness"
  | "minFitness"
  | "minAttributes"
  | "minCohesion"
  | "minTactics";

/** The columns that sort a squad table. */
export type SquadSort =
  | "name"
  | "position"
  | "age"
  | "currentAbility"
  | "potentialAbility"
  | "condition"
  | "matchSharpness"
  | "jadedness"
  | "morale";

/** The contract a move to another club gives the player, as stored; what is left out stays as it is. */
export interface MoveTerms {
  /** Pounds per week. */
  wage?: number;
  /** A date as a number like 20290630; it must come after the game's date. */
  expires?: number;
}

/** From `plan_club_move`: the move can be made, between these clubs. */
export interface MovePreview {
  from: { uid: number; name: string };
  to: { uid: number; name: string };
  /** What the fee does to the two clubs' money, when one is to be paid. */
  fee?: FeePlan;
  /** FM makes the move itself (the player is at your club), and it can't be undone. */
  permanent?: boolean;
  /** For a swap of board seats (`plan_board_swap`): the job he has and the one he takes, as contract codes. */
  jobs?: [number, number];
  /**
   * For a Director of Football's move: the name of the new club's director, who takes his place at the old club, or
   * whom FM releases where the move is `permanent`.
   */
  displaced?: string;
}

/** From `board_members`: a member of a club's board, and his seat's job as a contract code. */
export interface BoardMember {
  uid: number;
  name: string;
  job: number;
}

/** From `plan_end_loan`: the clubs the loan ends between, and the future fee ending it gives up. */
export interface LoanEndPreview {
  from: { uid: number; name: string };
  to: { uid: number; name: string };
  futureFee?: number;
}

/** From `plan_release`: the club the player leaves. */
export interface ReleasePreview {
  uid: number;
  name: string;
  /** FM releases him itself, and it can't be undone. */
  permanent?: boolean;
}

/** The human manager's move to a club: he may have none to leave, and the club's manager loses his job. */
export interface ManagerPreview extends Omit<MovePreview, "from"> {
  from: MovePreview["from"] | null;
  /** The name of the club's manager, whom the game dismisses. */
  displaced?: string;
}

/** An amount of money before and after a fee is paid, in pounds. */
export interface Amounts {
  before: number;
  after: number;
}

/** What a fee does to one club's money. */
export interface ClubMoney {
  club: number;
  balance: Amounts;
  /** The buying club's transfer budget, which the fee comes out of too, down to nothing; null when none is set. */
  transferBudget: Amounts | null;
}

/**
 * What paying a transfer fee does: the buying club pays it out of its balance and transfer budget, and the selling
 * club's balance takes it. A club the game keeps no full finances for is null: its money stays as it is.
 */
export interface FeePlan {
  fee: number;
  buyer: ClubMoney | null;
  seller: ClubMoney | null;
}

/** An edit `apply_edits` refused; it changed nothing. */
export interface FailedEdit {
  field: string;
  value: number;
  /** Why, e.g. that 250 is not a current ability, which takes 1 to 200. */
  error: Failure;
}

export interface ApplyReport {
  applied: LoggedChange[];
  failed: FailedEdit[];
}

/** What a mass edit does to a field. Values are as stored, like every edit's. */
export type MassOperationKind =
  | { op: "set"; value: number }
  /** May be negative; the result stays within the field's range. */
  | { op: "add"; amount: number }
  /** Multiplies by percent / 100, rounded; the result stays within the field's range. */
  | { op: "scale"; percent: number };

/** One field of a mass edit and what to do with it. Dates can only be set. */
export interface MassOperation {
  field: string;
  operation: MassOperationKind;
}

/** The filter of the list a mass edit applies to; only the one for its entity is used. */
export interface MassFilters {
  playerFilter?: PlayerFilter;
  staffFilter?: StaffFilter;
  clubFilter?: ClubFilter;
  /** The player list's "Best for": only the players who play its positions are listed. */
  best?: BestFor;
  /** The player the player list is compared with, whom it leaves out. */
  leftOut?: number;
}

/** How much of what a list selects is frozen: its players' or staff's attributes, or its clubs' money. */
export interface SelectionFreeze {
  /** How many the search and the filter select. */
  selected: number;
  /** How many of them are frozen now. */
  frozen: number;
}

/** How many a mass edit freezes (`frozen`) or unfreezes: the attributes of players or staff, the money of clubs. */
export interface FreezeCount {
  frozen: boolean;
  count: number;
}

/** A change a mass edit would write: as stored. */
export interface PlannedChange {
  uid: number;
  name: string;
  field: string;
  old: number;
  new: number;
}

/** A value a mass edit leaves alone, and why (no contract, not set, not plausible, ...). */
export interface SkippedField {
  uid: number;
  name: string;
  field: string;
  /** Why, in English; `code` and `params` say it in the window's language, as a `Failure` would. */
  reason: string;
  code: string;
  params: Record<string, string>;
}

/** From `plan_mass_edit`: what applying would change. Nothing is written yet. */
export interface MassPreview {
  /** Pass to `apply_mass_edit` to write exactly these changes. */
  id: number;
  /** How many players, staff or clubs the search and filter selected. */
  targets: number;
  /** How many of them already have the values the edit would give them. */
  unchanged: number;
  /** How many values would change, in all. */
  changes: number;
  /** The first 500 changes. */
  rows: PlannedChange[];
  /** How many values are left alone, in all. */
  skippedCount: number;
  /** The first 500 of them. */
  skipped: SkippedField[];
  /** How many it would freeze or unfreeze, when its freeze box was changed. */
  freeze: FreezeCount | null;
}

/** From `apply_mass_edit`. */
export interface MassReport {
  /** The batch the changes are logged under; `undo_batch` undoes them together. */
  batch: number;
  applied: number;
  /** Changes not written, e.g. because the game changed the value after the preview. */
  failed: { uid: number; name: string; field: string; error: Failure }[];
  /** What it froze or unfroze, how many could not be frozen, and why the first of them was refused. */
  freeze: (FreezeCount & { failed: number; error: Failure | null }) | null;
}

/** From `undo_batch`. */
export interface BatchUndo {
  undone: number;
  /** Changes the game has changed since, left as they are. */
  failed: { id: number; error: Failure }[];
  /** What was frozen again or unfrozen, when the mass edit had unfrozen or frozen it. */
  freeze: FreezeCount | null;
}

/** How many pictures of each kind the graphics packs hold. */
export interface GraphicsCounts {
  clubLogos: number;
  faces: number;
  flags: number;
  competitionLogos: number;
  kits: number;
}

/** From `graphics_info`: the user's graphics packs, read once in the background when the app starts. */
export interface GraphicsInfo {
  /** The folder they are read from, e.g. Documents\Sports Interactive\Football Manager 27\graphics. */
  root: string | null;
  /** False while the packs are still being read. */
  ready: boolean;
  counts: GraphicsCounts;
}
