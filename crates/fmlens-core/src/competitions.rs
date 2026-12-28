//! Reads competitions and awards. The game keeps each kind in a database table (`db::DATABASE_TABLE<T>`), a static
//! pointer to which sits in the game plugin (see [`BuildProfile::competitions`]); the table points at a
//! `(begin, end, capacity)` vector of pointers to the objects, laid out as [`CompetitionLayout`] and [`AwardLayout`]
//! place. Every object holds its index in the table, which is checked. Their edits go through [`crate::edit`], which
//! has the game apply a new substitution rule from here.
//!
//! [`BuildProfile::competitions`]: crate::profile::BuildProfile::competitions
//! [`CompetitionLayout`]: crate::profile::CompetitionLayout
//! [`AwardLayout`]: crate::profile::AwardLayout

use fmlens_mem::call::{Arg, Program, Step};
use fmlens_mem::{Process, is_user_pointer};
use serde::Serialize;

use crate::index::Listed;
use crate::players::{Nation, nation_name, nation_uid};
use crate::profile::TechnologyLayout;
use crate::rtti::class_of;
use crate::session::Session;
use crate::text::{Memo, read_fm_string};
use crate::transfer::{MoveError, PointerList};

/// The most rows a table is read with; the save measured had 8,238 competitions and 3,902 awards.
const MOST_ROWS: u64 = 100_000;

/// One competition, as the competitions list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitionSummary {
    pub uid: u32,
    /// Its place in the game's table of competitions, which a contract's competition bonus names it by.
    #[serde(skip)]
    pub index: u32,
    pub name: String,
    pub short_name: Option<String>,
    /// None for an international competition.
    pub nation: Option<String>,
    pub nation_uid: Option<u32>,
    pub continent: Option<String>,
    /// 0 to 200.
    pub reputation: u16,
    pub women: bool,
    /// Where the competition was when the list was read.
    #[serde(skip)]
    pub address: u64,
    /// The nation object it belongs to, what a nation field holds; 0 for an international competition.
    #[serde(skip)]
    pub nation_address: u64,
}

/// A rule of a competition, as its loaded rule data holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompetitionRule {
    /// The editor's name for it, e.g. "max_foreign_players".
    pub key: &'static str,
    pub value: RuleValue,
}

/// A number, or yes or no.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum RuleValue {
    Flag(bool),
    Number(u32),
}

/// The rules the profile shows: FM's code for each, the editor's name for it, and whether it is a yes or no. FM's
/// names, from its own rule loader, are the editor's names but for a few shortened ones.
const RULES: [(&[u8; 4], &str, bool); 19] = [
    (b"levl", "level", false),
    (b"mxss", "max_squad_size", false),
    (b"miss", "min_squad_size", false),
    (b"rcss", "recommended_squad_size", false),
    (b"mxps", "max_prelim_squad_size", false),
    (b"MiFp", "min_foreign_players", false),
    (b"MxFp", "max_foreign_players", false),
    (b"ftcp", "foreign_trialists_can_play", true),
    (b"SBal", "subs_allowed", false),
    (b"SBmx", "max_subs", false),
    (b"Ueit", "extended_injury_time", true),
    (b"DaOr", "daylight_offside_rule", true),
    (b"yctf", "yellow_cards_for_fine", false),
    (b"mgqm", "min_games_for_medal", false),
    (b"NoMd", "number_of_medals", false),
    (b"mnsc", "min_stadium_capacity", false),
    (b"mstc", "min_stadium_seating", false),
    (b"rqgp", "requires_grass_pitch", true),
    (b"rquh", "requires_undersoil_heating", true),
];

/// The most rules a competition is read with; the Premier League has 52.
const MOST_RULES: u64 = 512;

/// What a match may be played with besides its referee.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Technology {
    /// The video referee: kinds 1 to 3, and 4 for none (as are 0 and 5).
    Var,
    /// Goal-line technology: 100, and 5 for none.
    GoalLine,
}

impl Technology {
    /// Whether a record of the kind `kind` gives a match the technology.
    pub(crate) fn on(self, kind: u8) -> bool {
        match self {
            Technology::Var => (1..=3).contains(&kind),
            Technology::GoalLine => kind == 100,
        }
    }
}

/// Whether `bytes` are a technology record of the game's: a kind it uses, flags of 0 or 1, two pointers or none, and
/// a start date (day 1 of 1900 where it has none).
pub(crate) fn technology_fits(bytes: &[u8], t: &TechnologyLayout) -> bool {
    let u16_at = |at: u64| u16::from_le_bytes([bytes[at as usize], bytes[at as usize + 1]]);
    let pointer = |at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"));
    matches!(bytes[t.kind as usize], 0..=5 | 100)
        && bytes[t.televised as usize] <= 1
        && bytes[t.by_record as usize] <= 1
        && (u16_at(t.starts) & 0x1FF) <= 366
        && (1900..=2100).contains(&u16_at(t.starts + 2))
        && [0, 8].into_iter().all(|at| pointer(at) == 0 || is_user_pointer(pointer(at)))
}

