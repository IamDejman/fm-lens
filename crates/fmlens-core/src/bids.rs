//! Transfer bids for a player and the clubs interested in him.
//!
//! A bid is one of the transfer manager's offers, the same objects [`Session::future_transfers`] reads once a move is
//! agreed for a later day. The player's person block points at a list of the ids of his offers, and at a sorted list
//! of the indexes of the clubs interested in him. Both are read here. The edits have the game withdraw his offers,
//! with the routine its own editor runs before a release, and add a club to the interested ones or take one out.

use fmlens_mem::call::{Arg, Program, Step};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

use crate::clubs::ClubSummary;
use crate::date::FmDate;
use crate::players::{PlayerSummary, club_of_team, club_uid_of_team};
use crate::session::Session;
use crate::text::read_fm_string;
use crate::transfer::MoveError;

/// The longest list of offers or interested clubs a player is taken to have; a longer one is not a list.
const LONGEST: u64 = 4096;

/// What an offer is for, from the game's class of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BidKind {
    Transfer,
    Loan,
    Enquiry,
    Trial,
    Other,
}

impl BidKind {
    fn of(class: Option<&str>) -> Self {
        // MSVC's names read `.?AVLOAN_OFFER@@`; Itanium type names carry their length first.
        let name = class.map(|class| match class.strip_prefix(".?AV") {
            Some(msvc) => msvc.trim_end_matches('@'),
            None => class.trim_start_matches(|c: char| c.is_ascii_digit()),
        });
        match name {
            Some("FULL_TRANSFER_OFFER") => Self::Transfer,
            Some(class) if class.starts_with("LOAN_OFFER") => Self::Loan,
            Some("ENQUIRY_OFFER") => Self::Enquiry,
            Some("TRIAL_OFFER") => Self::Trial,
            _ => Self::Other,
        }
    }
}

/// A club FM Lens had the game list as interested in a player, or take out of that list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InterestChange {
    pub player: u32,
    pub club: u32,
    pub added: bool,
}

/// An offer for a player. `status` is the game's own code; `live` is false once the game counts it finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bid {
    /// Where the offer is, for diagnostics.
    #[serde(skip)]
    pub address: u64,
    pub offer: u32,
    pub kind: BidKind,
    /// The game's class of the offer, for kinds this does not name.
    pub class: Option<String>,
    pub status: u8,
    pub live: bool,
    /// The bidding club.
    pub club: Option<String>,
    pub club_uid: Option<u32>,
    /// The club he would leave, where the game has looked it up.
    pub from: Option<String>,
    pub from_uid: Option<u32>,
    /// The fee up front, in pounds.
    pub fee: i32,
    /// The instalments on top of it, in pounds. FM shows the two as one value.
    pub instalments: i32,
    /// Whether fees due on a condition come on top, which FM marks with a plus.
    pub add_ons: bool,
    /// The day the offer was made.
    pub made: Option<FmDate>,
}

/// A club interested in a player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InterestedClub {
    pub club: String,
    pub club_uid: u32,
}

/// The amount at the start of each `size`-byte entry of a list of an offer's fees.
fn entry_amounts(bytes: &[u8], size: usize) -> Vec<i32> {
    bytes.chunks_exact(size).filter_map(|entry| entry.first_chunk()).map(|amount| i32::from_le_bytes(*amount)).collect()
}

impl Session {
    /// The u32 values of the list `player`'s person block points at from `offset`: empty when he has none.
    fn person_ids(&self, player: &PlayerSummary, offset: u64) -> Result<Vec<u32>, MoveError> {
        let p = &self.layout.player;
        let object = self.person_object(player)?;
        let header = self.process.read_u64(object + p.at(p.person_block, player.shift) + offset)?;
        if header == 0 {
            return Ok(Vec::new());
        }
        if !is_user_pointer(header) {
            return Err(MoveError::Changed { address: header });
        }
        let (begin, end) = (self.process.read_u64(header)?, self.process.read_u64(header + 8)?);
        if begin == end {
            return Ok(Vec::new());
        }
        if !is_user_pointer(begin) || end < begin || !(end - begin).is_multiple_of(4) || end - begin > 4 * LONGEST {
            return Err(MoveError::Changed { address: header });
        }
        let bytes = self.process.read_bytes(begin, (end - begin) as usize)?;
        Ok(bytes.as_chunks::<4>().0.iter().map(|id| u32::from_le_bytes(*id)).collect())
    }

