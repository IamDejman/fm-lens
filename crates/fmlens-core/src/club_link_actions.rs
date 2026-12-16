//! Adding and removing a club's affiliations with the game's own routines, and changing an affiliation's terms; see
//! docs/recon/fm27-club-links.md. The game makes the link and lists it with both clubs, or takes it out of both
//! lists and frees it. The terms are plain fields of the link.

use fmlens_mem::call::{Arg, Program, Step};

use crate::clubs::MAX_DEBT;
use crate::transfer::Patches;
use crate::{ClubSummary, FmDate, MoveError, Session};

/// A link: the senior club, the other club, the annual fee (0x10), two words the game sets (0x14, 0x18), the terms
/// (0x1C), the day it began (0x20), the day it ends (0x24), two more dates, the kind (0x30) and six small bytes.
pub(crate) const RECORD: usize = 0x38;
const FEE: usize = 0x10;
const TERMS: usize = 0x1C;
const START: usize = 0x20;
const END: usize = 0x24;
const KIND: usize = 0x30;
/// The kinds that are plain affiliations between two separate clubs: one from the database, one the game agrees
/// during a career, and a partnership. Second teams, academies, women's sides and the like are left alone.
pub const AFFILIATION_KINDS: [u8; 3] = [1, 3, 0x10];
/// What the game makes when a board agrees an affiliation during a career.
const AGREED: u8 = 3;
/// Terms: the senior club's players go on loan to the other, the senior club has first option on the other's
/// players, and a fee is paid each year.
const LOANS: u32 = 0x4;
const FIRST_OPTION: u32 = 0x8;
const PAID: u32 = 0x200;
/// The game's date for no day: 1 January 1900.
const NO_DAY: u32 = 0x076C_0001;
const LAST_DAY: i64 = 21_001_231;

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn pointer(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"))
}

fn raw_day(day: FmDate) -> u32 {
    u32::from(day.year) << 16 | u32::from(day.day_of_year())
}

fn day(raw: u32) -> Option<FmDate> {
    FmDate::from_raw(raw as u16, (raw >> 16) as u16).filter(|day| day.year > 1900)
}

/// What a link's record says of it, for the club at `club`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LinkTerms {
    pub kind: u8,
    /// Whether `club` is the senior end.
    pub senior: bool,
    pub annual_fee: Option<u32>,
    pub loans: bool,
    pub first_option: bool,
    pub start: Option<FmDate>,
    pub ends: Option<FmDate>,
}

pub(crate) fn link_terms(bytes: &[u8], club: u64) -> LinkTerms {
    let terms = word(bytes, TERMS);
    LinkTerms {
        kind: bytes[KIND],
        senior: pointer(bytes, 0) == club,
        annual_fee: Some(word(bytes, FEE)).filter(|&fee| fee <= i32::MAX as u32),
        loans: terms & LOANS != 0,
        first_option: terms & FIRST_OPTION != 0,
        start: day(word(bytes, START)),
        ends: day(word(bytes, END)),
    }
}

/// An affiliation FM Lens had the game add or remove, and what undoing that takes.
#[derive(Debug, Clone)]
pub struct ClubLinkDeal {
    /// The club it was done from, and the club at the other end.
    pub club: u32,
    pub other: u32,
    /// The senior club and the other one, as the link holds them.
    pub first: u32,
    pub second: u32,
    pub added: bool,
    pub annual_fee: u32,
    record: u64,
    bytes: [u8; RECORD],
}

/// A change to one term of an affiliation, worked out from the game as it is now.
#[derive(Debug, Clone)]
pub struct ClubLinkPlan {
    pub club: u32,
    pub other: u32,
    pub field: String,
    pub before: i64,
    pub after: i64,
    record: u64,
    patches: Vec<crate::transfer::Patch>,
}

impl Session {
    /// Whether this build can add and remove affiliations.
    pub fn club_link_actions(&self) -> bool {
        self.profile.as_ref().is_some_and(|p| p.affiliation_terms && p.club_link_table.is_some())
            && self.layout.club.links.is_some()
            && self.game_function(|calls| calls.add_club_link).is_ok()
            && self.game_function(|calls| calls.remove_club_link).is_ok()
    }

