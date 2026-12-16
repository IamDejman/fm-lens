//! Adding and removing a club's sponsorship agreements with the game's own routines; see
//! docs/recon/fm27-sponsorships.md. The game makes the record and puts it in the club's list, or takes it out and
//! frees it. FM Lens only fills in the terms of the record the game has just made.

use fmlens_mem::call::{Arg, Program, Step};

use crate::clubs::{MAX_DEBT, MEMBERSHIP};
use crate::{ClubSummary, FmDate, MoveError, Session};

/// A sponsorship record: start and end dates, the total, the amount per season, the club's reputation when it was
/// agreed (0x12), the kind (0x14) and a byte that is 1 on every agreement a club holds (0x15).
const RECORD: usize = 24;
/// The kinds an agreement can be added as: main kit, stadium, general, shirt sleeve and kit manufacturer.
pub const SPONSORSHIP_KINDS: [u8; 5] = [1, 3, 4, 19, 22];
/// What the game's routine makes: an agreement of kind 10 worth the total it is given, over one year.
const FRESH_KIND: u8 = 10;
const FRESH_TOTAL: i32 = 1;
/// The reputation the game records for a club without a team.
const NO_REPUTATION: u16 = 1500;

/// An agreement FM Lens had the game add to a club or remove from it, and what undoing that takes.
#[derive(Debug, Clone)]
pub struct SponsorshipDeal {
    pub club: u32,
    pub added: bool,
    pub kind: u8,
    pub annual: i32,
    pub total: i32,
    /// The day it ends, as a number like 20300630.
    pub expires: i64,
    record: u64,
    bytes: [u8; RECORD],
}

fn terms(bytes: &[u8; RECORD]) -> (u8, i32, i32, i64) {
    let word = |at: usize| i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let day = u16::from_le_bytes([bytes[4], bytes[5]]);
    let year = u16::from_le_bytes([bytes[6], bytes[7]]);
    (bytes[0x14], word(12), word(8), FmDate::from_raw(day, year).map_or(0, FmDate::to_number))
}

/// The record a new agreement holds: the game's own start date and date flags, and the terms asked for.
fn filled(fresh: &[u8; RECORD], kind: u8, annual: i32, total: i32, expires: FmDate, reputation: u16) -> [u8; RECORD] {
    let mut bytes = *fresh;
    let flags = u16::from_le_bytes([fresh[4], fresh[5]]) & !0x1FF;
    bytes[4..6].copy_from_slice(&(flags | expires.day_of_year()).to_le_bytes());
    bytes[6..8].copy_from_slice(&expires.year.to_le_bytes());
    bytes[8..12].copy_from_slice(&total.to_le_bytes());
    bytes[12..16].copy_from_slice(&annual.to_le_bytes());
    bytes[0x10..0x12].fill(0);
    bytes[0x12..0x14].copy_from_slice(&reputation.to_le_bytes());
    bytes[0x14..].copy_from_slice(&[kind, 1, 0, 0]);
    bytes
}

impl Session {
    /// Whether this build can add and remove sponsorship agreements.
    pub fn sponsorship_actions(&self) -> bool {
        self.profile.as_ref().is_some_and(|p| p.sponsorships.is_some())
            && self.game_function(|calls| calls.add_sponsorship).is_ok()
            && (self.game_function(|calls| calls.remove_sponsorship).is_ok()
                || self.game_function(|calls| calls.free_sponsorship).is_ok())
    }

    /// The club's list of agreements and the address of each record in it.
    fn deals(&self, club: &ClubSummary) -> Result<(u64, Vec<u64>), MoveError> {
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let offset = self.profile.as_ref().and_then(|p| p.sponsorships).ok_or(MoveError::CallUnavailable)?;
        let list = self.process.read_u64(club.address + offset)?;
        let records = self.sponsorship_records(club).ok_or(MoveError::NotListed)?;
        Ok((list, records.into_iter().map(|(record, _)| record).collect()))
    }

    fn deal_bytes(&self, address: u64) -> Result<[u8; RECORD], MoveError> {
        self.process.read_bytes(address, RECORD)?.try_into().map_err(|_| MoveError::NotListed)
    }