/// A stage of a competition's running season.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeasonStage {
    /// The game's class of stage, e.g. "LEAGUE_STAGE" or "CUP_STAGE".
    pub kind: String,
    /// The substitutions a league stage plays by: what the season uses, where the rule data says what a season is set
    /// up with. `None` for the other kinds of stage, whose settings are not mapped, and for a rule FM words by the
    /// match.
    pub subs: Option<SubsRules>,
}

/// How many substitutions a team may make, and how many substitutes it may name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SubsRules {
    pub allowed: u8,
    pub named: u8,
}

/// The most stages a season is read with; the most seen is 9.
const MOST_STAGES: u64 = 64;

/// What each of FM's substitution rules allows and names, by the rule's number: the two tables FM's own text for a
/// fixture's substitutions is written from ("5 subs can be used in 3 stoppages, from a maximum of 9 named" is rule
/// 58). `None` for the two rules whose numbers depend on the match.
const SUBS_RULES: [Option<(u8, u8)>; 91] = [
    Some((3, 7)),
    Some((3, 5)),
    Some((3, 3)),
    Some((3, 5)),
    Some((3, 7)),
    Some((3, 4)),
    Some((3, 4)),
    Some((3, 6)),
    Some((3, 12)),
    Some((7, 7)),
    Some((3, 9)),
    Some((3, 5)),
    Some((3, 5)),
    Some((3, 5)),
    Some((3, 5)),
    Some((3, 6)),
    Some((5, 8)),
    Some((5, 9)),
    Some((15, 15)),
    Some((0, 0)),
    Some((5, 7)),
    Some((4, 7)),
    None,
    Some((5, 5)),
    Some((6, 9)),
    Some((3, 11)),
    Some((4, 9)),
    Some((3, 6)),
    None,
    Some((4, 4)),
    Some((6, 7)),
    Some((5, 5)),
    Some((5, 7)),
    Some((6, 12)),
    Some((3, 9)),
    Some((7, 12)),
    Some((8, 12)),
    Some((9, 12)),
    Some((10, 12)),
    Some((11, 12)),
    Some((12, 12)),
    Some((3, 10)),
    Some((5, 5)),
    Some((3, 9)),
    Some((3, 7)),
    Some((3, 12)),
    Some((6, 11)),
    Some((7, 9)),
    Some((5, 12)),
    Some((5, 9)),
    Some((4, 12)),
    Some((5, 7)),
    Some((3, 7)),
    Some((5, 5)),
    Some((4, 12)),
    Some((6, 9)),
    Some((5, 7)),
    Some((5, 12)),
    Some((5, 9)),
    Some((5, 10)),
    Some((5, 10)),
    Some((5, 12)),
    Some((5, 7)),
    Some((5, 9)),
    Some((5, 11)),
    Some((10, 11)),
    Some((5, 10)),
    Some((5, 12)),
    Some((5, 10)),
    Some((5, 11)),
    Some((5, 11)),
    Some((5, 6)),
    Some((5, 6)),
    Some((5, 15)),
    Some((5, 15)),
    Some((5, 15)),
    Some((3, 7)),
    Some((3, 7)),
    Some((5, 5)),
    Some((5, 11)),
    Some((4, 7)),
    Some((7, 12)),
    Some((6, 15)),
    Some((6, 12)),
    Some((6, 15)),
    Some((7, 9)),
    Some((10, 10)),
    Some((7, 9)),
    Some((7, 7)),
    Some((9, 9)),
    Some((9, 9)),
];

/// The substitutions of FM's substitution rule `rule`; `Err` for a number that is not a rule of FM's.
fn subs_rules(rule: u8) -> Result<Option<SubsRules>, ()> {
    let entry = SUBS_RULES.get(usize::from(rule)).ok_or(())?;
    Ok(entry.map(|(allowed, named)| SubsRules { allowed, named }))
}

/// A rule of a competition: its code, its value's type and the first four bytes of its value.
type RuleNode = (u32, u64, u32);

/// The database's record of a match technology, where it sets one: where it is, and its bytes.
type TechnologyRecord = Option<(u64, Vec<u8>)>;

/// The byte of a competition that has no substitution rule of its own: its matches play by their stage's.
pub(crate) const NO_SUBS_RULE: u8 = 0xFF;

