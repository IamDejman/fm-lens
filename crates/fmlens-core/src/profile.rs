use std::collections::BTreeMap;
use std::fmt;

use fmlens_mem::{Module, Process};
use serde::{Deserialize, Deserializer};

use crate::game::Storefront;

/// Field offsets inside FM's objects for one edition. They are shared by every
/// storefront build of the same game version, unlike the RVAs in [`BuildProfile`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub edition: u32,
    pub player: PlayerLayout,
    pub contract: ContractLayout,
    pub cluster: ClusterLayout,
    pub staff: StaffLayout,
    pub team: TeamLayout,
    pub club: ClubLayout,
    pub club_info: ClubInfoLayout,
    pub club_finance: ClubFinanceLayout,
    pub nation: NationLayout,
    pub injury: InjuryLayout,
    pub ban: BanLayout,
    pub relation: RelationLayout,
    pub heap: HeapLayout,
    /// A club's stadium; only in the layouts it has been checked in.
    #[serde(default)]
    pub stadium: Option<StadiumLayout>,
    /// A club's kit colours; a layout that does not place them leaves them out.
    #[serde(default)]
    pub club_kits: Option<ClubKitsLayout>,
    /// A club's loans and debts; only in the layouts they have been checked in.
    #[serde(default)]
    pub club_debts: Option<ClubDebtsLayout>,
    /// The retirements the game has planned; only in the layouts they have been checked in.
    #[serde(default)]
    pub retirement: Option<RetirementLayout>,
    /// The game's record of the save it has loaded; only in the layouts it has been checked in.
    #[serde(default)]
    pub save_system: Option<SaveSystemLayout>,
    /// A player's familiarity with his clubs and nations; only in the layouts it has been checked in.
    #[serde(default)]
    pub cohesion: Option<CohesionLayout>,
    /// The languages people speak; only in the layouts they have been checked in.
    #[serde(default)]
    pub language: Option<LanguageLayout>,
    /// A nation's own facts and its national team container; only in the layouts they have been checked in.
    #[serde(default)]
    pub national: Option<NationalLayout>,
    /// A promise made to a person; only in the layouts it has been checked in.
    #[serde(default)]
    pub promise: Option<PromiseLayout>,
    /// A team's dynamics record; only in the layouts it has been checked in.
    #[serde(default)]
    pub dynamics: Option<DynamicsLayout>,
    /// A match official; only in the layouts it has been checked in.
    #[serde(default)]
    pub official: Option<OfficialLayout>,
    /// A loaned player's loan contract; only in the layouts it has been checked in.
    #[serde(default)]
    pub loan: Option<LoanLayout>,
    /// A club's board; only in the layouts it has been checked in.
    #[serde(default)]
    pub board: Option<BoardLayout>,
    /// The game's list of work permits; only in the layouts it has been checked in.
    #[serde(default)]
    pub work_permit: Option<WorkPermitLayout>,
    /// Fee instalments and buy-back clauses; only in the layouts they have been checked in.
    #[serde(default)]
    pub fee_terms: Option<FeeTermsLayout>,
    /// How the text of a club's name is laid out; only in the layouts renaming a club has been checked in.
    #[serde(default)]
    pub club_names: Option<ClubNamesLayout>,
    /// Competitions and awards; only in the layouts they have been checked in.
    #[serde(default)]
    pub competition: Option<CompetitionLayout>,
    #[serde(default)]
    pub award: Option<AwardLayout>,
    /// The kinds of injury; only in the layouts they have been checked in.
    #[serde(default)]
    pub injury_kind: Option<InjuryKindLayout>,
    /// The database tables of every nation and every stadium; only in the layouts they have been described in.
    #[serde(default)]
    pub nation_table: Option<TableLayout>,
    #[serde(default)]
    pub stadium_table: Option<TableLayout>,
    /// The object the game's function that starts a loan takes; only in the layouts it has been traced in.
    #[serde(default)]
    pub starting_loan: Option<StartingLoanLayout>,
    /// The transfers the game has agreed for a later day; only in the layouts they have been traced in.
    #[serde(default)]
    pub future_transfer: Option<FutureTransferLayout>,
    /// A player's offers and the clubs interested in him; only in the layouts they have been traced in.
    #[serde(default)]
    pub bid: Option<BidLayout>,
    /// Players' familiarity with their team's tactic; only in the layouts it has been traced in.
    #[serde(default)]
    pub tactics: Option<TacticsLayout>,
    /// A player's registration for his team's league; only in the layouts it has been checked in.
    #[serde(default)]
    pub registration: Option<RegistrationLayout>,
    /// A player's career plans; only in the layouts they have been traced in.
    #[serde(default)]
    pub career_plan: Option<CareerPlanLayout>,
    /// What a member of staff knows of each nation; only in the layouts it has been traced in.
    #[serde(default)]
    pub knowledge: Option<KnowledgeLayout>,
}

/// A player's registration to play in his team's league: one of his relations (see [`RelationLayout`]), an entry that
/// points at the team with these codes. The game's `PLAYER_IS_REGISTERED_TO_PLAY` rule looks for the same entry.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistrationLayout {
    /// `u8` at the relation's `target_kind`: a team.
    pub target_kind: u8,
    /// `u8` at its `relation`: registered to play.
    pub relation: u8,
    /// `u8` at its `value`: the team's league.
    pub league: u8,
}

/// A player's career plans. The pointer at `list` in the player, shifted with his person block, leads to the
/// `(begin, end)` of pointers to plans of `size` bytes: a pointer to what he aims for at `target`, and at `kind` the
/// `u8` that says what it is (3 a club, 5 a continent, 9 a nation, by its national team container, 25 a
/// competition).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CareerPlanLayout {
    pub list: u64,
    pub target: u64,
    pub kind: u64,
    pub size: u64,
}

/// What a member of staff knows of nations. The pointer at `list` in his object, before his person block, leads to
/// the `(begin, end)` of pointers to entries of `size` bytes: a pointer to the nation's national team container at
/// `nation`, and the `u8` at `level`, 0 to 100.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnowledgeLayout {
    pub list: u64,
    pub nation: u64,
    pub level: u64,
    pub size: u64,
}

/// A player's familiarity with his team's tactic, which the game's editor raises to the most for a team
/// ([`CallRvas::maximise_tactics`]). His pointer at `record` leads to a record with a list of 4-byte entries
/// (begin, end, capacity) at each of `lists`, the familiarity in the low 14 bits of each entry's first u16, and a list
/// of 16-byte entries at `store`, the familiarity the u16 at `store_value`; `dirty` is the byte the game sets once it
/// has changed them. Familiarity runs to 10000. A team's id in the game's teams table is the u32 at `team_id`, and the
/// table's pointer at `teams` leads to its (begin, end) of teams.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TacticsLayout {
    pub record: u64,
    pub lists: Vec<u64>,
    pub store: u64,
    pub store_value: u64,
    pub dirty: u64,
    pub team_id: u64,
    pub teams: u64,
}

/// The transfers `TRANSFER_MANAGER` has agreed for a later day. From the manager: its offers at `offers` and the
/// records of the dated ones at `dated`, each a (begin, end) of pointers, and `dated_owner`, what
/// [`CallRvas::drop_dated_transfer`] takes. A record holds the player at `record_person`, the day (an FM date: day of
/// year, then year) at `record_date` and its offer's id (u32) at `record_offer`. An offer holds its id (u32) at
/// `offer_id`, the player at `offer_person`, the team he joins and the one he leaves at `offer_to_team` and
/// `offer_from_team`, and its status byte at `offer_status`, `pending` until its day. The player is his identity block,
/// or a stand-in the game has not looked up yet: its UID (u32) at `person_uid` is `u32::MAX`, and its u32 at
/// `person_index` is the identity block's.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FutureTransferLayout {
    pub offers: u64,
    pub dated: u64,
    pub dated_owner: u64,
    pub record_person: u64,
    pub record_date: u64,
    pub record_offer: u64,
    pub person_uid: u64,
    pub person_index: u64,
    pub offer_id: u64,
    pub offer_person: u64,
    pub offer_to_team: u64,
    pub offer_from_team: u64,
    pub offer_status: u64,
    pub pending: u8,
}

/// A player's offers and interest (see `crate::bids`). From his person block: at `person_offers` a pointer to a
/// `(begin, end)` list of u32 ids of the transfer manager's offers, at `interested_clubs` one to a sorted list of u32
/// club indexes; either pointer is null for none. In an offer ([`FutureTransferLayout`]): the fee up front (s32) at
/// `fee`. `finished` are the status codes the game counts as over.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidLayout {
    pub person_offers: u64,
    pub interested_clubs: u64,
    /// From the person block: the object the game's routines for the interested clubs take, which holds the list.
    /// None where it is not placed, and the list is then only read.
    #[serde(default)]
    pub interest_owner: Option<u64>,
    pub fee: u64,
    pub made: u64,
    pub shared: u64,
    pub instalments: u64,
    /// The bytes one instalment takes in that list; the lists at `add_ons` take 8 an entry.
    pub instalment_size: usize,
    pub add_ons: Vec<u64>,
    pub finished: Vec<u8>,
}

/// A `STARTING_LOAN`, the `size`-byte object [`CallRvas::start_loan`] takes: the player's identity block at `player`,
/// the borrowing club's team at `club`, the first and last days at `starts` and `ends` (FM dates: day of year, then
/// year), the build's 16 default bytes at `defaults`. The game's editor builds one in its own stack frame, owning
/// nothing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartingLoanLayout {
    pub size: u64,
    pub player: u64,
    pub club: u64,
    pub starts: u64,
    pub ends: u64,
    pub defaults: u64,
}

/// A competition (`db::COMP`), `size` bytes read from its start. `table_items` is where its database table points at
/// the vector of pointers to the competitions; `index` the u32 place in it each holds. Names are FM string pointers;
/// `nation` (none for an international competition) and `continent` are pointers to places whose name is an FM string
/// at `place_name`. `reputation` is a u16, 0 to 200, and `women` a byte, nonzero for a women's competition.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompetitionLayout {
    pub class: String,
    pub size: u64,
    pub table_items: u64,
    pub index: u64,
    pub uid: u64,
    pub name: u64,
    pub short_name: u64,
    pub continent: u64,
    pub nation: u64,
    pub place_name: u64,
    pub reputation: u64,
    pub women: u64,
    /// Pointer to the competition's loaded rule data (`ACTUAL_COMP`), and in it the `(begin, end, capacity)` vector of
    /// its rules: 16-byte entries of a key (a FourCC in the low 32 bits) and a pointer to a value node, `[type][value]`.
    #[serde(default)]
    pub actual: Option<u64>,
    #[serde(default)]
    pub rules: Option<u64>,
    /// Where a running season keeps its stages and their substitutions.
    #[serde(default)]
    pub season: Option<SeasonLayout>,
    /// Where the database says whether its matches have a video referee and goal-line technology.
    #[serde(default)]
    pub technology: Option<TechnologyLayout>,
    /// The substitution rule the competition has of its own, a signed byte: -1 for none, and then each match plays
    /// by its stage's rule.
    #[serde(default)]
    pub subs_override: Option<u64>,
}

/// A competition's video referee and goal-line technology. `var` and `goal_line` are pointers in the competition to a
/// record of `size` bytes each, null where the database sets none. In a record, `kind` is a `u8`: for the video
/// referee 1 to 3 are its kinds and 0, 4 and 5 none; for goal-line technology 100 is on and anything else off.
/// `televised` is 1 where only televised matches have it, `by_record` 1 where the game goes by the record before the
/// competition's rules, and `starts` the `u16` day and `u16` year it starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnologyLayout {
    pub var: u64,
    pub goal_line: u64,
    pub size: u64,
    pub starts: u64,
    pub kind: u64,
    pub televised: u64,
    pub by_record: u64,
}

/// A competition's running season. Its loaded rule data (`ACTUAL_COMP`) holds at `stages` the `(begin, end)` of
/// pointers to the season's stages (`sicomps::LEAGUE_STAGE`, `CUP_STAGE`...). A stage points back at its competition
/// at `competition`. A league stage points at its settings (`sicomps::LEAGUE_SETTINGS`) at `league_settings`, and
/// they hold at `subs_rules` a `u8`: the number of FM's substitution rule the stage plays by.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeasonLayout {
    pub stages: u64,
    pub competition: u64,
    pub league_settings: u64,
    pub subs_rules: u64,
}

/// A database table read as the competitions' is ([`CompetitionLayout`]): its objects of the mangled class `class`,
/// each read as `size` bytes, with their place in the table at `index`. A nation's fields are those of
/// [`NationLayout`], a stadium's those of [`StadiumLayout`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableLayout {
    pub class: String,
    pub size: u64,
    pub table_items: u64,
    pub index: u64,
}

/// A kind of injury (`db::INJURY`), read from its database table as a competition is ([`CompetitionLayout`]). Its
/// name is at [`InjuryLayout::kind_name`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InjuryKindLayout {
    pub class: String,
    pub size: u64,
    pub table_items: u64,
    pub index: u64,
    pub uid: u64,
    /// The mangled class name of the injury manager, which gives players their injuries.
    pub manager_class: String,
}

/// An award (`db::AWARD`), read as a competition is ([`CompetitionLayout`]); `competition`, `nation` and `continent`
/// are the pointers it is linked by, the rest bytes: `prestige` 0 to 20, `period` and `recipients` codes,
/// `goalkeepers_only` 1 for a goalkeepers' award, `women` 1 for a women's award and `max_age` the oldest a winner may
/// be (0 for any age). `min_age` is the youngest (0 for any age) and `min_games` the share of the games a winner must
/// have played, in percent. `live` points at the record the game keeps of an award it gives in this save, which
/// points back at the award 8 bytes in; an award without one is not given.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AwardLayout {
    pub class: String,
    pub size: u64,
    pub table_items: u64,
    pub index: u64,
    pub uid: u64,
    pub name: u64,
    pub continent: u64,
    pub competition: u64,
    pub nation: u64,
    pub goalkeepers_only: u64,
    pub prestige: u64,
    pub period: u64,
    pub women: u64,
    pub recipients: u64,
    pub max_age: u64,
    #[serde(default)]
    pub min_age: Option<u64>,
    #[serde(default)]
    pub min_games: Option<u64>,
    #[serde(default)]
    pub live: Option<u64>,
}

/// A loaned player's loan: in the player's person block, a pointer to a slot that points at a contract of the class
/// `class` (as [`crate::rtti::class_of`] names it), laid out as a contract ([`ContractLayout`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoanLayout {
    pub slot: u64,
    pub class: String,
    /// The class of a youth candidate's trial, which the game keeps in the same slot while he has no contract of his
    /// own; laid out as a contract too. Where the profile names it.
    #[serde(default)]
    pub trial_class: Option<String>,
    /// The loan's future fee, a u32 in the contract, `u32::MAX` for none.
    pub future_fee: u64,
    /// The byte of the fee's condition (matches to play, mandatory or optional), where the profile places it: a loan
    /// with a future fee is ended early only where it does.
    #[serde(default)]
    pub fee_condition: Option<u64>,
    /// What the borrower pays a month while he plays, an i32 in the contract, where the profile places it.
    #[serde(default)]
    pub monthly_playing: Option<u64>,
    /// What the borrower pays a month while he does not play, an i32 in the contract.
    #[serde(default)]
    pub monthly_unused: Option<u64>,
    /// The loan's rules, a u64 of flag bits the game sets when the loan starts, where the profile places it.
    #[serde(default)]
    pub flags: Option<u64>,
    /// The copy of the rules the game reads in place of `flags` once it is not 0: it makes one when the terms change.
    #[serde(default)]
    pub current_flags: Option<u64>,
    /// The competition a future fee depends on, an i32 place in the competition table, -1 for none.
    #[serde(default)]
    pub fee_competition: Option<u64>,
}

impl LoanLayout {
    /// Where the rules the game goes by are in the loan whose `flags` and `current_flags` words hold these values:
    /// the copy once it is set, else the first.
    pub fn rules(&self, flags: u64, current: u64) -> Option<(u64, u64)> {
        let (first, copy) = (self.flags?, self.current_flags?);
        Some(if current != 0 { (copy, current) } else { (first, flags) })
    }
}

/// A club's board: at `list` of the club, a pointer to a block that starts with a (begin, end, capacity) list of
/// pointers to its members' staff objects, in ascending order of their ids. A member's contract is of the class
/// `class` (as [`crate::rtti::class_of`] names it), `record` bytes long and laid out as a contract's first fields
/// ([`ContractLayout`]); his person block is of the class `member_class`. His staff object repeats his seat's wage, a
/// u32 at `wage_copy`, and his club's id, a u32 at `club_copy`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardLayout {
    pub list: u64,
    pub class: String,
    pub member_class: String,
    pub record: u64,
    pub wage_copy: u64,
    pub club_copy: u64,
}

/// Work permits: the transfer manager the game keeps them in ([`BuildProfile::transfer_manager`]), of class `class`; at
/// `records` its (begin, end) pair of pointers to the records, sorted by the u32 at `record_person`, which is the u32
/// at `person` of a player (from his person block, shifted with it).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPermitLayout {
    pub class: String,
    pub records: u64,
    pub person: u64,
    pub record_size: u64,
    pub record_person: u64,
    pub record_esc_since: u64,
    pub record_flags: u64,
}