    /// Has the game make an agreement for the club and put it in its list, then writes `fill` of what the game
    /// made over it. If that write is refused, the game takes the new agreement out again.
    fn insert_deal(
        &self,
        club: &ClubSummary,
        fill: impl FnOnce(&[u8; RECORD]) -> [u8; RECORD],
    ) -> Result<(u64, [u8; RECORD]), MoveError> {
        let add = self.game_function(|calls| calls.add_sponsorship)?;
        let (_, before) = self.deals(club)?;
        let mut program = Program::new();
        program.push(Step::new(
            add,
            &[Arg::value(club.address), Arg::value(FRESH_TOTAL as u64), Arg::value(1), Arg::value(0)],
        ));
        self.call_game(&program)?;

        let (_, after) = self.deals(club)?;
        let record = match after.split_last() {
            Some((&record, rest)) if rest == before && !before.contains(&record) => record,
            _ => return Err(MoveError::CallDeclined),
        };
        let fresh = self.deal_bytes(record)?;
        if (fresh[0x14], i32::from_le_bytes([fresh[8], fresh[9], fresh[10], fresh[11]])) != (FRESH_KIND, FRESH_TOTAL) {
            return Err(MoveError::CallDeclined);
        }
        let bytes = fill(&fresh);
        let mut patches = crate::transfer::Patches::default();
        patches.push(record, fresh.to_vec(), bytes.to_vec());
        if let Err(err) = self.apply_patches(&patches.0) {
            let _ = self.take_deal(club, record, &fresh);
            return Err(err);
        }
        Ok((record, bytes))
    }

    /// Has the game take the agreement at `record` out of the club's list and free it, provided it holds `bytes`.
    fn take_deal(&self, club: &ClubSummary, record: u64, bytes: &[u8; RECORD]) -> Result<(), MoveError> {
        let remove = self.game_function(|calls| calls.remove_sponsorship);
        let free = self.game_function(|calls| calls.free_sponsorship);
        let (list, before) = self.deals(club)?;
        let index = before.iter().position(|&held| held == record).ok_or(MoveError::Changed { address: record })?;
        if self.deal_bytes(record)? != *bytes {
            return Err(MoveError::Changed { address: record });
        }
        let expected: Vec<u64> = before.iter().copied().filter(|&held| held != record).collect();
        let mut program = Program::new();
        match (remove, free) {
            (Ok(remove), _) => {
                program.push(Step::new(remove, &[Arg::value(list), Arg::value(index as u64)]));
            }
            // The game has no routine of its own here: close the gap in the list as it does in place, then have
            // it take the record back.
            (Err(_), Ok(free)) => {
                let begin = self.process.read_u64(list)?;
                let end = self.process.read_u64(list + 8)?;
                if end != begin + 8 * before.len() as u64 {
                    return Err(MoveError::Changed { address: list });
                }
                let words = |records: &[u64]| records.iter().flat_map(|r| r.to_le_bytes()).collect::<Vec<u8>>();
                let mut patches = crate::transfer::Patches::default();
                patches.push(begin + 8 * index as u64, words(&before[index..]), {
                    let mut tail = words(&before[index + 1..]);
                    tail.extend_from_slice(&record.to_le_bytes());
                    tail
                });
                patches.push(list + 8, end.to_le_bytes(), (end - 8).to_le_bytes());
                self.apply_patches(&patches.0)?;
                program.push(Step::new(free, &[Arg::value(record)]));
            }
            (Err(err), Err(_)) => return Err(err),
        }
        self.call_game(&program)?;
        let (_, after) = self.deals(club)?;
        if after == expected { Ok(()) } else { Err(MoveError::CallDeclined) }
    }

