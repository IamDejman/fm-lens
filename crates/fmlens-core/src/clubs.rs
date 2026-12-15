use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};

use fmlens_mem::{Module, Process, is_user_pointer};
use serde::{Deserialize, Serialize};

use crate::calibrate::ArrayRef;
use crate::date::FmDate;
use crate::index::{Listed, SearchIndex};
use crate::players::{nation_name, nation_uid};
use crate::profile::{ClubDebtsLayout, ClubFinanceLayout, Layout, StadiumLayout};
use crate::relations::Related;
use crate::text::{Memo, read_fm_string};

/// Supporter-mix percentages in the order FM stores them.
/// How a club is owned, by the code FM keeps less one (0 is not set), in the order of FM's own list. Read against
/// clubs of each kind on Steam 26577676.
pub const OWNERSHIP: [&str; 8] = [
    "private",
    "public",
    "members_elections",
    "members",
    "consortium_private",
    "consortium_public",
    "members_elections_public",
    "members_public",
];

/// A club's benefactor by the code FM keeps less one (0 is none), as FM's own data names them: one who gives the
/// club money to spend, one who keeps it strong at its level, and one who covers its losses at the season's end.
pub const BENEFACTORS: [&str; 3] = ["foreground", "background", "underwriter"];

/// A club's sources of income as FM's Income page orders them, each with its step in i32s from gate receipts.
/// Investments, affiliate club and solidarity payments are not placed.
pub const INCOME_SOURCES: [(&str, u64); 14] = [
    ("gate_receipts", 0),
    ("season_tickets", 2),
    ("tv", 14),
    ("merchandising", 5),
    ("players_sold", 6),
    ("prize_money", 13),
    ("interest", 3),
    ("sponsorship", 7),
    ("match_day", 8),
    ("grants", 11),
    ("fundraising", 9),
    ("other", 1),
    ("corporate", 15),
    ("loans", 17),
];

/// Bytes one period of income takes from its gate receipts.
pub(crate) const INCOME_SPAN: u64 = 18 * 4;

pub const SUPPORTER_MIX: [&str; 6] = ["hardcore", "core", "family", "fair_weather", "casual", "other"];

/// Supporter traits (1–20) in the order FM stores them.
pub const SUPPORTER_TRAITS: [&str; 6] = ["loyalty", "passion", "patience", "affluence", "temperament", "expectations"];

/// The fields shown in club lists.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClubSummary {
    pub uid: u32,
    /// Full name, e.g. "Tottenham Hotspur".
    pub name: String,
    pub short_name: Option<String>,
    /// A women's club.
    pub women: bool,
    /// 0–10000, from the senior team.
    pub reputation: Option<u16>,
    pub founded: Option<u16>,
    /// The nation the club is from; none where the layout does not place it.
    pub nation: Option<String>,
    /// The nation's UID, e.g. for its flag.
    pub nation_uid: Option<u32>,
    #[serde(skip)]
    pub address: u64,
    /// The game's own index of the club, which its screens link to: the u32 before the UID.
    #[serde(skip)]
    pub index: u32,
}

impl Listed for ClubSummary {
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
        self.reputation.map_or(-1, i32::from)
    }
}

pub type ClubIndex = SearchIndex<ClubSummary>;

/// Reads every club. Entries without a name (a few special records share the array)
/// are skipped. Only reads memory.
pub fn read_clubs(
    process: &Process,
    module: &Module,
    array: &ArrayRef,
    layout: &Layout,
) -> fmlens_mem::Result<Vec<ClubSummary>> {
    let c = &layout.club;
    let (begin, count) = array.locate(process, module)?;
    let pointers = process.read_bytes(begin, (count * 8) as usize)?;
    let mut buf = vec![0u8; c.end() as usize];
    // Many clubs share a nation; resolve each pointer once.
    let mut nations = Memo::default();
    let mut nation_uids: HashMap<u64, Option<u32>> = HashMap::new();

    let mut clubs = Vec::with_capacity(count as usize);
    for chunk in pointers.as_chunks::<8>().0 {
        let object = u64::from_le_bytes(*chunk);
        if !is_user_pointer(object) || process.read_into(object, &mut buf).is_err() {
            continue;
        }
        let u64_at =
            |offset: u64| u64::from_le_bytes(buf[offset as usize..offset as usize + 8].try_into().expect("8 bytes"));
        let Some(name) = read_fm_string(process, u64_at(c.name)) else {
            continue;
        };
        let info = u64_at(c.info);
        // `plays_in` holds the club's own nation (Cardiff City: Wales), `nation` the one whose league it plays in.
        let nation_address = [c.plays_in, c.nation]
            .into_iter()
            .flatten()
            .map(u64_at)
            .find(|&nation| is_user_pointer(nation))
            .unwrap_or(0);
        let nation = nations.get(nation_address, |nation| nation_name(process, layout, nation));
        let nation_uid =
            *nation_uids.entry(nation_address).or_insert_with(|| nation_uid(process, layout, nation_address));
        clubs.push(ClubSummary {
            uid: u32::from_le_bytes(buf[c.uid as usize..c.uid as usize + 4].try_into().expect("4 bytes")),
            name,
            short_name: read_fm_string(process, u64_at(c.short_name)),
            women: buf[c.women as usize] == 1,
            reputation: senior_team(process, u64_at(c.teams))
                .and_then(|team| read_u16(process, team + layout.team.reputation)),
            founded: is_user_pointer(info)
                .then(|| read_u16(process, info + layout.club_info.founded))
                .flatten()
                .filter(|&year| year > 1800),
            nation_uid: nation.as_ref().and(nation_uid),
            nation,
            address: object,
            index: u32::from_le_bytes(buf[c.uid as usize - 4..c.uid as usize].try_into().expect("4 bytes")),
        });
    }
    Ok(clubs)
}

/// The first of a club's teams, which is its senior team.
fn senior_team(process: &Process, teams: u64) -> Option<u64> {
    if !is_user_pointer(teams) {
        return None;
    }
    process.read_u64(teams).ok().filter(|&team| is_user_pointer(team))
}

fn read_u16(process: &Process, addr: u64) -> Option<u16> {
    let bytes = process.read_bytes(addr, 2).ok()?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// Everything the club profile shows.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClubDetails {
    #[serde(flatten)]
    pub summary: ClubSummary,
    pub season_tickets: Option<u32>,
    pub social_media: Option<u32>,
    /// Supporter-mix percentages by [`SUPPORTER_MIX`] key; empty when unknown.
    pub supporter_mix: BTreeMap<&'static str, u8>,
    /// Supporter traits (1–20) by [`SUPPORTER_TRAITS`] key; empty when unknown.
    pub supporter_traits: BTreeMap<&'static str, u8>,
    /// training, youth_facilities, youth_coaching, youth_recruitment and, with full
    /// finances, corporate (1–20).
    pub facilities: BTreeMap<&'static str, u8>,
    /// How the club is owned, a code of [`OWNERSHIP`]; none where the layout does not place it. Read-only.
    pub ownership: Option<u8>,
    /// The club's benefactor: 0 none, else a code of [`BENEFACTORS`] or one FM Lens has no name for. None without
    /// the full finance record or where the layout does not place it.
    pub benefactor: Option<u8>,
    /// Only clubs with the full finance record have these.
    pub finances: Option<Finances>,
    /// What the club earned by source, in the order of [`INCOME_SOURCES`]; empty where the layout does not place it
    /// or the club has no finance record. Read-only.
    pub income: Vec<Income>,
    /// Contract figures, separate from income received. None for unavailable or invalid lists.
    #[serde(default)]
    pub sponsorships: Option<Vec<Sponsorship>>,
    /// Loan agreements, not the current outstanding balance or transfer debt.
    pub loans: Option<Vec<ClubLoan>>,
    pub staff_places: Option<Vec<crate::StaffPlace>>,
    pub vision: Option<Vec<crate::VisionTarget>>,
    /// The kinds of policy the game's add action can give the vision now: those its plan holds no objective of.
    #[serde(default)]
    pub vision_addable: Vec<u8>,
    pub board: Option<Vec<crate::BoardItem>>,
    /// The colours of its outfield kits; empty where the layout does not place them. Read-only.
    pub kits: Vec<KitPart>,
    /// Its loans and debts, in the game's order; none where the layout does not place them or the list does not
    /// check out, which is not the same as a club that owes nothing.
    pub debts: Option<Vec<Debt>>,
    /// The stadium the senior team plays at, when the layout knows where it is and it looks real.
    pub stadium: Option<Stadium>,
    /// Its rivals, strongest first (see [`crate::Session::club_rivals`]). Read-only.
    pub rivals: Vec<Related>,
    /// The clubs it has links with (see [`crate::Session::club_links`]). Read-only.
    pub links: Vec<crate::relations::Affiliation>,
}