/// Fee instalments and buy-back clauses. The transfer manager ([`BuildProfile::transfer_manager`], of class
/// `manager_class`) holds at `instalments` a (begin, end) pair of pointers to instalment records; a record names the
/// player by the u32 at `person` of his person block. A club holds at `club_deals` a pointer to a (begin, end) pair
/// of pointers to its deals, of several classes; one of `buy_back_class` is a buy-back clause on a player of its own.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeeTermsLayout {
    pub manager_class: String,
    pub instalments: u64,
    pub person: u64,
    pub instalment_size: u64,
    /// Pointers to the club that pays and the club that is paid.
    pub instalment_payer: u64,
    pub instalment_receiver: u64,
    /// The day the fee was agreed.
    pub instalment_agreed: u64,
    /// `i32` pounds for each month.
    pub instalment_amount: u64,
    /// `u32`: the player's person id.
    pub instalment_person: u64,
    /// `u8` months between payments, and `u8` months left.
    pub instalment_period: u64,
    pub instalment_months: u64,
    pub club_deals: u64,
    pub buy_back_class: String,
    pub buy_back_size: u64,
    pub buy_back_starts: u64,
    pub buy_back_ends: u64,
    /// `u32`: the player's UID.
    pub buy_back_player: u64,
    /// `i32` pounds.
    pub buy_back_fee: u64,
    /// Pointer to the club that holds the right.
    pub buy_back_club: u64,
}

/// A match official: an object of `size` bytes in the officials array ([`BuildProfile::officials`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfficialLayout {
    pub size: u64,
    /// Name-table entry pointers, as a person's.
    pub first_name: u64,
    pub last_name: u64,
    pub common_name: u64,
    /// Pointer to the nation.
    pub nation: u64,
    /// `u16` day of the year and `u16` year.
    pub date_of_birth: u64,
    /// `u16` each; reputation 0 to 10000.
    pub current_ability: u64,
    pub potential_ability: u64,
    pub reputation: u64,
    /// The first of the seven refereeing attributes, a `u8` each from 1 to 20, in the order of
    /// [`crate::OFFICIAL_ATTRIBUTES`]; only in the layouts they have been placed in.
    #[serde(default)]
    pub attributes: Option<u64>,
    pub uid: u64,
    /// Where the identity block starts, where the layout has to say (Windows: MSVC's vtables keep no offset to it).
    #[serde(default)]
    pub identity: Option<u64>,
}

/// A nation's facts, and the men's national team container it points at (which points back at it): the FIFA
/// ranking, the rivals and the national teams, which are laid out as a club's teams (see [`TeamLayout`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationalLayout {
    /// In a nation: FM string pointer to the three-letter code; pointers to the capital city and to the continent,
    /// whose names are FM string pointers at `place_name`.
    pub code: u64,
    pub capital: u64,
    pub continent: u64,
    pub place_name: u64,
    /// In a nation: the `(begin, end, capacity)` list of languages, of `entry_size` entries: a pointer to the
    /// language and, at `language_percent`, the `u8` share of people who speak it.
    pub languages: u64,
    pub entry_size: u64,
    pub language_percent: u64,
    /// In a nation: `u32` population; `u8` dual nationality (0 allowed, 2 not); `u8` years of residence that gain
    /// its nationality (255 none do).
    pub population: u64,
    pub dual_nationality: u64,
    pub naturalisation: u64,
    /// In a nation: pointers to the men's and the women's containers, laid out alike. In a container: pointer back
    /// to the nation.
    pub container: u64,
    pub women_container: u64,
    pub container_nation: u64,
    /// In a container: the list of its national teams, its relations (rivals), the `f32` FIFA points, the `u16`
    /// ranking (0 unranked), the `u16` years its association was founded and joined FIFA and its continental body,
    /// and its `i16` youth rating.
    pub teams: u64,
    pub rivals: u64,
    pub points: u64,
    pub ranking: u64,
    pub founded: u64,
    pub joined_fifa: u64,
    pub joined_continental: u64,
    pub youth_rating: u64,
    /// In a container: the `i8` game importance, 0 to 4, and the `u8` attendance, 0 to 16.
    pub game_importance: u64,
    pub attendance: u64,
    /// In a container: twelve `i8` style ratings, 0 to 20, in the order of `national::STYLE`.
    #[serde(default)]
    pub style: Option<u64>,
    /// In a national team: pointer to the manager.
    pub team_manager: u64,
    /// In a national team: `u32` id. The senior team's is the nation's UID.
    pub team_id: u64,
}

impl NationalLayout {
    /// One past the last byte the editor reads of a nation.
    pub fn nation_end(&self) -> u64 {
        [self.code, self.capital, self.continent, self.languages + 16, self.women_container, self.population + 4]
            .into_iter()
            .chain([self.dual_nationality, self.naturalisation])
            .max()
            .unwrap_or(0)
            + 8
    }

    /// One past the last byte the editor reads of a container.
    pub fn container_end(&self) -> u64 {
        [self.points + 4, self.ranking + 2, self.founded + 2, self.joined_fifa + 2, self.joined_continental + 2]
            .into_iter()
            .chain([self.youth_rating + 2, self.game_importance + 1, self.attendance + 1])
            .chain(self.style.map(|offset| offset + crate::national::STYLE.len() as u64))
            .max()
            .unwrap_or(0)
    }
}

/// The languages a person speaks besides, usually, his native one: a `(begin, end, capacity)` list of pointers to
/// 16-byte links, each a pointer to the language and how well he speaks it, 0 to 10.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanguageLayout {
    /// In a player, and in a member of staff: the list.
    pub player: u64,
    pub staff: u64,
    /// In a link: the pointer to the language, and the `u64` level.
    pub language: u64,
    pub level: u64,
    /// In a language: the FM string pointer to its name.
    pub name: u64,
}

/// A player's familiarity with the clubs and nations he plays for, which the game's team cohesion is made of: the
/// second `(begin, end, capacity)` list of the record his `relations` pointer leads to, of small entries that name a
/// club or nation by its internal id. The game's Max cohesion sets the entry for the team's club to the most.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CohesionLayout {
    /// In the relations record: the list.
    pub list: u64,
    /// In an entry: the `u32` internal id of the club or nation.
    pub id: u64,
    /// In an entry: `u8`, 1 for a club, 2 for a nation.
    pub kind: u64,
    /// In an entry: `u8` familiarity, 0 to 100.
    pub value: u64,
    /// In an entry: `u8`, set on entries the game's action leaves alone.
    pub flag: u64,
    /// Bytes per entry.
    pub size: u64,
    /// In a club: the `u32` internal id its entries name it by.
    pub club_id: u64,
}

/// The retirements the game has planned, which its retirement manager keeps (`RETIREMENT_MANAGER`, one object a
/// static points at, which each build profile places: [`BuildProfile::retirement_manager`]). It lists them twice: as
/// pointers to the entries, and as an index of 16-byte entries (the person id, 4 spare bytes, the pointer) sorted by
/// person id.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetirementLayout {
    /// In the manager: the `(begin, end, capacity)` list of pointers to the entries.
    pub planned: u64,
    /// In the manager: the `(begin, end, capacity)` index of the entries by person id.
    pub by_person: u64,
    /// In an entry: the `u32` id of the person who retires (`player_person`), and the date he retires.
    pub person: u64,
    pub date: u64,
    /// In a player: the `u32` id the game gives the person.
    pub player_person: u64,
}

/// The game's record of the save it has loaded (`SAVE_SYSTEM`, one object a static points at, which each build
/// profile places: [`BuildProfile::save_system`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveSystemLayout {
    /// The save's name as a pointer to a string of the game's: the file's name without its folder or `.fm`.
    pub name: u64,
}

/// A club's kit colours: the club points at its kit set, whose vector points at one record for each part of a kit.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubKitsLayout {
    /// In the club: the pointer to the kit set.
    pub set: u64,
    /// In the set: the vector of pointers to the parts.
    pub parts: u64,
    /// Bytes a part takes.
    pub size: u64,
    /// The part's colours, four bytes each: blue, green, red, alpha.
    pub trim: u64,
    pub main: u64,
    /// `u8`: 0 home, 1 away, 2 third.
    pub kit: u64,
    /// `u8` whose low nibble says which part: 1 shirt, 4 shorts, 5 socks.
    pub part: u64,
    /// `u8`: where a kit has a part twice, the lowest is the one it wears.
    pub order: u64,
    /// `u8`: 1 on the outfield players' kit, 0 on the goalkeeper's.
    pub outfield: u64,
}

/// A club's loans and debts (`db::STARTING_CLUB_DEBT`): its info record holds a vector of pointers to them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubDebtsLayout {
    /// In the club's info record: the vector of pointers to the debts.
    pub list: u64,
    /// Bytes a debt takes.
    pub size: u64,
    /// `i32` pounds: what was borrowed, what is paid each month, and how much of that payment is interest.
    pub amount: u64,
    pub monthly: u64,
    pub interest: u64,
    /// FM dates: the day the last payment is due and the day the debt began.
    pub ends: u64,
    pub starts: u64,
    /// `u8`: the game's code for what the debt is; 1 is a bank loan.
    pub kind: u64,
}

/// A stadium, which a club's senior team points at.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StadiumLayout {
    /// In the senior team: the pointer to the stadium.
    pub team_pointer: u64,
    /// FM string pointer.
    pub name: u64,
    /// `u32` capacities: the whole, the seats, the part in use when it is limited (0 when not) and the most it can
    /// be expanded to.
    pub capacity: u64,
    pub seating: u64,
    pub used: u64,
    pub expansion: u64,
    /// Pointer to the club that owns it.
    pub owner: u64,
    /// `u32`: the stadium's UID, which the game's name change files name it by.
    #[serde(default)]
    pub uid: Option<u64>,
}

impl StadiumLayout {
    /// One past the last byte of every stadium field.
    pub fn end(&self) -> u64 {
        [self.name + 8, self.capacity + 4, self.seating + 4, self.used + 4, self.expansion + 4, self.owner + 8]
            .into_iter()
            .max()
            .unwrap_or(0)
    }
}

/// One of a person's relations: a 16-byte entry of the list that starts the record his `relations` pointer leads to.
/// It points at its target, a nation, club, person or competition, and then says how he is tied to it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationLayout {
    /// Pointer to the target.
    pub target: u64,
    /// `u8`: 1 for a club, 3 for a person, 8 for a nation.
    pub target_kind: u64,
    /// `u8`: 9 for a nationality, 70 for a nation he was trained in, 72 for a club he was trained at; 1 and 2 for a
    /// favoured and disliked person, 3 and 4 for a favoured and disliked club.
    pub relation: u64,
    /// `u8`: for a training, the homegrown rule it meets; `i8` for a preference, its strength.
    pub value: u64,
    /// Bytes per entry.
    pub size: u64,
}

/// One current injury of a player. A player's `injuries` pointer leads to a record whose
/// first field is the list `(begin, end, capacity)` of these.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InjuryLayout {
    /// Pointer to the kind of injury.
    pub kind: u64,
    /// The team he was with when it happened.
    pub team: u64,
    /// Date.
    pub started: u64,
    /// `u16` days from `started` until he is back at the latest, and at the soonest.
    pub longest: u64,
    pub shortest: u64,
    /// In the kind of injury: its name, an FM string.
    pub kind_name: u64,
}

impl InjuryLayout {
    /// One past the last byte of every injury field.
    pub fn end(&self) -> u64 {
        [self.kind + 8, self.team + 8, self.started + 4, self.longest + 2, self.shortest + 2]
            .into_iter()
            .max()
            .unwrap_or(0)
    }
}

/// A promise made to a person (`INTERACTION_PROMISE`, 0x60 bytes). `list` is in the person block: a pointer to the
/// `(begin, end, capacity)` vector of pointers to his promises. In a promise: `person` points back at him, `made` and
/// `due` are dates (`due` becomes the end date once it closes), `id` is FM's `u16` number for the promise, bit 0 of
/// `closed` marks it ended, `category` is 0 for the promises FM's own Promises page leaves out, and `status` is FM's
/// status code, 0 while open.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromiseLayout {
    pub list: u64,
    pub person: u64,
    pub made: u64,
    pub due: u64,
    pub id: u64,
    pub closed: u64,
    pub category: u64,
    pub status: u64,
}

impl PromiseLayout {
    /// One past the last byte of every promise field.
    pub fn end(&self) -> u64 {
        [self.person + 8, self.made + 4, self.due + 4, self.id + 2, self.closed + 1, self.category + 1, self.status + 1]
            .into_iter()
            .max()
            .unwrap_or(0)
    }
}

/// A team's dynamics record, which keeps the dressing room atmosphere and the support for the manager as scores from
/// -100 to 100, each with the date the game worked it out. A team points at a `holder`, which points at the `record`;
/// the record points back at its `team`. The game's own logic reuses a score for seven days after its date.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DynamicsLayout {
    pub holder: u64,
    pub record: u64,
    pub team: u64,
    pub atmosphere_date: u64,
    pub support_date: u64,
}

/// One current ban of a player. The record a player's `injuries` pointer leads to holds,
/// after his list of current injuries, the list `(begin, end, capacity)` of his current
/// absences: his bans, and others such as a call-up. Each is a 32-byte entry, and a ban
/// carries `0xFFFF` at `marker`, where the others hold 0.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BanLayout {
    /// Where the list of absences is in the record.
    pub list: u64,
    /// The date the ban began.
    pub started: u64,
    /// `u16`, `0xFFFF` for a ban.
    pub marker: u64,
    /// `u8`: how many matches he still has to miss.
    pub matches: u64,
}