    /// The amounts of the clause entries in the (begin, end) list at `list`: `size` bytes each, the amount first.
    fn clause_amounts(&self, list: u64, size: usize) -> Result<Vec<i32>, MoveError> {
        let (begin, end) = (self.process.read_u64(list)?, self.process.read_u64(list + 8)?);
        if begin == end {
            return Ok(Vec::new());
        }
        let entry = size as u64;
        if !is_user_pointer(begin) || end < begin || !(end - begin).is_multiple_of(entry) || end - begin > entry * 64 {
            return Err(MoveError::Changed { address: list });
        }
        Ok(entry_amounts(&self.process.read_bytes(begin, (end - begin) as usize)?, size))
    }

    /// Every offer the game holds for `player`, live or finished, as his own list names them. Only reads memory.
    pub fn bids(&self, player: &PlayerSummary) -> Result<Vec<Bid>, MoveError> {
        let (Some(b), Some(f)) = (self.layout.bid.as_ref(), self.layout.future_transfer.as_ref()) else {
            return Err(MoveError::CallUnavailable);
        };
        let ids = self.person_ids(player, b.person_offers)?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let manager = self.transfer_manager()?;
        let Some(offers) = self.transfer_list(manager + f.offers)? else {
            return Ok(Vec::new());
        };
        let offers = offers.elements(&self.process)?;
        let identity = self.identity_block(self.person_object(player)?, player.shift)?;
        let (process, layout) = (&self.process, &self.layout);
        let mut bids = Vec::new();
        // The game leaves ids of offers it has dropped in the list, as -1 or pointing at an empty slot.
        for id in ids.into_iter().filter(|&id| id != u32::MAX) {
            let Some(&offer) = offers.get(id as usize).filter(|&&offer| is_user_pointer(offer)) else {
                continue;
            };
            if process.read_u32(offer + f.offer_id)? != id
                || !self.names(process.read_u64(offer + f.offer_person)?, identity, f)?
            {
                continue;
            }
            let status = process.read_bytes(offer + f.offer_status, 1)?[0];
            let class = crate::rtti::class_of(process, &self.plugin, offer);
            let (to, from) = (process.read_u64(offer + f.offer_to_team)?, process.read_u64(offer + f.offer_from_team)?);
            let shared = process.read_u64(offer + b.shared)?;
            let live = !b.finished.contains(&status);
            // A finished offer can keep a pointer to clause data the game has freed, so only a live one's is read.
            let (instalments, add_ons) = if live && is_user_pointer(shared) {
                let mut add_ons = false;
                for &list in &b.add_ons {
                    add_ons |= !self.clause_amounts(shared + list, 8)?.is_empty();
                }
                (self.clause_amounts(shared + b.instalments, b.instalment_size)?, add_ons)
            } else {
                (Vec::new(), false)
            };
            let made = process.read_u32(offer + b.made)?;
            let club = |team: u64| is_user_pointer(team).then(|| club_of_team(process, layout, team)).flatten();
            bids.push(Bid {
                address: offer,
                offer: id,
                kind: BidKind::of(class.as_deref()),
                class,
                status,
                live,
                club: club(to),
                club_uid: club_uid_of_team(process, layout, to),
                from: club(from),
                from_uid: club_uid_of_team(process, layout, from),
                fee: process.read_u32(offer + b.fee)? as i32,
                instalments: instalments.iter().fold(0, |sum, &amount| sum.saturating_add(amount)),
                add_ons,
                made: FmDate::from_raw(made as u16, (made >> 16) as u16),
            });
        }
        Ok(bids)
    }

    /// The offers withdrawing would withdraw for `player`: his live ones. The error says why they cannot be: he has
    /// none, or one of them is a move agreed for a later day, which the routine would cancel too and Cancel transfer
    /// is for. Only reads memory.
    pub fn plan_withdraw_offers(&self, player: &PlayerSummary) -> Result<Vec<Bid>, MoveError> {
        self.game_function(|calls| calls.withdraw_offers)?;
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let open: Vec<Bid> = self.bids(player)?.into_iter().filter(|bid| bid.live).collect();
        if open.iter().any(|bid| bid.status == f.pending) {
            return Err(MoveError::TransferPending);
        }
        if open.is_empty() {
            return Err(MoveError::NoOffers);
        }
        Ok(open)
    }