    /// The links in the club's list, in the game's order.
    fn link_records(&self, club: &ClubSummary) -> Result<Vec<u64>, MoveError> {
        let c = &self.layout.club;
        let links = c.links.ok_or(MoveError::CallUnavailable)?;
        if self.process.read_u32(club.address + c.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let words = self.process.read_bytes(club.address + links, 16)?;
        let (begin, end) = (pointer(&words, 0), pointer(&words, 8));
        if begin == end {
            return Ok(Vec::new());
        }
        if begin == 0 || end < begin || !(end - begin).is_multiple_of(8) || end - begin > 8 * 1024 {
            return Err(MoveError::NotListed);
        }
        let bytes = self.process.read_bytes(begin, (end - begin) as usize)?;
        Ok(bytes.chunks(8).map(|chunk| pointer(chunk, 0)).collect())
    }

    fn link_bytes(&self, record: u64) -> Result<[u8; RECORD], MoveError> {
        self.process.read_bytes(record, RECORD)?.try_into().map_err(|_| MoveError::NotListed)
    }

    /// Every link between the two clubs, either way round, of any kind.
    fn links_between(&self, club: &ClubSummary, other: &ClubSummary) -> Result<Vec<(u64, [u8; RECORD])>, MoveError> {
        let mut found = Vec::new();
        for record in self.link_records(club)? {
            let bytes = self.link_bytes(record)?;
            let ends = (pointer(&bytes, 0), pointer(&bytes, 8));
            if ends == (club.address, other.address) || ends == (other.address, club.address) {
                found.push((record, bytes));
            }
        }
        Ok(found)
    }

    /// The one affiliation between the two clubs. Refused when they have none, more than one link, or a link of
    /// another kind: the game's routines tell links apart by their two clubs alone.
    fn affiliation(&self, club: &ClubSummary, other: &ClubSummary) -> Result<(u64, [u8; RECORD]), MoveError> {
        match self.links_between(club, other)?.as_slice() {
            [(record, bytes)] if AFFILIATION_KINDS.contains(&bytes[KIND]) => Ok((*record, *bytes)),
            _ => Err(MoveError::NotListed),
        }
    }

    /// Has the game make a link from `first`, the senior club, to `second` with the terms `image` holds, and list
    /// it with both. With `exact`, the link is then made to hold all `image` does from the fee on. Refused when the
    /// two have a link already, which the game would change instead.
    fn insert_link(
        &self,
        first: &ClubSummary,
        second: &ClubSummary,
        image: &[u8; RECORD],
        exact: bool,
    ) -> Result<(u64, [u8; RECORD]), MoveError> {
        let add = self.game_function(|calls| calls.add_club_link)?;
        let table = self.profile.as_ref().and_then(|p| p.club_link_table).ok_or(MoveError::CallUnavailable)?;
        if first.uid == second.uid {
            return Err(MoveError::SameClub);
        }
        if !self.links_between(first, second)?.is_empty() {
            return Err(MoveError::SameRelation);
        }
        let (before_first, before_second) = (self.link_records(first)?, self.link_records(second)?);
        let mut program = Program::new();
        program.write_u32(0, word(image, START));
        program.write_u32(8, word(image, END));
        program.push(Step::new(
            add,
            &[
                Arg::value(self.plugin.base + table),
                Arg::value(u64::from(first.uid)),
                Arg::value(u64::from(second.uid)),
                Arg::value(u64::from(image[KIND])),
                Arg::value(u64::from(word(image, TERMS))),
                Arg::scratch(0),
                Arg::scratch(8),
                Arg::value(u64::from(word(image, 0x14))),
                // On the stack: the word at 0x18 and the fee, then the bytes at 0x33, 0x34 and 0x36.
                Arg::value(u64::from(word(image, 0x18)) | u64::from(word(image, FEE)) << 32),
                Arg::value(u64::from(image[0x33]) | u64::from(image[0x34]) << 16 | u64::from(image[0x36]) << 24),
            ],
        ));
        let record = self.call_game(&program)?.results.first().copied().unwrap_or(0);

        let listed = |before: &[u64], after: Vec<u64>| {
            after
                .split_last()
                .is_some_and(|(&last, rest)| last == record && rest == before && !before.contains(&record))
        };
        if !listed(&before_first, self.link_records(first)?) || !listed(&before_second, self.link_records(second)?) {
            return Err(MoveError::CallDeclined);
        }
        let fresh = self.link_bytes(record)?;
        if (pointer(&fresh, 0), pointer(&fresh, 8), fresh[KIND]) != (first.address, second.address, image[KIND]) {
            return Err(MoveError::CallDeclined);
        }
        // The routine takes most of the record; the rest is written over what it made.
        let mut bytes = fresh;
        if exact {
            bytes[FEE..].copy_from_slice(&image[FEE..]);
        }
        if bytes != fresh {
            let mut patches = Patches::default();
            patches.push(record, fresh.to_vec(), bytes.to_vec());
            if let Err(err) = self.apply_patches(&patches.0) {
                let _ = self.take_link(first, second, record, &fresh);
                return Err(err);
            }
        }
        Ok((record, bytes))
    }

    /// Has the game take the link at `record` out of both clubs' lists and free it, provided it holds `bytes` and
    /// is the only link between the two.
    fn take_link(
        &self,
        first: &ClubSummary,
        second: &ClubSummary,
        record: u64,
        bytes: &[u8; RECORD],
    ) -> Result<(), MoveError> {
        let remove = self.game_function(|calls| calls.remove_club_link)?;
        let table = self.profile.as_ref().and_then(|p| p.club_link_table).ok_or(MoveError::CallUnavailable)?;
        match self.links_between(first, second)?.as_slice() {
            [(held, now)] if *held == record && now == bytes => {}
            _ => return Err(MoveError::Changed { address: record }),
        }
        if (pointer(bytes, 0), pointer(bytes, 8)) != (first.address, second.address) {
            return Err(MoveError::NotListed);
        }
        let (before_first, before_second) = (self.link_records(first)?, self.link_records(second)?);
        if !before_second.contains(&record) {
            return Err(MoveError::NotListed);
        }
        let mut program = Program::new();
        program.push(Step::new(
            remove,
            &[
                Arg::value(self.plugin.base + table),
                Arg::value(first.address),
                Arg::value(second.address),
                Arg::value(1),
            ],
        ));
        self.call_game(&program)?;
        let without = |before: Vec<u64>| before.into_iter().filter(|&held| held != record).collect::<Vec<_>>();
        if self.link_records(first)? == without(before_first) && self.link_records(second)? == without(before_second) {
            Ok(())
        } else {
            Err(MoveError::CallDeclined)
        }
    }

    /// Has the game add an affiliation between `club` and `other` that begins today, with `club` as the senior
    /// club or, when `senior` is false, the other way round. The senior club's players go on loan to the other; it
    /// has no fee, no first option and no end until those terms are set.
    pub fn add_club_link(
        &self,
        club: &ClubSummary,
        other: &ClubSummary,
        senior: bool,
    ) -> Result<ClubLinkDeal, MoveError> {
        let today = self.game_date().ok_or(MoveError::CallUnavailable)?;
        let mut image = [0u8; RECORD];
        image[0x14..0x18].copy_from_slice(&1u32.to_le_bytes());
        image[TERMS..TERMS + 4].copy_from_slice(&LOANS.to_le_bytes());
        image[START..START + 4].copy_from_slice(&raw_day(today).to_le_bytes());
        for at in [END, 0x28, 0x2C] {
            image[at..at + 4].copy_from_slice(&NO_DAY.to_le_bytes());
        }
        image[KIND..].copy_from_slice(&[AGREED, 0x32, 0x32, 0xFF, 0xFF, 0xFF, 0, 0]);
        let (first, second) = if senior { (club, other) } else { (other, club) };
        let (record, bytes) = self.insert_link(first, second, &image, false)?;
        Ok(ClubLinkDeal {
            club: club.uid,
            other: other.uid,
            first: first.uid,
            second: second.uid,
            added: true,
            annual_fee: 0,
            record,
            bytes,
        })
    }

    /// Has the game remove the affiliation between `club` and `other`.
    pub fn remove_club_link(&self, club: &ClubSummary, other: &ClubSummary) -> Result<ClubLinkDeal, MoveError> {
        let (record, bytes) = self.affiliation(club, other)?;
        let senior = pointer(&bytes, 0) == club.address;
        let (first, second) = if senior { (club, other) } else { (other, club) };
        self.take_link(first, second, record, &bytes)?;
        Ok(ClubLinkDeal {
            club: club.uid,
            other: other.uid,
            first: first.uid,
            second: second.uid,
            added: false,
            annual_fee: word(&bytes, FEE),
            record,
            bytes,
        })
    }

    /// Undoes an addition by having the game remove the link, if it still holds what was added, and a removal by
    /// having the game make a link that holds what the removed one did. That one goes to the end of both lists.
    /// `first` and `second` are the clubs the change names as such.
    pub fn undo_club_link(
        &self,
        first: &ClubSummary,
        second: &ClubSummary,
        done: &ClubLinkDeal,
    ) -> Result<(), MoveError> {
        if let Some(lock) = self.session_lock() {
            return Err(MoveError::Locked(lock));
        }
        if (first.uid, second.uid) != (done.first, done.second) {
            return Err(MoveError::NotAClub { uid: done.first });
        }
        if done.added {
            self.take_link(first, second, done.record, &done.bytes)
        } else {
            self.insert_link(first, second, &done.bytes, true).map(|_| ())
        }
    }

    /// Works out setting `field` of the affiliation between `club` and `other` to `value`, from `from`: `fee` in
    /// pounds a year, `loans` and `firstOption` as 0 or 1, and `ends` as a number like 20300630, or 0 for no end.
    pub fn plan_club_link(
        &self,
        club: &ClubSummary,
        other: &ClubSummary,
        field: &str,
        from: i64,
        value: i64,
    ) -> Result<ClubLinkPlan, MoveError> {
        let (record, bytes) = self.affiliation(club, other)?;
        let within = |field: &'static str, min: i64, max: i64| {
            if (min..=max).contains(&value) { Ok(()) } else { Err(MoveError::OutOfRange { field, value, min, max }) }
        };
        let terms = word(&bytes, TERMS);
        let flag = |bit: u32| if value == 1 { terms | bit } else { terms & !bit };
        let mut after = bytes;
        let mut put = |at: usize, value: u32| after[at..at + 4].copy_from_slice(&value.to_le_bytes());
        let held = match field {
            "fee" => {
                within("link.fee", 0, MAX_DEBT)?;
                put(FEE, value as u32);
                put(TERMS, if value > 0 { terms | PAID } else { terms & !PAID });
                i64::from(word(&bytes, FEE))
            }
            "loans" => {
                within("link.loans", 0, 1)?;
                put(TERMS, flag(LOANS));
                i64::from(terms & LOANS != 0)
            }
            "firstOption" => {
                within("link.firstOption", 0, 1)?;
                put(TERMS, flag(FIRST_OPTION));
                i64::from(terms & FIRST_OPTION != 0)
            }
            "ends" => {
                let earliest = self.game_date().ok_or(MoveError::CallUnavailable)?.plus_days(1).to_number();
                let end = match value {
                    0 => NO_DAY,
                    _ => {
                        within("link.ends", earliest, LAST_DAY)?;
                        let out = MoveError::OutOfRange { field: "link.ends", value, min: earliest, max: LAST_DAY };
                        raw_day(FmDate::from_number(value).ok_or(out)?)
                    }
                };
                put(END, end);
                day(word(&bytes, END)).map_or(0, FmDate::to_number)
            }
            _ => return Err(MoveError::NotListed),
        };
        if held != from {
            return Err(MoveError::Changed { address: record });
        }
        let mut patches = Patches::default();
        if after != bytes {
            patches.push(record, bytes.to_vec(), after.to_vec());
        }
        Ok(ClubLinkPlan {
            club: club.uid,
            other: other.uid,
            field: field.to_owned(),
            before: from,
            after: value,
            record,
            patches: patches.0,
        })
    }