impl BanLayout {
    /// One past the last byte of every field of an entry.
    pub fn end(&self) -> u64 {
        [self.started + 4, self.marker + 2, self.matches + 1].into_iter().max().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerLayout {
    pub uid: u64,
    pub full_name: u64,
    pub first_name: u64,
    pub last_name: u64,
    pub common_name: u64,
    pub date_of_birth: u64,
    pub current_ability: u64,
    pub potential_ability: u64,
    pub nation: u64,
    /// Pointer to the record whose first field is the list of his relations; see [`RelationLayout`].
    pub relations: u64,
    pub team: u64,
    /// Start of the person block; fields from here on move with the person-block shift.
    pub person_block: u64,
    /// The block with the UID that contracts and captaincies point at, when it does not
    /// start the person block (on macOS it ends it).
    #[serde(default)]
    pub identity: Option<u64>,
    /// The `ACTUAL_PERSON` the game's signing takes, when it does not start the person block (on Windows it follows
    /// the person block's `PERSON`, which has no virtual-base pointer of its own).
    #[serde(default)]
    pub actual_person: Option<u64>,
    /// Shifts of the person block seen across player classes (player-coaches use 0xF8).
    pub person_block_shifts: Vec<u64>,
    pub height: u64,
    pub asking_price: u64,
    /// Stored base valuation in pounds; separate from asking price and the manager-specific range.
    #[serde(default)]
    pub transfer_value: Option<u64>,
    pub home_reputation: u64,
    pub current_reputation: u64,
    pub world_reputation: u64,
    pub international_caps: u64,
    pub international_goals: u64,
    pub u21_caps: u64,
    pub u21_goals: u64,
    pub contract: u64,
    /// `u16` 0..10000, live values the game changes every day.
    pub match_sharpness: u64,
    pub condition: u64,
    /// `i16`, -500 when rested and higher the more worn out he is by playing.
    pub jadedness: u64,
    /// `u8` 1..20: his morale, which the game shows in words as his overall happiness.
    pub morale: u64,
    /// `u64` bitmask of his traits (preferred moves), in the order of [`crate::TRAITS`].
    pub traits: u64,
    /// Pointer to the injury record; see [`InjuryLayout`].
    pub injuries: u64,
    /// First of the 15 position ratings, in [`crate::POSITIONS`] order.
    pub positions: u64,
    /// Pointer to the list of the records the game keeps of his positions, which it writes his ratings back from;
    /// only in the layouts it has been placed in, and positions are edited in no other. See
    /// `docs/recon/fm27-position-records.md`.
    #[serde(default)]
    pub position_records: Option<u64>,
    /// First of the 8 personality ratings, in [`crate::PERSONALITY`] order.
    pub personality: u64,
    /// Attribute offsets by key; see [`crate::ATTRIBUTE_GROUPS`].
    pub attributes: BTreeMap<String, u64>,
}

impl PlayerLayout {
    /// Where `offset` lands in an object whose person block is shifted by `shift`.
    pub fn at(&self, offset: u64, shift: u64) -> u64 {
        if offset >= self.person_block { offset + shift } else { offset }
    }

    /// Where the block that contracts and captaincies point at starts, before any shift.
    pub fn identity(&self) -> u64 {
        self.identity.unwrap_or(self.person_block)
    }

    /// Where the `ACTUAL_PERSON` the game's signing takes starts, before any shift.
    pub fn actual_person(&self) -> u64 {
        self.actual_person.unwrap_or(self.person_block)
    }

    /// One past the last byte of every direct player field, before any shift.
    pub fn end(&self) -> u64 {
        let fields = [
            self.uid + 4,
            self.full_name + 8,
            self.first_name + 8,
            self.last_name + 8,
            self.common_name + 8,
            self.date_of_birth + 4,
            self.current_ability + 2,
            self.potential_ability + 2,
            self.nation + 8,
            self.team + 8,
            self.height + 2,
            self.asking_price + 4,
            self.transfer_value.map_or(0, |offset| offset + 4),
            self.world_reputation + 2,
            self.international_goals + 2,
            self.u21_goals + 1,
            self.contract + 8,
            self.match_sharpness + 2,
            self.condition + 2,
            self.jadedness + 2,
            self.morale + 1,
            self.traits + 8,
            self.injuries + 8,
            self.positions + crate::POSITIONS.len() as u64,
            self.position_records.map_or(0, |offset| offset + 8),
            self.personality + crate::PERSONALITY.len() as u64,
        ];
        let attributes = self.attributes.values().map(|offset| offset + 1);
        fields.into_iter().chain(attributes).max().unwrap_or(0)
    }

    /// The largest person-block shift.
    pub fn max_shift(&self) -> u64 {
        self.person_block_shifts.iter().copied().max().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractLayout {
    /// Points back at the person block of the player or member of staff the contract belongs to.
    pub owner: u64,
    pub wage: u64,
    pub signed: u64,
    pub expires: u64,
    pub joined: u64,
    pub squad_status: u64,
    pub listing: u64,
    pub squad_number: u64,
    pub team: u64,
    /// The employer's senior team: the same as `team` but for player-coaches.
    pub senior_team: u64,
    pub job: u64,
    /// The list `(begin, end, capacity)` of the contract's clauses and bonuses: 8-byte entries, an amount and a kind.
    pub clauses: u64,
    /// The list of its bonuses for winning competitions: 32-byte entries.
    pub competition_bonuses: u64,
    /// Pointer to the list of its bonuses for winning awards: 16-byte entries, the award and the amount. Where the
    /// layout has it.
    #[serde(default)]
    pub award_bonuses: Option<u64>,
    /// `i32`, pounds per week.
    pub loyalty_bonus: u64,
    /// `i8` each: how happy the player is, and how happy with his playing time, as FMRTE shows them.
    pub happiness: u64,
    pub playing_time_happiness: u64,
    /// Pointer to the record of his reasons to be unhappy: a `u8` count, then a ring of ten pointers to 28-byte
    /// entries and the slot of the oldest (see `details::concern_entries`).
    pub unhappiness: u64,
}

impl ContractLayout {
    /// One past the last byte of every contract field.
    pub fn end(&self) -> u64 {
        [
            self.owner + 8,
            self.wage + 4,
            self.signed + 4,
            self.expires + 4,
            self.joined + 4,
            self.squad_status + 1,
            self.listing + 1,
            self.squad_number + 1,
            self.team + 8,
            self.senior_team + 8,
            self.job + 1,
            self.loyalty_bonus + 4,
            self.happiness + 1,
            self.playing_time_happiness + 1,
            self.unhappiness + 8,
        ]
        .into_iter()
        .max()
        .unwrap_or(0)
    }
}

/// Static values next to the entity arrays, as offsets from the players `(begin, end)` pair.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClusterLayout {
    pub current_date: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StaffLayout {
    /// Pointer to the record of his relations, laid out as a player's; only in the layouts it has been checked in.
    #[serde(default)]
    pub relations: Option<u64>,
    pub uid: u64,
    pub full_name: u64,
    pub first_name: u64,
    pub last_name: u64,
    pub common_name: u64,
    pub nation: u64,
    /// First of the 8 personality ratings, in [`crate::PERSONALITY`] order.
    pub personality: u64,
    pub date_of_birth: u64,
    pub contract: u64,
    pub home_reputation: u64,
    pub current_reputation: u64,
    pub world_reputation: u64,
    pub current_ability: u64,
    pub potential_ability: u64,
    /// Start of the person block; fields from here on move with the person-block shift.
    pub person_block: u64,
    /// The block with the UID that contracts point at, when it does not start the person
    /// block (on macOS it ends it).
    #[serde(default)]
    pub identity: Option<u64>,
    /// The `ACTUAL_PERSON` the game's signing takes, when it does not start the person block (see
    /// [`PlayerLayout::actual_person`]).
    #[serde(default)]
    pub actual_person: Option<u64>,
    /// Shifts of the person block seen across staff classes (the human manager uses 0x340).
    pub person_block_shifts: Vec<u64>,
    /// In the person block: the `i8` coaching licence (see [`crate::staff::licence_level`]); only in the layouts it
    /// has been traced in.
    #[serde(default)]
    pub coaching_licence: Option<u64>,
    /// The `u8` formation ids of his preferred formation in possession and out of possession, the two FM's staff
    /// profile shows; only in the layouts they have been traced in.
    #[serde(default)]
    pub formations: Option<[u64; 2]>,
    /// The pointer to his tendencies (see [`crate::staff::Tendency`]): a record that starts with the `(begin, end)`
    /// of a list of two-byte entries, an id and a value; only in the layouts it has been traced in.
    #[serde(default)]
    pub tendencies: Option<u64>,
    /// Attributes stored raw (0..100) by key; see [`crate::STAFF_ATTRIBUTE_GROUPS`].
    pub attributes: BTreeMap<String, u64>,
    /// Ratings stored as shown (1..20) by key.
    pub ratings: BTreeMap<String, u64>,
}

impl StaffLayout {
    /// Where `offset` lands in an object whose person block is shifted by `shift`.
    pub fn at(&self, offset: u64, shift: u64) -> u64 {
        if offset >= self.person_block { offset + shift } else { offset }
    }

    /// Where the block that contracts point at starts, before any shift.
    pub fn identity(&self) -> u64 {
        self.identity.unwrap_or(self.person_block)
    }

    /// Where the `ACTUAL_PERSON` the game's signing takes starts, before any shift.
    pub fn actual_person(&self) -> u64 {
        self.actual_person.unwrap_or(self.person_block)
    }

    /// One past the last byte of every staff field, before any shift.
    pub fn end(&self) -> u64 {
        let fields = [
            self.uid + 4,
            self.full_name + 8,
            self.first_name + 8,
            self.last_name + 8,
            self.common_name + 8,
            self.nation + 8,
            self.personality + crate::PERSONALITY.len() as u64,
            self.date_of_birth + 4,
            self.contract + 8,
            self.world_reputation + 2,
            self.potential_ability + 2,
        ];
        let single_bytes = self
            .attributes
            .values()
            .chain(self.ratings.values())
            .chain(self.coaching_licence.as_ref())
            .chain(self.formations.iter().flatten())
            .map(|offset| offset + 1);
        fields.into_iter().chain(single_bytes).chain(self.tendencies.map(|offset| offset + 8)).max().unwrap_or(0)
    }

    pub fn max_shift(&self) -> u64 {
        self.person_block_shifts.iter().copied().max().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamLayout {
    pub club: u64,
    /// `u8`: the kind of team, 0 for the first team.
    pub kind: u64,
    /// `u8`: the oldest its players may be; 100 for a team without a limit.
    pub age_limit: u64,
    /// The team's player pointers as `(begin, end, capacity)`.
    pub players: u64,
    /// Pointers to the person blocks of the captain and the vice-captain, null for none.
    pub captain: u64,
    pub vice_captain: u64,
    pub reputation: u64,
    /// Pointer to the object of the team's manager, null for none; where it has been traced.
    #[serde(default)]
    pub manager: Option<u64>,
    /// `u8`: 0 for a club's team, otherwise a nation's, whose `club` then points to the nation's teams.
    #[serde(default)]
    pub national: Option<u64>,
    /// Pointer to the competition the team plays its league football in this season, null for none; where it has been
    /// traced.
    #[serde(default)]
    pub division: Option<u64>,
}

impl TeamLayout {
    /// One past the last byte of every team field.
    pub fn end(&self) -> u64 {
        [
            self.club + 8,
            self.kind + 1,
            self.age_limit + 1,
            self.players + 24,
            self.captain + 8,
            self.vice_captain + 8,
            self.reputation + 2,
        ]
        .into_iter()
        .max()
        .unwrap_or(0)
    }
}

/// The text of a club's name. A name's pointer is to the text's length; `holders` is how far before it the game
/// counts, as a u32, how many records hold the text. The game also lists each club's short name by UID, in records
/// that begin with the name's pointer and hold the club's UID as a u32 at `listed_uid`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubNamesLayout {
    pub holders: u64,
    pub listed_uid: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubLayout {
    /// The club's relations, as a person's (see [`RelationLayout`]): a rival is a club it relates to with code 5.
    #[serde(default)]
    pub relations: Option<u64>,
    /// The `(begin, end, capacity)` list of pointers to the club's links with other clubs (affiliations), and in a
    /// link, the pointer to the other club.
    #[serde(default)]
    pub links: Option<u64>,
    #[serde(default)]
    pub link_club: Option<u64>,
    /// Pointers to the club's own nation (Cardiff City: Wales) and to the nation whose league it plays in (England).
    #[serde(default)]
    pub plays_in: Option<u64>,
    #[serde(default)]
    pub nation: Option<u64>,
    pub uid: u64,
    pub name: u64,
    pub short_name: u64,
    pub women: u64,
    pub teams: u64,
    pub info: u64,
    pub finance: u64,
    /// The club's staff by department, each a list of pointers as `(begin, end, capacity)`: the medical team, the
    /// coaches and the scouts.
    pub medical_staff: u64,
    pub coaching_staff: u64,
    pub scouting_staff: u64,
    /// The pointer to the club's Director of Football, null when it has none: no department lists him. Only in the
    /// layouts it has been checked in.
    #[serde(default)]
    pub director_of_football: Option<u64>,
}

impl ClubLayout {
    pub fn end(&self) -> u64 {
        [
            self.uid + 4,
            self.name + 8,
            self.short_name + 8,
            self.women + 1,
            self.teams + 8,
            self.info + 8,
            self.finance + 8,
            self.medical_staff + 24,
            self.coaching_staff + 24,
            self.scouting_staff + 24,
            self.plays_in.map_or(0, |offset| offset + 8),
            self.nation.map_or(0, |offset| offset + 8),
            self.director_of_football.map_or(0, |offset| offset + 8),
        ]
        .into_iter()
        .max()
        .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubInfoLayout {
    pub season_tickets: u64,
    pub founded: u64,
    pub social_media: u64,
    /// First of 6 supporter-mix percentages, in [`crate::SUPPORTER_MIX`] order.
    pub supporter_mix: u64,
    /// First of 6 supporter traits (1..20), in [`crate::SUPPORTER_TRAITS`] order.
    pub supporter_traits: u64,
    pub training: u64,
    pub youth_facilities: u64,
    pub youth_coaching: u64,
    pub youth_recruitment: u64,
    /// How the club is owned, a code of [`crate::OWNERSHIP`], 1 based; a layout that does not place it leaves it out.
    #[serde(default)]
    pub ownership: Option<u64>,
}

impl ClubInfoLayout {
    pub fn end(&self) -> u64 {
        [
            self.season_tickets + 4,
            self.founded + 2,
            self.social_media + 4,
            self.supporter_mix + 6,
            self.supporter_traits + 6,
            self.training + 1,
            self.youth_facilities + 1,
            self.youth_coaching + 1,
            self.youth_recruitment + 1,
            self.ownership.map_or(0, |offset| offset + 1),
        ]
        .into_iter()
        .max()
        .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClubFinanceLayout {
    pub balance: u64,
    pub transfer_budget: u64,
    pub total_wage_budget: u64,
    pub wage_budget: u64,
    pub ticket_price: u64,
    pub corporate: u64,
    /// The club's benefactor, a code of [`crate::BENEFACTORS`] in a byte; a layout that does not place it leaves it
    /// out.
    #[serde(default)]
    pub benefactor: Option<u64>,
    /// Gate receipts of this season and of last season, i32 pounds; the other sources follow by the steps of
    /// [`crate::INCOME_SOURCES`]. A layout that does not place them leaves income out.
    #[serde(default)]
    pub income: Option<[u64; 2]>,
}

impl ClubFinanceLayout {
    pub fn end(&self) -> u64 {
        [
            self.balance + 4,
            self.transfer_budget + 4,
            self.total_wage_budget + 4,
            self.wage_budget + 4,
            self.ticket_price + 4,
            self.corporate + 1,
            self.benefactor.map_or(0, |offset| offset + 1),
            self.income.map_or(0, |[this, last]| this.max(last) + crate::clubs::INCOME_SPAN),
        ]
        .into_iter()
        .max()
        .unwrap_or(0)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationLayout {
    pub uid: u64,
    pub name: u64,
}

/// What the game's allocator does with the blocks it hands out.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeapLayout {
    /// Block sizes in bytes, ascending. A buffer of more than the first size and up to the last one sits in
    /// the smallest block at least as large as it; outside that span the block size is not known.
    pub block_sizes: Vec<u64>,
}

impl HeapLayout {
    /// The size of the block that holds a buffer of `bytes`, where that is known.
    pub fn block_size(&self, bytes: u64) -> Option<u64> {
        let (&smallest, sizes) = self.block_sizes.split_first()?;
        if bytes <= smallest {
            return None;
        }
        sizes.iter().copied().find(|&size| size >= bytes)
    }
}

/// Read only the loan terms verified for a particular build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoanAgreementLayout {
    MonthlyFees,
    Extended,
}

/// Addresses that change with every build of the game plugin.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildProfile {
    pub name: String,
    pub edition: u32,
    pub storefront: Storefront,
    /// Additional read-only loan terms.
    #[serde(default)]
    pub loan_agreement: Option<LoanAgreementLayout>,
    /// Individual staff knowledge levels verified on this build.
    #[serde(default)]
    pub staff_knowledge_levels: bool,
    /// Human manager board record and its first additional coaching slot.
    #[serde(default)]
    pub staff_places: Option<[u64; 2]>,
    /// Competition bonus terms checked against the contract screen.
    #[serde(default)]
    pub bonus_conditions: bool,
    /// Both ends of a club affiliation, its annual fee and start date.
    #[serde(default)]
    pub affiliation_terms: bool,
    /// RVA of the database object the game's club link routines take.
    #[serde(default)]
    pub club_link_table: Option<u64>,
    /// Club-relative pointer to the sponsorship list header.
    #[serde(default)]
    pub sponsorships: Option<u64>,
    /// Offset of the loan pointer list inside club info.
    #[serde(default)]
    pub club_loans: Option<u64>,
    /// Senior team to management, manager details and club vision.
    #[serde(default)]
    pub club_vision: Option<[u64; 3]>,
    /// Only objective kinds independently verified through board review and reload.
    #[serde(default)]
    pub editable_vision: Vec<u8>,
    #[serde(default)]
    pub board_priorities: bool,
    #[serde(default)]
    pub board_goals: bool,
    #[serde(default)]
    pub board_competition_targets: bool,
    /// Team competition and its management record fallback used in cup assessments.
    #[serde(default)]
    pub board_stage_competition: Option<[u64; 2]>,
    /// Read-only diagnostics: removal dispatcher flag RVA, confidence report and list offsets, game mode RVA.
    #[serde(default)]
    pub board_diagnostics: Option<[u64; 4]>,
    /// The static pointer to the service the game's review sets an objective's status through.
    #[serde(default)]
    pub objective_service: Option<u64>,
    pub package_version: Option<String>,
    pub plugin: PluginFingerprint,
    pub arrays: ArrayRvas,
    /// RVA in the game plugin of the in-game date, where it is not next to the arrays at
    /// [`ClusterLayout::current_date`]: on macOS, and on Windows since the November 2026 update (Game Pass
    /// 0.9.2409.0, Steam build 26340721), it is a variable of its own.
    pub current_date: Option<u64>,
    /// Where this build keeps a club's corporate facilities in its finance record, where that is not at
    /// [`ClubFinanceLayout::corporate`]: Steam build 26620374 (27.1.0) moved it one byte on.
    pub club_finance_corporate: Option<u64>,
    /// RVA in the game plugin of the static pointer to the retirement manager ([`RetirementLayout`]). It is not at
    /// the same distance from the arrays in every build: 0xED60 before the players pair on Game Pass, 0xDAC0 on
    /// Steam.
    pub retirement_manager: Option<u64>,
    /// Where the human manager's own flags sit, on the one build where that has been traced. Absent elsewhere,
    /// which leaves the manager-only fields unavailable.
    #[serde(default)]
    pub human_manager: Option<HumanManagerLayout>,
    /// RVA in the game plugin of the `(begin, end)` pair of the match officials' array ([`OfficialLayout`]), on the
    /// one build where it has been read.
    #[serde(default)]
    pub officials: Option<u64>,
    /// RVA in the game plugin of the static pointer to the transfer manager, which keeps the work permits
    /// ([`WorkPermitLayout`]), on the builds where it has been found.
    #[serde(default)]
    pub transfer_manager: Option<u64>,
    /// RVA in the game plugin of the static pointer to the game's record of the loaded save ([`SaveSystemLayout`]),
    /// on the builds where it has been found.
    #[serde(default)]
    pub save_system: Option<u64>,
    /// RVAs in the game plugin of the static pointers to the database tables of competitions ([`CompetitionLayout`])
    /// and awards ([`AwardLayout`]), on the one build where they have been read.
    #[serde(default)]
    pub competitions: Option<u64>,
    #[serde(default)]
    pub awards: Option<u64>,
    /// RVAs in the game plugin of the static pointers to the database tables of every nation and every stadium
    /// ([`TableLayout`]), in the same block as the competitions'.
    #[serde(default)]
    pub nations: Option<u64>,
    #[serde(default)]
    pub stadiums: Option<u64>,
    /// RVA in the game plugin of the static pointer to the database table of the kinds of injury
    /// ([`InjuryKindLayout`]), on the one build where it has been read.
    #[serde(default)]
    pub injury_kinds: Option<u64>,
    /// RVA in the game plugin of the static pointer to the injury manager (`INJURY_MANAGER`), which gives players
    /// their injuries, on the one build where it has been read.
    #[serde(default)]
    pub injury_manager: Option<u64>,
    /// The game's own functions FM Lens has the game run, through the bridge on macOS, on the builds where their
    /// shapes have been traced.
    #[serde(default)]
    pub calls: Option<CallRvas>,
    /// What a `STARTING_LOAN` for [`CallRvas::start_loan`] starts from, on the one build where it has been traced.
    #[serde(default)]
    pub starting_loan: Option<StartingLoanRvas>,
    /// What the game's own editor actions start from, on the one build where it has been traced.
    #[serde(default)]
    pub editor: Option<EditorRvas>,
    /// The GAME_UI singleton, only where its entity-notification call is traced.
    #[serde(default)]
    pub game_ui: Option<u64>,
    /// What asking whether a player needs a work permit takes, on the builds where it has been traced.
    #[serde(default)]
    pub work_permit_check: Option<WorkPermitCheckRvas>,
    /// What stands in for the game's editor object in [`CallRvas::appoint_staff`], on the builds where it has been
    /// traced.
    #[serde(default)]
    pub editor_stand_in: Option<EditorStandIn>,
}

/// RVAs in the game plugin of what [`CallRvas::needs_work_permit`] takes: the byte that is 1 while work permits are
/// in force (otherwise the game gives none), the static pointer [`CallRvas::work_permit_rules`] takes first, and the
/// date the game passes for none (1 January 1900).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkPermitCheckRvas {
    pub enabled: u64,
    pub rules: u64,
    pub no_date: u64,
}

/// RVAs in the game plugin of the static pointers to the registry of the game's Value types (an integer Value is the
/// registry's entry at `integer_type` and the number) and to the database table of teams ([`TacticsLayout`]), and of
/// the byte the game's editor actions check is 1 before they do anything.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorRvas {
    pub value_types: u64,
    pub integer_type: u64,
    pub teams: u64,
    pub enabled: u64,
}

/// What [`CallRvas::appoint_staff`] reads of the game's editor object, which FM Lens has none of: a pointer at
/// `tracker`, which may be null, and at `interface` an object whose virtual method at `method` it calls and whose
/// answer may be null. `returns_null` is the RVA in the game plugin of a vtable slot whose function only returns
/// zero: the stand-in's vtable is placed so that `method` lands on it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorStandIn {
    pub tracker: u64,
    pub interface: u64,
    pub method: u64,
    pub returns_null: u64,
}

/// RVAs in the game plugin of what the game's editor builds a `STARTING_LOAN` from ([`StartingLoanLayout`]): its
/// vtable, and the 16 bytes it copies to [`StartingLoanLayout::defaults`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartingLoanRvas {
    pub vtable: u64,
    pub defaults: u64,
}

/// RVAs in the game plugin of the functions FM Lens has the game run ([`fmlens_mem::call`]). The bridge runs these
/// and no others for the build: fmlens-bridge/build.rs reads them from the same table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallRvas {
    /// GAME_UI::entity_changed(ui, identity): invalidates views of this entity.
    pub entity_changed: Option<u64>,
    /// Broadcast rfui to active views, with an entity-reference vector and optional panel IDs.
    pub refresh_views: Option<u64>,
    /// `INJURY_MANAGER::add_injury(manager, player, kind index, cause, 0, 0, 0, 0, [news byte, 0, 0])`: gives the
    /// player an injury of the kind and returns it, or null when it does not.
    pub add_injury: Option<u64>,
    /// `TRANSFER_MANAGER::set_work_permit(manager, identity block, club team, force, esc)`: makes the player a work
    /// permit record for the club's country, an ESC slot or not, or takes the slot away. Unforced, it does so only
    /// where the game's rules say he needs a permit. Returns nothing.
    pub set_work_permit: Option<u64>,
    /// `TRANSFER_MANAGER::find_work_permit(manager, identity block, club team)`: the place in the manager's list of the
    /// player's record for the club's country, as an int, or -1. Only reads.
    pub find_work_permit: Option<u64>,
    /// `TRANSFER_MANAGER::remove_work_permit(manager, identity block, record)`: takes the record out of the manager's
    /// lists and frees it. Returns nothing.
    pub remove_work_permit: Option<u64>,
    /// `TRANSFER_MANAGER::start_loan(manager, STARTING_LOAN*, 1)`: loans the player to the club team the object names,
    /// between its dates. Returns nothing.
    pub start_loan: Option<u64>,
    /// `TRANSFER_MANAGER::sign_free_agent(manager, person block, club team, terms map*, references*, 0)`: signs a
    /// free agent for the club team on the terms in the map, the game's own where it has none. Returns a bool.
    pub sign_free_agent: Option<u64>,
    /// Builds an empty terms map in three qwords; returns it.
    pub map_new: Option<u64>,
    /// Destroys a terms map [`CallRvas::map_new`] built.
    pub map_drop: Option<u64>,
    /// Destroys the list of entity references [`CallRvas::sign_free_agent`] fills, three qwords from zero.
    pub refs_drop: Option<u64>,
    /// `TRANSFER_MANAGER::end_contract(manager, player object, contract, kind, team or 0, 1, 0, 0, [0, 0])`: ends the
    /// contract, as the game's daily check does once a loan runs out (the player goes back to his club) and its editor
    /// calls on a player's own contract, which leaves him at his club with none. The kind only picks the news.
    /// Returns nothing.
    pub end_contract: Option<u64>,
    /// `TRANSFER_MANAGER::withdraw_offers(manager, identity block, 1, 0, 0, 0, 0)`: withdraws the offers clubs have made
    /// for the person, as the game's editor does before it releases a player. Returns nothing.
    pub withdraw_offers: Option<u64>,
    /// `(person block, club)`: lists the club among the clubs interested in the person, in the list's order, unless
    /// it is his own club or is listed already.
    pub add_interest: Option<u64>,
    /// `(person block, club)`: takes the club out of the clubs interested in the person.
    pub remove_interest: Option<u64>,
    /// `(manager, &offer slot, 0, 1, 0, 1, 0)`: the bidding club withdraws the one offer, as FM's own Withdraw does.
    /// The slot holds a counted reference to the offer.
    pub withdraw_offer: Option<u64>,
    /// `(manager, &offer slot, 0, 0, 0, 0)`: the offer is rejected, as the game does for the club it was made to.
    pub reject_offer: Option<u64>,
    /// `TRANSFER_MANAGER::leave_team(manager, identity block, team, reason, 0, 0, 0, 1, [1, 0])`: has the person leave
    /// the team that employs him. Reason 9 is a release, as the game's editor does it: he becomes a free agent.
    /// Returns nothing.
    pub leave_team: Option<u64>,
    /// The type of a date Value; takes nothing.
    pub date_type: Option<u64>,
    /// `(type, Value*, raw date*)`: makes the Value of the date, 16 bytes.
    pub date_value: Option<u64>,
    /// `(map*, key, Value*)`: puts a copy of the Value in a terms map under the four-letter key.
    pub map_insert: Option<u64>,
    /// Destroys a Value.
    pub value_drop: Option<u64>,
    /// `TRANSFER_MANAGER::cancel_offer(manager, slot*, team, 2 or 0, 0, 0, 0, 1, [0, 0])`: cancels the offer the
    /// slot holds a reference to, for the team the player joins (2) or the one he leaves (0). Returns nothing.
    pub cancel_offer: Option<u64>,
    /// `(manager + dated_owner, offer, identity block)`: drops the manager's record of a transfer agreed for a later
    /// day, as the game's editor does once it has cancelled the offer.
    pub drop_dated_transfer: Option<u64>,
    /// `(slot*, slot*)`: copies a {pointer, u32} slot, taking a reference to the object (count at +0x08).
    pub ref_copy: Option<u64>,
    /// `(object)`: gives back a reference to the object, destroying it with the last.
    pub ref_drop: Option<u64>,
    /// `(slot*, slot*)`: makes the first {pointer, u32} slot hold what the second does, giving back its reference to
    /// the object it held. An empty second slot gives the reference back, and does nothing if the first is empty.
    pub ref_assign: Option<u64>,
    /// `(Value*, map*)`: makes the Value of a struct, moving the map's entries into it.
    pub struct_value: Option<u64>,
    /// The game's editor action that makes every player of a team fully familiar with its tactic: `(map*)`, the map
    /// holding under 'dref' a struct whose own map holds the team's reference under 'dref'. Returns nothing.
    pub maximise_tactics: Option<u64>,
    /// `(rules root, nation, women's)`: the work permit rules of the nation, for its men's or women's football, or
    /// the game's default ones. Only reads.
    pub work_permit_rules: Option<u64>,
    /// `(rules, identity block, club team, 1, 0, 6, 0, no date*, no date*, null)`: whether the rules say the player
    /// needs a work permit to play for the team, as a bool. The game asks it before it gives a permit, and its screens
    /// ask it too. Only reads.
    pub needs_work_permit: Option<u64>,
    /// `ACTUAL_PERSON::add_relation(person, entry*, allow a null target)`: copies the 16-byte entry onto the end of
    /// the person's list of relations, making him a record of them if he has none, and returns the copy, or null when
    /// it adds nothing. Before it adds, it drops his weakest favoured and disliked people once the list has reached
    /// the game's limit.
    pub add_relation: Option<u64>,
    /// `ACTUAL_PERSON::add_language(person, language, level*)`: gives the person a new link to the language at the
    /// level, 10 at the most, on the end of his list of languages, and returns the link. For a language in the list
    /// already it raises that one's level instead; it returns null for his own language and for a list of 30. It
    /// raises the level it is given to 2 for the second language of his nation.
    pub add_language: Option<u64>,
    /// The game's editor's `(editor, person block, team, terms map*)`: appoints the person to the staff of a
    /// national team in the job the map holds under 'Pcjo', a manager's by dismissing the team's manager. It makes
    /// the contract itself, and does nothing for a human manager the game does not let manage the nation. Of the
    /// editor it reads only what [`EditorStandIn`] names. Returns nothing.
    pub appoint_staff: Option<u64>,
    /// The game's editor action that removes an objective from a club's vision: `(map*)`, the map holding under
    /// 'dref' a struct whose own map holds the senior team's reference under 'dref', under 'eoid' the objective's
    /// kind, under 'eost' whose it is (1 the board's, 2 the supporters') and, for an objective about something, under
    /// 'eolr' a struct whose map holds that reference under 'dref'. It takes the first objective of the plan that
    /// matches, records it as removed so the board does not bring it back, and destroys it. Returns nothing.
    pub remove_objective: Option<u64>,
    /// `(objective)`, the result through `x8`: makes a new plain objective holding what the given one does, and puts
    /// its pointer in the slot.
    pub clone_objective: Option<u64>,
    /// `(plan, slot*)`: gives the plan the objective the slot owns, as the game does when it builds a club's vision.
    /// The game refuses one that clashes with what the plan holds, and destroys it.
    pub add_objective: Option<u64>,
    /// `(service, plan, status, objective, 0)`: marks the objective achieved (1) or failed (2) as the game's review
    /// does, telling the board's confidence and stamping the day. It does nothing for 0, so it cannot reopen one.
    pub set_objective_status: Option<u64>,
    /// `(club, total, years, 0)`: makes a sponsorship agreement of kind 10 that starts today, worth the total over
    /// the years, and puts it in the club's list, making the list when the club has none. Returns nothing.
    pub add_sponsorship: Option<u64>,
    /// `(list, index)`: takes the agreement at the index out of a club's sponsorship list and frees its record, as
    /// the game does before it replaces an agreement.
    pub remove_sponsorship: Option<u64>,
    /// `(record)`: gives one sponsorship record back to the game's pool. For builds without `remove_sponsorship`,
    /// where the game takes an agreement out of the list in place wherever it removes one.
    pub free_sponsorship: Option<u64>,
    /// `(table, senior club UID, other club UID, kind, terms, &start, &end, word 0x14, then on the stack the word
    /// at 0x18 with the fee, and three small bytes)`: makes a link between two clubs and lists it with both, or
    /// changes the one they have; see docs/recon/fm27-club-links.md.
    pub add_club_link: Option<u64>,
    /// `(table, senior club, other club, 1)`: takes the first link from the one club to the other out of both
    /// clubs' lists and frees it.
    pub remove_club_link: Option<u64>,
    /// `(0, club, stadium)`: the yearly rent the club would pay to play at the stadium; 0 when a ground share
    /// links the club and the stadium's owner. See docs/recon/fm27-ground-moves.md.
    pub stadium_rent: Option<u64>,
    /// `(club, old stadium, new stadium, 0, rent, 0, news)`: moves the club's teams from the one stadium to the
    /// other as a tenant, writes the move into the club's history, and makes a news item when `news` is not 0.
    pub move_to_stadium: Option<u64>,
    /// `(0, loaded rule data, rule)`: gives every match the competition has yet to play the substitution rule, or
    /// its stage's own for -1, and drops the selections its two teams made.
    pub set_substitutions: Option<u64>,
}

impl CallRvas {
    /// Every function listed.
    pub fn all(&self) -> Vec<u64> {
        [
            self.entity_changed,
            self.refresh_views,
            self.add_injury,
            self.set_work_permit,
            self.find_work_permit,
            self.remove_work_permit,
            self.start_loan,
            self.sign_free_agent,
            self.map_new,
            self.map_drop,
            self.refs_drop,
            self.end_contract,
            self.withdraw_offers,
            self.leave_team,
            self.date_type,
            self.date_value,
            self.map_insert,
            self.value_drop,
            self.cancel_offer,
            self.drop_dated_transfer,
            self.ref_copy,
            self.ref_drop,
            self.ref_assign,
            self.struct_value,
            self.maximise_tactics,
            self.work_permit_rules,
            self.needs_work_permit,
            self.add_relation,
            self.add_language,
            self.appoint_staff,
            self.remove_objective,
            self.clone_objective,
            self.add_objective,
            self.set_objective_status,
            self.add_sponsorship,
            self.remove_sponsorship,
            self.free_sponsorship,
            self.add_club_link,
            self.remove_club_link,
            self.add_interest,
            self.remove_interest,
            self.withdraw_offer,
            self.reject_offer,
            self.stadium_rent,
            self.move_to_stadium,
            self.set_substitutions,
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// The human manager's flags word, traced statically on the arm64 half of Steam build 26340721: the
/// `become_unsackable` action toggles bit 1 of the u32 at `flags` from the start of a `db::HUMAN_NON_PLAYER`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HumanManagerLayout {
    /// Offset of the flags word from the start of the object, not shifted with the person block.
    pub flags: u64,
    /// The shift of the person block of a human manager on this build: the only one the flags were traced at.
    pub person_shift: u64,
    /// The mangled class name a human manager's vtable resolves to.
    pub class: String,
    /// Where in the object the vtable that names the class is: 0 on macOS, the person block on Windows.
    #[serde(default)]
    pub class_at: u64,
}

/// Identifies a build of the game plugin from its headers as mapped in memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum PluginFingerprint {
    /// `game_plugin.dll` on Windows: two values of its PE header.
    Pe { size_of_image: u32, link_timestamp: u32 },
    /// `game_plugin` on macOS: its `LC_UUID`. The arm64 and the Intel half of the universal
    /// binary have one each, so a build has a profile per architecture.
    MachO {
        #[serde(deserialize_with = "uuid_from_text")]
        uuid: [u8; 16],
    },
}

impl PluginFingerprint {
    /// Reads the fingerprint of the game plugin `plugin` from the headers mapped in `process`.
    #[cfg(windows)]
    pub fn read(process: &Process, plugin: &Module) -> fmlens_mem::Result<Self> {
        let image = fmlens_mem::PeImage::read(process, plugin.base)?;
        Ok(Self::Pe { size_of_image: image.size_of_image, link_timestamp: image.timestamp })
    }

    /// Reads the fingerprint of the game plugin `plugin` from the headers mapped in `process`.
    #[cfg(target_os = "macos")]
    pub fn read(process: &Process, plugin: &Module) -> fmlens_mem::Result<Self> {
        let image = fmlens_mem::MachImage::read(process, plugin.base)?;
        let uuid = image.uuid.ok_or(fmlens_mem::Error::InvalidMachO { base: plugin.base, reason: "no LC_UUID" })?;
        Ok(Self::MachO { uuid })
    }
}

impl PluginFingerprint {
    /// The fingerprint as one short word for the usage counts: `179ad000-6af5c8c6` (size of image, link timestamp)
    /// or the UUID in hex. It tells whether two stores ship the same plugin.
    pub fn id(&self) -> String {
        match self {
            PluginFingerprint::Pe { size_of_image, link_timestamp } => {
                format!("{size_of_image:08x}-{link_timestamp:08x}")
            }
            PluginFingerprint::MachO { uuid } => uuid.iter().map(|b| format!("{b:02x}")).collect(),
        }
    }
}

impl fmt::Display for PluginFingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PluginFingerprint::Pe { size_of_image, link_timestamp } => {
                write!(f, "size of image {size_of_image:#x}, link timestamp {link_timestamp:#010x}")
            }
            PluginFingerprint::MachO { uuid } => {
                let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02X}")).collect::<String>();
                let (a, b, c, d, e) = (&uuid[..4], &uuid[4..6], &uuid[6..8], &uuid[8..10], &uuid[10..]);
                write!(f, "UUID {}-{}-{}-{}-{}", hex(a), hex(b), hex(c), hex(d), hex(e))
            }
        }
    }
}

/// A UUID as macOS writes it, e.g. "9E8E47DE-F704-314C-917D-C32D12637678".
fn uuid_from_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[u8; 16], D::Error> {
    let text = String::deserialize(deserializer)?;
    let hex: String = text.chars().filter(|&c| c != '-').collect();
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| hex.get(i..i + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()))
        .collect();
    bytes.and_then(|bytes| bytes.try_into().ok()).ok_or_else(|| serde::de::Error::custom(format!("not a UUID: {text}")))
}