/// The substitution rules a competition can be given, each with the stoppages it keeps the substitutions to: FM's
/// plain "N from M" rules, one for each pair of numbers, then its rules that allow them in three stoppages only. The
/// other rules of FM's add conditions its text for them was not read for, and are not offered.
pub(crate) const SUBS_CHOICES: [(u8, Option<u8>); 54] = [
    (2, None),
    (6, None),
    (1, None),
    (7, None),
    (0, None),
    (10, None),
    (41, None),
    (25, None),
    (8, None),
    (21, None),
    (26, None),
    (50, None),
    (23, None),
    (72, None),
    (20, None),
    (16, None),
    (17, None),
    (66, None),
    (64, None),
    (48, None),
    (74, None),
    (30, None),
    (24, None),
    (46, None),
    (33, None),
    (84, None),
    (9, None),
    (47, None),
    (35, None),
    (36, None),
    (89, None),
    (37, None),
    (86, None),
    (65, None),
    (38, None),
    (39, None),
    (40, None),
    (18, None),
    (77, Some(3)),
    (54, Some(3)),
    (78, Some(3)),
    (71, Some(3)),
    (56, Some(3)),
    (58, Some(3)),
    (59, Some(3)),
    (69, Some(3)),
    (61, Some(3)),
    (73, Some(3)),
    (83, Some(3)),
    (82, Some(3)),
    (88, Some(3)),
    (85, Some(3)),
    (81, Some(3)),
    (90, Some(3)),
];

/// The substitutions a running season plays by: those of its stages where every stage made so far is a league stage
/// and they all agree. A season with a cup or group stage has none here, as theirs are not read.
fn season_subs(stages: &[SeasonStage]) -> Option<SubsRules> {
    let first = stages.first()?.subs?;
    stages.iter().all(|stage| stage.kind == "LEAGUE_STAGE" && stage.subs == Some(first)).then_some(first)
}

/// The `sicomps` class `name` without its namespace, where it ends in `suffix`: "LEAGUE_STAGE" from MSVC's
/// `.?AVLEAGUE_STAGE@sicomps@@` and from the Itanium ABI's `N7sicomps12LEAGUE_STAGEE`.
fn sicomps_class(name: &str, suffix: &str) -> Option<String> {
    let class = match name.strip_prefix(".?AV") {
        Some(msvc) => msvc.strip_suffix("@sicomps@@")?,
        None => name.strip_prefix("N7sicomps")?.strip_suffix('E')?.trim_start_matches(|c: char| c.is_ascii_digit()),
    };
    (class.ends_with(suffix) && class.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')).then(|| class.to_owned())
}

/// The key of a rule entry for FM's code `code`: the code's letters, first letter highest, in the low 32 bits.
fn rule_code(code: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*code)
}

impl Listed for CompetitionSummary {
    fn uid(&self) -> u32 {
        self.uid
    }

    fn names(&self) -> String {
        match &self.short_name {
            Some(short) => format!("{} {short}", self.name),
            None => self.name.clone(),
        }
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn rank(&self) -> i32 {
        i32::from(self.reputation)
    }
}

/// One award, as the awards list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AwardSummary {
    pub uid: u32,
    pub name: String,
    /// The competition it is given in; none for a nation's or the world's award.
    pub competition: Option<String>,
    pub competition_uid: Option<u32>,
    pub nation: Option<String>,
    pub nation_uid: Option<u32>,
    pub continent: Option<String>,
    /// 0 to 20.
    pub prestige: u8,
    /// How often it is given: 1 weekly, 2 monthly, 3 each season, 4 at the end of the competition, 5 each calendar
    /// year, 6 each year, 7 each round; other codes are not named yet.
    pub period: u8,
    /// Whether it is a women's award.
    pub women: bool,
    /// Who gets it: 1 a player, 2 a manager, 7 a team of players; other codes are not named yet.
    pub recipients: u8,
    pub goalkeepers_only: bool,
    /// The oldest a winner may be; none when any age may win.
    pub max_age: Option<u8>,
    /// The youngest a winner may be; none when any age may win.
    pub min_age: Option<u8>,
    /// The share of the games a winner must have played, in percent; none where the build does not place it.
    pub min_games: Option<u8>,
    /// Whether the game gives the award in this save. One it does not give keeps its settings unread.
    pub given: bool,
    #[serde(skip)]
    pub address: u64,
}

impl Listed for AwardSummary {
    fn uid(&self) -> u32 {
        self.uid
    }