/// A stadium's name and capacities, as stored.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stadium {
    pub name: Option<String>,
    pub capacity: u32,
    pub seating: u32,
    /// The capacity in use when it is limited; 0 when it is not.
    pub used: u32,
    /// The most it can be expanded to.
    pub expansion: u32,
    /// The club that owns it, when its owner is one of the clubs read (see [`stadium_owner`]). The reader of a club's
    /// profile leaves it out: whoever has the clubs fills it in from `owner_address`.
    pub owner: Option<StadiumClub>,
    /// What the stadium's owner field holds; 0 when it holds no pointer.
    #[serde(skip)]
    pub owner_address: u64,
}

/// The club at `address`, a stadium's owner field, as a row names it: one of `clubs`, or none. A stadium a council or
/// nobody owns, and an owner that is not a club the app read, have none.
pub fn stadium_owner<'a>(address: u64, clubs: impl IntoIterator<Item = &'a ClubSummary>) -> Option<StadiumClub> {
    if !is_user_pointer(address) {
        return None;
    }
    clubs.into_iter().find(|club| club.address == address).map(StadiumClub::of)
}

/// A club whose senior team plays at a stadium.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumClub {
    pub uid: u32,
    pub name: String,
    pub women: bool,
}

impl StadiumClub {
    fn of(club: &ClubSummary) -> Self {
        Self { uid: club.uid, name: club.name.clone(), women: club.women }
    }
}

/// One senior-team stadium, with every club whose senior team plays there. Read from the same layout as the club
/// profile.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StadiumSummary {
    /// Row id: the UID of the first of `clubs`, as a club plays at one stadium; for a stadium no club plays at, an id
    /// that is no club's and no other stadium's.
    pub uid: u32,
    /// Highest reputation first. Empty for a stadium no club's senior team plays at.
    pub clubs: Vec<StadiumClub>,
    pub name: Option<String>,
    pub capacity: u32,
    pub seating: u32,
    pub used: u32,
    pub expansion: u32,
    /// The club that owns it, when its owner is one of the clubs read.
    pub owner: Option<StadiumClub>,
}

impl StadiumSummary {
    /// The club the row is named after when the stadium has no name of its own.
    fn first_club(&self) -> &str {
        self.clubs.first().map_or("", |club| club.name.as_str())
    }
}

impl Listed for StadiumSummary {
    fn matches_uid(&self, uid: u32) -> bool {
        self.uid == uid || self.clubs.iter().any(|club| club.uid == uid)
    }

    fn uid(&self) -> u32 {
        self.uid
    }