    /// Writes a planned change of terms, provided the link is still listed and holds what the plan read.
    pub fn apply_club_link(&self, club: &ClubSummary, plan: &ClubLinkPlan) -> Result<ClubLinkPlan, MoveError> {
        self.link_listed(club, plan)?;
        self.apply_patches(&plan.patches)?;
        Ok(plan.clone())
    }

    /// Puts the terms back, provided the link is still listed and holds what the change wrote.
    pub fn undo_club_link_terms(&self, club: &ClubSummary, done: &ClubLinkPlan) -> Result<(), MoveError> {
        self.link_listed(club, done)?;
        self.undo_patches(&done.patches)
    }

    /// A freed link's memory is the game's to reuse: a change is only for a link the club still lists.
    fn link_listed(&self, club: &ClubSummary, plan: &ClubLinkPlan) -> Result<(), MoveError> {
        if club.uid != plan.club {
            return Err(MoveError::NotAClub { uid: plan.club });
        }
        if self.link_records(club)?.contains(&plan.record) {
            Ok(())
        } else {
            Err(MoveError::Changed { address: plan.record })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_links_terms() {
        let mut bytes = [0u8; RECORD];
        bytes[..8].copy_from_slice(&0x7000u64.to_le_bytes());
        bytes[8..16].copy_from_slice(&0x8000u64.to_le_bytes());
        bytes[FEE..FEE + 4].copy_from_slice(&50_000u32.to_le_bytes());
        bytes[TERMS..TERMS + 4].copy_from_slice(&(LOANS | PAID | 0x4000).to_le_bytes());
        bytes[START..START + 4].copy_from_slice(&0x07E8_0049u32.to_le_bytes());
        bytes[END..END + 4].copy_from_slice(&NO_DAY.to_le_bytes());
        bytes[KIND] = 0x10;
        let terms = link_terms(&bytes, 0x8000);
        assert_eq!((terms.kind, terms.senior, terms.annual_fee), (0x10, false, Some(50_000)));
        assert_eq!((terms.loans, terms.first_option, terms.ends), (true, false, None));
        assert_eq!(terms.start.map(|day| day.year), Some(2024));
        assert!(link_terms(&bytes, 0x7000).senior);
    }

    #[test]
    fn a_day_survives_the_games_encoding() {
        let day_in = FmDate::from_number(20_300_630).expect("a day");
        assert_eq!(day(raw_day(day_in)), Some(day_in));
        assert_eq!(day(NO_DAY), None);
    }
}