    fn names(&self) -> String {
        match &self.competition {
            Some(competition) => format!("{} {competition}", self.name),
            None => self.name.clone(),
        }
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn rank(&self) -> i32 {
        i32::from(self.prestige)
    }
}

/// The objects of the database table whose static pointer is `slot` bytes into the game plugin, each read as `size`
/// bytes: those whose index is their place in the table, all of class `class`. Empty when the table is not there or
/// is not of that class. Only reads memory.
pub(crate) fn table_rows(
    session: &Session,
    slot: u64,
    items: u64,
    class: &str,
    index_at: u64,
    size: u64,
) -> Result<Vec<(u64, Vec<u8>)>, MoveError> {
    let process = &session.process;
    let Some(table) = process.read_u64(session.plugin.base + slot).ok().filter(|&t| is_user_pointer(t)) else {
        return Ok(Vec::new());
    };
    let Some(vector) = process.read_u64(table + items).ok().filter(|&v| is_user_pointer(v)) else {
        return Ok(Vec::new());
    };
    let Some(list) = PointerList::read_up_to(process, vector, MOST_ROWS)? else {
        return Ok(Vec::new());
    };
    let pointers = list.elements(process)?;
    let Some(&first) = pointers.first() else {
        return Ok(Vec::new());
    };
    if !is_user_pointer(first) || class_of(process, &session.plugin, first).as_deref() != Some(class) {
        return Ok(Vec::new());
    }
    let vtable = process.read_u64(first)?;
    let mut rows = Vec::with_capacity(pointers.len());
    for (index, pointer) in pointers.into_iter().enumerate() {
        if !is_user_pointer(pointer) {
            continue;
        }
        let bytes = process.read_bytes(pointer, size as usize)?;
        let word = |at: u64| u64::from_le_bytes(bytes[at as usize..at as usize + 8].try_into().expect("8 bytes"));
        let own_index = u32::from_le_bytes(bytes[index_at as usize..index_at as usize + 4].try_into().expect("4"));
        // Every row is of one class and knows its place: anything else means the table is not what the profile says.
        if word(0) != vtable || own_index as usize != index {
            return Ok(Vec::new());
        }
        rows.push((pointer, bytes));
    }
    Ok(rows)
}

/// The name of a place (a nation or continent) at `place`: an FM string at `name` bytes into it.
fn place_name(process: &Process, place: u64, name: u64) -> Option<String> {
    is_user_pointer(place).then(|| read_fm_string(process, process.read_u64(place + name).ok()?)).flatten()
}

impl Session {
    /// Every competition. Empty where this build's profile or layout does not place them, or the table does not check
    /// out. Only reads memory.
    pub fn competitions(&self) -> Result<Vec<CompetitionSummary>, MoveError> {
        let (Some(c), Some(slot)) =
            (self.layout.competition.as_ref(), self.profile.as_ref().and_then(|p| p.competitions))
        else {
            return Ok(Vec::new());
        };
        let rows = table_rows(self, slot, c.table_items, &c.class, c.index, c.size)?;
        let (mut nations, mut continents) = (Memo::default(), Memo::default());
        let mut competitions = Vec::with_capacity(rows.len());
        for (pointer, bytes) in rows {
            let u16_at = |at: u64| u16::from_le_bytes([bytes[at as usize], bytes[at as usize + 1]]);
            let u64_at = |at: u64| u64::from_le_bytes(bytes[at as usize..at as usize + 8].try_into().expect("8 bytes"));
            let uid = u32::from_le_bytes(bytes[c.uid as usize..c.uid as usize + 4].try_into().expect("4 bytes"));
            let index = u32::from_le_bytes(bytes[c.index as usize..c.index as usize + 4].try_into().expect("4 bytes"));
            // The table ends with a placeholder that has no name.
            let Some(name) = read_fm_string(&self.process, u64_at(c.name)).filter(|name| !name.trim().is_empty())
            else {
                continue;
            };
            let (nation, continent) = (u64_at(c.nation), u64_at(c.continent));
            competitions.push(CompetitionSummary {
                uid,
                index,
                name,
                short_name: read_fm_string(&self.process, u64_at(c.short_name)).filter(|s| !s.trim().is_empty()),
                nation: nations.get(nation, |nation| nation_name(&self.process, &self.layout, nation)),
                nation_uid: is_user_pointer(nation).then(|| nation_uid(&self.process, &self.layout, nation)).flatten(),
                continent: continents.get(continent, |continent| place_name(&self.process, continent, c.place_name)),
                reputation: u16_at(c.reputation),
                women: bytes[c.women as usize] != 0,
                address: pointer,
                nation_address: nation,
            });
        }
        Ok(competitions)
    }