    fn names(&self) -> String {
        self.name
            .iter()
            .map(String::as_str)
            .chain(self.clubs.iter().map(|club| club.name.as_str()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn display_name(&self) -> &str {
        self.name.as_deref().unwrap_or_else(|| self.first_club())
    }

    fn rank(&self) -> i32 {
        i32::try_from(self.capacity).unwrap_or(i32::MAX)
    }
}

/// Filters for the stadiums list. Unset fields match every stadium.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StadiumFilter {
    /// At least two senior clubs play at the same ground, regardless of ownership.
    pub shared_only: bool,
    /// `Some(true)` for the stadiums a women's club plays at, `Some(false)` for those a men's club plays at.
    pub women: Option<bool>,
    pub min_capacity: Option<u32>,
    pub max_capacity: Option<u32>,
}

impl StadiumFilter {
    pub fn matches(&self, stadium: &StadiumSummary) -> bool {
        (!self.shared_only || stadium.clubs.len() > 1)
            && self.women.is_none_or(|women| stadium.clubs.iter().any(|club| club.women == women))
            && self.min_capacity.is_none_or(|min| stadium.capacity >= min)
            && self.max_capacity.is_none_or(|max| stadium.capacity <= max)
    }
}

/// The largest capacity a stadium's fields are believed to hold; the biggest of the test save held 115,109.
const MOST_SEATS: u32 = 300_000;

/// Whether a stadium's bytes (from its start to [`StadiumLayout::end`]) look like a stadium's: capacities in range,
/// with no more seats than room.
pub(crate) fn stadium_looks_real(bytes: &[u8], s: &StadiumLayout) -> bool {
    let u32_at =
        |offset: u64| u32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
    let (capacity, seating) = (u32_at(s.capacity), u32_at(s.seating));
    capacity <= MOST_SEATS && seating <= capacity && u32_at(s.used) <= MOST_SEATS && u32_at(s.expansion) <= MOST_SEATS
}

/// The stadium the senior team of the club at `club` plays at, with its address, when the layout knows where it is
/// and it looks real.
pub(crate) fn club_stadium(process: &Process, layout: &Layout, club: u64) -> Option<(u64, Vec<u8>)> {
    let s = layout.stadium.as_ref()?;
    let teams = process.read_u64(club + layout.club.teams).ok().filter(|&p| is_user_pointer(p))?;
    let team = process.read_u64(teams).ok().filter(|&p| is_user_pointer(p))?;
    if process.read_u64(team + layout.team.club).ok()? != club {
        return None;
    }
    let stadium = process.read_u64(team + s.team_pointer).ok().filter(|&p| is_user_pointer(p))?;
    let bytes = process.read_bytes(stadium, s.end() as usize).ok()?;
    stadium_looks_real(&bytes, s).then_some((stadium, bytes))
}

/// The stadiums the layout can read, each once: first those the clubs' senior teams play at, with those clubs, then
/// the others of `table`, every stadium of the game's table of them (see [`Session::stadium_table`]), which may be
/// empty. A stadium of the table is listed only when it has a name and looks like a stadium. Empty when this build has
/// no stadium layout. Only reads memory.
///
/// [`Session::stadium_table`]: crate::session::Session::stadium_table
pub fn read_stadiums<'a>(
    process: &Process,
    layout: &Layout,
    clubs: impl IntoIterator<Item = &'a ClubSummary>,
    table: Vec<(u64, Vec<u8>)>,
) -> Vec<StadiumSummary> {
    let Some(s) = layout.stadium.as_ref() else {
        return Vec::new();
    };
    let clubs: Vec<&ClubSummary> = clubs.into_iter().collect();
    let by_address: HashMap<u64, &ClubSummary> = clubs.iter().map(|&club| (club.address, club)).collect();
    let found: Vec<(u64, &ClubSummary, Vec<u8>)> = clubs
        .iter()
        .filter_map(|&club| {
            let (address, bytes) = club_stadium(process, layout, club.address)?;
            Some((address, club, bytes))
        })
        .collect();
    let played_at: HashSet<u64> = found.iter().map(|&(address, _, _)| address).collect();
    let row = |bytes: &Vec<u8>| {
        let mut row = stadium_row(process, s, bytes);
        row.owner = by_address.get(&owner_address(bytes, s)).map(|&club| StadiumClub::of(club));
        row
    };
    let mut rows = group_by_stadium(found, row);
    let unplayed = table.into_iter().enumerate().filter_map(|(place, (address, bytes))| {
        let looks_real = !played_at.contains(&address) && stadium_looks_real(&bytes, s);
        looks_real.then(|| (place, row(&bytes)))
    });
    let unplayed = with_row_ids(unplayed, clubs.iter().map(|club| club.uid));
    rows.extend(unplayed);
    rows
}

/// The stadiums no club plays at, given with their place in the game's table, that have a name, each with a row id of
/// its own: no club's UID in `taken` and no other stadium's.
fn with_row_ids(
    stadiums: impl IntoIterator<Item = (usize, StadiumSummary)>,
    taken: impl IntoIterator<Item = u32>,
) -> Vec<StadiumSummary> {
    let mut used: HashSet<u32> = taken.into_iter().collect();
    stadiums
        .into_iter()
        .filter(|(_, stadium)| stadium.name.is_some())
        .map(|(place, mut stadium)| {
            stadium.uid = UNPLAYED_STADIUM_IDS.wrapping_add(place as u32);
            while !used.insert(stadium.uid) {
                stadium.uid = stadium.uid.wrapping_add(1);
            }
            stadium
        })
        .collect()
}

/// Where the row ids of the stadiums no club plays at start: above every UID the test saves held.
const UNPLAYED_STADIUM_IDS: u32 = 0xF000_0000;

/// What the owner field of a stadium's bytes holds.
fn owner_address(bytes: &[u8], s: &StadiumLayout) -> u64 {
    u64::from_le_bytes(bytes[s.owner as usize..s.owner as usize + 8].try_into().expect("8 bytes"))
}

/// One row per stadium address in `found`, which gives the stadium each club plays at with the stadium's bytes; the
/// row is made by `row` from the bytes the first time the stadium is seen. Rows keep the order they were first seen in.
fn group_by_stadium<'a, B>(
    found: impl IntoIterator<Item = (u64, &'a ClubSummary, B)>,
    row: impl Fn(&B) -> StadiumSummary,
) -> Vec<StadiumSummary> {
    let mut at: HashMap<u64, usize> = HashMap::new();
    let mut rows: Vec<(StadiumSummary, Vec<&ClubSummary>)> = Vec::new();
    for (address, club, bytes) in found {
        match at.entry(address) {
            Entry::Occupied(seen) => rows[*seen.get()].1.push(club),
            Entry::Vacant(new) => {
                new.insert(rows.len());
                rows.push((row(&bytes), vec![club]));
            }
        }
    }
    rows.into_iter()
        .map(|(mut row, mut tenants)| {
            // Stable, and an unknown reputation goes last.
            tenants.sort_by_key(|club| std::cmp::Reverse(club.reputation));
            row.uid = tenants[0].uid;
            row.clubs = tenants.iter().map(|&club| StadiumClub::of(club)).collect();
            row
        })
        .collect()
}

/// A stadium's row from its bytes, with no clubs yet.
fn stadium_row(process: &Process, s: &StadiumLayout, bytes: &[u8]) -> StadiumSummary {
    let u32_at =
        |offset: u64| u32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
    let name = u64::from_le_bytes(bytes[s.name as usize..s.name as usize + 8].try_into().expect("8 bytes"));
    StadiumSummary {
        uid: 0,
        clubs: Vec::new(),
        name: read_fm_string(process, name).filter(|name| !name.trim().is_empty()),
        capacity: u32_at(s.capacity),
        seating: u32_at(s.seating),
        used: u32_at(s.used),
        expansion: u32_at(s.expansion),
        owner: None,
    }
}

/// The class (vtable) of stadiums: the one the clubs' stadiums share, when nearly all of them share one. Only objects
/// of this class are written to.
pub(crate) fn stadium_class(process: &Process, module: &Module, array: &ArrayRef, layout: &Layout) -> Option<u64> {
    let (begin, count) = array.locate(process, module).ok()?;
    let pointers = process.read_bytes(begin, (count * 8) as usize).ok()?;
    let mut classes: BTreeMap<u64, usize> = BTreeMap::new();
    let mut found = 0;
    for chunk in pointers.as_chunks::<8>().0 {
        let club = u64::from_le_bytes(*chunk);
        if let Some((_, bytes)) = is_user_pointer(club).then(|| club_stadium(process, layout, club)).flatten() {
            found += 1;
            *classes.entry(u64::from_le_bytes(bytes[..8].try_into().expect("8 bytes"))).or_default() += 1;
        }
    }
    let (&class, &count) = classes.iter().max_by_key(|&(_, &count)| count)?;
    (count >= 10 && count * 100 >= found * 99).then_some(class)
}

/// The kits a club's colours are read for, by FM's number, and the parts of one by the code FM keeps.
pub const KITS: [&str; 3] = ["home", "away", "third"];
pub const KIT_PARTS: [(u8, &str); 3] = [(1, "shirt"), (4, "shorts"), (5, "socks")];

/// The colours of one part of a kit, as `#RRGGBB`.
#[derive(Debug, Clone, Serialize)]
pub struct KitPart {
    /// One of [`KITS`].
    pub kit: &'static str,
    /// shirt, shorts or socks.
    pub part: &'static str,
    pub main: String,
    pub trim: String,
}

/// The outfield kits of the club at `club`, home first and each from the shirt down; empty when the club has none or
/// its records do not look like kits. Only reads memory.
fn read_kits(process: &Process, k: &crate::profile::ClubKitsLayout, club: u64) -> Vec<KitPart> {
    let pointer = |address: u64| process.read_u64(address).ok().filter(|&p| is_user_pointer(p));
    let Some(set) = pointer(club + k.set) else { return Vec::new() };
    let (Some(begin), Some(end)) = (pointer(set + k.parts), pointer(set + k.parts + 8)) else { return Vec::new() };
    let count = end.saturating_sub(begin) / 8;
    if count == 0 || count > 256 || (end - begin) % 8 != 0 {
        return Vec::new();
    }
    let Ok(pointers) = process.read_bytes(begin, (count * 8) as usize) else { return Vec::new() };
    // (kit, part, order) -> colours; the lowest order of a part wins.
    let mut found: BTreeMap<(usize, usize), (u8, String, String)> = BTreeMap::new();
    for chunk in pointers.as_chunks::<8>().0 {
        let record = u64::from_le_bytes(*chunk);
        let Some(bytes) = is_user_pointer(record).then(|| process.read_bytes(record, k.size as usize).ok()).flatten()
        else {
            return Vec::new();
        };
        let colour = |offset: u64| {
            let b = &bytes[offset as usize..offset as usize + 4];
            (b[3] == 0xFF).then(|| format!("#{:02X}{:02X}{:02X}", b[2], b[1], b[0]))
        };
        let (Some(main), Some(trim)) = (colour(k.main), colour(k.trim)) else { return Vec::new() };
        let kit = usize::from(bytes[k.kit as usize]);
        let part = KIT_PARTS.iter().position(|&(code, _)| code == bytes[k.part as usize] & 0x0F);
        let (Some(part), true) = (part, kit < KITS.len() && bytes[k.outfield as usize] == 1) else { continue };
        let order = bytes[k.order as usize];
        if found.get(&(kit, part)).is_none_or(|&(held, ..)| order < held) {
            found.insert((kit, part), (order, main, trim));
        }
    }
    found
        .into_iter()
        .map(|((kit, part), (_, main, trim))| KitPart { kit: KITS[kit], part: KIT_PARTS[part].1, main, trim })
        .collect()
}

/// A change of one colour of a club's kit, worked out from the game as it is now, and what undoing it takes once
/// written.
#[derive(Debug, Clone)]
pub struct KitPlan {
    pub club: u32,
    /// The colour before and after, as `#RRGGBB`.
    pub before: String,
    pub after: String,
    patches: Vec<crate::transfer::Patch>,
}

impl crate::Session {
    /// Works out giving the `part` (shirt, shorts or socks) of the outfield `kit` (home, away or third) of `club` the
    /// colour `rgb`: its main colour, or for `trim` its trim. The record FM reads first for that part is the one
    /// changed. Nothing is written.
    pub fn plan_kit_colour(
        &self,
        club: &ClubSummary,
        kit: &str,
        part: &str,
        trim: bool,
        rgb: [u8; 3],
    ) -> Result<KitPlan, crate::MoveError> {
        use crate::MoveError;
        let k = self.layout.club_kits.as_ref().ok_or(MoveError::NotListed)?;
        let kit = KITS.iter().position(|&name| name == kit).ok_or(MoveError::NotListed)?;
        let part = KIT_PARTS.iter().find(|&&(_, name)| name == part).ok_or(MoveError::NotListed)?.0;
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let pointer = |address: u64| -> Result<u64, MoveError> {
            let found = self.process.read_u64(address)?;
            is_user_pointer(found).then_some(found).ok_or(MoveError::NotListed)
        };
        let set = pointer(club.address + k.set)?;
        let (begin, end) = (pointer(set + k.parts)?, pointer(set + k.parts + 8)?);
        let count = end.saturating_sub(begin) / 8;
        if count == 0 || count > 256 || (end - begin) % 8 != 0 {
            return Err(MoveError::NotListed);
        }
        // The record of the part with the lowest order, as `read_kits` shows it.
        let mut first: Option<(u8, u64, Vec<u8>)> = None;
        for index in 0..count {
            let record = pointer(begin + index * 8)?;
            let bytes = self.process.read_bytes(record, k.size as usize)?;
            let is_it = usize::from(bytes[k.kit as usize]) == kit
                && bytes[k.part as usize] & 0x0F == part
                && bytes[k.outfield as usize] == 1;
            let order = bytes[k.order as usize];
            if is_it && first.as_ref().is_none_or(|&(held, ..)| order < held) {
                first = Some((order, record, bytes));
            }
        }
        let (_, record, bytes) = first.ok_or(MoveError::NotListed)?;
        let offset = if trim { k.trim } else { k.main };
        let held = &bytes[offset as usize..offset as usize + 4];
        if held[3] != 0xFF {
            return Err(MoveError::NotListed);
        }
        let hex = |b: u8, g: u8, r: u8| format!("#{r:02X}{g:02X}{b:02X}");
        let [r, g, b] = rgb;
        let mut patches = crate::transfer::Patches::default();
        patches.push(record + offset, held.to_vec(), vec![b, g, r, 0xFF]);
        if patches.0.is_empty() {
            return Err(MoveError::SameRelation);
        }
        let (before, after) = (hex(held[0], held[1], held[2]), hex(b, g, r));
        Ok(KitPlan { club: club.uid, before, after, patches: patches.0 })
    }