/// RVAs in the game plugin of the `(begin, end)` pairs of the entity arrays.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArrayRvas {
    pub players: u64,
    pub staff: u64,
    pub clubs: u64,
}

#[cfg(windows)]
const LAYOUTS: &[&str] = &[include_str!("../../../profiles/fm27/layout.toml")];

/// On macOS the game is built with clang, which lays some of its classes out otherwise.
#[cfg(target_os = "macos")]
const LAYOUTS: &[&str] = &[include_str!("../../../profiles/fm27/layout-macos.toml")];

const BUILDS: &[&str] = &[
    include_str!("../../../profiles/fm27/gamepass-0.9.2355.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2409.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2435.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2524.0.toml"),
    include_str!("../../../profiles/fm27/epic-27.1.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2562.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2667.0.toml"),
    include_str!("../../../profiles/fm27/gamepass-0.9.2701.0.toml"),
    include_str!("../../../profiles/fm27/steam-26227640.toml"),
    include_str!("../../../profiles/fm27/steam-26340721.toml"),
    include_str!("../../../profiles/fm27/steam-26385295.toml"),
    include_str!("../../../profiles/fm27/steam-26577676.toml"),
    include_str!("../../../profiles/fm27/steam-26620374.toml"),
    include_str!("../../../profiles/fm27/steam-26797085.toml"),
    include_str!("../../../profiles/fm27/steam-27154886.toml"),
    include_str!("../../../profiles/fm27/steam-27314995.toml"),
    include_str!("../../../profiles/fm27/steam-26227640-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26227640-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-26340721-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26340721-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-26385295-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26385295-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-26577676-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26577676-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-26620374-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26620374-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-26797085-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-26797085-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-27154886-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-27154886-macos-arm64.toml"),
    include_str!("../../../profiles/fm27/steam-27314995-macos-x86_64.toml"),
    include_str!("../../../profiles/fm27/steam-27314995-macos-arm64.toml"),
];