    /// The rules of `competition` that FM keeps as plain numbers and yes-or-no values, in the order of [`RULES`];
    /// `None` where the layout does not place them or the rule data does not check out. The substitutions are those
    /// of the running season where its stages give them, as that is what its matches play by. Last come whether its
    /// matches have a video referee and goal-line technology, where the database decides that. Only reads memory.
    pub fn competition_rules(
        &self,
        competition: &CompetitionSummary,
    ) -> Result<Option<Vec<CompetitionRule>>, MoveError> {
        let Some(nodes) = self.rule_nodes(competition.address, competition.uid)? else {
            return Ok(None);
        };
        let node = |code: &[u8; 4]| nodes.iter().find(|&&(at, ..)| at == rule_code(code)).copied();
        // FM's value types are objects of its own, found where they are this run: every competition holds its year,
        // year interval and base year as numbers and says whether it is inactive and whether it is a league as yes or
        // no.
        let Some((_, number, year)) = node(b"year") else {
            return Ok(None);
        };
        if !(1900..=2100).contains(&year)
            || [b"ygap", b"bsyr"].iter().any(|code| node(code).map(|n| n.1) != Some(number))
        {
            return Ok(None);
        }
        let flag = [b"inac", b"ilgf", b"cita"].iter().find_map(|code| node(code)).map(|n| n.1).filter(|&f| f != number);
        // A competition with a substitution rule of its own has every match play by it, whatever its stages say.
        let own = match self.layout.competition.as_ref().and_then(|c| c.subs_override) {
            Some(at) => subs_rules(self.process.read_bytes(competition.address + at, 1)?[0]).ok().flatten(),
            None => None,
        };
        let season = own.or(self.season_stages(competition)?.as_deref().and_then(season_subs));
        // Whether its matches have a video referee and goal-line technology, where the database decides it.
        let mut technology = Vec::new();
        for (key, which) in [("uses_var", Technology::Var), ("uses_goal_line", Technology::GoalLine)] {
            if let Some(set) = self.technology(competition.address, competition.uid, which)? {
                let on = set.is_some_and(|(_, kind)| which.on(kind));
                technology.push(CompetitionRule { key, value: RuleValue::Flag(on) });
            }
        }
        Ok(Some(
            RULES
                .iter()
                .filter_map(|&(code, key, is_flag)| {
                    let played = season.and_then(|subs| match key {
                        "subs_allowed" => Some(subs.allowed),
                        "max_subs" => Some(subs.named),
                        _ => None,
                    });
                    if let Some(played) = played {
                        return Some(CompetitionRule { key, value: RuleValue::Number(u32::from(played)) });
                    }
                    let (_, kind, value) = node(code)?;
                    let value = if is_flag {
                        (Some(kind) == flag && value & 0xFF <= 1).then_some(RuleValue::Flag(value & 0xFF == 1))?
                    } else {
                        // FM's "none" is all bits set.
                        (kind == number && value != u32::MAX).then_some(RuleValue::Number(value))?
                    };
                    Some(CompetitionRule { key, value })
                })
                .chain(technology)
                .collect(),
        ))
    }

    /// Each rule of the competition at `address`: its code, its value's type and the first four bytes of its value.
    /// `None` where the layout does not place the rules, the competition has no loaded rule data or it does not
    /// check out.
    fn rule_nodes(&self, address: u64, uid: u32) -> Result<Option<Vec<RuleNode>>, MoveError> {
        let Some(c) = self.layout.competition.as_ref() else {
            return Ok(None);
        };
        let (Some(actual), Some(rules)) = (c.actual, c.rules) else {
            return Ok(None);
        };
        if !is_user_pointer(address)
            || self.process.read_u32(address + c.uid).ok() != Some(uid)
            || class_of(&self.process, &self.plugin, address).as_deref() != Some(c.class.as_str())
        {
            return Err(MoveError::Changed { address });
        }
        let actual = self.process.read_u64(address + actual)?;
        if !is_user_pointer(actual) {
            return Ok(None);
        }
        let header = self.process.read_bytes(actual + rules, 16)?;
        let begin = u64::from_le_bytes(header[0..8].try_into().expect("8 bytes"));
        let end = u64::from_le_bytes(header[8..16].try_into().expect("8 bytes"));
        let size = end.wrapping_sub(begin);
        if !is_user_pointer(begin) || end < begin || size % 16 != 0 || size / 16 > MOST_RULES {
            return Ok(None);
        }
        let entries = self.process.read_bytes(begin, size as usize)?;
        let mut nodes = Vec::with_capacity(entries.len() / 16);
        for entry in entries.as_chunks::<16>().0 {
            let code = u32::from_le_bytes(entry[0..4].try_into().expect("4 bytes"));
            let node = u64::from_le_bytes(entry[8..16].try_into().expect("8 bytes"));
            if !is_user_pointer(node) {
                return Ok(None);
            }
            let bytes = self.process.read_bytes(node, 12)?;
            let kind = u64::from_le_bytes(bytes[0..8].try_into().expect("8 bytes"));
            nodes.push((code, kind, u32::from_le_bytes(bytes[8..12].try_into().expect("4 bytes"))));
        }
        Ok(Some(nodes))
    }

    /// The loaded rule data of the competition at `address` with the UID `uid`, where this build can give it a
    /// substitution rule of its own: the layout places the rule, the game's routine for it can be run and the
    /// competition is played in this save. Only reads memory.
    pub(crate) fn subs_target(&self, address: u64, uid: u32) -> Result<Option<u64>, MoveError> {
        let Some(c) = self.layout.competition.as_ref() else {
            return Ok(None);
        };
        let (Some(actual), Some(_)) = (c.actual, c.subs_override) else {
            return Ok(None);
        };
        if self.game_function(|calls| calls.set_substitutions).is_err() {
            return Ok(None);
        }
        if !is_user_pointer(address)
            || self.process.read_u32(address + c.uid).ok() != Some(uid)
            || class_of(&self.process, &self.plugin, address).as_deref() != Some(c.class.as_str())
        {
            return Err(MoveError::Changed { address });
        }
        let actual = self.process.read_u64(address + actual)?;
        Ok(is_user_pointer(actual).then_some(actual))
    }