    /// Writes a planned change of a kit's colour over the bytes it expects.
    pub fn apply_kit_colour(&self, plan: &KitPlan) -> Result<KitPlan, crate::MoveError> {
        self.apply_patches(&plan.patches)?;
        Ok(plan.clone())
    }

    /// Puts the colour back as it was, provided the record still holds what the change wrote.
    pub fn undo_kit_colour(&self, done: &KitPlan) -> Result<(), crate::MoveError> {
        self.undo_patches(&done.patches)
    }
}

/// One sponsorship agreement. Both amounts are in pounds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sponsorship {
    /// Its place in the club's list, which names it in an edit.
    #[serde(default)]
    pub index: usize,
    pub kind: u8,
    pub total: i32,
    pub annual: i32,
    pub expires: Option<crate::FmDate>,
}

fn agreement_date(bytes: &[u8], offset: usize) -> Option<crate::FmDate> {
    let raw = bytes.get(offset..offset + 4)?;
    crate::FmDate::from_raw(u16::from_le_bytes([raw[0], raw[1]]), u16::from_le_bytes([raw[2], raw[3]]))
}

/// Club borrowing. Principal and scheduled monthly payment are in pounds.
#[derive(Debug, Clone, Serialize)]
pub struct ClubLoan {
    pub kind: u8,
    pub principal: i32,
    pub monthly: Option<i32>,
    pub start: crate::FmDate,
    pub expires: crate::FmDate,
}

fn club_loan(bytes: &[u8]) -> Option<ClubLoan> {
    let principal = i32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    let payment = i32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let expires = agreement_date(bytes, 16)?;
    let start = agreement_date(bytes, 20)?;
    let kind = *bytes.get(24)?;
    // A zero payment on some loan types does not establish a repayment schedule.
    let monthly = (payment > 0).then_some(payment);
    (principal > 0 && payment >= 0 && start < expires).then_some(ClubLoan { kind, principal, monthly, start, expires })
}

impl crate::Session {
    pub(crate) fn club_loans(&self, club: &ClubSummary) -> Option<Vec<ClubLoan>> {
        let offset = self.profile.as_ref()?.club_loans?;
        let info = self.process.read_u64(club.address.checked_add(self.layout.club.info)?).ok()?;
        if !is_user_pointer(info) {
            return None;
        }
        let header = info.checked_add(offset)?;
        let mut seen = HashSet::new();
        self.pointer_list(header, 64)?
            .into_iter()
            .map(|record| {
                // Records are packed at a 28-byte stride. Check the enclosing aligned address
                // without rounding down the address used for the actual read.
                if !record.is_multiple_of(4) || !is_user_pointer(record & !7) || !seen.insert(record) {
                    return None;
                }
                club_loan(&self.process.read_bytes(record, 28).ok()?)
            })
            .collect()
    }
}

#[test]
fn loan_terms_keep_principal_distinct_from_instalments_and_ignore_date_flags() {
    let raw = [177411740u32, 811947, 220575, 0, 0x08042299, 0x07eb229f, 257];
    let bytes = |words: [u32; 7]| words.map(u32::to_le_bytes).concat();
    let loan = club_loan(&bytes(raw)).unwrap();
    assert_eq!((loan.kind, loan.principal, loan.monthly), (1, 177411740, Some(811947)));
    assert_eq!(loan.start, crate::FmDate { year: 2027, month: 6, day: 8 });
    assert_eq!(loan.expires, crate::FmDate { year: 2052, month: 6, day: 1 });
    let mut deferred = raw;
    deferred[1] = 0;
    deferred[6] = 264;
    assert_eq!(club_loan(&bytes(deferred)).unwrap().monthly, None);
    assert!(club_loan(&bytes(raw)[..24]).is_none());
    for (index, value) in [(0, 0), (0, u32::MAX), (1, u32::MAX), (4, raw[5]), (5, 0)] {
        let mut bad = raw;
        bad[index] = value;
        assert!(club_loan(&bytes(bad)).is_none());
    }
}

fn sponsorship(bytes: &[u8]) -> Option<Sponsorship> {
    let start = agreement_date(bytes, 0)?;
    let expires = agreement_date(bytes, 4)?;
    let total = i32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?);
    let annual = i32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?);
    let kind = *bytes.get(20)?;
    (start < expires && annual > 0 && annual <= total).then_some(Sponsorship {
        index: 0,
        kind,
        total,
        annual,
        // The membership record date can disagree with FM’s sponsorship screen.
        expires: (kind != MEMBERSHIP).then_some(expires),
    })
}