    /// Has the game withdraw the offers made for `player`, with the routine its editor runs before a release:
    /// `withdraw_offers(manager, identity block, 1, 0, 0, 0, 0)`, which cancels each unfinished offer of his that
    /// names a bidding team and drops its dated record. `expected` are the ids the user was shown; any other set of
    /// live offers is refused. The offers the game no longer counts live are returned; nothing undoes it.
    pub fn withdraw_offers(&self, player: &PlayerSummary, expected: &[u32]) -> Result<Vec<Bid>, MoveError> {
        let withdraw = self.game_function(|calls| calls.withdraw_offers)?;
        let manager = self.transfer_manager()?;
        let object = self.person_object(player)?;
        let open = self.plan_withdraw_offers(player)?;
        if !open.iter().map(|bid| bid.offer).eq(expected.iter().copied()) {
            return Err(MoveError::Changed { address: object });
        }
        let identity = self.identity_block(object, player.shift)?;
        let zero = Arg::value(0);
        let mut program = Program::new();
        program.push(Step::new(
            withdraw,
            &[Arg::value(manager), Arg::value(identity), Arg::value(1), zero, zero, zero, zero],
        ));
        self.call_game(&program)?;
        let after = self.bids(player)?;
        let withdrawn: Vec<Bid> =
            open.into_iter().filter(|bid| !after.iter().any(|now| now.offer == bid.offer && now.live)).collect();
        if withdrawn.is_empty() {
            return Err(MoveError::CallDeclined);
        }
        Ok(withdrawn)
    }

    /// Has the game end the one offer `offer` for `player`: the bidding club withdraws it, or with `reject` the club
    /// it was made to rejects it. Only a live transfer or loan offer that is not yet an agreed move is taken; the
    /// offer the game no longer counts live is returned, and nothing undoes it.
    pub fn end_offer(&self, player: &PlayerSummary, offer: u32, reject: bool) -> Result<Bid, MoveError> {
        self.game_function(|calls| if reject { calls.reject_offer } else { calls.withdraw_offer })?;
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let manager = self.transfer_manager()?;
        let bid = self
            .bids(player)?
            .into_iter()
            .find(|bid| bid.offer == offer && bid.live)
            .ok_or(MoveError::Changed { address: self.person_object(player)? })?;
        if bid.status == f.pending {
            return Err(MoveError::TransferPending);
        }
        if !matches!(bid.kind, BidKind::Transfer | BidKind::Loan) {
            return Err(MoveError::CallUnavailable);
        }
        self.run_end_offer(manager, bid.address, reject)?;
        if self.bids(player)?.iter().any(|now| now.offer == offer && now.live) {
            return Err(MoveError::CallDeclined);
        }
        Ok(bid)
    }

    /// The clubs the game lists as interested in `player`, in its order. Only reads memory.
    pub fn interested_clubs(&self, player: &PlayerSummary) -> Result<Vec<InterestedClub>, MoveError> {
        let b = self.layout.bid.as_ref().ok_or(MoveError::CallUnavailable)?;
        let indexes = self.person_ids(player, b.interested_clubs)?;
        if indexes.is_empty() {
            return Ok(Vec::new());
        }
        let c = &self.layout.club;
        // A club's index is the u32 before its UID. Where each club is does not change within a career, so the
        // lookup is made once for the session; every hit is still checked against the club it finds.
        if self.club_indexes.get().is_none() {
            // Fills the lookup itself, so it cannot run inside the `get_or_init` below: that would wait on itself.
            let _ = self.clubs();
        }
        let by_index = self.club_indexes.get_or_init(Default::default);
        let mut clubs = Vec::new();
        for index in indexes {
            let club = *by_index.get(&index).ok_or(MoveError::Changed { address: u64::from(index) })?;
            if self.process.read_u32(club + c.uid - 4)? != index {
                return Err(MoveError::Changed { address: club });
            }
            let name = read_fm_string(&self.process, self.process.read_u64(club + c.name)?);
            clubs.push(InterestedClub {
                club: name.unwrap_or_default(),
                club_uid: self.process.read_u32(club + c.uid)?,
            });
        }
        Ok(clubs)
    }

    /// Has the game list `club` among the clubs interested in `player` (`interested`), or take it out, with its own
    /// routines for the list: `(person block, club)`. Refused where the list already says so, and for the club he
    /// plays for, which the game never lists. The list is read again afterwards.
    pub fn set_interest(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        interested: bool,
    ) -> Result<InterestChange, MoveError> {
        let routine =
            self.game_function(|calls| if interested { calls.add_interest } else { calls.remove_interest })?;
        let p = &self.layout.player;
        let owner = self.layout.bid.as_ref().and_then(|b| b.interest_owner).ok_or(MoveError::CallUnavailable)?;
        let object = self.person_object(player)?;
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        let listed = |session: &Self| -> Result<bool, MoveError> {
            Ok(session.interested_clubs(player)?.iter().any(|found| found.club_uid == club.uid))
        };
        if listed(self)? == interested || (interested && player.club_uid == Some(club.uid)) {
            return Err(MoveError::Changed { address: club.address });
        }
        let block = object + p.at(p.person_block, player.shift) + owner;
        let mut program = Program::new();
        program.push(Step::new(routine, &[Arg::value(block), Arg::value(club.address)]));
        self.call_game(&program)?;
        if listed(self)? != interested {
            return Err(MoveError::CallDeclined);
        }
        Ok(InterestChange { player: player.uid, club: club.uid, added: interested })
    }