    /// Has the game give every match the competition has yet to play the substitution rule `rule`, or its stage's
    /// own for [`NO_SUBS_RULE`], and drop the selections the two teams made under the old one. The game does this
    /// itself where a rule changes mid-season; the competition's own byte is written apart from it.
    pub(crate) fn set_substitutions(&self, address: u64, uid: u32, rule: u8) -> Result<(), MoveError> {
        let actual = self.subs_target(address, uid)?.ok_or(MoveError::CallUnavailable)?;
        let function = self.game_function(|calls| calls.set_substitutions)?;
        // The rule is a signed number to the game: -1 for none.
        let rule = i64::from(rule as i8) as u64;
        let mut program = Program::new();
        program.push(Step::new(function, &[Arg::value(0), Arg::value(actual), Arg::value(rule)]));
        self.call_game(&program)?;
        Ok(())
    }

    /// What the database says of `technology` for the competition at `address` with the UID `uid`: the record that
    /// sets it and its kind, or `Some(None)` where the database sets none. `None` where that does not decide what a
    /// match gets: the layout does not place it, the competition is not played in this save, a record does not
    /// check out, or the competition's own rules say which matches have it ("VRrl"; "DBVR" has the game leave the
    /// video referee's record out), which the game asks before the record unless the video referee's record says not
    /// to. Only reads memory.
    pub(crate) fn technology(
        &self,
        address: u64,
        uid: u32,
        technology: Technology,
    ) -> Result<Option<Option<(u64, u8)>>, MoveError> {
        let Some(t) = self.layout.competition.as_ref().and_then(|c| c.technology.as_ref()) else {
            return Ok(None);
        };
        let Some(nodes) = self.rule_nodes(address, uid)? else {
            return Ok(None);
        };
        // `None` for a record that does not check out, `Some(None)` where the database sets none.
        let record = |at: u64| -> Result<Option<TechnologyRecord>, MoveError> {
            let pointer = self.process.read_u64(address + at)?;
            if pointer == 0 {
                return Ok(Some(None));
            }
            if !is_user_pointer(pointer) {
                return Ok(None);
            }
            let bytes = self.process.read_bytes(pointer, t.size as usize)?;
            Ok(technology_fits(&bytes, t).then_some(Some((pointer, bytes))))
        };
        let Some(var) = record(t.var)? else {
            return Ok(None);
        };
        let has = |code: &[u8; 4]| nodes.iter().any(|&(at, ..)| at == rule_code(code));
        let by_record = var.as_ref().is_some_and(|(_, bytes)| bytes[t.by_record as usize] == 1);
        if !by_record && (has(b"VRrl") || (technology == Technology::Var && has(b"DBVR"))) {
            return Ok(None);
        }
        let found = match technology {
            Technology::Var => Some(var),
            Technology::GoalLine => record(t.goal_line)?,
        };
        Ok(found.map(|record| record.map(|(pointer, bytes)| (pointer, bytes[t.kind as usize]))))
    }

    /// The stages of `competition`'s running season, in the game's order; `None` where the layout does not place
    /// them or they do not check out: every stage must be a stage of the game's that points back at the competition,
    /// with settings of the game's. Only reads memory.
    pub fn season_stages(&self, competition: &CompetitionSummary) -> Result<Option<Vec<SeasonStage>>, MoveError> {
        let Some(c) = self.layout.competition.as_ref() else {
            return Ok(None);
        };
        let (Some(actual), Some(season)) = (c.actual, c.season.as_ref()) else {
            return Ok(None);
        };
        let address = competition.address;
        if !is_user_pointer(address)
            || self.process.read_u32(address + c.uid).ok() != Some(competition.uid)
            || class_of(&self.process, &self.plugin, address).as_deref() != Some(c.class.as_str())
        {
            return Err(MoveError::Changed { address });
        }
        let actual = self.process.read_u64(address + actual)?;
        if !is_user_pointer(actual) {
            return Ok(None);
        }
        let header = self.process.read_bytes(actual + season.stages, 16)?;
        let begin = u64::from_le_bytes(header[0..8].try_into().expect("8 bytes"));
        let end = u64::from_le_bytes(header[8..16].try_into().expect("8 bytes"));
        let size = end.wrapping_sub(begin);
        if size == 0 {
            return Ok(Some(Vec::new()));
        }
        if !is_user_pointer(begin) || end < begin || size % 8 != 0 || size / 8 > MOST_STAGES {
            return Ok(None);
        }
        let class = |object: u64, suffix: &str| {
            class_of(&self.process, &self.plugin, object).and_then(|name| sicomps_class(&name, suffix))
        };
        let mut stages = Vec::with_capacity((size / 8) as usize);
        for pointer in self.process.read_bytes(begin, size as usize)?.as_chunks::<8>().0 {
            let stage = u64::from_le_bytes(*pointer);
            // A stage the season has not made yet.
            if stage == 0 {
                continue;
            }
            if !is_user_pointer(stage) {
                return Ok(None);
            }
            let Some(kind) = class(stage, "_STAGE") else {
                return Ok(None);
            };
            if self.process.read_u64(stage + season.competition)? != address {
                return Ok(None);
            }
            let subs = if kind == "LEAGUE_STAGE" {
                let settings = self.process.read_u64(stage + season.league_settings)?;
                if !is_user_pointer(settings) || class(settings, "_SETTINGS").as_deref() != Some("LEAGUE_SETTINGS") {
                    return Ok(None);
                }
                let Ok(subs) = subs_rules(self.process.read_bytes(settings + season.subs_rules, 1)?[0]) else {
                    return Ok(None);
                };
                subs
            } else {
                None
            };
            stages.push(SeasonStage { kind, subs });
        }
        Ok(Some(stages))
    }