impl crate::Session {
    /// The club's sponsorships, each with the address of its record; `None` when the build does not place the
    /// list or any record in it does not check out. Only reads memory.
    pub(crate) fn sponsorship_records(&self, club: &ClubSummary) -> Option<Vec<(u64, Sponsorship)>> {
        let offset = self.profile.as_ref()?.sponsorships?;
        let header = self.process.read_u64(club.address.checked_add(offset)?).ok()?;
        if !is_user_pointer(header) {
            return None;
        }
        let mut seen = HashSet::new();
        self.pointer_list(header, 128)?
            .into_iter()
            .enumerate()
            .map(|(index, record)| {
                if !is_user_pointer(record) || !seen.insert(record) {
                    return None;
                }
                let deal = sponsorship(&self.process.read_bytes(record, 21).ok()?)?;
                Some((record, Sponsorship { index, ..deal }))
            })
            .collect()
    }

    /// The club's agreements, each numbered by where its record comes among them in memory. The game sorts its
    /// list by amount a moment after an agreement is added, so a place in that list does not name an agreement
    /// for long; the order of the records does until one is added or removed.
    pub(crate) fn numbered_sponsorships(&self, club: &ClubSummary) -> Option<Vec<(u64, Sponsorship)>> {
        let mut deals = self.sponsorship_records(club)?;
        deals.sort_by_key(|&(record, _)| record);
        for (index, (_, deal)) in deals.iter_mut().enumerate() {
            deal.index = index;
        }
        Some(deals)
    }

    /// The club's agreements, the largest per season first, as the game lists them.
    pub(crate) fn club_sponsorships(&self, club: &ClubSummary) -> Option<Vec<Sponsorship>> {
        let mut deals: Vec<_> = self.numbered_sponsorships(club)?.into_iter().map(|(_, deal)| deal).collect();
        deals.sort_by_key(|deal| std::cmp::Reverse(deal.annual));
        Some(deals)
    }

    /// Works out setting `field` (one of [`SPONSORSHIP_FIELDS`]) of the agreement numbered `index` among those of `club`
    /// to `value`: pounds, or for `expires` a date as a number like 20300630. `from` is what the field was shown
    /// as; an agreement that holds something else by now is refused. The amount per season has to fit in the
    /// total, and an expiry has to come after today and after the agreement began. The club membership record is
    /// not an agreement of this kind and is refused. Nothing is written.
    pub fn plan_sponsorship(
        &self,
        club: &ClubSummary,
        index: usize,
        field: &str,
        from: i64,
        value: i64,
    ) -> Result<SponsorshipPlan, crate::MoveError> {
        use crate::MoveError;
        let field = *SPONSORSHIP_FIELDS.iter().find(|&&name| name == field).ok_or(MoveError::NotListed)?;
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let deals = self.numbered_sponsorships(club).ok_or(MoveError::NotListed)?;
        let (record, deal) = deals.get(index).ok_or(MoveError::NotInList { index })?;
        let record = *record;
        if deal.kind == MEMBERSHIP {
            return Err(MoveError::NotListed);
        }
        let bytes = self.process.read_bytes(record, 21)?;
        let (start, expires) = match (agreement_date(&bytes, 0), agreement_date(&bytes, 4)) {
            (Some(start), Some(expires)) => (start, expires),
            _ => return Err(MoveError::NotListed),
        };
        let (offset, held) = match field {
            "total" => (8, i64::from(deal.total)),
            "annual" => (12, i64::from(deal.annual)),
            _ => (4, expires.to_number()),
        };
        if held != from {
            return Err(MoveError::Changed { address: record + offset });
        }
        let within = |name: &'static str, min: i64, max: i64| {
            if (min..=max).contains(&value) {
                Ok(())
            } else {
                Err(MoveError::OutOfRange { field: name, value, min, max })
            }
        };
        let before = bytes[offset as usize..offset as usize + 4].to_vec();
        let after = match field {
            "total" => {
                within("sponsorship.total", i64::from(deal.annual), MAX_DEBT)?;
                (value as i32).to_le_bytes().to_vec()
            }
            "annual" => {
                within("sponsorship.annual", 1, i64::from(deal.total))?;
                (value as i32).to_le_bytes().to_vec()
            }
            _ => {
                let earliest = self.game_date().map_or(start, |today| today.max(start)).plus_days(1);
                within("sponsorship.expires", earliest.to_number(), 21_001_231)?;
                let date = FmDate::from_number(value).ok_or(MoveError::OutOfRange {
                    field: "sponsorship.expires",
                    value,
                    min: earliest.to_number(),
                    max: 21_001_231,
                })?;
                // The bits above the day are the game's own and stay.
                let flags = u16::from_le_bytes([before[0], before[1]]) & !0x1FF;
                [(flags | date.day_of_year()).to_le_bytes(), date.year.to_le_bytes()].concat()
            }
        };
        let mut patches = crate::transfer::Patches::default();
        patches.push(record + offset, before, after);
        if patches.0.is_empty() {
            return Err(MoveError::SameRelation);
        }
        Ok(SponsorshipPlan { club: club.uid, index, field, before: held, after: value, record, patches: patches.0 })
    }

    /// Writes a planned change of a sponsorship over the bytes it expects.
    pub fn apply_sponsorship(&self, plan: &SponsorshipPlan) -> Result<SponsorshipPlan, crate::MoveError> {
        self.apply_patches(&plan.patches)?;
        Ok(plan.clone())
    }

    /// Puts the agreement back as it was, provided the club still holds it and the record still holds what the
    /// change wrote. One the game has removed since is left alone: its record is no longer an agreement.
    pub fn undo_sponsorship(&self, club: &ClubSummary, done: &SponsorshipPlan) -> Result<(), crate::MoveError> {
        if club.uid != done.club || !self.in_sponsorship(club, done.record) {
            return Err(crate::MoveError::Changed { address: done.record });
        }
        self.undo_patches(&done.patches)
    }
}

/// The fields of a sponsorship that can be changed.
pub const SPONSORSHIP_FIELDS: [&str; 3] = ["annual", "total", "expires"];
/// The game's code for the club membership record, which is kept with the sponsorships.
pub(crate) const MEMBERSHIP: u8 = 7;

/// A change of one field of one of a club's sponsorships, worked out from the game as it is now, and what undoing
/// it takes once written.
#[derive(Debug, Clone)]
pub struct SponsorshipPlan {
    pub club: u32,
    pub index: usize,
    /// One of [`SPONSORSHIP_FIELDS`].
    pub field: &'static str,
    /// Pounds, or for `expires` a date as a number like 20300630.
    pub before: i64,
    pub after: i64,
    record: u64,
    patches: Vec<crate::transfer::Patch>,
}

#[test]
fn sponsorship_preserves_unknown_kinds_and_checks_dates_and_amounts() {
    let raw = [0x07eb329d_u32, 0x07f2329d, 88597159, 12656737, 0x25150000, 0x113];
    let bytes = |words: [u32; 6]| words.map(u32::to_le_bytes).concat();
    let deal = sponsorship(&bytes(raw)).unwrap();
    assert_eq!((deal.kind, deal.annual, deal.total), (19, 12656737, 88597159));
    assert_eq!(deal.expires, Some(crate::FmDate { year: 2034, month: 6, day: 6 }));
    let mut membership = raw;
    membership[5] = 0x107;
    let member = sponsorship(&bytes(membership)).unwrap();
    assert_eq!((member.kind, member.annual, member.expires), (7, 12656737, None));
    let mut unknown = raw;
    unknown[5] = 0x1fe;
    assert_eq!(sponsorship(&bytes(unknown)).unwrap().kind, 254);
    assert!(sponsorship(&bytes(raw)[..20]).is_none());
    for (index, value) in [(0, 0), (1, raw[0]), (2, 1), (3, 0), (3, u32::MAX)] {
        let mut bad = raw;
        bad[index] = value;
        assert!(sponsorship(&bytes(bad)).is_none());
    }
}