/// The built-in object layout for `edition`, if there is one.
pub fn layout_for(edition: u32) -> Option<Layout> {
    LAYOUTS.iter().map(|text| parse::<Layout>(text)).find(|layout| layout.edition == edition)
}

/// The built-in build profile matching `fingerprint`, if there is one.
pub fn profile_for(fingerprint: PluginFingerprint) -> Option<BuildProfile> {
    BUILDS.iter().map(|text| parse::<BuildProfile>(text)).find(|profile| profile.plugin == fingerprint)
}

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> T {
    toml::from_str(text).expect("built-in profiles are checked by the unit tests")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS: &str = include_str!("../../../profiles/fm27/layout.toml");
    const MACOS: &str = include_str!("../../../profiles/fm27/layout-macos.toml");

    /// The same code reads a competition's match technology on every platform.
    #[test]
    fn both_layouts_place_a_competitions_match_technology() {
        for text in [WINDOWS, MACOS] {
            let layout = parse::<Layout>(text);
            let c = layout.competition.as_ref().expect("competitions");
            let t = c.technology.as_ref().expect("match technology");
            assert_eq!((t.var, t.goal_line, t.size), (0xD0, 0xD8, 0x18));
            assert_eq!((t.starts, t.kind, t.televised, t.by_record), (0x10, 0x14, 0x15, 0x16));
            assert!(t.goal_line + 8 <= c.size);
        }
    }

    /// A like or dislike keeps a person as his identity block and reads its UID where a club's record keeps one, so
    /// pointing one at a player or member of staff needs both layouts to agree.
    #[test]
    fn a_persons_identity_block_holds_the_uid_where_a_club_does() {
        for text in [WINDOWS, MACOS] {
            let layout = parse::<Layout>(text);
            assert_eq!(layout.player.uid - layout.player.identity(), layout.club.uid);
            assert_eq!(layout.staff.uid - layout.staff.identity(), layout.club.uid);
        }
    }

    #[test]
    fn attribute_groups_cover_the_layout() {
        for text in [WINDOWS, MACOS] {
            let layout: Layout = parse(text);
            let mut grouped: Vec<&str> =
                crate::ATTRIBUTE_GROUPS.iter().flat_map(|(_, keys)| keys.iter().copied()).collect();
            grouped.sort_unstable();
            let mut mapped: Vec<&str> = layout.player.attributes.keys().map(String::as_str).collect();
            mapped.sort_unstable();
            assert_eq!(grouped, mapped);
        }
    }

    #[test]
    fn the_mac_layout_follows_the_windows_one() {
        let (windows, mac): (Layout, Layout) = (parse(WINDOWS), parse(MACOS));
        assert_eq!(windows.player.identity(), windows.player.person_block);
        assert_eq!(windows.staff.identity(), windows.staff.person_block);
        // MSVC puts the signing's ACTUAL_PERSON after the person block's PERSON; on macOS they start together.
        assert_eq!(windows.player.actual_person(), windows.player.person_block + 0x28);
        assert_eq!(windows.staff.actual_person(), windows.staff.person_block + 0x28);
        assert_eq!(
            (mac.player.actual_person(), mac.staff.actual_person()),
            (mac.player.person_block, mac.staff.person_block)
        );

        // The player's own fields sit 8 bytes earlier, the person's 0x40, the identity block 0x100 later.
        for (key, &offset) in &windows.player.attributes {
            assert_eq!(mac.player.attributes[key], offset - 8, "{key}");
        }
        assert_eq!(
            (mac.player.positions, mac.player.morale, mac.player.jadedness),
            (windows.player.positions - 8, windows.player.morale - 8, windows.player.jadedness - 8)
        );
        assert_eq!(mac.player.position_records, windows.player.position_records.map(|offset| offset - 8));
        assert_eq!(mac.player.date_of_birth, windows.player.date_of_birth - 0x40);
        assert_eq!(mac.player.traits, windows.player.traits - 0x40);
        assert_eq!(mac.player.relations, windows.player.relations - 0x40);
        assert_eq!(mac.player.international_caps, windows.player.international_caps - 0x40);
        assert_eq!(mac.player.identity(), windows.player.identity() + 0x100);
        assert_eq!(mac.player.uid - mac.player.identity(), windows.player.uid - windows.player.identity());
        // Paul Ifill, a player-coach: his UID at 0x48C.
        assert_eq!(mac.player.at(mac.player.uid, 0xF8), 0x48C);
        assert_eq!(mac.player.at(mac.player.team, 0xF8), mac.player.team);

        // Staff keep their own fields where they are; their identity block also ends the person.
        assert_eq!(mac.staff.attributes, windows.staff.attributes);
        assert_eq!(mac.staff.current_ability, windows.staff.current_ability);
        assert_eq!(mac.staff.uid - mac.staff.identity(), windows.staff.uid - windows.staff.identity());
        assert_eq!(mac.player.identity() - mac.player.person_block, mac.staff.identity() - mac.staff.person_block);

        // The records the people point at are laid out alike.
        assert_eq!(mac.contract.end(), windows.contract.end());
        assert_eq!(mac.team.end(), windows.team.end());
        assert_eq!(mac.club_finance.end(), windows.club_finance.end());
        assert_eq!(
            (mac.ban.list, mac.ban.started, mac.ban.marker, mac.ban.matches),
            (windows.ban.list, windows.ban.started, windows.ban.marker, windows.ban.matches)
        );
        let relation = |l: &Layout| {
            let r = &l.relation;
            (r.target, r.target_kind, r.relation, r.value, r.size)
        };
        assert_eq!(relation(&mac), relation(&windows));
        let stadium = |l: &Layout| {
            let s = l.stadium.as_ref().expect("stadiums");
            (s.team_pointer, s.name, s.capacity, s.seating, s.used, s.expansion, s.owner)
        };
        assert_eq!(stadium(&mac), stadium(&windows));
        // The retirement manager's lists and entries too; a player keeps the game's id 8 bytes into his identity
        // block. The static pointer to the manager is placed by the build profiles.
        let retirement = |l: &Layout| {
            let r = l.retirement.as_ref().expect("planned retirements");
            (r.planned, r.by_person, r.person, r.date, r.player_person - l.player.identity())
        };
        assert_eq!(retirement(&mac), retirement(&windows));
        // The game's own allocator, with the same size classes on both systems.
        assert_eq!(mac.heap.block_sizes, windows.heap.block_sizes);
    }

    #[test]
    fn fingerprints_parse() {
        let pe: PluginFingerprint = toml::from_str("size_of_image = 0x10\nlink_timestamp = 0x20").expect("PE");
        assert_eq!(pe, PluginFingerprint::Pe { size_of_image: 0x10, link_timestamp: 0x20 });
        assert_eq!(pe.id(), "00000010-00000020");
        let mach_o: PluginFingerprint =
            toml::from_str(r#"uuid = "9E8E47DE-F704-314C-917D-C32D12637678""#).expect("Mach-O");
        assert_eq!(mach_o.to_string(), "UUID 9E8E47DE-F704-314C-917D-C32D12637678");
        assert!(toml::from_str::<PluginFingerprint>(r#"uuid = "9E8E47DE-F704""#).is_err());
        assert!(toml::from_str::<PluginFingerprint>("size_of_image = 1\nlink_timestamp = 2\nuuid = 3").is_err());
    }

    #[test]
    fn every_build_places_the_nation_and_stadium_tables_in_the_awards_block() {
        // The block of table pointers keeps one order: competitions 0x18, nations 0x28, kinds of injury 0x40 and
        // stadiums 0x80 after the awards (docs/recon/fm27-competitions-awards-2.md).
        let mut placed = 0;
        for profile in BUILDS.iter().map(|text| parse::<BuildProfile>(text)) {
            let Some(awards) = profile.awards else {
                assert_eq!((profile.nations, profile.stadiums), (None, None), "{}", profile.name);
                continue;
            };
            assert_eq!(profile.competitions, Some(awards + 0x18), "{}", profile.name);
            assert_eq!(profile.nations, Some(awards + 0x28), "{}", profile.name);
            assert_eq!(profile.injury_kinds, Some(awards + 0x40), "{}", profile.name);
            assert_eq!(profile.stadiums, Some(awards + 0x80), "{}", profile.name);
            placed += 1;
        }
        assert_eq!(placed, 21);
        for (layout, items, nation, stadium) in [
            (parse::<Layout>(WINDOWS), 0x80, ".?AVNATION@db@@", ".?AVSTADIUM@db@@"),
            (parse::<Layout>(MACOS), 0x88, "N2db6NATIONE", "N2db7STADIUME"),
        ] {
            let (n, s) = (layout.nation_table.expect("nation table"), layout.stadium_table.expect("stadium table"));
            assert_eq!((n.class.as_str(), s.class.as_str()), (nation, stadium));
            // The tables are the competitions' kind of table.
            let c = layout.competition.as_ref().expect("competitions");
            assert_eq!((n.table_items, s.table_items, c.table_items), (items, items, items));
            assert_eq!((n.index, s.index), (c.index, c.index));
            // A row holds every field the lists read.
            assert!(n.size >= layout.nation.uid + 4 && n.size >= layout.nation.name + 8);
            assert!(s.size >= layout.stadium.as_ref().expect("stadium").end());
        }
    }

    #[test]
    fn only_the_builds_with_the_objective_routines_can_edit_board_targets() {
        let builds: Vec<BuildProfile> = BUILDS.iter().map(|text| parse(text)).collect();
        // 27.2.0 and 27.2.1 each place the board's targets in all three of their profiles.
        assert_eq!(builds.iter().filter(|p| p.club_vision.is_some()).count(), 6);
        let enabled: Vec<_> = builds.iter().filter(|p| !p.editable_vision.is_empty()).collect();
        let mut names: Vec<_> = enabled.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names.len(), 6);
        for (name, build) in names.iter().zip([
            "27154886 (27.2.0)",
            "27154886 (27.2.0, macOS, Apple silicon)",
            "27154886",
            "27314995 (27.2.1)",
            "27314995 (27.2.1, macOS, Apple silicon)",
            "27314995",
        ]) {
            assert!(name.contains(build), "{name}");
        }
        for profile in &enabled {
            assert_eq!(profile.club_vision, Some([0xa0, 0xc8, 0x78]));
            assert_eq!(profile.editable_vision, [0x69, 0x68, 0x51, 0x52, 0x54]);
        }
        for profile in &builds {
            assert_eq!(profile.board_priorities, profile.club_vision.is_some());
            assert_eq!(profile.board_goals, profile.club_vision.is_some());
            assert_eq!(profile.board_competition_targets, profile.club_vision.is_some());
            // Each profile keeps the removal dispatcher's flag and the game mode in its own statics.
            let diagnostics = if profile.name.contains("Apple silicon") {
                [0x5810ca4, 0x2e0, 0x78, 0x5810c40]
            } else if profile.name.ends_with("(27.2.0)") {
                [0x58d5fe4, 0x2e0, 0x78, 0x58d5f80]
            } else if profile.name.ends_with("(27.2.1)") {
                [0x58d6fe4, 0x2e0, 0x78, 0x58d6f80]
            } else {
                [0x5dbf094, 0x2e0, 0x78, 0x5dbf030]
            };
            assert_eq!(profile.board_diagnostics, profile.club_vision.map(|_| diagnostics));
            assert_eq!(profile.board_stage_competition, profile.club_vision.map(|_| [0x98, 0xe0]));
        }
    }

    #[test]
    fn built_in_profiles_parse() {
        assert!(layout_for(27).is_some());
        let layout: Layout = parse(WINDOWS);
        assert_eq!(layout.player.uid, 0x294);
        assert_eq!(layout.player.at(layout.player.uid, 0xF8), 0x38C);
        assert_eq!(layout.player.at(layout.player.team, 0xF8), 0x130);

        // Lists measured on the test save: 19 pointers in 160 bytes, 29 in 256, 33 to 36 in 288, 41 in 384.
        assert_eq!(layout.heap.block_size(19 * 8), Some(160));
        assert_eq!(layout.heap.block_size(29 * 8), Some(256));
        assert_eq!(layout.heap.block_size(33 * 8), Some(288));
        assert_eq!(layout.heap.block_size(36 * 8), Some(288));
        assert_eq!(layout.heap.block_size(41 * 8), Some(384));
        assert_eq!(layout.heap.block_size(18 * 8), None);
        assert_eq!(layout.heap.block_size(65 * 8), None);

        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1943_6000, link_timestamp: 0x6ADF_B161 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2355.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.arrays.players, 0x568_1DC0);
        assert_eq!(profile.edition, layout.edition);
        // The static pointer to the retirement manager, 0xED60 before the players pair on this build.
        assert_eq!(profile.retirement_manager, Some(0x567_3060));

        // The Game Pass update of November 2026: everything 0x2000 further, and the in-game date apart from the arrays.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x175D_A000, link_timestamp: 0x6AE5_63A1 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2409.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2409.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x568_3DC0, 0x568_3E08, 0x568_3F78)
        );
        assert_eq!(profile.current_date, Some(0x562_57C8));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xED60));

        // The full release on Game Pass (0.9.2435.0): the statics about 0x2CC000 back, the manager's 0xED70 before
        // the players pair, and no function traced.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1796_9000, link_timestamp: 0x6AE8_CF77 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2435.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2435.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x53B_7DE0, 0x53B_7E28, 0x53B_7F98)
        );
        assert_eq!(profile.current_date, Some(0x535_97C8));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xED70));
        assert!(profile.calls.is_none());

        // The update of 17 November on Game Pass (0.9.2524.0): the statics moved again, the manager's 0xD2E8 before
        // the players pair, the corporate facilities further on in the finance record, and no function traced.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x179A_D000, link_timestamp: 0x6AF5_C8C6 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2524.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2524.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x53F_AE88, 0x53F_AED0, 0x53F_B040)
        );
        assert_eq!(profile.current_date, Some(0x539_DD10));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xD2E8));
        assert_eq!(profile.club_finance_corporate, Some(0x8AD));
        assert!(profile.calls.is_none());

        // The update of 24 November on Game Pass (0.9.2562.0): every static 0x1FE0 back, the layout as before, and
        // no function traced.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1762_4000, link_timestamp: 0x6AFF_583B };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2562.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2562.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x53F_AE88 - 0x1FE0, 0x53F_AED0 - 0x1FE0, 0x53F_B040 - 0x1FE0)
        );
        assert_eq!(profile.current_date, Some(0x539_DD10 - 0x2000));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xD2E8));
        assert_eq!(profile.club_finance_corporate, Some(0x8AD));
        assert!(profile.calls.is_none());

        // The update of 9 December on Game Pass (0.9.2667.0, FM 27.2.0): no static kept its distance from the
        // players pair, the layout as before, and no function traced.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1758_7000, link_timestamp: 0x6B13_23E5 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2667.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2667.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x545_ECF8, 0x545_ED40, 0x545_EEB0)
        );
        assert_eq!(profile.current_date, Some(0x540_19E0));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xD148));
        assert_eq!(profile.club_finance_corporate, Some(0x8AD));
        assert!(profile.calls.is_none());

        // The update of 15 December on Game Pass (0.9.2701.0, FM 27.2.1): only the plugin's headers changed, so
        // every place is where 0.9.2667.0 keeps it.
        let before = profile;
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x178F_4000, link_timestamp: 0x6B1B_D113 };
        let profile = profile_for(fingerprint).expect("Game Pass 0.9.2701.0 profile");
        assert_eq!(profile.storefront, Storefront::GamePass);
        assert_eq!(profile.package_version.as_deref(), Some("0.9.2701.0"));
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (before.arrays.players, before.arrays.staff, before.arrays.clubs)
        );
        assert_eq!(profile.current_date, before.current_date);
        assert_eq!(profile.retirement_manager, before.retirement_manager);
        assert_eq!(profile.club_finance_corporate, Some(0x8AD));
        assert!(profile.calls.is_none());

        // Epic's 27.1.0 is the code of Steam build 26620374 under another fingerprint: the places read on Epic are
        // that build's, and no function is traced.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1809_5000, link_timestamp: 0x6AF5_C793 };
        let epic = profile_for(fingerprint).expect("Epic 27.1.0 profile");
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1887_8000, link_timestamp: 0x6AF5_C68F };
        let steam = profile_for(fingerprint).expect("Steam build 26620374 profile");
        assert_eq!(epic.storefront, Storefront::Epic);
        assert_eq!(
            (epic.arrays.players, epic.arrays.staff, epic.arrays.clubs),
            (steam.arrays.players, steam.arrays.staff, steam.arrays.clubs)
        );
        assert_eq!(epic.current_date, steam.current_date);
        assert_eq!(epic.retirement_manager, steam.retirement_manager);
        assert_eq!(epic.club_finance_corporate, steam.club_finance_corporate);
        assert!(epic.calls.is_none());

        // The same version on Steam, packaged differently: another fingerprint and other RVAs, the manager's static
        // 0xDAC0 before the players pair.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x19E6_9000, link_timestamp: 0x6ADF_B11C };
        let profile = profile_for(fingerprint).expect("Steam build 26227640 profile");
        assert_eq!(profile.storefront, Storefront::Steam);
        assert_eq!(profile.arrays.players, 0x570_37D0);
        assert_eq!(profile.edition, layout.edition);
        assert_eq!(profile.retirement_manager, Some(0x56F_5D10));

        // 27.0.0 on Steam (build 26340721): moved as Game Pass 0.9.2409.0 did, the date apart from the arrays.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x1821_C000, link_timestamp: 0x6AE5_65AF };
        let profile = profile_for(fingerprint).expect("Steam build 26340721 profile");
        assert_eq!(profile.storefront, Storefront::Steam);
        assert_eq!(
            (profile.arrays.players, profile.arrays.staff, profile.arrays.clubs),
            (0x570_57D0, 0x570_5818, 0x570_5988)
        );
        assert_eq!(profile.current_date, Some(0x56A_F378));
        assert_eq!(profile.retirement_manager, Some(profile.arrays.players - 0xDAC0));

        // On macOS, the Intel half of the same build: told apart by its LC_UUID.
        let uuid = [0x22, 0xCF, 0xE5, 0xC3, 0xB5, 0xCF, 0x3C, 0x00, 0x80, 0x43, 0x1E, 0xA1, 0x90, 0xA6, 0x9B, 0x89];
        let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("Steam build 26227640 on macOS profile");
        assert_eq!(profile.storefront, Storefront::Steam);
        assert_eq!(profile.arrays.players, 0x5C8_91C8);
        assert_eq!((profile.arrays.staff, profile.arrays.clubs), (0x5C8_9210, 0x5C8_9380));
        assert_eq!(profile.retirement_manager, Some(0x5C5_FEF0));

        // Its arm64 half, which Apple silicon runs natively: other RVAs, and the date apart.
        let uuid = [0x9E, 0x8E, 0x47, 0xDE, 0xF7, 0x04, 0x31, 0x4C, 0x91, 0x7D, 0xC3, 0x2D, 0x12, 0x63, 0x76, 0x78];
        let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("the arm64 half's profile");
        assert_eq!(profile.arrays.players, 0x56D_2E18);
        assert_eq!(profile.current_date, Some(0x56B_1DB8));
        assert_eq!(profile.retirement_manager, Some(0x56A_82A8));

        // 27.0.0 (Steam build 26340721): new UUIDs for both halves, the Launch Preview's RVAs.
        let uuid = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0's arm64 half");
        assert_eq!(profile.arrays.players, 0x56D_2E18);
        assert_eq!(profile.current_date, Some(0x56B_1DB8));
        let uuid = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0's Intel half");
        assert_eq!(profile.arrays.players, 0x5C8_91C8);
        assert_eq!(profile.current_date, Some(0x5C6_9700));

        // On Windows the Launch Preview's date sits with the arrays.
        let fingerprint = PluginFingerprint::Pe { size_of_image: 0x19E6_9000, link_timestamp: 0x6ADF_B11C };
        assert_eq!(profile_for(fingerprint).and_then(|profile| profile.current_date), None);
    }

    /// Read against FM's Facilities screen (docs/EDITING-VALIDATION.md, 17 December 2026).
    #[test]
    fn every_profile_that_moves_corporate_facilities_puts_them_at_0x8ad() {
        let mut moved = 0;
        for profile in BUILDS.iter().map(|text| parse::<BuildProfile>(text)) {
            if let Some(corporate) = profile.club_finance_corporate {
                assert_eq!(corporate, 0x8AD, "{}", profile.name);
                moved += 1;
            }
        }
        assert!(moved > 0);
    }

    #[test]
    fn only_the_traced_builds_know_the_human_manager() {
        let arm64 = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let intel = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        // 27.0.1 carries the layout across.
        let arm64_1 = [0x2A, 0x2D, 0x0E, 0xD6, 0x32, 0x4E, 0x3D, 0x0D, 0xA2, 0x7D, 0x10, 0xAE, 0xDB, 0xD0, 0xE2, 0x70];
        let intel_1 = [0x94, 0xCD, 0xDC, 0x80, 0x84, 0x74, 0x32, 0x7A, 0x85, 0xE0, 0xE4, 0xFF, 0x95, 0xDC, 0x68, 0x93];
        // Build 26577676 is 27.0.1 with the same functions and statics.
        let arm64_2 = [0xA8, 0x55, 0x0B, 0x47, 0xFD, 0xE0, 0x3D, 0x0D, 0xA6, 0xCB, 0x1B, 0x63, 0xDE, 0xE8, 0xDA, 0x19];
        let intel_2 = [0xDD, 0x0E, 0xE1, 0x57, 0x4C, 0x9C, 0x31, 0xA7, 0x81, 0xDD, 0x0D, 0x11, 0x22, 0xE6, 0x2F, 0xC7];
        // 27.1.0 moved the code and kept the layout.
        let arm64_3 = [0x86, 0x9F, 0x5F, 0x90, 0xFD, 0x89, 0x36, 0x06, 0x8A, 0xE4, 0x2B, 0x4A, 0x7F, 0x02, 0xF3, 0x24];
        let intel_3 = [0x86, 0x46, 0x25, 0xAF, 0x9A, 0xA9, 0x32, 0x54, 0x8E, 0xC5, 0x47, 0xE9, 0xD4, 0x86, 0x13, 0x2A];
        // So did 27.1.1.
        let arm64_4 = [0xF5, 0x3E, 0xAD, 0x40, 0xBD, 0x51, 0x30, 0x7F, 0x9B, 0xD8, 0xBA, 0x24, 0x57, 0x7B, 0xF2, 0xAF];
        let intel_4 = [0xD1, 0xD8, 0x1C, 0x1A, 0x44, 0xAD, 0x33, 0x42, 0xB6, 0xD4, 0xB8, 0xDD, 0xF2, 0xEA, 0x6B, 0x61];
        // And 27.2.0.
        let arm64_5 = [0xAC, 0xF6, 0xB3, 0x0F, 0x59, 0x92, 0x35, 0x77, 0xA1, 0x93, 0x25, 0x7A, 0x78, 0xA0, 0x17, 0x35];
        let intel_5 = [0x52, 0x3F, 0x31, 0x9A, 0xC8, 0xDA, 0x3E, 0xCC, 0xAD, 0x7F, 0xBC, 0xCF, 0xAA, 0x17, 0xFE, 0x67];
        // And 27.2.1.
        let arm64_6 = [0x82, 0x81, 0x8D, 0x44, 0x7C, 0x55, 0x3B, 0xFB, 0xA2, 0x6A, 0x8A, 0x1D, 0xCE, 0x78, 0x05, 0xC9];
        let intel_6 = [0x0C, 0x3C, 0x14, 0x9C, 0x84, 0xF0, 0x3E, 0x0D, 0x92, 0xF7, 0x77, 0x39, 0x21, 0x57, 0x4D, 0x79];
        let traced = [
            arm64, intel, arm64_1, intel_1, arm64_2, intel_2, arm64_3, intel_3, arm64_4, intel_4, arm64_5, intel_5,
            arm64_6, intel_6,
        ]
        .map(|uuid| PluginFingerprint::MachO { uuid });
        for plugin in &traced {
            let profile = profile_for(*plugin).expect("27.0.0 or 27.0.1 on macOS");
            assert_eq!(
                profile.human_manager,
                Some(HumanManagerLayout {
                    flags: 0x3FC,
                    person_shift: 0x340,
                    class: "N2db16HUMAN_NON_PLAYERE".to_owned(),
                    class_at: 0
                })
            );
        }
        let windows = PluginFingerprint::Pe { size_of_image: 0x1821_C000, link_timestamp: 0x6AE5_65AF };
        assert_eq!(
            profile_for(windows).expect("27.0.0 on Windows").human_manager,
            Some(HumanManagerLayout {
                flags: 0x3FC,
                person_shift: 0x340,
                class: ".?AVHUMAN_NON_PLAYER@db@@".to_owned(),
                class_at: 0x440
            })
        );
        let windows_1 = PluginFingerprint::Pe { size_of_image: 0x17CB_9000, link_timestamp: 0x6AE8_B5A4 };
        assert_eq!(
            profile_for(windows_1).expect("27.0.1 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        let windows_2 = PluginFingerprint::Pe { size_of_image: 0x185F_A000, link_timestamp: 0x6AF3_8E5C };
        assert_eq!(
            profile_for(windows_2).expect("build 26577676 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        // 27.1.0 moved the code; the routine that sets the flag is the same, instruction for instruction.
        let windows_3 = PluginFingerprint::Pe { size_of_image: 0x1887_8000, link_timestamp: 0x6AF5_C68F };
        assert_eq!(
            profile_for(windows_3).expect("27.1.0 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        // 27.1.1 moved it a little; it is still the same routine.
        let windows_4 = PluginFingerprint::Pe { size_of_image: 0x1849_A000, link_timestamp: 0x6AFF_57A2 };
        assert_eq!(
            profile_for(windows_4).expect("27.1.1 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        // 27.2.0 moved it further; still instruction for instruction.
        let windows_5 = PluginFingerprint::Pe { size_of_image: 0x17FC_C000, link_timestamp: 0x6B13_2166 };
        assert_eq!(
            profile_for(windows_5).expect("27.2.0 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        // 27.2.1 moved it 0x370 on, the same again.
        let windows_6 = PluginFingerprint::Pe { size_of_image: 0x188F_F000, link_timestamp: 0x6B1B_D38E };
        assert_eq!(
            profile_for(windows_6).expect("27.2.1 on Windows").human_manager,
            profile_for(windows).expect("27.0.0 on Windows").human_manager
        );
        for text in BUILDS {
            let profile: BuildProfile = parse(text);
            if !traced.contains(&profile.plugin)
                && ![windows, windows_1, windows_2, windows_3, windows_4, windows_5, windows_6]
                    .contains(&profile.plugin)
            {
                assert!(profile.human_manager.is_none(), "{}", profile.name);
            }
        }
    }

    /// 27.0.1 (Steam build 26385295) moved every static and every function; its macOS profiles carry 27.0.0's values
    /// across, the block of table pointers moved as one.
    #[test]
    fn steam_27_0_1_on_macos_carries_27_0_0_across() {
        let old_arm64 =
            [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let old_intel =
            [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let arm64 = [0x2A, 0x2D, 0x0E, 0xD6, 0x32, 0x4E, 0x3D, 0x0D, 0xA2, 0x7D, 0x10, 0xAE, 0xDB, 0xD0, 0xE2, 0x70];
        let intel = [0x94, 0xCD, 0xDC, 0x80, 0x84, 0x74, 0x32, 0x7A, 0x85, 0xE0, 0xE4, 0xFF, 0x95, 0xDC, 0x68, 0x93];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0 or 27.0.1 on macOS");
        for (new, old, moved, date) in
            [(arm64, old_arm64, 0x9_C038, 0x574_DDB8), (intel, old_intel, 0x7_A020, 0x5CE_3700)]
        {
            let (new, old) = (profile(new), profile(old));
            assert_eq!(new.storefront, Storefront::Steam);
            assert_eq!(new.current_date, Some(date));
            assert_eq!(
                (new.arrays.players, new.arrays.staff, new.arrays.clubs),
                (old.arrays.players + moved, old.arrays.staff + moved, old.arrays.clubs + moved)
            );
            assert_eq!(new.officials, old.officials.map(|rva| rva + moved));
            assert_eq!(new.awards, old.awards.map(|rva| rva + moved));
            assert_eq!(new.competitions, old.competitions.map(|rva| rva + moved));
            assert_eq!(new.injury_kinds, old.injury_kinds.map(|rva| rva + moved));
            assert_eq!(new.human_manager, old.human_manager);
            assert_eq!(new.work_permit_check.is_some(), old.work_permit_check.is_some());
            let count = |calls: Option<CallRvas>| calls.map(|calls| calls.all().len());
            assert_eq!(count(new.calls), count(old.calls));
        }
    }

    /// The update of 12 November 2026 (Steam build 26577676) rebuilt game_plugin. On macOS every function and static
    /// FM Lens uses is where build 26385295 has it; the two constants it reads from `__TEXT`, the loan's default bytes
    /// and the date for none, sit 0x30 further in both halves. The record of the loaded save and the routines that add
    /// a relation and a language were found on this build alone, so the older one goes without them.
    #[test]
    fn steam_26577676_on_macos_is_26385295_with_two_constants_moved() {
        let old_arm64 =
            [0x2A, 0x2D, 0x0E, 0xD6, 0x32, 0x4E, 0x3D, 0x0D, 0xA2, 0x7D, 0x10, 0xAE, 0xDB, 0xD0, 0xE2, 0x70];
        let old_intel =
            [0x94, 0xCD, 0xDC, 0x80, 0x84, 0x74, 0x32, 0x7A, 0x85, 0xE0, 0xE4, 0xFF, 0x95, 0xDC, 0x68, 0x93];
        let arm64 = [0xA8, 0x55, 0x0B, 0x47, 0xFD, 0xE0, 0x3D, 0x0D, 0xA6, 0xCB, 0x1B, 0x63, 0xDE, 0xE8, 0xDA, 0x19];
        let intel = [0xDD, 0x0E, 0xE1, 0x57, 0x4C, 0x9C, 0x31, 0xA7, 0x81, 0xDD, 0x0D, 0x11, 0x22, 0xE6, 0x2F, 0xC7];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.1 on macOS");
        let found = [(0x574_0BC0, 0xCF_9528, 0xCB_DFF4), (0x5CD_9AE0, 0xDA_3510, 0xD6_5C10)];
        for ((new, old), (save_system, add_relation, add_language)) in
            [(arm64, old_arm64), (intel, old_intel)].into_iter().zip(found)
        {
            let (mut new, old) = (profile(new), profile(old));
            assert!(new.name.contains("26577676"), "{}", new.name);
            assert_eq!(new.save_system.take(), Some(save_system));
            let calls = new.calls.as_mut().expect("calls");
            assert_eq!(calls.add_relation.take(), Some(add_relation));
            assert_eq!(calls.add_language.take(), Some(add_language));
            new.name.clone_from(&old.name);
            new.plugin = old.plugin;
            let loan = new.starting_loan.as_mut().expect("starting loan");
            assert_eq!(Some(loan.defaults), old.starting_loan.as_ref().map(|loan| loan.defaults + 0x30));
            loan.defaults -= 0x30;
            let check = new.work_permit_check.as_mut().expect("the work permit check");
            assert_eq!(Some(check.no_date), old.work_permit_check.as_ref().map(|check| check.no_date + 0x30));
            check.no_date -= 0x30;
            assert_eq!(format!("{new:?}"), format!("{old:?}"));
        }
    }

    /// 27.1.0 (Steam build 26620374, 17 November 2026) on macOS: both halves grew, so nothing is where build 26577676
    /// has it, but each half keeps every value that build has, and the blocks of pointers moved as one.
    #[test]
    fn steam_27_1_0_on_macos_keeps_every_value_of_26577676() {
        let old_arm64 =
            [0xA8, 0x55, 0x0B, 0x47, 0xFD, 0xE0, 0x3D, 0x0D, 0xA6, 0xCB, 0x1B, 0x63, 0xDE, 0xE8, 0xDA, 0x19];
        let old_intel =
            [0xDD, 0x0E, 0xE1, 0x57, 0x4C, 0x9C, 0x31, 0xA7, 0x81, 0xDD, 0x0D, 0x11, 0x22, 0xE6, 0x2F, 0xC7];
        let arm64 = [0x86, 0x9F, 0x5F, 0x90, 0xFD, 0x89, 0x36, 0x06, 0x8A, 0xE4, 0x2B, 0x4A, 0x7F, 0x02, 0xF3, 0x24];
        let intel = [0x86, 0x46, 0x25, 0xAF, 0x9A, 0xA9, 0x32, 0x54, 0x8E, 0xC5, 0x47, 0xE9, 0xD4, 0x86, 0x13, 0x2A];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("a macOS build");
        // How far the block of table pointers and arrays moved, and the managers' pointers, in each half.
        for ((new, old), (tables, managers)) in
            [(arm64, old_arm64), (intel, old_intel)].into_iter().zip([(0x3_4178, 0x3_4010), (0x5_0180, 0x5_0010)])
        {
            let (new, old) = (profile(new), profile(old));
            assert!(new.name.contains("26620374"), "{}", new.name);
            assert_eq!(new.arrays.players, old.arrays.players + tables);
            assert_eq!(new.arrays.staff, old.arrays.staff + tables);
            assert_eq!(new.arrays.clubs, old.arrays.clubs + tables);
            assert_eq!(new.officials, old.officials.map(|at| at + tables));
            assert_eq!(new.awards, old.awards.map(|at| at + tables));
            assert_eq!(new.nations, old.nations.map(|at| at + tables));
            assert_eq!(new.stadiums, old.stadiums.map(|at| at + tables));
            assert_eq!(new.injury_manager, old.injury_manager.map(|at| at + managers));
            assert_eq!(new.retirement_manager, old.retirement_manager.map(|at| at + managers));
            assert_eq!(new.human_manager, old.human_manager);
            assert_eq!(new.starting_loan.is_some(), old.starting_loan.is_some());
            assert_eq!(new.editor.is_some(), old.editor.is_some());
            assert_eq!(new.work_permit_check.is_some(), old.work_permit_check.is_some());
            let (new, old) = (new.calls.expect("27.1.0's calls"), old.calls.expect("build 26577676's calls"));
            assert_eq!(new.all().len(), old.all().len());
            assert_eq!(new.add_relation.is_some(), old.add_relation.is_some());
            assert_eq!(new.add_language.is_some(), old.add_language.is_some());
        }
    }

    /// The same update on Windows: another DLL (size and link time), every value where build 26385295 has it. The
    /// routine that adds a relation was found and run on this build alone, so the older one goes without it; so do
    /// the ones that add a language and that make the human manager a national team's.
    #[test]
    fn steam_26577676_on_windows_is_26385295_under_another_fingerprint() {
        let old = PluginFingerprint::Pe { size_of_image: 0x17CB_9000, link_timestamp: 0x6AE8_B5A4 };
        let new = PluginFingerprint::Pe { size_of_image: 0x185F_A000, link_timestamp: 0x6AF3_8E5C };
        let (old, mut new) = (profile_for(old).expect("27.0.1"), profile_for(new).expect("build 26577676"));
        assert!(new.name.contains("26577676"), "{}", new.name);
        new.name.clone_from(&old.name);
        new.plugin = old.plugin;
        let calls = new.calls.as_mut().expect("build 26577676's calls");
        assert_eq!(calls.add_relation.take(), Some(0x30D_AA90));
        assert_eq!(calls.add_language.take(), Some(0x196_3190));
        assert_eq!(calls.appoint_staff.take(), Some(0x2A9_5CA0));
        assert!(new.editor_stand_in.take().is_some());
        assert_eq!(new.loan_agreement, Some(LoanAgreementLayout::Extended));
        assert!(old.loan_agreement.is_none());
        new.loan_agreement = old.loan_agreement;
        assert_eq!(format!("{new:?}"), format!("{old:?}"));
    }

    /// 27.1.0 on Windows (Steam build 26620374) moved every function and static. The arrays and the block of table
    /// pointers moved together, 0x5B0A8 on, and the profile keeps every call build 26577676 has.
    #[test]
    fn steam_27_1_0_on_windows_keeps_every_call_of_26577676() {
        let old = PluginFingerprint::Pe { size_of_image: 0x185F_A000, link_timestamp: 0x6AF3_8E5C };
        let new = PluginFingerprint::Pe { size_of_image: 0x1887_8000, link_timestamp: 0x6AF5_C68F };
        let (old, new) = (profile_for(old).expect("build 26577676"), profile_for(new).expect("27.1.0"));
        assert!(new.name.contains("26620374"), "{}", new.name);
        let moved = 0x5_B0A8;
        assert_eq!(
            (new.arrays.players, new.arrays.staff, new.arrays.clubs),
            (old.arrays.players + moved, old.arrays.staff + moved, old.arrays.clubs + moved)
        );
        assert_eq!(new.officials, old.officials.map(|rva| rva + moved));
        assert_eq!(new.awards, old.awards.map(|rva| rva + moved));
        assert_eq!(new.nations, old.nations.map(|rva| rva + moved));
        assert_eq!(new.stadiums, old.stadiums.map(|rva| rva + moved));
        assert_eq!(new.save_system, new.transfer_manager.map(|rva| rva + 0x1B0));
        assert_eq!(new.retirement_manager, new.injury_manager.map(|rva| rva + 8));
        assert_ne!(new.current_date, old.current_date);
        assert_eq!(new.human_manager, old.human_manager);
        assert!(new.editor_stand_in.is_some());
        let (old, new) = (old.calls.expect("build 26577676's calls"), new.calls.expect("27.1.0's calls"));
        assert_eq!(new.all().len(), old.all().len());
        assert_eq!(new.appoint_staff, Some(0x26A_24D0));
    }

    /// 27.1.1 (Steam build 26797085, 24 November 2026) on macOS: a small update. Each half keeps every value 27.1.0
    /// has, and the block of table pointers and arrays moved as one: 0xFFF0 on in the arm64 half, 0x6030 back in
    /// the Intel one.
    #[test]
    fn steam_27_1_1_on_macos_keeps_every_value_of_27_1_0() {
        let old_arm64 =
            [0x86, 0x9F, 0x5F, 0x90, 0xFD, 0x89, 0x36, 0x06, 0x8A, 0xE4, 0x2B, 0x4A, 0x7F, 0x02, 0xF3, 0x24];
        let old_intel =
            [0x86, 0x46, 0x25, 0xAF, 0x9A, 0xA9, 0x32, 0x54, 0x8E, 0xC5, 0x47, 0xE9, 0xD4, 0x86, 0x13, 0x2A];
        let arm64 = [0xF5, 0x3E, 0xAD, 0x40, 0xBD, 0x51, 0x30, 0x7F, 0x9B, 0xD8, 0xBA, 0x24, 0x57, 0x7B, 0xF2, 0xAF];
        let intel = [0xD1, 0xD8, 0x1C, 0x1A, 0x44, 0xAD, 0x33, 0x42, 0xB6, 0xD4, 0xB8, 0xDD, 0xF2, 0xEA, 0x6B, 0x61];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("a macOS build");
        // How far the block of table pointers and arrays moved, and the managers' pointers, in each half.
        for ((new, old), (tables, managers)) in
            [(arm64, old_arm64), (intel, old_intel)].into_iter().zip([(0xFFF0_i64, 0x1_0000_i64), (-0x6030, -0x6020)])
        {
            let (new, old) = (profile(new), profile(old));
            let moved = |at: u64, by: i64| at.wrapping_add_signed(by);
            assert!(new.name.contains("26797085"), "{}", new.name);
            assert_eq!(new.arrays.players, moved(old.arrays.players, tables));
            assert_eq!(new.arrays.staff, moved(old.arrays.staff, tables));
            assert_eq!(new.arrays.clubs, moved(old.arrays.clubs, tables));
            assert_eq!(new.officials, old.officials.map(|at| moved(at, tables)));
            assert_eq!(new.awards, old.awards.map(|at| moved(at, tables)));
            assert_eq!(new.nations, old.nations.map(|at| moved(at, tables)));
            assert_eq!(new.stadiums, old.stadiums.map(|at| moved(at, tables)));
            assert_eq!(new.injury_manager, old.injury_manager.map(|at| moved(at, managers)));
            assert_eq!(new.retirement_manager, old.retirement_manager.map(|at| moved(at, managers)));
            assert_eq!(new.current_date, old.current_date.map(|at| moved(at, managers)));
            assert_eq!(new.human_manager, old.human_manager);
            assert_eq!(new.starting_loan.is_some(), old.starting_loan.is_some());
            assert_eq!(new.editor.is_some(), old.editor.is_some());
            assert_eq!(new.work_permit_check.is_some(), old.work_permit_check.is_some());
            let (new, old) = (new.calls.expect("27.1.1's calls"), old.calls.expect("27.1.0's calls"));
            assert_eq!(new.all().len(), old.all().len());
            assert_eq!(new.add_relation.is_some(), old.add_relation.is_some());
            assert_eq!(new.add_language.is_some(), old.add_language.is_some());
        }
    }

    /// 27.2.0 (Steam build 27154886, 9 December 2026) on macOS: a bigger update. Each half keeps every value 27.1.1
    /// has, and the block of table pointers and arrays moved as one: 0x5C100 on in the arm64 half, 0x70150 in the
    /// Intel one.
    #[test]
    fn steam_27_2_0_on_macos_keeps_every_value_of_27_1_1() {
        let old_arm64 =
            [0xF5, 0x3E, 0xAD, 0x40, 0xBD, 0x51, 0x30, 0x7F, 0x9B, 0xD8, 0xBA, 0x24, 0x57, 0x7B, 0xF2, 0xAF];
        let old_intel =
            [0xD1, 0xD8, 0x1C, 0x1A, 0x44, 0xAD, 0x33, 0x42, 0xB6, 0xD4, 0xB8, 0xDD, 0xF2, 0xEA, 0x6B, 0x61];
        let arm64 = [0xAC, 0xF6, 0xB3, 0x0F, 0x59, 0x92, 0x35, 0x77, 0xA1, 0x93, 0x25, 0x7A, 0x78, 0xA0, 0x17, 0x35];
        let intel = [0x52, 0x3F, 0x31, 0x9A, 0xC8, 0xDA, 0x3E, 0xCC, 0xAD, 0x7F, 0xBC, 0xCF, 0xAA, 0x17, 0xFE, 0x67];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("a macOS build");
        // How far the block of table pointers and arrays moved, the managers' pointers and the date, in each half.
        for ((new, old), (tables, managers, date)) in [(arm64, old_arm64), (intel, old_intel)]
            .into_iter()
            .zip([(0x5_C100_u64, 0x5_C078_u64, 0x5_C078_u64), (0x7_0150, 0x7_00A0, 0x7_00D0)])
        {
            let (new, old) = (profile(new), profile(old));
            assert!(new.name.contains("27154886"), "{}", new.name);
            assert_eq!(new.arrays.players, old.arrays.players + tables);
            assert_eq!(new.arrays.staff, old.arrays.staff + tables);
            assert_eq!(new.arrays.clubs, old.arrays.clubs + tables);
            assert_eq!(new.officials, old.officials.map(|at| at + tables));
            assert_eq!(new.awards, old.awards.map(|at| at + tables));
            assert_eq!(new.nations, old.nations.map(|at| at + tables));
            assert_eq!(new.stadiums, old.stadiums.map(|at| at + tables));
            assert_eq!(new.injury_manager, old.injury_manager.map(|at| at + managers));
            assert_eq!(new.retirement_manager, old.retirement_manager.map(|at| at + managers));
            assert_eq!(new.current_date, old.current_date.map(|at| at + date));
            assert_eq!(new.club_finance_corporate, old.club_finance_corporate);
            assert_eq!(new.human_manager, old.human_manager);
            assert_eq!(new.starting_loan.is_some(), old.starting_loan.is_some());
            assert_eq!(new.editor.is_some(), old.editor.is_some());
            assert_eq!(new.work_permit_check.is_some(), old.work_permit_check.is_some());
            let (new, old) = (new.calls.expect("27.2.0's calls"), old.calls.expect("27.1.1's calls"));
            // The club vision's and the sponsorships' actions were traced on 27.2.0 only.
            let vision = [
                new.remove_objective,
                new.clone_objective,
                new.add_objective,
                new.set_objective_status,
                new.add_sponsorship,
                new.remove_sponsorship,
                new.free_sponsorship,
                new.add_club_link,
                new.remove_club_link,
                new.stadium_rent,
                new.move_to_stadium,
            ];
            assert_eq!(new.all().len(), old.all().len() + vision.iter().flatten().count());
            assert_eq!(new.add_relation.is_some(), old.add_relation.is_some());
            assert_eq!(new.add_language.is_some(), old.add_language.is_some());
        }
    }

    /// 27.2.1 (Steam build 27314995, 15 December 2026) on macOS: a small update. No static moved in either half, the
    /// Intel half's functions are where they were and the arm64 half's are at most 8 bytes on. Only the two constants moved.
    #[test]
    fn steam_27_2_1_on_macos_keeps_every_value_of_27_2_0() {
        let old_arm64 =
            [0xAC, 0xF6, 0xB3, 0x0F, 0x59, 0x92, 0x35, 0x77, 0xA1, 0x93, 0x25, 0x7A, 0x78, 0xA0, 0x17, 0x35];
        let old_intel =
            [0x52, 0x3F, 0x31, 0x9A, 0xC8, 0xDA, 0x3E, 0xCC, 0xAD, 0x7F, 0xBC, 0xCF, 0xAA, 0x17, 0xFE, 0x67];
        let arm64 = [0x82, 0x81, 0x8D, 0x44, 0x7C, 0x55, 0x3B, 0xFB, 0xA2, 0x6A, 0x8A, 0x1D, 0xCE, 0x78, 0x05, 0xC9];
        let intel = [0x0C, 0x3C, 0x14, 0x9C, 0x84, 0xF0, 0x3E, 0x0D, 0x92, 0xF7, 0x77, 0x39, 0x21, 0x57, 0x4D, 0x79];
        let profile = |uuid| profile_for(PluginFingerprint::MachO { uuid }).expect("a macOS build");
        // How far a function moved at most, and how far the two constants did.
        for ((new, old), (step, constants)) in
            [(arm64, old_arm64), (intel, old_intel)].into_iter().zip([(8_u64, -0x10_i64), (0, 0xF0)])
        {
            let (mut new, mut old) = (profile(new), profile(old));
            assert!(new.name.contains("27314995 (27.2.1"), "{}", new.name);
            let (loan, was) = (new.starting_loan.take().expect("loan"), old.starting_loan.take().expect("loan"));
            assert_eq!(loan.vtable, was.vtable);
            assert_eq!(loan.defaults as i64, was.defaults as i64 + constants);
            let (check, was) =
                (new.work_permit_check.take().expect("check"), old.work_permit_check.take().expect("check"));
            assert_eq!((check.enabled, check.rules), (was.enabled, was.rules));
            assert_eq!(check.no_date as i64, was.no_date as i64 + constants);
            let (mut calls, mut was) =
                (new.calls.take().expect("27.2.1's calls"), old.calls.take().expect("27.2.0's calls"));
            // The routines for the interested clubs and a competition's substitutions were traced on 27.2.1 only.
            assert!(calls.add_interest.take().is_some() && calls.remove_interest.take().is_some());
            assert!(calls.set_substitutions.take().is_some());
            // So were the routines that withdraw and reject one offer.
            assert!(calls.withdraw_offer.take().is_some() && calls.reject_offer.take().is_some());
            // Rejecting needs the slot emptied, not the offer released: ref_assign, which follows ref_copy.
            let ref_copy = calls.ref_copy.expect("ref_copy");
            assert!((0x20..=0x24).contains(&(calls.ref_assign.take().expect("ref_assign") - ref_copy)));
            assert!(calls.ref_drop.is_none() && was.ref_drop.take().is_some());
            assert_eq!(calls.all().len(), was.all().len());
            for (at, was) in calls.all().into_iter().zip(was.all()) {
                assert!((was..=was + step).contains(&at), "{was:#x} -> {at:#x}");
            }
            assert_eq!(
                (new.arrays.players, new.arrays.staff, new.arrays.clubs),
                (old.arrays.players, old.arrays.staff, old.arrays.clubs)
            );
            assert_eq!(
                (new.officials, new.awards, new.competitions, new.nations, new.stadiums),
                (old.officials, old.awards, old.competitions, old.nations, old.stadiums)
            );
            assert_eq!(
                (new.injury_manager, new.retirement_manager, new.current_date),
                (old.injury_manager, old.retirement_manager, old.current_date)
            );
            assert_eq!((new.transfer_manager, new.save_system), (old.transfer_manager, old.save_system));
            assert_eq!(new.club_finance_corporate, old.club_finance_corporate);
            assert_eq!(new.human_manager, old.human_manager);
            assert_eq!(new.editor.is_some(), old.editor.is_some());
        }
    }

    /// The game's reject routine releases the offer it is handed and empties the slot. A second release of the offer by
    /// its address destroys it while FM still lists it, so a build that can reject must release by the slot.
    #[test]
    fn a_build_that_rejects_offers_releases_them_by_the_slot() {
        let mut rejecting = 0;
        for profile in BUILDS.iter().map(|text| parse::<BuildProfile>(text)) {
            let Some(calls) = &profile.calls else { continue };
            if calls.reject_offer.is_some() {
                rejecting += 1;
                assert!(calls.ref_assign.is_some() && calls.ref_drop.is_none(), "{}", profile.name);
            }
        }
        assert_eq!(rejecting, 3, "27.2.1 on Apple silicon, Intel and Windows");
    }

    /// 27.1.1 on Windows (Steam build 26797085): the functions moved, the statics hardly did. The arrays, the table
    /// pointers and the date are where 27.1.0 has them; the injury and retirement managers' pointers are 0x20 on.
    #[test]
    fn steam_27_1_1_on_windows_keeps_the_statics_of_27_1_0() {
        let old = PluginFingerprint::Pe { size_of_image: 0x1887_8000, link_timestamp: 0x6AF5_C68F };
        let new = PluginFingerprint::Pe { size_of_image: 0x1849_A000, link_timestamp: 0x6AFF_57A2 };
        let (old, new) = (profile_for(old).expect("27.1.0"), profile_for(new).expect("27.1.1"));
        assert!(new.name.contains("26797085"), "{}", new.name);
        assert_eq!(format!("{:?}", new.arrays), format!("{:?}", old.arrays));
        assert_eq!(new.current_date, old.current_date);
        assert_eq!(new.officials, old.officials);
        assert_eq!(new.awards, old.awards);
        assert_eq!(new.nations, old.nations);
        assert_eq!(new.stadiums, old.stadiums);
        assert_eq!(new.transfer_manager, old.transfer_manager);
        assert_eq!(new.save_system, old.save_system);
        assert_eq!(new.injury_manager, old.injury_manager.map(|rva| rva + 0x20));
        assert_eq!(new.retirement_manager, old.retirement_manager.map(|rva| rva + 0x20));
        assert_eq!(new.human_manager, old.human_manager);
        assert!(new.editor_stand_in.is_some());
        let (old, new) = (old.calls.expect("27.1.0's calls"), new.calls.expect("27.1.1's calls"));
        assert_eq!(new.all().len(), old.all().len());
        assert_ne!(new.entity_changed, old.entity_changed);
        assert_eq!(new.appoint_staff, Some(0x26A_2930));
    }

    /// 27.2.0 on Windows (Steam build 27154886): everything moved. The arrays and the table pointers are 0x5CE10 on,
    /// the two managers' pointers 0x5CFB0 and the date 0x5CC80; the records and the calls FM Lens knows are the same.
    #[test]
    fn steam_27_2_0_on_windows_keeps_every_value_of_27_1_1() {
        let old = PluginFingerprint::Pe { size_of_image: 0x1849_A000, link_timestamp: 0x6AFF_57A2 };
        let new = PluginFingerprint::Pe { size_of_image: 0x17FC_C000, link_timestamp: 0x6B13_2166 };
        let (old, new) = (profile_for(old).expect("27.1.1"), profile_for(new).expect("27.2.0"));
        assert!(new.name.contains("27154886"), "{}", new.name);
        let tables = 0x5_CE10;
        assert_eq!(
            (new.arrays.players, new.arrays.staff, new.arrays.clubs),
            (old.arrays.players + tables, old.arrays.staff + tables, old.arrays.clubs + tables)
        );
        assert_eq!(new.officials, old.officials.map(|rva| rva + tables));
        assert_eq!(new.awards, old.awards.map(|rva| rva + tables));
        assert_eq!(new.nations, old.nations.map(|rva| rva + tables));
        assert_eq!(new.stadiums, old.stadiums.map(|rva| rva + tables));
        assert_eq!(new.current_date, old.current_date.map(|rva| rva + 0x5_CC80));
        assert_eq!(new.injury_manager, old.injury_manager.map(|rva| rva + 0x5_CFB0));
        assert_eq!(new.retirement_manager, old.retirement_manager.map(|rva| rva + 0x5_CFB0));
        assert_eq!(new.save_system, new.transfer_manager.map(|rva| rva + 0x1A8));
        assert_eq!(new.club_finance_corporate, old.club_finance_corporate);
        assert_eq!(new.human_manager, old.human_manager);
        assert!(new.editor_stand_in.is_some());
        let (old, new) = (old.calls.expect("27.1.1's calls"), new.calls.expect("27.2.0's calls"));
        // The club vision's and the sponsorships' actions were traced on 27.2.0 and later, and the two calls of a
        // ground move are found from 27.2.0 on.
        assert_eq!(new.all().len(), old.all().len() + 8);
        assert_ne!(new.entity_changed, old.entity_changed);
        assert_eq!(new.appoint_staff, Some(0x270_7210));
    }

    /// 27.2.1 on Windows (Steam build 27314995): a small update. Every static is 0x1000 on, the records and the calls
    /// FM Lens knows are the same, and no function moved more than 0x440.
    #[test]
    fn steam_27_2_1_on_windows_keeps_every_value_of_27_2_0() {
        let old = PluginFingerprint::Pe { size_of_image: 0x17FC_C000, link_timestamp: 0x6B13_2166 };
        let new = PluginFingerprint::Pe { size_of_image: 0x188F_F000, link_timestamp: 0x6B1B_D38E };
        let (old, new) = (profile_for(old).expect("27.2.0"), profile_for(new).expect("27.2.1"));
        assert!(new.name.contains("27314995 (27.2.1)"), "{}", new.name);
        let moved = 0x1000;
        assert_eq!(
            (new.arrays.players, new.arrays.staff, new.arrays.clubs),
            (old.arrays.players + moved, old.arrays.staff + moved, old.arrays.clubs + moved)
        );
        assert_eq!(new.officials, old.officials.map(|rva| rva + moved));
        assert_eq!(new.awards, old.awards.map(|rva| rva + moved));
        assert_eq!(new.current_date, old.current_date.map(|rva| rva + moved));
        assert_eq!(new.injury_manager, old.injury_manager.map(|rva| rva + moved));
        assert_eq!(new.retirement_manager, old.retirement_manager.map(|rva| rva + moved));
        assert_eq!(new.transfer_manager, old.transfer_manager.map(|rva| rva + moved));
        assert_eq!(new.save_system, new.transfer_manager.map(|rva| rva + 0x1A8));
        assert_eq!(new.club_finance_corporate, old.club_finance_corporate);
        assert_eq!(new.human_manager, old.human_manager);
        assert!(new.editor_stand_in.is_some());
        let (old, new) = (old.calls.expect("27.2.0's calls"), new.calls.expect("27.2.1's calls"));
        // The routines for the interested clubs and a competition's substitutions were traced on 27.2.1 only.
        assert_eq!(new.all().len(), old.all().len() + 5);
        assert_eq!(new.set_substitutions, Some(0xE8_A160));
        assert_eq!((new.withdraw_offer, new.reject_offer), (Some(0xCD_6CD0), Some(0xD4_1120)));
        assert_eq!(new.map_new, old.map_new);
        assert_eq!(new.entity_changed, old.entity_changed.map(|rva| rva + 0x440));
        assert_eq!(new.appoint_staff, Some(0x270_7650));
    }

    /// 27.0.1 on Windows: another DLL (size and link time), every static in the block of table pointers 0x11B040 further.
    #[test]
    fn steam_27_0_1_on_windows_carries_27_0_0_across() {
        let old = PluginFingerprint::Pe { size_of_image: 0x1821_C000, link_timestamp: 0x6AE5_65AF };
        let new = PluginFingerprint::Pe { size_of_image: 0x17CB_9000, link_timestamp: 0x6AE8_B5A4 };
        let (old, new) = (profile_for(old).expect("27.0.0"), profile_for(new).expect("27.0.1"));
        let moved = 0x11_B040;
        assert_eq!(new.storefront, Storefront::Steam);
        assert_eq!(new.current_date, old.current_date.map(|rva| rva + moved));
        assert_eq!(
            (new.arrays.players, new.arrays.staff, new.arrays.clubs),
            (old.arrays.players + moved, old.arrays.staff + moved, old.arrays.clubs + moved)
        );
        assert_eq!(new.officials, old.officials.map(|rva| rva + moved));
        assert_eq!(new.transfer_manager, old.transfer_manager.map(|rva| rva + moved));
        // The loaded save's record: 0x1B0 after the transfer manager's pointer, read on build 26577676.
        assert_eq!(new.save_system, new.transfer_manager.map(|rva| rva + 0x1B0));
        assert_eq!(new.retirement_manager, Some(new.arrays.players - 0xDAC0));
        let calls = new.calls.expect("27.0.1's calls");
        assert_eq!((calls.withdraw_offers, calls.leave_team), (Some(0xB3_3630), Some(0xB2_CFB0)));
        assert_eq!(calls.all().len(), old.calls.expect("27.0.0's calls").all().len());
    }

    #[test]
    fn both_halves_of_27_0_0_on_macos_find_the_officials() {
        let arm64 = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let intel = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let officials = |uuid| profile_for(PluginFingerprint::MachO { uuid }).and_then(|profile| profile.officials);
        assert_eq!(officials(arm64), Some(0x56D_2E90));
        assert_eq!(officials(intel), Some(0x5C8_9240));
    }

    #[test]
    fn both_halves_of_27_0_0_on_macos_have_work_permits() {
        let arm64 = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let intel = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let permits = |uuid| {
            let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0 on macOS");
            let calls = profile.calls.unwrap_or_default();
            (profile.transfer_manager, calls.set_work_permit, calls.find_work_permit, calls.remove_work_permit)
        };
        assert_eq!(permits(arm64), (Some(0x56A_49F8), Some(0x2D8_5294), Some(0x2DD_D12C), Some(0x2DC_0210)));
        assert_eq!(permits(intel), (Some(0x5C5_DE80), Some(0x309_A010), Some(0x30F_C8E0), Some(0x30D_8D20)));
        let intel = profile_for(PluginFingerprint::MachO { uuid: intel }).and_then(|profile| profile.calls);
        assert_eq!(intel.map(|calls| calls.all().len()), Some(26), "the traced Intel game calls");
    }

    #[test]
    fn both_halves_of_27_0_0_on_macos_refresh_fm() {
        let arm64 = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let intel = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let refresh = |uuid| {
            let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0 on macOS");
            let calls = profile.calls.unwrap_or_default();
            (profile.game_ui, calls.entity_changed, calls.refresh_views)
        };
        assert_eq!(refresh(arm64), (Some(0x56D_48B8), Some(0x3_0B50), Some(0x2_FC20)));
        assert_eq!(refresh(intel), (Some(0x5C8_AC88), Some(0x3_08A0), Some(0x2_FA70)));
    }

    /// Static Intel twins of the ARM64 functions. This pins mapping, not live behavior.
    #[test]
    fn steam_27_0_0_on_intel_finds_what_was_traced() {
        let uuid = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let profile = profile_for(PluginFingerprint::MachO { uuid }).expect("27.0.0 on Intel");
        assert_eq!((profile.awards, profile.competitions), (Some(0x5C8_90C8), Some(0x5C8_90E0)));
        assert_eq!((profile.injury_kinds, profile.injury_manager), (Some(0x5C8_9108), Some(0x5C5_FEE0)));
        let editor = profile.editor.expect("Intel editor tables");
        assert_eq!(
            (editor.value_types, editor.integer_type, editor.teams, editor.enabled),
            (0x5CF_1DC8, 0x28, 0x5C8_9160, 0x5C8_9890)
        );
        let loan = profile.starting_loan.expect("Intel starting loan");
        assert_eq!((loan.vtable, loan.defaults), (0x5B7_71C0, 0x596_4E20));
        let manager = profile.human_manager.expect("Intel human manager");
        assert_eq!(
            (manager.flags, manager.person_shift, manager.class.as_str()),
            (0x3FC, 0x340, "N2db16HUMAN_NON_PLAYERE")
        );
        let calls = profile.calls.expect("Intel game actions");
        assert_eq!(
            calls,
            CallRvas {
                entity_changed: Some(0x3_08A0),
                refresh_views: Some(0x2_FA70),
                add_injury: Some(0x293_F740),
                set_work_permit: Some(0x309_A010),
                find_work_permit: Some(0x30F_C8E0),
                remove_work_permit: Some(0x30D_8D20),
                start_loan: Some(0x312_D0E0),
                sign_free_agent: Some(0x312_1760),
                map_new: Some(0x48F_4260),
                map_drop: Some(0x48F_4300),
                refs_drop: Some(0x48F_B750),
                end_contract: Some(0x305_C2E0),
                withdraw_offers: Some(0x306_08D0),
                leave_team: Some(0x305_9A20),
                date_type: Some(0x47E_C450),
                date_value: Some(0x47E_C640),
                map_insert: Some(0x48F_4910),
                value_drop: Some(0x490_0410),
                cancel_offer: Some(0x302_5BE0),
                drop_dated_transfer: Some(0x197_5560),
                ref_copy: Some(0x7A_20C0),
                ref_drop: Some(0x502_2660),
                ref_assign: None,
                struct_value: Some(0x490_0DF0),
                maximise_tactics: Some(0x256_C7C0),
                work_permit_rules: Some(0x471_8EB0),
                needs_work_permit: Some(0x1DD_B6B0),
                add_relation: None,
                add_language: None,
                appoint_staff: None,
                remove_objective: None,
                clone_objective: None,
                add_objective: None,
                set_objective_status: None,
                add_sponsorship: None,
                remove_sponsorship: None,
                free_sponsorship: None,
                add_club_link: None,
                remove_club_link: None,
                add_interest: None,
                remove_interest: None,
                withdraw_offer: None,
                reject_offer: None,
                stadium_rent: None,
                move_to_stadium: None,
                set_substitutions: None,
            }
        );
        assert_eq!(calls.all().len(), 26);
        let arm: BuildProfile =
            toml::from_str(include_str!("../../../profiles/fm27/steam-26340721-macos-arm64.toml")).unwrap();
        assert_eq!(calls.all().len(), arm.calls.unwrap().all().len());
    }

    /// 27.0.0 on Windows: the statics and the game's own functions traced on the Steam test save (see
    /// docs/EDITING-VALIDATION.md, "Windows reads" and "Windows game actions").
    #[test]
    fn steam_27_0_0_on_windows_finds_what_was_traced() {
        let windows = PluginFingerprint::Pe { size_of_image: 0x1821_C000, link_timestamp: 0x6AE5_65AF };
        let profile = profile_for(windows).expect("27.0.0 on Windows");
        assert_eq!(
            (profile.game_ui, profile.officials, profile.transfer_manager, profile.awards, profile.competitions),
            (Some(0x570_1B50), Some(0x570_5848), Some(0x56F_3A18), Some(0x570_56D0), Some(0x570_56E8))
        );
        assert_eq!((profile.injury_kinds, profile.injury_manager), (Some(0x570_5710), Some(0x56F_7D08)));
        let calls = profile.calls.expect("the game's own actions");
        assert_eq!((calls.entity_changed, calls.refresh_views), (Some(0x1D_81B0), Some(0x1D_73D0)));
        assert_eq!(
            (calls.set_work_permit, calls.find_work_permit, calls.remove_work_permit),
            (Some(0xB5_0C80), Some(0xBB_10C0), Some(0xB8_F540))
        );
        assert_eq!(
            (calls.add_injury, calls.start_loan, calls.sign_free_agent, calls.maximise_tactics),
            (Some(0x2DA_8370), Some(0xBD_F080), Some(0xBD_6270), Some(0x31A_B350))
        );
        assert_eq!((calls.withdraw_offers, calls.leave_team), (Some(0xB1_7790), Some(0xB1_1110)));
        assert_eq!(calls.all().len(), 26, "every call but ref_drop");
    }

    /// What asking whether a player needs a work permit takes, as each build's set_work_permit reads it.
    #[test]
    fn steam_27_0_0_asks_for_work_permits_as_the_game_does() {
        let arm64 = [0xF4, 0x54, 0x03, 0x55, 0x21, 0x86, 0x39, 0xCB, 0x91, 0x19, 0xC7, 0x06, 0xA6, 0xA3, 0x53, 0x46];
        let intel = [0x09, 0x81, 0xAB, 0x31, 0xAC, 0x3B, 0x3D, 0x93, 0x94, 0x4F, 0x47, 0xFE, 0x4B, 0x59, 0xCD, 0x9E];
        let windows = PluginFingerprint::Pe { size_of_image: 0x1821_C000, link_timestamp: 0x6AE5_65AF };
        let check = |fingerprint| {
            let profile = profile_for(fingerprint).expect("27.0.0");
            let calls = profile.calls.unwrap_or_default();
            let rvas = profile.work_permit_check.expect("the work permit check");
            (calls.work_permit_rules, calls.needs_work_permit, rvas.enabled, rvas.rules, rvas.no_date)
        };
        assert_eq!(
            check(PluginFingerprint::MachO { uuid: arm64 }),
            (Some(0x422_4DF4), Some(0x1C3_2B9C), 0x56D_499A, 0x56D_57D0, 0x52E_FDF0)
        );
        assert_eq!(
            check(PluginFingerprint::MachO { uuid: intel }),
            (Some(0x471_8EB0), Some(0x1DD_B6B0), 0x5C8_AD6A, 0x5C8_BBD8, 0x58B_A950)
        );
        assert_eq!(check(windows), (Some(0x182_B490), Some(0x240_C760), 0x570_135A, 0x570_B280, 0x4AF_D81C));
    }
}