    /// Undoes a change to the clubs interested in `player`, with the game's other routine, where the list still
    /// says what the change left.
    pub fn undo_interest(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        done: &InterestChange,
    ) -> Result<(), MoveError> {
        if (player.uid, club.uid) != (done.player, done.club) {
            return Err(MoveError::NotAClub { uid: done.club });
        }
        self.set_interest(player, club, !done.added).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_comes_from_the_class() {
        assert_eq!(BidKind::of(Some("FULL_TRANSFER_OFFER")), BidKind::Transfer);
        assert_eq!(BidKind::of(Some("10LOAN_OFFER")), BidKind::Loan);
        assert_eq!(BidKind::of(Some("ENQUIRY_OFFER")), BidKind::Enquiry);
        assert_eq!(BidKind::of(Some("DRAFT_OFFER")), BidKind::Other);
        assert_eq!(BidKind::of(Some(".?AVFULL_TRANSFER_OFFER@@")), BidKind::Transfer);
        assert_eq!(BidKind::of(Some(".?AVLOAN_OFFER@@")), BidKind::Loan);
        assert_eq!(BidKind::of(Some(".?AVTRIAL_OFFER@@")), BidKind::Trial);
        assert_eq!(BidKind::of(Some(".?AVB_CLUB_MOVE_OFFER@@")), BidKind::Other);
        assert_eq!(BidKind::of(None), BidKind::Other);
    }

    #[test]
    fn instalments_are_read_at_each_platforms_entry_size() {
        // One of 1,778,629 over 36 months, paid every 12, as Windows holds it, then the same one twice.
        let entry = [0xC5, 0x23, 0x1B, 0, 0x24, 0x7F, 0, 0, 12, 0xEB, 0xDF, 0x39];
        assert_eq!(entry_amounts(&entry, 12), [1_778_629]);
        assert_eq!(entry_amounts(&[entry, entry].concat(), 12), [1_778_629, 1_778_629]);
        assert_eq!(entry_amounts(&entry[..8], 8), [1_778_629]);
    }

    #[test]
    fn both_layouts_place_offers() {
        let mac: crate::profile::Layout =
            toml::from_str(include_str!("../../../profiles/fm27/layout-macos.toml")).expect("macOS layout");
        let bid = mac.bid.expect("the macOS layout places a player's offers");
        // An agreed move (19) and an accepted bid (8) are live; a completed one (20) is not.
        assert!(!bid.finished.contains(&19) && !bid.finished.contains(&8) && bid.finished.contains(&20));
        assert!(mac.future_transfer.is_some(), "offers are read through the future transfers' list");
        let windows: crate::profile::Layout =
            toml::from_str(include_str!("../../../profiles/fm27/layout.toml")).expect("Windows layout");
        let windows_bid = windows.bid.expect("the Windows layout places a player's offers");
        // The Windows person block holds both lists 0x30 further on; the offer itself is laid out the same.
        assert_eq!(windows_bid.person_offers, bid.person_offers + 0x30);
        assert_eq!(windows_bid.interested_clubs, bid.interested_clubs + 0x30);
        // The routines for the list take the object that holds it: at +0x88 on macOS, +0x90 on Windows.
        assert_eq!(bid.interest_owner.map(|owner| bid.interested_clubs - owner), Some(0x88));
        assert_eq!(windows_bid.interest_owner.map(|owner| windows_bid.interested_clubs - owner), Some(0x90));
        assert_eq!((windows_bid.fee, windows_bid.made, windows_bid.shared), (bid.fee, bid.made, bid.shared));
        // The Windows compiler gives an instalment 12 bytes where the macOS one packs the same three values into 8.
        assert_eq!((windows_bid.instalment_size, bid.instalment_size), (12, 8));
        assert_eq!(windows_bid.finished, bid.finished);
        assert!(windows.future_transfer.is_some());
    }
}