/// One of a club's loans or debts, as the game stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Debt {
    /// Its place in the club's list.
    pub index: usize,
    /// The game's code for what it is; 1 is a bank loan. The others are not named.
    pub kind: u8,
    /// What was borrowed, pounds.
    pub amount: i32,
    /// What the club pays each month, pounds; 0 where nothing is paid monthly.
    pub monthly: i32,
    /// How much of each monthly payment is interest, pounds.
    pub interest: i32,
    pub starts: FmDate,
    /// The day the last payment is due.
    pub ends: FmDate,
}

/// The fields of a debt that can be changed.
pub const DEBT_FIELDS: [&str; 4] = ["amount", "monthly", "interest", "ends"];
/// The most a debt or its monthly payment can be set to, pounds.
pub const MAX_DEBT: i64 = 2_000_000_000;

/// The debt in the bytes of one record, when they look like one: amounts that are not negative, interest that fits
/// in the payment, and a start before its end.
fn decode_debt(bytes: &[u8], d: &ClubDebtsLayout, index: usize) -> Option<Debt> {
    let i32_at =
        |offset: u64| i32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
    let date = |offset: u64| {
        let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
        FmDate::from_raw(u16_at(offset as usize), u16_at(offset as usize + 2))
    };
    let debt = Debt {
        index,
        kind: bytes[d.kind as usize],
        amount: i32_at(d.amount),
        monthly: i32_at(d.monthly),
        interest: i32_at(d.interest),
        starts: date(d.starts)?,
        ends: date(d.ends)?,
    };
    let sane = debt.amount >= 0
        && debt.monthly >= 0
        && (0..=debt.monthly).contains(&debt.interest)
        && debt.kind != 0
        && debt.starts < debt.ends;
    sane.then_some(debt)
}

/// The debts of the club whose info record is at `info`, each with the address of its record; `None` when the list
/// or any record in it does not check out. Only reads memory.
fn read_debts(process: &Process, d: &ClubDebtsLayout, info: u64) -> Option<Vec<(u64, Debt)>> {
    let (begin, end) = (process.read_u64(info + d.list).ok()?, process.read_u64(info + d.list + 8).ok()?);
    if begin == end {
        return Some(Vec::new());
    }
    let count = end.checked_sub(begin)? / 8;
    if !is_user_pointer(begin) || !is_user_pointer(end) || count > 64 || (end - begin) % 8 != 0 {
        return None;
    }
    let pointers = process.read_bytes(begin, (count * 8) as usize).ok()?;
    let mut debts = Vec::new();
    for (index, chunk) in pointers.as_chunks::<8>().0.iter().enumerate() {
        let record = u64::from_le_bytes(*chunk);
        // The game keeps these 0x1C-byte records in a pool, four-byte aligned, so not every one is on an eight.
        let placed = record.is_multiple_of(4) && is_user_pointer(record & !7);
        let bytes = placed.then(|| process.read_bytes(record, d.size as usize).ok()).flatten()?;
        debts.push((record, decode_debt(&bytes, d, index)?));
    }
    Some(debts)
}

/// A change of one field of one of a club's debts, worked out from the game as it is now, and what undoing it takes
/// once written.
#[derive(Debug, Clone)]
pub struct DebtPlan {
    pub club: u32,
    pub index: usize,
    /// One of [`DEBT_FIELDS`].
    pub field: &'static str,
    /// Pounds, or for `ends` a date as a number like 20520601.
    pub before: i64,
    pub after: i64,
    patches: Vec<crate::transfer::Patch>,
}

impl crate::Session {
    /// Works out setting `field` (one of [`DEBT_FIELDS`]) of the debt at `index` in the list of `club` to `value`:
    /// pounds, or for `ends` a date as a number like 20520601. `from` is what the field was shown as; a debt that
    /// holds something else by now is refused. Interest has to fit in the monthly payment, and an end date has to
    /// come after today and after the debt began. Nothing is written.
    pub fn plan_debt(
        &self,
        club: &ClubSummary,
        index: usize,
        field: &str,
        from: i64,
        value: i64,
    ) -> Result<DebtPlan, crate::MoveError> {
        use crate::MoveError;
        let d = self.layout.club_debts.as_ref().ok_or(MoveError::NotListed)?;
        let field = *DEBT_FIELDS.iter().find(|&&name| name == field).ok_or(MoveError::NotListed)?;
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let info = self.process.read_u64(club.address + self.layout.club.info)?;
        let debts = is_user_pointer(info).then(|| read_debts(&self.process, d, info)).flatten();
        let debts = debts.ok_or(MoveError::NotListed)?;
        let &(record, debt) = debts.get(index).ok_or(MoveError::NotInList { index })?;
        let (offset, held) = match field {
            "amount" => (d.amount, i64::from(debt.amount)),
            "monthly" => (d.monthly, i64::from(debt.monthly)),
            "interest" => (d.interest, i64::from(debt.interest)),
            _ => (d.ends, debt.ends.to_number()),
        };
        if held != from {
            return Err(MoveError::Changed { address: record + offset });
        }
        let within = |name: &'static str, min: i64, max: i64| {
            if (min..=max).contains(&value) {
                Ok(())
            } else {
                Err(MoveError::OutOfRange { field: name, value, min, max })
            }
        };
        let before = self.process.read_bytes(record + offset, 4)?;
        let after = match field {
            "amount" => {
                within("debt.amount", 1, MAX_DEBT)?;
                (value as i32).to_le_bytes().to_vec()
            }
            "monthly" => {
                within("debt.monthly", i64::from(debt.interest), MAX_DEBT)?;
                (value as i32).to_le_bytes().to_vec()
            }
            "interest" => {
                within("debt.interest", 0, i64::from(debt.monthly))?;
                (value as i32).to_le_bytes().to_vec()
            }
            _ => {
                let earliest = self.game_date().map_or(debt.starts, |today| today.max(debt.starts)).plus_days(1);
                within("debt.ends", earliest.to_number(), 21_001_231)?;
                let date = FmDate::from_number(value).ok_or(MoveError::OutOfRange {
                    field: "debt.ends",
                    value,
                    min: earliest.to_number(),
                    max: 21_001_231,
                })?;
                // The bits above the day are the game's own and stay.
                let flags = u16::from_le_bytes([before[0], before[1]]) & !0x1FF;
                [(flags | date.day_of_year()).to_le_bytes(), date.year.to_le_bytes()].concat()
            }
        };
        let mut patches = crate::transfer::Patches::default();
        patches.push(record + offset, before, after);
        if patches.0.is_empty() {
            return Err(MoveError::SameRelation);
        }
        Ok(DebtPlan { club: club.uid, index, field, before: held, after: value, patches: patches.0 })
    }

    /// Writes a planned change of a debt over the bytes it expects.
    pub fn apply_debt(&self, plan: &DebtPlan) -> Result<DebtPlan, crate::MoveError> {
        self.apply_patches(&plan.patches)?;
        Ok(plan.clone())
    }

    /// Puts the debt back as it was, provided the record still holds what the change wrote.
    pub fn undo_debt(&self, done: &DebtPlan) -> Result<(), crate::MoveError> {
        self.undo_patches(&done.patches)
    }
}

/// One source of a club's income, in pounds.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Income {
    /// A key of [`INCOME_SOURCES`].
    pub source: &'static str,
    pub this_season: i32,
    pub last_season: i32,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finances {
    /// Pounds.
    pub balance: i32,
    /// Pounds.
    pub transfer_budget: i32,
    /// Pounds per week.
    pub wage_budget: i32,
    /// Pounds per week.
    pub total_wage_budget: i32,
    /// Average match ticket, pounds.
    pub ticket_price: f32,
}