    /// Has the game add an agreement of `kind` (one of [`SPONSORSHIP_KINDS`]) to the club, starting today, worth
    /// `annual` pounds a season and `total` in all, ending on `expires` (a number like 20300630).
    pub fn add_sponsorship(
        &self,
        club: &ClubSummary,
        kind: u8,
        annual: i64,
        total: i64,
        expires: i64,
    ) -> Result<SponsorshipDeal, MoveError> {
        let within = |field: &'static str, value: i64, min: i64, max: i64| {
            if (min..=max).contains(&value) { Ok(()) } else { Err(MoveError::OutOfRange { field, value, min, max }) }
        };
        if !SPONSORSHIP_KINDS.contains(&kind) {
            return Err(MoveError::NotListed);
        }
        within("sponsorship.total", total, 1, MAX_DEBT)?;
        within("sponsorship.annual", annual, 1, total)?;
        let earliest = self.game_date().ok_or(MoveError::CallUnavailable)?.plus_days(1).to_number();
        within("sponsorship.expires", expires, earliest, 21_001_231)?;
        let end = FmDate::from_number(expires).ok_or(MoveError::OutOfRange {
            field: "sponsorship.expires",
            value: expires,
            min: earliest,
            max: 21_001_231,
        })?;
        let reputation = club.reputation.unwrap_or(NO_REPUTATION);
        let (record, bytes) =
            self.insert_deal(club, |fresh| filled(fresh, kind, annual as i32, total as i32, end, reputation))?;
        Ok(SponsorshipDeal {
            club: club.uid,
            added: true,
            kind,
            annual: annual as i32,
            total: total as i32,
            expires,
            record,
            bytes,
        })
    }

    /// Has the game remove the agreement numbered `index` among the club's, shown as worth `annual` a season and
    /// `total` in all; one that holds something else by now is refused, and so is the club membership record.
    pub fn remove_sponsorship(
        &self,
        club: &ClubSummary,
        index: usize,
        annual: i64,
        total: i64,
    ) -> Result<SponsorshipDeal, MoveError> {
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let records = self.numbered_sponsorships(club).ok_or(MoveError::NotListed)?;
        let record = records.get(index).ok_or(MoveError::NotInList { index })?.0;
        let bytes = self.deal_bytes(record)?;
        let (kind, held_annual, held_total, expires) = terms(&bytes);
        if kind == MEMBERSHIP {
            return Err(MoveError::NotListed);
        }
        if (i64::from(held_annual), i64::from(held_total)) != (annual, total) {
            return Err(MoveError::Changed { address: record });
        }
        self.take_deal(club, record, &bytes)?;
        Ok(SponsorshipDeal {
            club: club.uid,
            added: false,
            kind,
            annual: held_annual,
            total: held_total,
            expires,
            record,
            bytes,
        })
    }

    /// Undoes an addition by having the game remove the agreement, if it still holds what was added, and a removal
    /// by having the game add an agreement that holds what the removed one did. That one goes to the end of the list.
    pub fn undo_sponsorship_deal(&self, club: &ClubSummary, done: &SponsorshipDeal) -> Result<(), MoveError> {
        if let Some(lock) = self.session_lock() {
            return Err(MoveError::Locked(lock));
        }
        if club.uid != done.club {
            return Err(MoveError::NotAClub { uid: done.club });
        }
        if done.added {
            self.take_deal(club, done.record, &done.bytes)
        } else {
            self.insert_deal(club, |_| done.bytes).map(|_| ())
        }
    }

    /// Whether `address` lies in one of the club's sponsorship records as the list holds them now.
    pub(crate) fn in_sponsorship(&self, club: &ClubSummary, address: u64) -> bool {
        self.deals(club).is_ok_and(|(_, records)| records.iter().any(|&r| (r..r + RECORD as u64).contains(&address)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_agreement_keeps_the_games_start_and_date_flags() {
        let mut fresh = [0u8; RECORD];
        fresh[..8].copy_from_slice(&[0x9a, 0x00, 0xec, 0x07, 0x9b, 0x32, 0xed, 0x07]);
        fresh[8] = 1;
        fresh[12] = 1;
        fresh[0x14..].copy_from_slice(&[FRESH_KIND, 0, 1, 0]);
        let end = FmDate::from_number(20_300_630).unwrap();
        let bytes = filled(&fresh, 4, 2_000_000, 6_000_000, end, 9075);
        assert_eq!(bytes[..4], fresh[..4]);
        assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 0x3200 | end.day_of_year());
        assert_eq!(terms(&bytes), (4, 2_000_000, 6_000_000, 20_300_630));
        assert_eq!(bytes[0x10..], [0, 0, 0x73, 0x23, 4, 1, 0, 0]);
    }
}