    /// Every award. Empty where this build's profile or layout does not place them, or the table does not check out.
    /// Only reads memory.
    pub fn awards(&self) -> Result<Vec<AwardSummary>, MoveError> {
        let (Some(a), Some(c), Some(slot)) = (
            self.layout.award.as_ref(),
            self.layout.competition.as_ref(),
            self.profile.as_ref().and_then(|p| p.awards),
        ) else {
            return Ok(Vec::new());
        };
        let rows = table_rows(self, slot, a.table_items, &a.class, a.index, a.size)?;
        let (mut nations, mut continents, mut competitions) = (Memo::default(), Memo::default(), Memo::default());
        let mut awards = Vec::with_capacity(rows.len());
        for (address, bytes) in rows {
            let u64_at = |at: u64| u64::from_le_bytes(bytes[at as usize..at as usize + 8].try_into().expect("8 bytes"));
            let uid = u32::from_le_bytes(bytes[a.uid as usize..a.uid as usize + 4].try_into().expect("4 bytes"));
            let Some(name) = read_fm_string(&self.process, u64_at(a.name)).filter(|name| !name.trim().is_empty())
            else {
                continue;
            };
            let (nation, continent, competition) = (u64_at(a.nation), u64_at(a.continent), u64_at(a.competition));
            let competition = is_user_pointer(competition).then_some(competition);
            let max_age = bytes[a.max_age as usize];
            awards.push(AwardSummary {
                uid,
                name,
                competition: competition.and_then(|comp| {
                    competitions
                        .get(comp, |comp| read_fm_string(&self.process, self.process.read_u64(comp + c.name).ok()?))
                }),
                competition_uid: competition.and_then(|comp| self.process.read_u32(comp + c.uid).ok()),
                nation: nations.get(nation, |nation| nation_name(&self.process, &self.layout, nation)),
                nation_uid: is_user_pointer(nation).then(|| nation_uid(&self.process, &self.layout, nation)).flatten(),
                continent: continents.get(continent, |continent| place_name(&self.process, continent, c.place_name)),
                prestige: bytes[a.prestige as usize],
                period: bytes[a.period as usize],
                women: bytes[a.women as usize] == 1,
                recipients: bytes[a.recipients as usize],
                goalkeepers_only: bytes[a.goalkeepers_only as usize] == 1,
                max_age: (max_age != 0 && max_age != 0xFF).then_some(max_age),
                min_age: a.min_age.map(|at| bytes[at as usize]).filter(|&age| age != 0 && age != 0xFF),
                min_games: a.min_games.map(|at| bytes[at as usize]),
                given: a.live.is_some_and(|at| self.award_given(address, u64_at(at))),
                address,
            });
        }
        Ok(awards)
    }

    /// Whether `live`, read from the award at `award`, is the record of an award the game gives in this save: it
    /// points back at the award.
    pub(crate) fn award_given(&self, award: u64, live: u64) -> bool {
        is_user_pointer(live) && self.process.read_u64(live + 8).ok() == Some(award)
    }

    /// Every nation in the game's table of them, whether anyone in the save is from it or not. Empty where this
    /// build's profile or layout does not place the table, or the table does not check out. Only reads memory.
    pub fn nation_table(&self) -> Result<Vec<Nation>, MoveError> {
        let (Some(t), Some(slot)) = (self.layout.nation_table.as_ref(), self.profile.as_ref().and_then(|p| p.nations))
        else {
            return Ok(Vec::new());
        };
        let n = &self.layout.nation;
        let size = t.size.max(n.uid + 4).max(n.name + 8);
        let rows = table_rows(self, slot, t.table_items, &t.class, t.index, size)?;
        Ok(rows
            .into_iter()
            .filter_map(|(address, bytes)| {
                let uid = u32::from_le_bytes(bytes[n.uid as usize..n.uid as usize + 4].try_into().expect("4 bytes"));
                let name = u64::from_le_bytes(bytes[n.name as usize..n.name as usize + 8].try_into().expect("8 bytes"));
                let name = read_fm_string(&self.process, name).filter(|name| !name.trim().is_empty())?;
                Some(Nation { address, uid: Some(uid), name })
            })
            .collect())
    }