/// Reads the full profile of `club`; `None` when its object no longer belongs to it.
/// Only reads memory.
pub fn read_club_details(
    process: &Process,
    layout: &Layout,
    club: &ClubSummary,
) -> fmlens_mem::Result<Option<ClubDetails>> {
    let c = &layout.club;
    let buf = process.read_bytes(club.address, c.end() as usize)?;
    let u64_at =
        |offset: u64| u64::from_le_bytes(buf[offset as usize..offset as usize + 8].try_into().expect("8 bytes"));
    if u32::from_le_bytes(buf[c.uid as usize..c.uid as usize + 4].try_into().expect("4 bytes")) != club.uid {
        return Ok(None);
    }

    let mut details = ClubDetails {
        summary: club.clone(),
        season_tickets: None,
        social_media: None,
        supporter_mix: BTreeMap::new(),
        supporter_traits: BTreeMap::new(),
        facilities: BTreeMap::new(),
        ownership: None,
        benefactor: None,
        finances: None,
        income: Vec::new(),
        sponsorships: None,
        loans: None,
        staff_places: None,
        vision: None,
        vision_addable: Vec::new(),
        board: None,
        kits: layout.club_kits.as_ref().map_or_else(Vec::new, |k| read_kits(process, k, club.address)),
        debts: None,
        stadium: None,
        rivals: Vec::new(),
        links: Vec::new(),
    };
    if let (Some(s), Some((_, bytes))) = (layout.stadium.as_ref(), club_stadium(process, layout, club.address)) {
        let u32_at =
            |offset: u64| u32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
        let name = u64::from_le_bytes(bytes[s.name as usize..s.name as usize + 8].try_into().expect("8 bytes"));
        details.stadium = Some(Stadium {
            name: read_fm_string(process, name),
            capacity: u32_at(s.capacity),
            seating: u32_at(s.seating),
            used: u32_at(s.used),
            expansion: u32_at(s.expansion),
            owner: None,
            owner_address: owner_address(&bytes, s),
        });
    }

    let i = &layout.club_info;
    let info = u64_at(c.info);
    if let (Some(d), true) = (layout.club_debts.as_ref(), is_user_pointer(info)) {
        details.debts = read_debts(process, d, info).map(|debts| debts.into_iter().map(|(_, debt)| debt).collect());
    }
    if let Some(info) = is_user_pointer(info).then(|| process.read_bytes(info, i.end() as usize).ok()).flatten() {
        let u32_at =
            |offset: u64| u32::from_le_bytes(info[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
        details.season_tickets = Some(u32_at(i.season_tickets));
        details.social_media = Some(u32_at(i.social_media));
        details.supporter_mix =
            SUPPORTER_MIX.iter().enumerate().map(|(n, &key)| (key, info[i.supporter_mix as usize + n])).collect();
        details.supporter_traits =
            SUPPORTER_TRAITS.iter().enumerate().map(|(n, &key)| (key, info[i.supporter_traits as usize + n])).collect();
        for (key, offset) in [
            ("training", i.training),
            ("youth_facilities", i.youth_facilities),
            ("youth_coaching", i.youth_coaching),
            ("youth_recruitment", i.youth_recruitment),
        ] {
            details.facilities.insert(key, info[offset as usize]);
        }
        details.ownership = i.ownership.map(|offset| info[offset as usize]);
    }

    let f = &layout.club_finance;
    let finance = u64_at(c.finance);
    if let Some(bytes) = is_user_pointer(finance).then(|| process.read_bytes(finance, f.end() as usize).ok()).flatten()
        && finances_look_real(&bytes, f)
    {
        let i32_at =
            |offset: u64| i32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
        details.facilities.insert("corporate", bytes[f.corporate as usize]);
        details.benefactor = f.benefactor.map(|offset| bytes[offset as usize]);
        details.finances = Some(Finances {
            balance: i32_at(f.balance),
            transfer_budget: i32_at(f.transfer_budget),
            wage_budget: i32_at(f.wage_budget),
            total_wage_budget: i32_at(f.total_wage_budget),
            ticket_price: f32_at(&bytes, f.ticket_price),
        });
        if let Some([this, last]) = f.income {
            details.income = INCOME_SOURCES
                .iter()
                .map(|&(source, step)| Income {
                    source,
                    this_season: i32_at(this + step * 4),
                    last_season: i32_at(last + step * 4),
                })
                .collect();
        }
    }
    Ok(Some(details))
}

fn f32_at(bytes: &[u8], offset: u64) -> f32 {
    f32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"))
}

/// Whether the bytes of a finance record (from its start to [`ClubFinanceLayout::end`])
/// look like a real club's full record. The smaller finance class ends long before the
/// budget fields, so what is read there belongs to something else and looks wrong.
/// The transfer budget is not checked: a club that has overspent has a real negative one.
pub(crate) fn finances_look_real(bytes: &[u8], f: &ClubFinanceLayout) -> bool {
    let i32_at =
        |offset: u64| i32::from_le_bytes(bytes[offset as usize..offset as usize + 4].try_into().expect("4 bytes"));
    let ticket_price = f32_at(bytes, f.ticket_price);
    ticket_price.is_finite()
        && (1.0..=1000.0).contains(&ticket_price)
        && (1..=20).contains(&bytes[f.corporate as usize])
        && i32_at(f.wage_budget) >= 0
        && i32_at(f.total_wage_budget) >= 0
}

/// The class (vtable) of the full finance record: the one shared by the clubs whose
/// finances look real, when nearly all of them share one. Only records of this class
/// are long enough to hold the budgets, so only they are ever written.
pub(crate) fn full_finance_class(process: &Process, module: &Module, array: &ArrayRef, layout: &Layout) -> Option<u64> {
    let f = &layout.club_finance;
    let (begin, count) = array.locate(process, module).ok()?;
    let pointers = process.read_bytes(begin, (count * 8) as usize).ok()?;
    let mut classes: BTreeMap<u64, usize> = BTreeMap::new();
    let mut real = 0;
    for chunk in pointers.as_chunks::<8>().0 {
        let club = u64::from_le_bytes(*chunk);
        let Some(finance) = is_user_pointer(club).then(|| process.read_u64(club + layout.club.finance).ok()).flatten()
        else {
            continue;
        };
        if !is_user_pointer(finance) {
            continue;
        }
        let Ok(bytes) = process.read_bytes(finance, f.end() as usize) else {
            continue;
        };
        if finances_look_real(&bytes, f) {
            real += 1;
            *classes.entry(u64::from_le_bytes(bytes[..8].try_into().expect("8 bytes"))).or_default() += 1;
        }
    }
    let (&class, &count) = classes.iter().max_by_key(|&(_, &count)| count)?;
    // One class for (nearly) every real-looking record, and more than a handful of them.
    (count >= 10 && count * 100 >= real * 99).then_some(class)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn debts_layout() -> ClubDebtsLayout {
        ClubDebtsLayout {
            list: 0x50,
            size: 0x1C,
            amount: 0x00,
            monthly: 0x04,
            interest: 0x08,
            ends: 0x10,
            starts: 0x14,
            kind: 0x18,
        }
    }

    /// Arsenal's bank loan as read from Steam 27154886, which FM lists as from 08/06/2027 until 01/06/2052.
    #[test]
    fn decodes_a_debt_and_refuses_what_is_not_one() {
        let bytes: [u8; 0x1C] = [
            0x9C, 0x16, 0x93, 0x0A, 0xAB, 0x63, 0x0C, 0x00, 0x9F, 0x5D, 0x03, 0x00, 0, 0, 0, 0, 0x99, 0x22, 0x04, 0x08,
            0x9F, 0x22, 0xEB, 0x07, 1, 1, 0, 0,
        ];
        let d = debts_layout();
        let debt = decode_debt(&bytes, &d, 0).expect("a debt");
        assert_eq!((debt.amount, debt.monthly, debt.interest, debt.kind), (177_411_740, 811_947, 220_575, 1));
        assert_eq!(debt.starts.to_number(), 20_270_608);
        assert_eq!(debt.ends.to_number(), 20_520_601);

        let mut ends_first = bytes;
        ends_first[0x12..0x14].copy_from_slice(&2020u16.to_le_bytes());
        assert_eq!(decode_debt(&ends_first, &d, 0), None);
        let mut more_interest_than_payment = bytes;
        more_interest_than_payment[0x08..0x0C].copy_from_slice(&900_000i32.to_le_bytes());
        assert_eq!(decode_debt(&more_interest_than_payment, &d, 0), None);
        assert_eq!(decode_debt(&[0; 0x1C], &d, 0), None);
    }

    fn stadium(name: Option<&str>, capacity: u32) -> StadiumSummary {
        StadiumSummary {
            uid: 1,
            clubs: vec![StadiumClub { uid: 1, name: "Northbridge".to_owned(), women: false }],
            name: name.map(str::to_owned),
            capacity,
            seating: capacity,
            used: 0,
            expansion: capacity + 1000,
            owner: None,
        }
    }

    #[test]
    fn overspent_transfer_budget_is_a_real_finance_record() {
        let f = ClubFinanceLayout {
            balance: 8,
            transfer_budget: 12,
            total_wage_budget: 16,
            wage_budget: 20,
            ticket_price: 24,
            corporate: 28,
            benefactor: None,
            income: None,
        };
        let record = |transfer_budget: i32, wage_budget: i32| {
            let mut bytes = vec![0u8; f.end() as usize];
            bytes[12..16].copy_from_slice(&transfer_budget.to_le_bytes());
            bytes[16..20].copy_from_slice(&2_000_000i32.to_le_bytes());
            bytes[20..24].copy_from_slice(&wage_budget.to_le_bytes());
            bytes[24..28].copy_from_slice(&35.0f32.to_le_bytes());
            bytes[28] = 12;
            bytes
        };
        assert!(finances_look_real(&record(40_000_000, 1_500_000), &f));
        // No budget set by the board, and a club that has spent more than its budget.
        assert!(finances_look_real(&record(-1, 1_500_000), &f));
        assert!(finances_look_real(&record(-12_500_000, 1_500_000), &f));
        assert!(!finances_look_real(&record(40_000_000, -5), &f));
    }

    #[test]
    fn stadium_filter_bounds_capacity() {
        let row = stadium(Some("Harbour Park"), 40_000);
        assert!(
            StadiumFilter { min_capacity: Some(30_000), max_capacity: Some(50_000), ..StadiumFilter::default() }
                .matches(&row)
        );
        assert!(!StadiumFilter { min_capacity: Some(41_000), ..StadiumFilter::default() }.matches(&row));
        assert!(!StadiumFilter { max_capacity: Some(10_000), ..StadiumFilter::default() }.matches(&row));
        assert_eq!(row.names(), "Harbour Park Northbridge");
        assert_eq!(stadium(None, 12_000).display_name(), "Northbridge");
    }

    fn club(uid: u32, name: &str, women: bool, reputation: Option<u16>) -> ClubSummary {
        ClubSummary {
            uid,
            name: name.to_owned(),
            short_name: None,
            women,
            reputation,
            founded: None,
            nation: None,
            nation_uid: None,
            address: 0,
            index: 0,
        }
    }

    #[test]
    fn a_stadium_s_owner_is_one_of_the_clubs_read_or_none() {
        let city = ClubSummary { address: 0x7000_1000, ..club(10, "City", false, Some(6000)) };
        let ladies = ClubSummary { address: 0x7000_2000, ..club(30, "City Women", true, None) };
        let clubs = [&city, &ladies];
        let owner = stadium_owner(0x7000_2000, clubs).expect("a club the app read");
        assert_eq!((owner.uid, owner.name.as_str(), owner.women), (30, "City Women", true));
        // A pointer to something that is no club the app read, and no pointer at all, name no owner.
        assert!(stadium_owner(0x7000_3000, clubs).is_none());
        assert!(stadium_owner(0, clubs).is_none());
        assert!(stadium_owner(0x10, [&ClubSummary { address: 0x10, ..city.clone() }]).is_none());
    }

    #[test]
    fn stadiums_no_club_plays_at_get_ids_of_their_own() {
        let taken = [UNPLAYED_STADIUM_IDS + 2, 602];
        let unplayed = |name, capacity| StadiumSummary { clubs: Vec::new(), ..stadium(name, capacity) };
        let rows = with_row_ids(
            [(0, unplayed(Some("Ground A"), 500)), (1, unplayed(None, 900)), (2, unplayed(Some("Ground C"), 1200))],
            taken,
        );
        // A stadium without a name is left out; one whose id is a club's UID takes the next free one.
        assert_eq!(
            rows.iter().map(|row| row.name.as_deref()).collect::<Vec<_>>(),
            [Some("Ground A"), Some("Ground C")]
        );
        assert_eq!(rows[0].uid, UNPLAYED_STADIUM_IDS);
        assert_eq!(rows[1].uid, UNPLAYED_STADIUM_IDS + 3);
        assert!(rows.iter().all(|row| row.clubs.is_empty()));
        // With no club, a stadium is found by its name and keeps to no men's or women's filter.
        assert_eq!(rows[1].display_name(), "Ground C");
        assert!(!StadiumFilter { women: Some(false), ..StadiumFilter::default() }.matches(&rows[1]));
        assert!(StadiumFilter::default().matches(&rows[1]));
    }

    #[test]
    fn shared_stadiums_are_one_row_with_every_club() {
        let (city, rovers, ladies, town) = (
            club(10, "City", false, Some(6000)),
            club(20, "Rovers", false, Some(7000)),
            club(30, "City Women", true, None),
            club(40, "Town", false, Some(3000)),
        );
        let found = [(0x100, &city, 40_000), (0x200, &town, 9_000), (0x100, &rovers, 40_000), (0x100, &ladies, 40_000)];
        let rows = group_by_stadium(found, |&capacity| StadiumSummary { clubs: Vec::new(), ..stadium(None, capacity) });
        assert_eq!(rows.len(), 2);
        // The best-known club first; the row is named after it and takes its UID.
        let shared = &rows[0];
        assert_eq!(shared.clubs.iter().map(|c| c.uid).collect::<Vec<_>>(), [20, 10, 30]);
        assert_eq!((shared.uid, shared.display_name()), (20, "Rovers"));
        assert_eq!(shared.names(), "Rovers City City Women");
        assert_eq!((rows[1].uid, rows[1].clubs.len()), (40, 1));
        // A ground both kinds of club play at matches either kind.
        assert!(StadiumFilter { women: Some(true), ..StadiumFilter::default() }.matches(shared));
        assert!(StadiumFilter { women: Some(false), ..StadiumFilter::default() }.matches(shared));
        assert!(!StadiumFilter { women: Some(true), ..StadiumFilter::default() }.matches(&rows[1]));
        let filter = StadiumFilter { shared_only: true, women: Some(true), ..Default::default() };
        assert!(filter.matches(shared));
        let shared_only = StadiumFilter { shared_only: true, ..Default::default() };
        assert!(!shared_only.matches(&rows[1]));
        let index = SearchIndex::new(rows);
        for id in ["10", "20", "30"] {
            let hits = index.search(id);
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].uid, 20);
        }
        assert!(index.get(30).is_none());
        assert!(index.search("3").is_empty());
    }
}