    /// Every stadium in the game's table of them, as its address and its bytes up to the last field of
    /// [`StadiumLayout`](crate::profile::StadiumLayout). Empty where this build's profile or layout does not place the
    /// table, or the table does not check out. Only reads memory.
    pub fn stadium_table(&self) -> Result<Vec<(u64, Vec<u8>)>, MoveError> {
        let (Some(t), Some(s), Some(slot)) = (
            self.layout.stadium_table.as_ref(),
            self.layout.stadium.as_ref(),
            self.profile.as_ref().and_then(|p| p.stadiums),
        ) else {
            return Ok(Vec::new());
        };
        table_rows(self, slot, t.table_items, &t.class, t.index, t.size.max(s.end()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_codes_read_as_fm_stores_them() {
        // The Premier League's entry for its year has the key 0x79656172, "year" from its highest byte down.
        assert_eq!(rule_code(b"year"), 0x7965_6172);
        assert_eq!(rule_code(b"MxFp"), 0x4D78_4670);
        // Every rule is named once.
        let mut keys: Vec<&str> = RULES.iter().map(|&(_, key, _)| key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), RULES.len());
    }

    #[test]
    fn stage_classes_read_on_both_platforms() {
        assert_eq!(sicomps_class(".?AVLEAGUE_STAGE@sicomps@@", "_STAGE").as_deref(), Some("LEAGUE_STAGE"));
        assert_eq!(sicomps_class("N7sicomps12LEAGUE_STAGEE", "_STAGE").as_deref(), Some("LEAGUE_STAGE"));
        assert_eq!(sicomps_class("N7sicomps12CUP_SETTINGSE", "_SETTINGS").as_deref(), Some("CUP_SETTINGS"));
        // Another namespace, another kind of class, and a class that only holds the word.
        assert_eq!(sicomps_class(".?AVCOMP@db@@", "_STAGE"), None);
        assert_eq!(sicomps_class(".?AVLEAGUE_SETTINGS@sicomps@@", "_STAGE"), None);
        assert_eq!(sicomps_class(".?AVCUP_STAGE_RULES_HELPER@sicomps@@", "_STAGE"), None);
    }

    #[test]
    fn a_season_gives_its_substitutions_where_its_league_stages_agree() {
        let stage = |kind: &str, subs: Option<(u8, u8)>| SeasonStage {
            kind: kind.to_owned(),
            subs: subs.map(|(allowed, named)| SubsRules { allowed, named }),
        };
        let league = |subs| stage("LEAGUE_STAGE", Some(subs));
        assert_eq!(season_subs(&[league((5, 9))]), Some(SubsRules { allowed: 5, named: 9 }));
        assert_eq!(season_subs(&[league((5, 12)), league((5, 12))]), Some(SubsRules { allowed: 5, named: 12 }));
        assert_eq!(season_subs(&[]), None);
        assert_eq!(season_subs(&[league((5, 9)), league((5, 7))]), None);
        // A qualifying competition's table of second-placed teams is a league stage of its own.
        assert_eq!(season_subs(&[stage("GROUP_STAGE", None), league((3, 7))]), None);
        assert_eq!(season_subs(&[league((5, 9)), stage("CUP_STAGE", None)]), None);
        assert_eq!(season_subs(&[stage("LEAGUE_STAGE", None)]), None);
    }

    #[test]
    fn a_substitution_rule_gives_its_numbers() {
        // FM's "5 subs can be used in 3 stoppages, from a maximum of 9 named".
        assert_eq!(subs_rules(58), Ok(Some(SubsRules { allowed: 5, named: 9 })));
        assert_eq!(subs_rules(0), Ok(Some(SubsRules { allowed: 3, named: 7 })));
        // A rule worded by the match, and a number past FM's last rule.
        assert_eq!(subs_rules(28), Ok(None));
        assert_eq!(subs_rules(91), Err(()));
        assert!(SUBS_RULES.iter().flatten().all(|&(allowed, named)| allowed <= named && named <= 15));
        // Every rule on offer has numbers, and no two say the same thing.
        let mut offered: Vec<_> =
            SUBS_CHOICES.iter().map(|&(rule, stoppages)| (subs_rules(rule).unwrap().unwrap(), stoppages)).collect();
        assert_eq!(offered[16], (SubsRules { allowed: 5, named: 9 }, None));
        assert!(SUBS_CHOICES.contains(&(58, Some(3))));
        offered.sort_by_key(|&(subs, stoppages)| (subs.allowed, subs.named, stoppages));
        offered.dedup();
        assert_eq!(offered.len(), SUBS_CHOICES.len());
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn the_macos_layout_places_the_rules() {
        let layout = crate::layout_for(27).expect("FM27 layout");
        if let Some(c) = layout.competition.as_ref() {
            assert_eq!((c.actual, c.rules), (Some(0xB0), Some(0x50)));
            assert!(c.actual.is_some_and(|actual| actual + 8 <= c.size));
        }
    }
}
