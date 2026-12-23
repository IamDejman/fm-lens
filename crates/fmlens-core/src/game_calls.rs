//! Edits the game makes itself.
//!
//! An injury is an object from the game's own pool, a work permit a record the transfer manager
//! keeps and files, and a loan, its end or a free agent's signing (now or on a later day) a contract,
//! an offer and a move: more than values the editor can write. For those FM Lens has the game
//! run its own functions, on its main thread, through the bridge ([`fmlens_mem::call`]). Only on
//! macOS, and only on a build whose profile lists the functions ([`CallRvas`]).

use fmlens_mem::call::{Arg, Outcome, Program, Step};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

use crate::clubs::ClubSummary;
use crate::date::FmDate;
use crate::medical::HealPlan;
use crate::national::{self, Side};
use crate::players::{Nation, PlayerSummary};
use crate::profile::{CallRvas, FutureTransferLayout};
use crate::rtti::class_of;
use crate::session::Session;
use crate::staff::{StaffIndex, StaffSummary};
use crate::text::read_fm_string;
use crate::transfer::{
    MoveError, MoveTerms, PLAYER_JOB, Patches, PointerList, TransferPlan, exchange_patches, removal_patches,
};

/// The cause the game's own training injuries give `add_injury`.
const TRAINING_CAUSE: u64 = 3;

/// The reason `leave_team` takes for a released contract, as the game's editor passes it.
const RELEASED: u64 = 9;

/// A kind of injury the game knows, as a choice for [`Session::add_injury`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InjuryKind {
    pub uid: u32,
    pub name: String,
}

/// Which edits the game can make itself on this connection: those whose functions and objects this build's profile
/// names, on a system the bridge runs them on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameActions {
    pub add_injury: bool,
    pub work_permit: bool,
    pub start_loan: bool,
    pub sign_free_agent: bool,
    /// Transferring a player with a club to another, for a fee.
    pub transfer: bool,
    pub end_loan: bool,
    /// Releasing a player from his contract, as the game's editor does it.
    pub release: bool,
    /// Signing a free agent on a later day, and cancelling any transfer agreed for a later day.
    pub future_transfer: bool,
    /// Withdrawing the offers made for a player, as the game's editor does before a release.
    pub withdraw_offers: bool,
    /// Withdrawing or rejecting one offer for a player, as FM does it.
    pub end_offer: bool,
    /// Adding a club to the clubs interested in a player and taking one out, with the game's routines for the list.
    pub interest: bool,
    /// Every player of a team fully familiar with its tactic, as the game's editor does it.
    pub max_tactics: bool,
    /// Every familiarity with a tactic a team's players hold lowered to 0, which FM Lens writes itself.
    pub min_tactics: bool,
    /// The human manager made the manager of a club, as the game's editor does it.
    pub move_manager: bool,
    /// The human manager made the manager of a national team, as the game's editor does it.
    pub move_to_nation: bool,
    /// A member of staff signed for a club by the game: into a full department, or from no club at all.
    pub sign_staff: bool,
    /// A like or dislike added to a person's list, by the game's own routine.
    pub add_preference: bool,
    /// A language added to a person's list, by the game's own routine.
    pub add_language: bool,
    /// A club renamed. The editor's own write, listed here as it is offered per build like the rest.
    pub rename_club: bool,
    /// An objective of a club's vision removed, added or settled, by the game's own routines.
    pub objectives: bool,
    /// A sponsorship agreement added to a club or removed from it, by the game's own routines.
    pub sponsorships: bool,
    /// An affiliation added between two clubs or removed, by the game's own routines.
    pub club_links: bool,
    /// A club moved to the ground another club plays at, by the game's own routine.
    pub ground_moves: bool,
}

/// An FM date as the game's functions take it: the day of the year, then the year.
fn packed_date(date: FmDate) -> u32 {
    u32::from(date.day_of_year()) | u32::from(date.year) << 16
}

/// A date FM keeps for "not set": 1 January 1900.
const UNSET_DATE: u32 = 0x076C_0001;

/// The 16 bytes the game's editor starts a loan's fees from, none of them set: the same on every build read.
const LOAN_DEFAULTS: [u8; 16] = [0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

/// An injury the game gave a player, with what takes it away again.
#[derive(Debug, Clone)]
pub struct AddedInjury {
    pub player: u32,
    pub kind: String,
    pub undo: HealPlan,
}

/// A loan the game started: the player went from his club to another until `ends`.
#[derive(Debug, Clone, Copy)]
pub struct StartedLoan {
    pub player: u32,
    pub from_club: u32,
    pub to_club: u32,
    pub ends: FmDate,
    /// His squad number at his own club, which the game empties when it starts the loan.
    pub squad_number: Option<i64>,
}

/// A contract the game ended: the player left the club `from_club`, and is at the club `club_after` now, if any, with a
/// contract still or none.
#[derive(Debug, Clone, Copy)]
pub struct GameRelease {
    pub player: u32,
    pub from_club: u32,
    pub club_after: Option<u32>,
    pub contract_left: bool,
}

/// A loan the game ended: the player went back from the club he was loaned to, to his own. `starts`, `ends` and `wage`
/// are the loan's terms, for starting it again as it was.
#[derive(Debug, Clone, Copy)]
pub struct EndedLoan {
    pub player: u32,
    pub from_club: u32,
    pub to_club: u32,
    pub starts: Option<FmDate>,
    pub ends: Option<FmDate>,
    /// Pounds per week the borrowing club paid of his wage.
    pub wage: i32,
    /// Whether his own club had him on its loan list, which the game's end of a loan can change; none where it could
    /// not be read.
    pub loan_listed: Option<bool>,
    /// The squad number he kept at his own club while on loan, which starting the loan again empties.
    pub squad_number: Option<i64>,
}

/// A loan's future fee and the byte of its condition, as the loan contract holds them.
#[derive(Debug, Clone, Copy)]
struct FutureFee {
    amount: u32,
    condition: u8,
}

/// The fee condition of a loan agreed without a future fee.
const NO_FEE_CONDITION: u8 = 255;

/// The kinds of contract end the game's daily check passes for a loan that ran out, which pick its news: one for a
/// parent club a human manager runs, one for any other.
const LOAN_ENDED_HUMAN: u64 = 2;
const LOAN_ENDED: u64 = 3;

/// A free agent the game signed for a club, and the end of the contract he has now.
#[derive(Debug, Clone, Copy)]
pub struct SignedPlayer {
    pub player: u32,
    pub club: u32,
    pub expires: Option<FmDate>,
}

/// A player the game transferred from one club to another for `fee` pounds, and the end of the contract he has now.
#[derive(Debug, Clone, Copy)]
pub struct TransferredPlayer {
    pub player: u32,
    pub from_club: u32,
    pub to_club: u32,
    pub fee: i64,
    pub expires: Option<FmDate>,
}

/// Where the signing's terms map and its list of entity references sit in the call's scratch memory: three qwords
/// each, from zero.
const TERMS_MAP: usize = 0;
const REFERENCES: usize = 0x20;

/// The four-letter key of the job term of a signing ('Pcjo'): the contract job the game makes him.
const JOB_TERM: u64 = 0x5063_6A6F;
/// The contract job of a club's manager.
pub const MANAGER_JOB: u8 = 16;
/// Where the job term's integer Value is built in the call's scratch memory, after the terms map and the references.
const JOB_VALUE: usize = 0x40;
/// Where a call keeps the stand-in for the game's editor object ([`crate::profile::EditorStandIn`]): the field its
/// `tracker` lands on, zeros like the rest but its vtable.
const STAND_IN: usize = 0x100;
/// A function that only returns zero, as x86-64 and arm64 code.
const RETURNS_NULL: [&[u8]; 3] =
    [&[0x33, 0xC0, 0xC3], &[0x31, 0xC0, 0xC3], &[0x00, 0x00, 0x80, 0xD2, 0xC0, 0x03, 0x5F, 0xD6]];

/// The human manager's move to a club, worked out from the game as it is now: nothing is written. The game dismisses
/// the club's manager as it makes him its manager.
#[derive(Debug, Clone, Copy)]
pub struct ManagerPlan {
    pub member: u32,
    pub from_club: Option<u32>,
    pub to_club: u32,
    /// The member of staff who manages the club now, whom the game dismisses; none when it has none the lists know.
    pub displaced: Option<u32>,
}

/// The human manager's move to a national team, worked out from the game as it is now: nothing is written.
#[derive(Debug, Clone, Copy)]
pub struct NationalPlan {
    pub member: u32,
    /// The member of staff who manages the team now, whom the game dismisses; none when it has none the lists know.
    pub displaced: Option<u32>,
}

/// The human manager the game made the manager of `to_club`. Nothing undoes it: the manager it dismissed stays
/// dismissed, so only another move takes him back.
#[derive(Debug, Clone, Copy)]
pub struct MovedManager {
    pub member: u32,
    pub from_club: Option<u32>,
    pub to_club: u32,
}

/// A free agent the game agreed to sign for a club on a later day, `joins`; until then he stays a free agent. `offer`
/// is the id of the game's pending transfer, which undoing cancels.
#[derive(Debug, Clone, Copy)]
pub struct AgreedSigning {
    pub player: u32,
    pub club: u32,
    pub joins: FmDate,
    pub offer: u32,
}

impl AgreedSigning {
    fn is_only_transfer(&self, player: u32, transfers: &[FutureTransfer]) -> bool {
        matches!(transfers, [only] if self.matches(player, only))
    }

    pub fn matches(&self, player: u32, transfer: &FutureTransfer) -> bool {
        self.player == player
            && self.offer == transfer.offer
            && Some(self.club) == transfer.club_uid
            && Some(self.joins) == transfer.joins
    }
}

/// A transfer the game agreed for a player on a later day, as his profile shows it: he joins `club` on `joins`.
/// `offer` is the id of the game's offer, which waits for that day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FutureTransfer {
    pub offer: u32,
    pub club: Option<String>,
    pub club_uid: Option<u32>,
    pub joins: Option<FmDate>,
}

/// A transfer agreed for a later day as cancelling takes it: the offer, and the team and kind `cancel_offer` takes.
struct PendingTransfer {
    offer: u64,
    cancel: Option<(u64, u64)>,
    shown: FutureTransfer,
}

fn matches_preview(pending: &[PendingTransfer], expected: &[FutureTransfer]) -> bool {
    let mut offers = std::collections::HashSet::new();
    !pending.is_empty()
        && pending.iter().map(|p| &p.shown).eq(expected)
        && pending.iter().all(|p| offers.insert(p.shown.offer))
}

/// The key of a signing's date in its terms map: 'TrDt'.
const TRANSFER_DATE: u64 = 0x5472_4474;
/// Where the signing's date sits in the scratch memory, as the game's raw date, and the Value made from it.
const RAW_DATE: usize = 0x40;
const DATE_VALUE: usize = 0x50;
/// The key of a transfer's fee in its terms map, 'TrFe', and where its integer Value sits in the scratch memory.
const TRANSFER_FEE: u64 = 0x5472_4665;
const FEE_VALUE: usize = 0x60;
/// Where a player-coach's job term, a player's, sits in the scratch memory as an integer Value.
const PLAYER_JOB_VALUE: usize = 0x70;

/// Where cancelling puts the offer in the scratch memory: as read, and the copy that holds a reference through the call.
/// Each slot is a pointer and a u32. An empty slot follows, for giving the reference back.
const OFFER_READ: usize = 0;
const OFFER_HELD: usize = 0x10;
const NO_OFFER: usize = 0x20;
/// What `cancel_offer` cancels for: the team the player joins, or the one he leaves.
const CANCEL_JOINING: u64 = 2;
const CANCEL_LEAVING: u64 = 0;
/// The longest list of offers the editor reads.
const LONGEST_OFFERS: u64 = 1 << 20;

/// A player's work permit record, and for an ESC slot the day it began as the game keeps it.
type PermitRecord = (u64, Option<u32>);

/// A work permit for his club's country the game gave a player or took away.
#[derive(Debug, Clone, Copy)]
pub struct PermitChange {
    pub player: u32,
    /// Whether he holds one now.
    pub granted: bool,
    /// Whether he held one before.
    pub was_granted: bool,
    /// For an ESC slot he held, the day it began as the game keeps it: the 4 bytes at the record's
    /// `record_esc_since`. None for a work permit or nothing.
    pub was_esc: Option<u32>,
    /// Whether it was for the country of the club he is on loan from rather than his club's.
    pub parent: bool,
}

impl PermitChange {
    /// The day the ESC slot he held began.
    pub fn esc_since(&self) -> Option<FmDate> {
        self.was_esc.and_then(|raw| FmDate::from_raw(raw as u16, (raw >> 16) as u16))
    }
}

impl Session {
    /// Which edits the game can make itself here.
    pub fn game_actions(&self) -> GameActions {
        // Renaming a club takes none of the game's functions.
        let none = GameActions { rename_club: self.renames_clubs(), ..GameActions::default() };
        let (Some(profile), Some(calls)) = (&self.profile, self.profile.as_ref().and_then(|p| p.calls.as_ref())) else {
            return none;
        };
        #[cfg(windows)]
        if fmlens_mem::bridge::library().is_none() {
            return none;
        }
        // Resolve discovery once here, including a failed attempt. Otherwise a temporarily
        // unresponsive helper would incur a timeout for every action in this list.
        #[cfg(target_os = "macos")]
        if self.process.bridge_capabilities().is_err() {
            return none;
        }
        let available = |function: Option<u64>| function.is_some_and(|rva| self.helper_supports(rva).unwrap_or(false));
        GameActions {
            add_injury: available(calls.add_injury)
                && profile.injury_manager.is_some()
                && profile.injury_kinds.is_some()
                && self.layout.injury_kind.is_some(),
            work_permit: available(calls.set_work_permit)
                && available(calls.find_work_permit)
                && available(calls.remove_work_permit)
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some(),
            start_loan: available(calls.start_loan)
                && profile.transfer_manager.is_some()
                && profile.starting_loan.is_some()
                && self.layout.work_permit.is_some()
                && self.layout.starting_loan.is_some()
                && self.layout.loan.is_some(),
            sign_free_agent: available(calls.sign_free_agent)
                && available(calls.map_new)
                && available(calls.map_drop)
                && available(calls.refs_drop)
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some(),
            transfer: available(calls.sign_free_agent)
                && available(calls.map_new)
                && available(calls.map_drop)
                && available(calls.refs_drop)
                && available(calls.map_insert)
                && profile.editor.is_some()
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some(),
            end_loan: available(calls.end_contract)
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some()
                && self.layout.loan.is_some(),
            release: available(calls.withdraw_offers)
                && available(calls.leave_team)
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some()
                && self.layout.loan.is_some(),
            future_transfer: available(calls.sign_free_agent)
                && available(calls.map_new)
                && available(calls.map_drop)
                && available(calls.refs_drop)
                && available(calls.date_type)
                && available(calls.date_value)
                && available(calls.map_insert)
                && available(calls.value_drop)
                && available(calls.cancel_offer)
                && available(calls.drop_dated_transfer)
                && available(calls.ref_copy)
                && (available(calls.ref_drop) || available(calls.ref_assign))
                && profile.transfer_manager.is_some()
                && self.layout.work_permit.is_some()
                && self.layout.future_transfer.is_some(),
            withdraw_offers: available(calls.withdraw_offers)
                && profile.transfer_manager.is_some()
                && self.layout.bid.is_some()
                && self.layout.future_transfer.is_some(),
            end_offer: available(calls.withdraw_offer)
                && available(calls.reject_offer)
                && available(calls.ref_copy)
                && available(calls.ref_assign)
                && profile.transfer_manager.is_some()
                && self.layout.bid.is_some()
                && self.layout.future_transfer.is_some(),
            interest: available(calls.add_interest)
                && available(calls.remove_interest)
                && self.layout.bid.as_ref().is_some_and(|b| b.interest_owner.is_some()),
            max_tactics: available(calls.maximise_tactics)
                && available(calls.struct_value)
                && available(calls.map_new)
                && available(calls.map_insert)
                && available(calls.map_drop)
                && profile.editor.as_ref().is_some_and(|editor| {
                    self.process.read_bytes(self.plugin.base + editor.enabled, 1).is_ok_and(|byte| byte[0] == 1)
                })
                && self.layout.tactics.is_some(),
            min_tactics: self.layout.tactics.is_some(),
            move_to_nation: available(calls.appoint_staff)
                && available(calls.map_new)
                && available(calls.map_insert)
                && available(calls.map_drop)
                && profile.editor.is_some()
                && profile.editor_stand_in.is_some()
                && profile.human_manager.is_some()
                && self.layout.national.is_some()
                && self.layout.team.manager.is_some(),
            move_manager: available(calls.sign_free_agent)
                && available(calls.map_new)
                && available(calls.map_insert)
                && available(calls.map_drop)
                && available(calls.refs_drop)
                && profile.transfer_manager.is_some()
                && profile.editor.is_some()
                && profile.human_manager.is_some()
                && self.layout.team.manager.is_some()
                && self.layout.work_permit.is_some(),
            sign_staff: available(calls.sign_free_agent)
                && available(calls.map_new)
                && available(calls.map_insert)
                && available(calls.map_drop)
                && available(calls.refs_drop)
                && profile.transfer_manager.is_some()
                && profile.editor.is_some()
                && self.layout.work_permit.is_some(),
            add_preference: available(calls.add_relation),
            add_language: available(calls.add_language) && self.layout.language.is_some(),
            rename_club: none.rename_club,
            objectives: self.objective_actions(),
            sponsorships: self.sponsorship_actions(),
            club_links: self.club_link_actions(),
            ground_moves: self.ground_actions(),
        }
    }

    /// Has the game run `program`. Refused while the checks a change to the game's lists and records needs have not
    /// passed, as any such change is.
    pub(crate) fn call_game(&self, program: &Program) -> Result<Outcome, MoveError> {
        if let Some(lock) = self.structure_lock() {
            return Err(MoveError::Locked(lock));
        }
        #[cfg(target_os = "macos")]
        {
            let crate::profile::PluginFingerprint::MachO { uuid } = self.fingerprint else {
                return Err(MoveError::CallUnavailable);
            };
            let allowed = self.profile.as_ref().and_then(|p| p.calls.as_ref()).map(CallRvas::all).unwrap_or_default();
            Ok(self.process.call(uuid, program, |rva| allowed.contains(&rva))?)
        }
        #[cfg(windows)]
        {
            let crate::profile::PluginFingerprint::Pe { size_of_image, link_timestamp } = self.fingerprint else {
                return Err(MoveError::CallUnavailable);
            };
            let allowed = self.profile.as_ref().and_then(|p| p.calls.as_ref()).map(CallRvas::all).unwrap_or_default();
            Ok(self.process.call((size_of_image, link_timestamp), program, |rva| allowed.contains(&rva))?)
        }
    }

    /// The function `pick` names in this build's profile.
    pub(crate) fn game_function(&self, pick: impl Fn(&CallRvas) -> Option<u64>) -> Result<u64, MoveError> {
        let function =
            self.profile.as_ref().and_then(|p| p.calls.as_ref()).and_then(pick).ok_or(MoveError::CallUnavailable)?;
        if !self.helper_supports(function)? {
            return Err(MoveError::CallUnavailable);
        }
        Ok(function)
    }

    /// Only narrows the build profile. Earlier helpers have no discovery message and
    /// retain their original CALL allowlist, which still checks each complete program.
    /// On Windows the bridge library ships with the editor and knows the same profiles.
    pub(crate) fn helper_supports(&self, function: u64) -> Result<bool, MoveError> {
        #[cfg(target_os = "macos")]
        {
            let crate::profile::PluginFingerprint::MachO { uuid } = self.fingerprint else {
                return Ok(false);
            };
            Ok(listed(self.process.bridge_capabilities()?, uuid, function))
        }
        #[cfg(windows)]
        {
            let _ = function;
            Ok(fmlens_mem::bridge::library().is_some())
        }
    }

    /// The object behind the static pointer at `slot`, when it is of `class`.
    fn singleton(&self, slot: Option<u64>, class: &str) -> Result<u64, MoveError> {
        let slot = slot.ok_or(MoveError::CallUnavailable)?;
        let object = self.process.read_u64(self.plugin.base + slot)?;
        if !is_user_pointer(object) || class_of(&self.process, &self.plugin, object).as_deref() != Some(class) {
            return Err(MoveError::CallUnavailable);
        }
        Ok(object)
    }

    /// `player`'s object, checked to still be his, and not a player-coach's.
    fn player_object(&self, player: &PlayerSummary) -> Result<u64, MoveError> {
        let object = self.person_object(player)?;
        if player.shift != 0 {
            return Err(MoveError::PlayerCoach);
        }
        Ok(object)
    }

    /// `player`'s object, checked to still be his: a player-coach's too, whose fields from the person block on are
    /// read with his shift.
    pub(crate) fn person_object(&self, player: &PlayerSummary) -> Result<u64, MoveError> {
        let p = &self.layout.player;
        if self.process.read_u32(player.address + p.at(p.uid, player.shift))? != player.uid {
            return Err(MoveError::Moved { uid: player.uid });
        }
        Ok(player.address)
    }

    /// The kinds of injury in the game's database, in its order.
    pub fn injury_kinds(&self) -> Result<Vec<InjuryKind>, MoveError> {
        Ok(self.indexed_injury_kinds()?.into_iter().map(|(_, kind)| kind).collect())
    }

    /// The kinds of injury with their places in the game's table, which is what its functions take. Unnamed ones are
    /// left out.
    fn indexed_injury_kinds(&self) -> Result<Vec<(u64, InjuryKind)>, MoveError> {
        let (Some(k), Some(slot)) = (&self.layout.injury_kind, self.profile.as_ref().and_then(|p| p.injury_kinds))
        else {
            return Ok(Vec::new());
        };
        let rows = crate::competitions::table_rows(self, slot, k.table_items, &k.class, k.index, k.size)?;
        let name_at = self.layout.injury.kind_name as usize;
        let mut kinds = Vec::with_capacity(rows.len());
        for (index, (_, bytes)) in rows.into_iter().enumerate() {
            let uid = u32::from_le_bytes(bytes[k.uid as usize..k.uid as usize + 4].try_into().expect("4 bytes"));
            let text = u64::from_le_bytes(bytes[name_at..name_at + 8].try_into().expect("8 bytes"));
            if let Some(name) = read_fm_string(&self.process, text).filter(|name| !name.is_empty()) {
                kinds.push((index as u64, InjuryKind { uid, name }));
            }
        }
        Ok(kinds)
    }

    /// Has the game give `player` an injury of the kind with `kind_uid`, as its training injuries do: only a player
    /// with no current injury gets one, and the game picks how long it lasts.
    pub fn add_injury(&self, player: &PlayerSummary, kind_uid: u32) -> Result<AddedInjury, MoveError> {
        let function = self.game_function(|calls| calls.add_injury)?;
        let manager_class = self.layout.injury_kind.as_ref().map(|k| k.manager_class.as_str()).unwrap_or_default();
        let manager = self.singleton(self.profile.as_ref().and_then(|p| p.injury_manager), manager_class)?;
        let object = self.player_object(player)?;
        if !self.injuries(player)?.is_empty() {
            return Err(MoveError::AlreadyInjured);
        }
        let (index, kind) = self
            .indexed_injury_kinds()?
            .into_iter()
            .find(|(_, kind)| kind.uid == kind_uid)
            .ok_or(MoveError::NoInjuryKind { uid: kind_uid })?;

        let mut program = Program::new();
        let zero = Arg::value(0);
        program.push(Step::new(
            function,
            &[
                Arg::value(manager),
                Arg::value(object),
                Arg::value(index),
                Arg::value(TRAINING_CAUSE),
                zero,
                zero,
                zero,
                zero,
                // On the stack: no news item, then a null pointer and a u16 0.
                zero,
                zero,
                zero,
            ],
        ));
        let outcome = self.call_game(&program)?;
        if outcome.results.first().is_none_or(|&injury| !is_user_pointer(injury)) {
            return Err(MoveError::CallDeclined);
        }
        // What takes it away again: the list emptied, as healing does.
        let undo = self.plan_heal(player)?;
        Ok(AddedInjury { player: player.uid, kind: kind.name, undo })
    }

    /// Has the game give `player` a work permit for his club's country, or take his away, as its own editor does: it
    /// makes him a record without an ESC slot, where its rules say he needs one, or removes his record. A player on
    /// loan without one there has the one for his parent club's country taken away, where he holds it.
    pub fn set_work_permit(&self, player: &PlayerSummary, grant: bool) -> Result<PermitChange, MoveError> {
        let (manager, identity, club_team) = self.permit_holder(player)?;
        let (team, held, parent) = self.held_permit(player, manager, identity, club_team)?;
        match (grant, held) {
            (true, None) => {
                self.give_permit(manager, identity, team, false, false)?;
            }
            (false, Some((record, _))) => self.take_permit(manager, identity, team, record)?,
            // The profile offers Grant only without a record and Revoke only with one: the game has moved on.
            _ => return Err(MoveError::CallDeclined),
        }
        let was_esc = held.and_then(|(_, esc)| esc);
        Ok(PermitChange { player: player.uid, granted: grant, was_granted: held.is_some(), was_esc, parent })
    }

    /// Undoes `change`: a permit given is taken away again, and one taken away given back, as an ESC slot from the day
    /// it began where it was one.
    pub fn undo_work_permit(&self, player: &PlayerSummary, change: &PermitChange) -> Result<(), MoveError> {
        let w = self.layout.work_permit.as_ref().ok_or(MoveError::CallUnavailable)?;
        let (manager, identity, club_team) = self.permit_holder(player)?;
        let team = if change.parent { self.parent_team(player).ok_or(MoveError::CallDeclined)? } else { club_team };
        match (change.was_granted, self.club_permit(manager, identity, team)?) {
            (true, None) => {
                match (self.give_permit(manager, identity, team, true, change.was_esc.is_some())?, change.was_esc) {
                    // The game dates the slot today, and keeps its list of ESC slots unordered: the record gets back its
                    // own day, which is read back.
                    ((record, Some(today)), Some(since)) => {
                        self.write_patch(record + w.record_esc_since, &today.to_le_bytes(), &since.to_le_bytes())
                    }
                    _ => Ok(()),
                }
            }
            (false, Some((record, _))) => self.take_permit(manager, identity, team, record),
            _ => Err(MoveError::CallDeclined),
        }
    }

    /// Whether the game's rules say `player` needs a work permit to play for his club, asked as the game asks before it
    /// gives one: where they say he does not, it gives him none. Only reads. None where this build, the bridge FM
    /// loaded, or his team (a nation's) does not let it be asked.
    pub fn needs_work_permit(&self, player: &PlayerSummary) -> Result<Option<bool>, MoveError> {
        let check = self.profile.as_ref().and_then(|p| p.work_permit_check.as_ref());
        let (Some(check), Some(national)) = (check, self.layout.team.national) else {
            return Ok(None);
        };
        let functions =
            (self.game_function(|calls| calls.work_permit_rules), self.game_function(|calls| calls.needs_work_permit));
        let (rules_of, needs) = match functions {
            (Ok(rules_of), Ok(needs)) => (rules_of, needs),
            (Err(MoveError::CallUnavailable), _) | (_, Err(MoveError::CallUnavailable)) => return Ok(None),
            (Err(e), _) | (_, Err(e)) => return Err(e),
        };
        let (_, identity, team) = self.permit_holder(player)?;
        let base = self.plugin.base;
        // With work permits switched off the game gives none.
        if self.process.read_bytes(base + check.enabled, 1)?[0] != 1 {
            return Ok(Some(false));
        }
        if self.process.read_bytes(team + national, 1)?[0] != 0 {
            return Ok(None);
        }
        let club = self.process.read_u64(team + self.layout.team.club)?;
        let Some(nation) = self.layout.club.nation.filter(|_| is_user_pointer(club)) else {
            return Ok(None);
        };
        let nation = self.process.read_u64(club + nation)?;
        let women = self.process.read_bytes(club + self.layout.club.women, 1)?[0] & 1;
        let root = self.process.read_u64(base + check.rules)?;
        let mut program = Program::new();
        program.push(Step::new(rules_of, &[Arg::value(root), Arg::value(nation), Arg::value(u64::from(women))]));
        let rules = self.call_game(&program)?.results.first().copied().unwrap_or(0);
        // Without rules the game gives none; with them it asks, which must not be done of none.
        if !is_user_pointer(rules) {
            return Ok(Some(false));
        }
        // The date for none, where this build's profile has it: anything else there must not be passed as a date.
        let none = base + check.no_date;
        if self.process.read_u32(none)? != UNSET_DATE {
            return Ok(None);
        }
        let mut program = Program::new();
        program.push(Step::new(
            needs,
            &[
                Arg::value(rules),
                Arg::value(identity),
                Arg::value(team),
                Arg::value(1),
                Arg::value(0),
                Arg::value(6),
                Arg::value(0),
                Arg::value(none),
                Arg::value(none),
                Arg::value(0),
            ],
        ));
        // A bool.
        let needed = self.call_game(&program)?.results.first().copied().unwrap_or(0) & 1 == 1;
        Ok(Some(needed))
    }

    /// What the game's work permit functions take: the transfer manager, the player's identity block and his club
    /// team.
    fn permit_holder(&self, player: &PlayerSummary) -> Result<(u64, u64, u64), MoveError> {
        let class = self.layout.work_permit.as_ref().map(|w| w.class.as_str()).unwrap_or_default();
        let manager = self.singleton(self.profile.as_ref().and_then(|p| p.transfer_manager), class)?;
        let object = self.player_object(player)?;
        let team = self.process.read_u64(object + self.layout.player.team)?;
        if !is_user_pointer(team) {
            return Err(MoveError::FreeAgent);
        }
        Ok((manager, self.identity_block(object, 0)?, team))
    }

    /// The team whose country the player's permit is for, his record there as [`Session::club_permit`] reads it, and
    /// whether it is his parent club's team: his club team, or for a player on loan who holds no permit for that
    /// country, the parent club's where he holds one for its country. The profile shows both.
    fn held_permit(
        &self,
        player: &PlayerSummary,
        manager: u64,
        identity: u64,
        team: u64,
    ) -> Result<(u64, Option<PermitRecord>, bool), MoveError> {
        let held = self.club_permit(manager, identity, team)?;
        if held.is_none()
            && let Some(parent) = self.parent_team(player).filter(|&parent| parent != team)
            && let Some(found) = self.club_permit(manager, identity, parent)?
        {
            return Ok((parent, Some(found), true));
        }
        Ok((team, held, false))
    }

    /// The player's record for his club's country, as the game finds it, and for an ESC slot the day it began as the
    /// game keeps it; none when he holds no permit there. The game gives its place in the list of records, which is
    /// read here.
    fn club_permit(&self, manager: u64, identity: u64, team: u64) -> Result<Option<(u64, Option<u32>)>, MoveError> {
        let find = self.game_function(|calls| calls.find_work_permit)?;
        let w = self.layout.work_permit.as_ref().ok_or(MoveError::CallUnavailable)?;
        let mut program = Program::new();
        program.push(Step::new(find, &[Arg::value(manager), Arg::value(identity), Arg::value(team)]));
        let outcome = self.call_game(&program)?;
        // An int: its place, or -1.
        let Ok(index) = usize::try_from(outcome.results.first().copied().unwrap_or(u64::MAX) as u32 as i32) else {
            return Ok(None);
        };
        let records = self.permit_records().ok_or(MoveError::CallUnavailable)?;
        let record = *records.get(index).ok_or(MoveError::CallDeclined)?;
        // The record must be his: the person's id the identity block holds at +0x08.
        if self.process.read_u32(record + w.record_person)? != self.process.read_u32(identity + 8)? {
            return Err(MoveError::Changed { address: record });
        }
        let esc = self.process.read_bytes(record + w.record_flags, 1)?[0] & 1 == 1;
        let since = if esc { Some(self.process.read_u32(record + w.record_esc_since)?) } else { None };
        Ok(Some((record, since)))
    }

    /// Has the game make the player a record for his club's country: with `force` 0 and no ESC slot, as its editor
    /// does, only where its rules say he needs a permit; forced, as it was, to give back one taken away. Gives the record
    /// as [`Session::club_permit`] reads it.
    fn give_permit(
        &self,
        manager: u64,
        identity: u64,
        team: u64,
        force: bool,
        esc: bool,
    ) -> Result<(u64, Option<u32>), MoveError> {
        let set = self.game_function(|calls| calls.set_work_permit)?;
        let mut program = Program::new();
        program.push(Step::new(
            set,
            &[
                Arg::value(manager),
                Arg::value(identity),
                Arg::value(team),
                Arg::value(u64::from(force)),
                Arg::value(u64::from(esc)),
            ],
        ));
        self.call_game(&program)?;
        match self.club_permit(manager, identity, team)? {
            Some(made) if made.1.is_some() == esc => Ok(made),
            _ => Err(MoveError::CallDeclined),
        }
    }

    /// Has the game remove the player's `record`, as its editor does; it frees the record and drops it from its lists.
    fn take_permit(&self, manager: u64, identity: u64, team: u64, record: u64) -> Result<(), MoveError> {
        let remove = self.game_function(|calls| calls.remove_work_permit)?;
        let mut program = Program::new();
        program.push(Step::new(remove, &[Arg::value(manager), Arg::value(identity), Arg::value(record)]));
        self.call_game(&program)?;
        match self.club_permit(manager, identity, team)? {
            None => Ok(()),
            Some(_) => Err(MoveError::CallDeclined),
        }
    }

    /// Has the game loan `player` to the senior team of `club` from today until `ends`, as its own editor does: it
    /// makes the loan contract and moves him. Not for a player on loan already, a free agent, or a move between a men's
    /// and a women's club. The game says nothing back, so the loan is read back to tell.
    pub fn start_loan(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        ends: FmDate,
    ) -> Result<StartedLoan, MoveError> {
        self.start_loan_from(player, club, None, ends)
    }

    /// Has the game start again the loan it ended, `ended`, back to `club`: from the day it started until the day it
    /// was to end. The game's loan has the borrower pay nothing; the caller writes `ended.wage` back.
    pub fn restart_loan(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        ended: &EndedLoan,
    ) -> Result<StartedLoan, MoveError> {
        let ends = ended.ends.ok_or(MoveError::UnusualContract)?;
        self.start_loan_from(player, club, ended.starts, ends)
    }

    /// As [`Session::start_loan`], from `starts` where it is given and not after today.
    fn start_loan_from(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        starts: Option<FmDate>,
        ends: FmDate,
    ) -> Result<StartedLoan, MoveError> {
        let function = self.game_function(|calls| calls.start_loan)?;
        let (Some(rvas), Some(o)) =
            (self.profile.as_ref().and_then(|p| p.starting_loan.as_ref()), self.layout.starting_loan.as_ref())
        else {
            return Err(MoveError::CallUnavailable);
        };
        let class = self.layout.work_permit.as_ref().map(|w| w.class.as_str()).unwrap_or_default();
        let manager = self.singleton(self.profile.as_ref().and_then(|p| p.transfer_manager), class)?;
        let object = self.player_object(player)?;
        if self.loan(player).is_some() {
            return Err(MoveError::OnLoan);
        }
        let (process, layout) = (&self.process, &self.layout);
        let team = process.read_u64(object + layout.player.team)?;
        if !is_user_pointer(team) {
            return Err(MoveError::FreeAgent);
        }
        let own_club = process.read_u64(team + layout.team.club)?;
        if process.read_u32(club.address + layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        if club.address == own_club {
            return Err(MoveError::SameClub);
        }
        let women = |address: u64| process.read_bytes(address + layout.club.women, 1).map(|b| b[0]);
        if !is_user_pointer(own_club) || women(own_club)? != women(club.address)? {
            return Err(MoveError::MenAndWomen);
        }
        let senior = self.senior_team(club)?;
        let today = self.game_date().ok_or(MoveError::CallUnavailable)?;
        if ends <= today {
            let max = self.field(crate::edit::Entity::Player, "loan.ends").map_or(i64::MAX, |field| field.max);
            return Err(MoveError::OutOfRange {
                field: "loan.ends",
                value: ends.to_number(),
                min: today.plus_days(1).to_number(),
                max,
            });
        }
        let from_club = process.read_u32(own_club + layout.club.uid)?;
        let squad_number = self.squad_number(player);

        // The object as the game's editor builds it, then the player, the club and the dates.
        let mut loan = vec![0u8; o.size as usize];
        let mut put = |at: u64, bytes: &[u8]| loan[at as usize..at as usize + bytes.len()].copy_from_slice(bytes);
        put(0, &(self.plugin.base + rvas.vtable).to_le_bytes());
        put(0x08, &[0xFF; 8]);
        put(0x30, &[UNSET_DATE.to_le_bytes(), UNSET_DATE.to_le_bytes(), UNSET_DATE.to_le_bytes()].concat());
        put(0x3C, &[0xFF; 0x0D]);
        // A build that keeps them elsewhere would start the loan with fees of whatever is there.
        let defaults = process.read_bytes(self.plugin.base + rvas.defaults, 16)?;
        if defaults != LOAN_DEFAULTS {
            return Err(MoveError::CallUnavailable);
        }
        put(o.defaults, &defaults);
        put(0x6F, &[0xFF]);
        put(o.player, &self.identity_block(object, 0)?.to_le_bytes());
        put(o.club, &senior.to_le_bytes());
        put(o.starts, &packed_date(starts.filter(|&day| day <= today).unwrap_or(today)).to_le_bytes());
        put(o.ends, &packed_date(ends).to_le_bytes());

        let mut program = Program::new();
        program.write(0, &loan);
        program.push(Step::new(function, &[Arg::value(manager), Arg::scratch(0), Arg::value(1)]));
        self.call_game(&program)?;
        if self.loan(player).is_none() {
            return Err(MoveError::CallDeclined);
        }
        Ok(StartedLoan { player: player.uid, from_club, to_club: club.uid, ends, squad_number })
    }

    /// Has the game sign the free agent `player` for the senior team of `club`, as its own editor does: it makes the
    /// contract, on its own terms, and moves him. `terms` then replace its wage and end date, where given; the caller
    /// writes them. The game says whether he signed, and his team is read back to tell.
    pub fn sign_free_agent(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        terms: MoveTerms,
    ) -> Result<SignedPlayer, MoveError> {
        let (object, senior) = self.signing_target(player, club)?;
        self.check_terms(terms, self.game_date())?;
        let signed = self.run_signing(object, player.shift, senior, None, None)?;
        let expires = self.joined(object, player.shift, club, signed)?;
        // He has signed either way; a failed move leaves him in the squad the game chose.
        let _ = self.join_senior_squad(object, player.shift, club, senior);
        Ok(SignedPlayer { player: player.uid, club: club.uid, expires })
    }

    /// Has the game transfer `player` from his club to the senior team of `club` for `fee` pounds, as its own editor
    /// does: it makes the offer and the contract, on its own terms, and moves him, with its news and his history. Any
    /// club may sell, a human manager's too. `terms` then replace its wage and end date, where given; the caller
    /// writes them. His team is read back to tell. Nothing undoes it.
    pub fn transfer_player(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        terms: MoveTerms,
        fee: i64,
    ) -> Result<TransferredPlayer, MoveError> {
        let TransferPlan { from_club, to_club, object, shift, senior, .. } = self.plan_transfer(player, club, terms)?;
        let amount = i32::try_from(fee).ok().filter(|&amount| amount >= 0).ok_or(MoveError::OutOfRange {
            field: "transfer.fee",
            value: fee,
            min: 0,
            max: i64::from(i32::MAX),
        })?;
        let moved = self.run_signing(object, shift, senior, None, Some(amount))?;
        let expires = self.joined(object, shift, club, moved)?;
        // He has moved either way; a failed move leaves him in the squad the game chose.
        let _ = self.join_senior_squad(object, shift, club, senior);
        Ok(TransferredPlayer { player: player.uid, from_club, to_club, fee, expires })
    }

    /// Checks that the player `object`, his person block shifted by `shift`, plays for `club` now, after the game said
    /// whether he `joined`, and reads the end of the contract he has.
    fn joined(&self, object: u64, shift: u64, club: &ClubSummary, joined: bool) -> Result<Option<FmDate>, MoveError> {
        let (process, layout) = (&self.process, &self.layout);
        let p = &layout.player;
        let team = process.read_u64(object + p.at(p.team, shift))?;
        if !joined || !is_user_pointer(team) || process.read_u64(team + layout.team.club)? != club.address {
            return Err(MoveError::CallDeclined);
        }
        let contract = process.read_u64(object + p.at(p.contract, shift))?;
        if !is_user_pointer(contract) {
            return Ok(None);
        }
        let date = process.read_bytes(contract + layout.contract.expires, 4)?;
        Ok(FmDate::from_raw(u16::from_le_bytes([date[0], date[1]]), u16::from_le_bytes([date[2], date[3]])))
    }

    /// The game puts a young player it signs in a youth team of `club`, though his contract is with `senior`. He
    /// moves to the senior team's squad instead: off every youth list that holds him, onto the senior list. Nothing
    /// is written when he already plays for `senior`, or when the lists are not as expected.
    fn join_senior_squad(&self, object: u64, shift: u64, club: &ClubSummary, senior: u64) -> Result<(), MoveError> {
        let (process, layout) = (&self.process, &self.layout);
        let team_at = object + layout.player.at(layout.player.team, shift);
        let team = process.read_u64(team_at)?;
        if team == senior || !is_user_pointer(team) || process.read_u64(team + layout.team.club)? != club.address {
            return Ok(());
        }
        let mut teams = PointerList::read(process, club.address + layout.club.teams)?
            .ok_or(MoveError::NotListed)?
            .elements(process)?;
        teams.sort_unstable();
        teams.dedup();
        if !teams.contains(&team) {
            return Err(MoveError::NotListed);
        }
        let mut patches = Patches::default();
        // The list of the team he plays for, where he is in it, and its players.
        let mut held = None;
        for &youth in teams.iter().filter(|&&t| t != senior) {
            let Some(list) = PointerList::read(process, youth + layout.team.players)? else {
                continue;
            };
            let elements = list.elements(process)?;
            let found: Vec<usize> = (0..elements.len()).filter(|&j| elements[j] == object).collect();
            match found[..] {
                [] => {}
                [index] if youth == team => held = Some((list, index, elements)),
                [index] => removal_patches(&list, index, &elements, &mut patches),
                _ => return Err(MoveError::NotListed),
            }
        }
        let list = PointerList::read(process, senior + layout.team.players)?.ok_or(MoveError::NoRoom { players: 0 })?;
        let squad = list.elements(process)?;
        let joins = !squad.contains(&object);
        let full = joins && list.len() + 1 > list.room(process, &layout.heap)?;
        let mut emptied = Patches::default();
        match held {
            Some((youth, index, mut elements)) if full => {
                // The senior list is full. The game has just grown his youth list's block for him: the two lists
                // exchange blocks.
                elements.remove(index);
                let block = |l: &PointerList| process.read_bytes(l.begin_address(), 8 * l.slots() as usize);
                emptied = exchange_patches(
                    (&list, &block(&list)?, &[squad, vec![object]].concat()),
                    (&youth, &block(&youth)?, &elements),
                    &mut patches,
                )
                .ok_or(MoveError::NoRoom { players: list.len() })?;
            }
            held => {
                if let Some((youth, index, elements)) = held {
                    removal_patches(&youth, index, &elements, &mut patches);
                }
                if full {
                    return Err(MoveError::NoRoom { players: list.len() });
                }
                if joins {
                    self.append_patches(&list, object, &mut patches)?;
                }
            }
        }
        patches.push(team_at, team.to_le_bytes(), senior.to_le_bytes());
        self.apply_patches(&emptied.0)?;
        self.apply_patches(&patches.0).inspect_err(|_| {
            let _ = self.undo_patches(&emptied.0);
        })
    }

    /// Has the game agree to sign the free agent `player` for the senior team of `club` on `joins`, a day after
    /// today, as its own editor does with a date: it keeps the signing, pending, until that day, and makes the
    /// contract then, on its own terms. He stays a free agent until then. The game's new record of it is read back.
    pub fn sign_free_agent_later(
        &self,
        player: &PlayerSummary,
        club: &ClubSummary,
        joins: FmDate,
    ) -> Result<AgreedSigning, MoveError> {
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let manager = self.transfer_manager()?;
        let (object, senior) = self.signing_target(player, club)?;
        let today = self.game_date().ok_or(MoveError::CallUnavailable)?;
        if joins <= today {
            let max = self.field(crate::edit::Entity::Player, "contract.expires").map_or(i64::MAX, |field| field.max);
            return Err(MoveError::OutOfRange {
                field: "transfer.joins",
                value: joins.to_number(),
                min: today.plus_days(1).to_number(),
                max,
            });
        }
        if !self.future_transfers(player)?.is_empty() {
            return Err(MoveError::TransferPending);
        }
        let before = self.dated_offers(manager, f)?;
        let signed = self.run_signing(object, player.shift, senior, Some(joins), None)?;
        // One new dated record, for an offer that names him and waits for its day; and he has not joined yet.
        let added: Vec<u32> = self.dated_offers(manager, f)?.into_iter().filter(|id| !before.contains(id)).collect();
        let [offer] = added[..] else {
            return Err(MoveError::CallDeclined);
        };
        let agreed = AgreedSigning { player: player.uid, club: club.uid, joins, offer };
        let p = &self.layout.player;
        if !signed || is_user_pointer(self.process.read_u64(object + p.at(p.team, player.shift))?) {
            return Err(MoveError::CallDeclined);
        }
        // The game chooses the terms. Only record an undoable signing if the actual destination and date agree.
        let transfers = self.future_transfers(player)?;
        if !agreed.is_only_transfer(player.uid, &transfers) {
            return Err(MoveError::CallDeclined);
        }
        Ok(agreed)
    }

    /// Has the game cancel the signing of `player` it agreed for a later day, the pending transfer `offer`, as its own
    /// editor cancels a future transfer: it cancels the offer, then drops its dated record. Read back to tell.
    pub fn cancel_signing(&self, player: &PlayerSummary, agreed: AgreedSigning) -> Result<(), MoveError> {
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let manager = self.transfer_manager()?;
        // FM drops the player's first dated record. Never undo one signing across another pending deal.
        let (identity, pending) = self.cancellable_transfers(player)?;
        let [only] = pending.as_slice() else {
            return Err(MoveError::TransferPending);
        };
        let found = only.offer;
        let offer = agreed.offer;
        if !agreed.matches(player.uid, &only.shown) {
            return Err(MoveError::NotPending);
        }
        let target = only.cancel.ok_or(MoveError::CallDeclined)?;
        self.run_cancel(manager, f, found, target, identity)?;
        if self.dated_offers(manager, f)?.contains(&offer) || self.pending_offer(manager, f, offer)?.is_some() {
            return Err(MoveError::CallDeclined);
        }
        Ok(())
    }

    /// The transfers the game agreed for `player` on a later day, club to club, a free agent's signing or a loan, in
    /// the order it keeps them. Only reads memory; none where the build's layout does not place them.
    pub fn future_transfers(&self, player: &PlayerSummary) -> Result<Vec<FutureTransfer>, MoveError> {
        if self.layout.future_transfer.is_none() {
            return Ok(Vec::new());
        }
        Ok(self.pending_transfers(player)?.1.into_iter().map(|pending| pending.shown).collect())
    }

    /// What [`Self::cancel_future_transfers`] would cancel, checked as it checks them. Only reads memory.
    pub fn plan_cancel_future_transfers(&self, player: &PlayerSummary) -> Result<Vec<FutureTransfer>, MoveError> {
        let (_, pending) = self.cancellable_transfers(player)?;
        Ok(pending.into_iter().map(|pending| pending.shown).collect())
    }

    /// Has the game cancel every transfer it agreed for `player` on a later day, as its own editor does: for each, it
    /// cancels the offer, then drops a dated record of his. It drops the first record it finds of his, not the
    /// offer's, so all of them go together. Read back to tell: none of the offers waits for its day, and no record of
    /// them is left. Says what was cancelled.
    pub fn cancel_future_transfers(
        &self,
        player: &PlayerSummary,
        expected: &[FutureTransfer],
    ) -> Result<Vec<FutureTransfer>, MoveError> {
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let manager = self.transfer_manager()?;
        let (identity, pending) = self.cancellable_transfers(player)?;
        // Cancelling one offer can drop another dated record. Validate the entire batch before the first call.
        if !matches_preview(&pending, expected) {
            return Err(MoveError::Changed { address: player.address });
        }
        for transfer in &pending {
            let target = transfer.cancel.ok_or(MoveError::CallDeclined)?;
            self.run_cancel(manager, f, transfer.offer, target, identity)?;
        }
        let dated = self.dated_offers(manager, f)?;
        for transfer in &pending {
            let id = transfer.shown.offer;
            if dated.contains(&id) || self.pending_offer(manager, f, id)?.is_some() {
                return Err(MoveError::CallDeclined);
            }
        }
        Ok(pending.into_iter().map(|pending| pending.shown).collect())
    }

    /// `player`'s identity block and his transfers agreed for a later day, each with a team the game cancels it for,
    /// as [`Self::cancel_future_transfers`] needs them.
    fn cancellable_transfers(&self, player: &PlayerSummary) -> Result<(u64, Vec<PendingTransfer>), MoveError> {
        let (identity, pending) = self.pending_transfers(player)?;
        if pending.is_empty() {
            return Err(MoveError::NotPending);
        }
        if pending.iter().any(|transfer| transfer.cancel.is_none()) {
            return Err(MoveError::CallDeclined);
        }
        Ok((identity, pending))
    }

    /// `player`'s identity block and the offers the transfer manager agreed for him on a later day: each of its dated
    /// records that names him, whose offer still waits for its day. Only reads memory.
    fn pending_transfers(&self, player: &PlayerSummary) -> Result<(u64, Vec<PendingTransfer>), MoveError> {
        let f = self.layout.future_transfer.as_ref().ok_or(MoveError::CallUnavailable)?;
        let manager = self.transfer_manager()?;
        let identity = self.identity_block(self.person_object(player)?, player.shift)?;
        let (process, layout) = (&self.process, &self.layout);
        let Some(records) = self.transfer_list(manager + f.dated)? else {
            return Ok((identity, Vec::new()));
        };
        let mut pending = Vec::new();
        for record in records.elements(process)? {
            if !is_user_pointer(record) || !self.names(process.read_u64(record + f.record_person)?, identity, f)? {
                continue;
            }
            let id = process.read_u32(record + f.record_offer)?;
            // FM drops the first dated record for this player. Skipping an orphan here could remove
            // that record while cancelling a different deal. Check both person references, including stubs.
            let offer = self.pending_offer(manager, f, id)?.ok_or(MoveError::Changed { address: record })?;
            if !self.names(process.read_u64(offer + f.offer_person)?, identity, f)? {
                return Err(MoveError::Changed { address: offer });
            }
            let joining = process.read_u64(offer + f.offer_to_team)?;
            let raw = process.read_u32(record + f.record_date)?;
            pending.push(PendingTransfer {
                offer,
                cancel: self.cancel_target(f, offer)?,
                shown: FutureTransfer {
                    offer: id,
                    club: is_user_pointer(joining)
                        .then(|| crate::players::club_of_team(process, layout, joining))
                        .flatten(),
                    club_uid: crate::players::club_uid_of_team(process, layout, joining),
                    joins: FmDate::from_raw(raw as u16, (raw >> 16) as u16),
                },
            });
        }
        Ok((identity, pending))
    }

    /// Whether the person reference `person` is the player whose identity block is `identity`: that block, or a
    /// stand-in for it the game has not looked up yet.
    pub(crate) fn names(&self, person: u64, identity: u64, f: &FutureTransferLayout) -> Result<bool, MoveError> {
        if person == identity {
            return Ok(true);
        }
        if !is_user_pointer(person) {
            return Ok(false);
        }
        let process = &self.process;
        Ok(process.read_u32(person + f.person_uid)? == u32::MAX
            && process.read_u32(person + f.person_index)? == process.read_u32(identity + f.person_index)?)
    }

    /// The team and kind `cancel_offer` cancels the offer `offer` for, as the game's editor picks them: the team the
    /// player joins, else the one he leaves. None for an offer with neither.
    fn cancel_target(&self, f: &FutureTransferLayout, offer: u64) -> Result<Option<(u64, u64)>, MoveError> {
        let joining = self.process.read_u64(offer + f.offer_to_team)?;
        let leaving = self.process.read_u64(offer + f.offer_from_team)?;
        Ok(if is_user_pointer(joining) {
            Some((joining, CANCEL_JOINING))
        } else if is_user_pointer(leaving) {
            Some((leaving, CANCEL_LEAVING))
        } else {
            None
        })
    }

    /// A program that takes a reference to the offer `offer` into the slot at [`OFFER_HELD`], as the game's own
    /// callers hold one while they end an offer, and the step that gives it back, to run last.
    fn hold_offer(&self, offer: u64) -> Result<(Program, Step), MoveError> {
        let ref_copy = self.game_function(|calls| calls.ref_copy)?;
        // Rejecting gives the reference back itself and empties the slot, so release what the slot still holds and
        // never the offer by its address. Builds with only ref_drop have no reject routine.
        let release = match self.game_function(|calls| calls.ref_assign) {
            Ok(ref_assign) => Step::new(ref_assign, &[Arg::scratch(OFFER_HELD), Arg::scratch(NO_OFFER)]),
            Err(MoveError::CallUnavailable) => {
                Step::new(self.game_function(|calls| calls.ref_drop)?, &[Arg::value(offer)])
            }
            Err(error) => return Err(error),
        };
        let mut program = Program::new();
        program.write_u64(OFFER_READ, offer);
        program.push(Step::new(ref_copy, &[Arg::scratch(OFFER_HELD), Arg::scratch(OFFER_READ)]));
        Ok((program, release.cleanup()))
    }

    /// Has the game end the one live offer `offer`: the bidding club withdraws it, or with `reject` it is rejected,
    /// by the routines FM runs for either, with the arguments its own handlers pass.
    pub(crate) fn run_end_offer(&self, manager: u64, offer: u64, reject: bool) -> Result<(), MoveError> {
        let routine = self.game_function(|calls| if reject { calls.reject_offer } else { calls.withdraw_offer })?;
        let (mut program, release) = self.hold_offer(offer)?;
        let (zero, one) = (Arg::value(0), Arg::value(1));
        let held = [Arg::value(manager), Arg::scratch(OFFER_HELD)];
        let rest: &[Arg] = if reject { &[zero, zero, zero, zero] } else { &[zero, one, zero, one, zero] };
        program.push(Step::new(routine, &[&held[..], rest].concat()));
        program.push(release);
        self.call_game(&program)?;
        Ok(())
    }

    /// Has the game cancel the pending offer `offer` for the team and kind `target`, then drop a dated record of the
    /// player whose identity block is `identity`, as its own editor does for each of a player's future transfers.
    fn run_cancel(
        &self,
        manager: u64,
        f: &FutureTransferLayout,
        offer: u64,
        (team, kind): (u64, u64),
        identity: u64,
    ) -> Result<(), MoveError> {
        let cancel = self.game_function(|calls| calls.cancel_offer)?;
        let drop_dated = self.game_function(|calls| calls.drop_dated_transfer)?;
        let (mut program, release) = self.hold_offer(offer)?;
        let zero = Arg::value(0);
        program.push(Step::new(
            cancel,
            &[
                Arg::value(manager),
                Arg::scratch(OFFER_HELD),
                Arg::value(team),
                Arg::value(kind),
                zero,
                zero,
                zero,
                Arg::value(1),
                // On the stack: two zeros, as the game's editor passes.
                zero,
                zero,
            ],
        ));
        program.push(Step::new(
            drop_dated,
            &[Arg::value(manager + f.dated_owner), Arg::value(offer), Arg::value(identity)],
        ));
        program.push(release);
        self.call_game(&program)?;
        Ok(())
    }

    /// Works out making the human manager `member` the manager of the senior team of `club`, and who manages it now.
    /// Nothing is written.
    pub fn plan_manager_move(
        &self,
        member: &StaffSummary,
        club: &ClubSummary,
        staff: &StaffIndex,
    ) -> Result<ManagerPlan, MoveError> {
        let (_, senior) = self.manager_target(member, club)?;
        let manager = self.layout.team.manager.ok_or(MoveError::CallUnavailable)?;
        let sitting = self.process.read_u64(senior + manager)?;
        let displaced = self.staff_at(sitting, staff).map(|found| found.uid);
        Ok(ManagerPlan { member: member.uid, from_club: member.club_uid, to_club: club.uid, displaced })
    }

    /// Has the game make the human manager `member` the manager of the senior team of `club`, as its own editor
    /// does: it signs him with a manager's contract on its own terms, which ends the job he has, and dismisses the
    /// club's manager. His contract is read back to tell.
    pub fn move_manager(&self, member: &StaffSummary, club: &ClubSummary) -> Result<MovedManager, MoveError> {
        let (object, senior) = self.manager_target(member, club)?;
        let s = &self.layout.staff;
        let signed = self.run_staff_signing(object + s.at(s.actual_person(), member.shift), senior, MANAGER_JOB)?;

        // His contract now names the club's senior team.
        let (process, layout) = (&self.process, &self.layout);
        let contract = process.read_u64(object + s.at(s.contract, member.shift))?;
        let team = if is_user_pointer(contract) { process.read_u64(contract + layout.contract.team)? } else { 0 };
        if !signed || !is_user_pointer(team) || process.read_u64(team + layout.team.club)? != club.address {
            return Err(MoveError::CallDeclined);
        }
        Ok(MovedManager { member: member.uid, from_club: member.club_uid, to_club: club.uid })
    }

    /// Has the game sign the person at `person`, a member of staff's person block, for the team `senior` in the job
    /// `job`, a contract code, as its own editor does: it ends the contract he has, makes a new one on its own terms
    /// and puts him among the club's staff. Says whether the game says he signed.
    pub(crate) fn run_staff_signing(&self, person: u64, senior: u64, job: u8) -> Result<bool, MoveError> {
        let function = self.game_function(|calls| calls.sign_free_agent)?;
        let map_new = self.game_function(|calls| calls.map_new)?;
        let map_insert = self.game_function(|calls| calls.map_insert)?;
        let map_drop = self.game_function(|calls| calls.map_drop)?;
        let refs_drop = self.game_function(|calls| calls.refs_drop)?;
        let manager = self.transfer_manager()?;

        // The terms as the game's editor gives them: only the job, as an integer Value the map copies. The map and
        // the list are destroyed whatever the signing does.
        let mut program = Program::new();
        program.write_u64(JOB_VALUE, self.integer_type()?);
        program.write_u64(JOB_VALUE + 8, u64::from(job));
        program.push(Step::new(map_new, &[Arg::scratch(TERMS_MAP)]));
        program.push(Step::new(map_insert, &[Arg::scratch(TERMS_MAP), Arg::value(JOB_TERM), Arg::scratch(JOB_VALUE)]));
        let signing = program.push(Step::new(
            function,
            &[
                Arg::value(manager),
                Arg::value(person),
                Arg::value(senior),
                Arg::scratch(TERMS_MAP),
                Arg::scratch(REFERENCES),
                Arg::value(0),
            ],
        ));
        program.push(Step::new(refs_drop, &[Arg::scratch(REFERENCES)]).cleanup());
        program.push(Step::new(map_drop, &[Arg::scratch(TERMS_MAP)]).cleanup());
        let outcome = self.call_game(&program)?;
        Ok(outcome.results.get(signing).is_some_and(|&result| result as u8 != 0))
    }

    /// Fails unless this build's profile names all that [`Session::run_staff_signing`] calls.
    pub(crate) fn staff_signing_ready(&self) -> Result<(), MoveError> {
        for pick in [
            (|calls| calls.sign_free_agent) as fn(&CallRvas) -> Option<u64>,
            |calls| calls.map_new,
            |calls| calls.map_insert,
            |calls| calls.map_drop,
            |calls| calls.refs_drop,
        ] {
            self.game_function(pick)?;
        }
        self.transfer_manager()?;
        self.integer_type()?;
        Ok(())
    }

    /// Works out making the human manager `member` the manager of the senior national team of `nation`, the women's
    /// or the men's, and who manages it now. Nothing is written.
    pub fn plan_national_move(
        &self,
        member: &StaffSummary,
        nation: &Nation,
        women: bool,
        staff: &StaffIndex,
    ) -> Result<NationalPlan, MoveError> {
        let (_, _, sitting) = self.national_target(member, nation, women)?;
        Ok(NationalPlan { member: member.uid, displaced: self.staff_at(sitting, staff).map(|found| found.uid) })
    }

    /// Has the game make the human manager `member` the manager of the senior national team of `nation`, as its own
    /// editor does: it makes his contract with the nation and dismisses the team's manager. The job he has at a club
    /// stays. The team's manager is read back to tell: the game does nothing for a nation it does not let him manage.
    pub fn move_to_nation(&self, member: &StaffSummary, nation: &Nation, women: bool) -> Result<(), MoveError> {
        let (object, team, _) = self.national_target(member, nation, women)?;
        let profile = self.profile.as_ref().ok_or(MoveError::CallUnavailable)?;
        let editor = profile.editor.as_ref().ok_or(MoveError::CallUnavailable)?;
        let stand_in = profile.editor_stand_in.as_ref().ok_or(MoveError::CallUnavailable)?;
        let function = self.game_function(|calls| calls.appoint_staff)?;
        let map_new = self.game_function(|calls| calls.map_new)?;
        let map_insert = self.game_function(|calls| calls.map_insert)?;
        let map_drop = self.game_function(|calls| calls.map_drop)?;
        let types = self.process.read_u64(self.plugin.base + editor.value_types)?;
        if !is_user_pointer(types) {
            return Err(MoveError::CallUnavailable);
        }
        // The stand-in's method is still the one that only returns zero.
        let slot = self.plugin.base + stand_in.returns_null;
        let method = self.process.read_u64(slot)?;
        if !is_user_pointer(method)
            || !RETURNS_NULL.iter().any(|code| self.process.read_bytes(method, code.len()).is_ok_and(|at| at == *code))
        {
            return Err(MoveError::CallUnavailable);
        }
        let interface = usize::try_from(stand_in.interface.wrapping_sub(stand_in.tracker))
            .ok()
            .and_then(|apart| STAND_IN.checked_add(apart))
            .filter(|at| at + 8 <= fmlens_mem::call::SCRATCH_SIZE)
            .ok_or(MoveError::CallUnavailable)?;
        let before = usize::try_from(stand_in.tracker)
            .ok()
            .and_then(|tracker| tracker.checked_sub(STAND_IN))
            .filter(|&before| before <= fmlens_mem::call::MOST_BEFORE)
            .ok_or(MoveError::CallUnavailable)?;
        let s = &self.layout.staff;

        // The terms as the game's editor gives them: only the job, a manager's. The editor object is a stand-in:
        // no tracker, and an interface whose method answers null.
        let mut program = Program::new();
        program.write_u64(JOB_VALUE, types + editor.integer_type);
        program.write_u64(JOB_VALUE + 8, u64::from(MANAGER_JOB));
        program.write_u64(interface, slot.wrapping_sub(stand_in.method));
        program.push(Step::new(map_new, &[Arg::scratch(TERMS_MAP)]));
        program.push(Step::new(map_insert, &[Arg::scratch(TERMS_MAP), Arg::value(JOB_TERM), Arg::scratch(JOB_VALUE)]));
        program.push(Step::new(
            function,
            &[
                Arg::before(before),
                Arg::value(object + s.at(s.actual_person(), member.shift)),
                Arg::value(team),
                Arg::scratch(TERMS_MAP),
            ],
        ));
        program.push(Step::new(map_drop, &[Arg::scratch(TERMS_MAP)]).cleanup());
        self.call_game(&program)?;

        // The team's manager is him now.
        let manager = self.layout.team.manager.ok_or(MoveError::CallUnavailable)?;
        if self.process.read_u64(team + manager)? != object {
            return Err(MoveError::CallDeclined);
        }
        Ok(())
    }

    /// Whether `nation` has a senior national team of that side.
    pub fn has_national_team(&self, nation: &Nation, women: bool) -> bool {
        let side = if women { Side::Women } else { Side::Men };
        nation
            .uid
            .is_some_and(|uid| national::senior_team(&self.process, &self.layout, nation.address, uid, side).is_some())
    }

    /// The human manager `member`'s object, the senior national team of `nation` of that side and the manager the
    /// team has now (zero for none), checked for a move: he is still himself, the team is the nation's, and he does
    /// not manage it already.
    fn national_target(
        &self,
        member: &StaffSummary,
        nation: &Nation,
        women: bool,
    ) -> Result<(u64, u64, u64), MoveError> {
        self.check_human(member)?;
        let side = if women { Side::Women } else { Side::Men };
        let team = nation
            .uid
            .and_then(|uid| national::senior_team(&self.process, &self.layout, nation.address, uid, side))
            .ok_or(MoveError::NoNationalTeam)?;
        let manager = self.layout.team.manager.ok_or(MoveError::CallUnavailable)?;
        let sitting = self.process.read_u64(team + manager)?;
        if sitting == member.address {
            return Err(MoveError::ManagesAlready);
        }
        Ok((member.address, team, sitting))
    }

    /// The human manager `member`'s object and the senior team of `club`, checked for his move: he is the human
    /// manager the build was traced on, still where the lists have him, and the club is still the club and not his.
    fn manager_target(&self, member: &StaffSummary, club: &ClubSummary) -> Result<(u64, u64), MoveError> {
        self.check_human(member)?;
        if member.club_uid == Some(club.uid) {
            return Err(MoveError::SameClub);
        }
        Ok((member.address, self.senior_team(club)?))
    }

    /// `member` is the human manager, and his object still carries his UID and class.
    fn check_human(&self, member: &StaffSummary) -> Result<(), MoveError> {
        let human = self.profile.as_ref().and_then(|p| p.human_manager.as_ref()).ok_or(MoveError::CallUnavailable)?;
        let s = &self.layout.staff;
        if !member.is_human || member.shift != human.person_shift {
            return Err(MoveError::CallUnavailable);
        }
        if self.process.read_u32(member.address + s.at(s.uid, member.shift))? != member.uid
            || class_of(&self.process, &self.plugin, member.address + human.class_at).as_deref()
                != Some(human.class.as_str())
        {
            return Err(MoveError::Moved { uid: member.uid });
        }
        Ok(())
    }

    /// `player`'s object and the senior team of `club`, checked for a signing: he is a free agent (a player-coach
    /// with no job too), and the club is still the club.
    fn signing_target(&self, player: &PlayerSummary, club: &ClubSummary) -> Result<(u64, u64), MoveError> {
        let object = self.person_object(player)?;
        let (process, layout) = (&self.process, &self.layout);
        let p = &layout.player;
        if is_user_pointer(process.read_u64(object + p.at(p.team, player.shift))?)
            || is_user_pointer(process.read_u64(object + p.at(p.contract, player.shift))?)
        {
            return Err(MoveError::HasClub);
        }
        if process.read_u32(club.address + layout.club.uid)? != club.uid {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        Ok((object, self.senior_team(club)?))
    }

    /// Has the game sign the player `object`, his person block shifted by `shift`, for the team `senior`, on `joins`
    /// when given (the date term of the terms map), else today, for `fee` pounds when given (its fee term). Says
    /// whether the game says he signed.
    fn run_signing(
        &self,
        object: u64,
        shift: u64,
        senior: u64,
        joins: Option<FmDate>,
        fee: Option<i32>,
    ) -> Result<bool, MoveError> {
        let function = self.game_function(|calls| calls.sign_free_agent)?;
        let map_new = self.game_function(|calls| calls.map_new)?;
        let map_drop = self.game_function(|calls| calls.map_drop)?;
        let refs_drop = self.game_function(|calls| calls.refs_drop)?;
        let manager = self.transfer_manager()?;

        // The map and the list start empty, and are destroyed whatever the signing does.
        let mut program = Program::new();
        program.push(Step::new(map_new, &[Arg::scratch(TERMS_MAP)]));
        if let Some(joins) = joins {
            let date_type = self.game_function(|calls| calls.date_type)?;
            let date_value = self.game_function(|calls| calls.date_value)?;
            let map_insert = self.game_function(|calls| calls.map_insert)?;
            let value_drop = self.game_function(|calls| calls.value_drop)?;
            // The date, as the game's editor adds it: a date Value made from the raw date, copied into the map.
            program.write_u32(RAW_DATE, packed_date(joins));
            let kind = program.push(Step::new(date_type, &[]));
            program.push(Step::new(date_value, &[Arg::result(kind), Arg::scratch(DATE_VALUE), Arg::scratch(RAW_DATE)]));
            program.push(Step::new(
                map_insert,
                &[Arg::scratch(TERMS_MAP), Arg::value(TRANSFER_DATE), Arg::scratch(DATE_VALUE)],
            ));
            program.push(Step::new(value_drop, &[Arg::scratch(DATE_VALUE)]).cleanup());
        }
        if let Some(fee) = fee {
            let map_insert = self.game_function(|calls| calls.map_insert)?;
            // The fee, as the game's editor adds it: an integer Value (the type registry's entry, then the number),
            // which holds nothing to free.
            program.write_u64(FEE_VALUE, self.integer_type()?);
            program.write_u64(FEE_VALUE + 8, u64::from(fee as u32));
            program.push(Step::new(
                map_insert,
                &[Arg::scratch(TERMS_MAP), Arg::value(TRANSFER_FEE), Arg::scratch(FEE_VALUE)],
            ));
        }
        if shift != 0 {
            // Without a job the game gives a player-coach a staff job, so he is signed with a player's.
            let map_insert = self.game_function(|calls| calls.map_insert)?;
            program.write_u64(PLAYER_JOB_VALUE, self.integer_type()?);
            program.write_u64(PLAYER_JOB_VALUE + 8, u64::from(PLAYER_JOB));
            program.push(Step::new(
                map_insert,
                &[Arg::scratch(TERMS_MAP), Arg::value(JOB_TERM), Arg::scratch(PLAYER_JOB_VALUE)],
            ));
        }
        let signing = program.push(Step::new(
            function,
            &[
                Arg::value(manager),
                Arg::value(object + self.layout.player.at(self.layout.player.actual_person(), shift)),
                Arg::value(senior),
                Arg::scratch(TERMS_MAP),
                Arg::scratch(REFERENCES),
                Arg::value(0),
            ],
        ));
        program.push(Step::new(refs_drop, &[Arg::scratch(REFERENCES)]).cleanup());
        program.push(Step::new(map_drop, &[Arg::scratch(TERMS_MAP)]).cleanup());
        let outcome = self.call_game(&program)?;
        Ok(outcome.results.get(signing).is_some_and(|&result| result as u8 != 0))
    }

    /// The type registry's entry for an integer Value, which the game's editor builds terms with.
    fn integer_type(&self) -> Result<u64, MoveError> {
        let editor = self.profile.as_ref().and_then(|p| p.editor.as_ref()).ok_or(MoveError::CallUnavailable)?;
        let types = self.process.read_u64(self.plugin.base + editor.value_types)?;
        if !is_user_pointer(types) {
            return Err(MoveError::CallUnavailable);
        }
        Ok(types + editor.integer_type)
    }

    /// The transfer manager, which the build profile points at.
    pub(crate) fn transfer_manager(&self) -> Result<u64, MoveError> {
        let class = self.layout.work_permit.as_ref().map(|w| w.class.as_str()).unwrap_or_default();
        self.singleton(self.profile.as_ref().and_then(|p| p.transfer_manager), class)
    }

    /// A malformed list must not count as evidence that a player is clear to sign or an offer is gone.
    pub(crate) fn transfer_list(&self, header: u64) -> Result<Option<PointerList>, MoveError> {
        let list = PointerList::read_up_to(&self.process, header, LONGEST_OFFERS)?;
        if list.is_none() && self.process.read_bytes(header, 24)?.iter().any(|&byte| byte != 0) {
            return Err(MoveError::Changed { address: header });
        }
        Ok(list)
    }

    /// The ids of the offers the transfer manager `manager` has dated records of: the transfers agreed for a later day.
    fn dated_offers(&self, manager: u64, f: &FutureTransferLayout) -> Result<Vec<u32>, MoveError> {
        let Some(records) = self.transfer_list(manager + f.dated)? else {
            return Ok(Vec::new());
        };
        let mut ids = Vec::new();
        for record in records.elements(&self.process)? {
            if is_user_pointer(record) {
                ids.push(self.process.read_u32(record + f.record_offer)?);
            }
        }
        Ok(ids)
    }

    /// The offer `id` of the transfer manager `manager`, while it waits for its day.
    fn pending_offer(&self, manager: u64, f: &FutureTransferLayout, id: u32) -> Result<Option<u64>, MoveError> {
        let Some(offers) = self.transfer_list(manager + f.offers)? else {
            return Ok(None);
        };
        for offer in offers.elements(&self.process)? {
            if is_user_pointer(offer)
                && self.process.read_u32(offer + f.offer_id)? == id
                && self.process.read_bytes(offer + f.offer_status, 1)?[0] == f.pending
            {
                return Ok(Some(offer));
            }
        }
        Ok(None)
    }

    /// The UIDs of the clubs `player`'s loan would end between: the club he is loaned to, then his own. Only reads
    /// memory.
    pub fn plan_end_loan(&self, player: &PlayerSummary) -> Result<(u32, u32), MoveError> {
        let object = self.player_object(player)?;
        let terms = self.loan(player).ok_or(MoveError::NotOnLoan)?;
        // The game completes a transfer with a future fee when the loan ends, so the fee is taken out of the loan
        // first: only where the profile places the fee's condition too.
        if terms.future_fee.is_some() && self.layout.loan.as_ref().is_none_or(|l| l.fee_condition.is_none()) {
            return Err(MoveError::FutureFee);
        }
        // He plays for the club he is loaned to; his own contract names his parent club.
        let team = self.process.read_u64(object + self.layout.player.team)?;
        match (crate::players::club_uid_of_team(&self.process, &self.layout, team), terms.parent_uid) {
            (Some(borrower), Some(parent)) if borrower != parent => Ok((borrower, parent)),
            _ => Err(MoveError::UnusualContract),
        }
    }

    /// Has the game end `player`'s loan today, as its daily check does once a loan runs out: it ends the loan
    /// contract and he goes back to his own club, with the game's news of it. `human_clubs` are the UIDs of the clubs
    /// human managers run, for the news. The game says nothing back, so the loan is read back to tell. A future fee
    /// is taken out of the loan first, so he goes back rather than the transfer going through, and put back should the
    /// game not end the loan.
    pub fn end_loan(&self, player: &PlayerSummary, human_clubs: &[u32]) -> Result<EndedLoan, MoveError> {
        let function = self.game_function(|calls| calls.end_contract)?;
        let class = self.layout.work_permit.as_ref().map(|w| w.class.as_str()).unwrap_or_default();
        let manager = self.singleton(self.profile.as_ref().and_then(|p| p.transfer_manager), class)?;
        let object = self.player_object(player)?;
        let (from_club, to_club) = self.plan_end_loan(player)?;
        let loan = self.loan_contract(object, 0).ok_or(MoveError::NotOnLoan)?;
        let terms = self.loan(player).ok_or(MoveError::NotOnLoan)?;
        let loan_listed = self
            .field(crate::edit::Entity::Player, "contract.loan_listed")
            .and_then(|field| self.read_field(&player.target(), &field))
            .ok()
            .map(|value| value != 0);
        let squad_number = self.squad_number(player);
        let kind = if human_clubs.contains(&to_club) { LOAN_ENDED_HUMAN } else { LOAN_ENDED };
        let fee = self.take_future_fee(loan)?;

        let zero = Arg::value(0);
        let mut program = Program::new();
        program.push(Step::new(
            function,
            &[
                Arg::value(manager),
                Arg::value(object),
                Arg::value(loan),
                Arg::value(kind),
                zero,
                Arg::value(1),
                zero,
                zero,
                // On the stack: a byte 0 and a qword 0, as the game's own callers pass.
                zero,
                zero,
            ],
        ));
        let called = self.call_game(&program);
        // The loan is the game's to free once it has ended it, so the fee goes back only into a loan he still has.
        if self.loan_contract(object, 0) == Some(loan) {
            if let Some(fee) = fee {
                self.put_future_fee(loan, fee)?;
            }
            called?;
            return Err(MoveError::CallDeclined);
        }
        called?;
        let (process, layout) = (&self.process, &self.layout);
        let team = process.read_u64(object + layout.player.team)?;
        if self.loan_contract(object, 0).is_some() {
            return Err(MoveError::CallDeclined);
        }
        if crate::players::club_uid_of_team(process, layout, team) != Some(to_club) {
            let club = crate::players::club_of_team(process, layout, team).unwrap_or_else(|| "-".to_owned());
            return Err(MoveError::JoinedOther { club });
        }
        Ok(EndedLoan {
            player: player.uid,
            from_club,
            to_club,
            starts: terms.starts,
            ends: terms.ends,
            wage: terms.wage,
            loan_listed,
            squad_number,
        })
    }

    /// Takes the future fee out of the loan contract at `loan`, leaving it as a loan agreed without one, and gives
    /// back what it held; none for a loan without a fee. A loan whose fee's condition the profile does not place is
    /// refused.
    fn take_future_fee(&self, loan: u64) -> Result<Option<FutureFee>, MoveError> {
        let Some(l) = self.layout.loan.as_ref() else {
            return Ok(None);
        };
        let amount = self.process.read_u32(loan + l.future_fee)?;
        if amount == u32::MAX {
            return Ok(None);
        }
        let at = l.fee_condition.ok_or(MoveError::FutureFee)?;
        let held = FutureFee { amount, condition: self.process.read_bytes(loan + at, 1)?[0] };
        self.process.write_bytes(loan + at, &[NO_FEE_CONDITION])?;
        let taken = self.process.write_bytes(loan + l.future_fee, &u32::MAX.to_le_bytes());
        if taken.is_err() || self.process.read_u32(loan + l.future_fee).ok() != Some(u32::MAX) {
            self.put_future_fee(loan, held)?;
            taken?;
            return Err(MoveError::CallDeclined);
        }
        Ok(Some(held))
    }

    /// Puts the future fee `fee` back into the loan contract at `loan`, as [`Self::take_future_fee`] found it.
    fn put_future_fee(&self, loan: u64, fee: FutureFee) -> Result<(), MoveError> {
        let Some(l) = self.layout.loan.as_ref() else {
            return Ok(());
        };
        self.process.write_bytes(loan + l.future_fee, &fee.amount.to_le_bytes())?;
        if let Some(at) = l.fee_condition {
            self.process.write_bytes(loan + at, &[fee.condition])?;
        }
        Ok(())
    }

    /// Has the game release `player` from his contract, as its own editor does (at 0x238eddc): it withdraws the offers
    /// made for him, then has him leave the team his contract is with, for a release. He becomes a free agent, and the
    /// club gets no fee and no row in its transfer history, as with the editor. The checks of a release come first: a
    /// player on loan is refused, so no loan needs ending. What the game leaves him as is read back.
    pub fn release_through_game(&self, player: &PlayerSummary) -> Result<GameRelease, MoveError> {
        let withdraw = self.game_function(|calls| calls.withdraw_offers)?;
        let leave = self.game_function(|calls| calls.leave_team)?;
        let manager = self.transfer_manager()?;
        let from_club = self.plan_release(player)?.from_club;
        let (object, shift) = (self.person_object(player)?, player.shift);
        if self.loan_contract(object, shift).is_some() {
            return Err(MoveError::OnLoan);
        }
        let identity = self.identity_block(object, shift)?;
        let (process, layout) = (&self.process, &self.layout);
        let p = &layout.player;
        let contract = process.read_u64(object + p.at(p.contract, shift))?;
        let team = process.read_u64(contract + layout.contract.team)?;
        let zero = Arg::value(0);
        let mut program = Program::new();
        program.push(Step::new(
            withdraw,
            &[Arg::value(manager), Arg::value(identity), Arg::value(1), zero, zero, zero, zero],
        ));
        program.push(Step::new(
            leave,
            &[
                Arg::value(manager),
                Arg::value(identity),
                Arg::value(team),
                Arg::value(RELEASED),
                zero,
                zero,
                zero,
                Arg::value(1),
                // On the stack: a byte 1 and a qword 0, as the game's editor passes.
                Arg::value(1),
                zero,
            ],
        ));
        self.call_game(&program)?;
        let team = process.read_u64(object + p.at(p.team, shift))?;
        Ok(GameRelease {
            player: player.uid,
            from_club,
            club_after: crate::players::club_uid_of_team(process, layout, team),
            contract_left: is_user_pointer(process.read_u64(object + p.at(p.contract, shift))?),
        })
    }

    /// The senior team of `club`, checked to point back at it.
    pub(crate) fn senior_team(&self, club: &ClubSummary) -> Result<u64, MoveError> {
        let (process, layout) = (&self.process, &self.layout);
        let senior = match PointerList::read(process, club.address + layout.club.teams)? {
            Some(teams) => teams.elements(process)?.first().copied().unwrap_or(0),
            None => 0,
        };
        if !is_user_pointer(senior) || process.read_u64(senior + layout.team.club)? != club.address {
            return Err(MoveError::NotAClub { uid: club.uid });
        }
        Ok(senior)
    }

    /// The player object's identity block: where its vtable says its virtual base starts, whatever his `shift`.
    #[cfg(target_os = "macos")]
    pub(crate) fn identity_block(&self, object: u64, _shift: u64) -> Result<u64, MoveError> {
        let vtable = self.process.read_u64(object)?;
        Ok(object.wrapping_add_signed(self.process.read_u64(vtable - 0x18)? as i64))
    }

    /// The player object's identity block, his person block shifted by `shift`. MSVC's vtables keep no offset to it,
    /// so the layout places it.
    #[cfg(windows)]
    pub(crate) fn identity_block(&self, object: u64, shift: u64) -> Result<u64, MoveError> {
        Ok(object + self.layout.player.at(self.layout.player.identity(), shift))
    }
}

/// Whether the helper can call `function` in the plugin `uuid`, going by the functions it lists. A helper too old to
/// list them is tried, and the call is refused as a whole if it cannot run it.
#[cfg(target_os = "macos")]
fn listed(caps: Option<&fmlens_mem::bridge::Capabilities>, uuid: [u8; 16], function: u64) -> bool {
    caps.is_none_or(|caps| {
        caps.plugin_uuid == uuid
            && caps.max_steps > 0
            && caps.scratch_size >= fmlens_mem::call::SCRATCH_SIZE
            && caps.functions.contains(&function)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signing_readback_requires_one_matching_deal() {
        let joins = FmDate { year: 2028, month: 7, day: 1 };
        let agreed = AgreedSigning { player: 7, club: 5, joins, offer: 12 };
        let row = FutureTransfer { offer: 12, club_uid: Some(5), club: None, joins: Some(joins) };
        assert!(agreed.is_only_transfer(7, std::slice::from_ref(&row)));
        assert!(!agreed.is_only_transfer(8, std::slice::from_ref(&row)));
        assert!(!agreed.is_only_transfer(7, &[]));
        for other in [
            FutureTransfer { offer: 13, ..row.clone() },
            FutureTransfer { club_uid: Some(6), ..row.clone() },
            FutureTransfer { joins: Some(joins.plus_days(1)), ..row.clone() },
            FutureTransfer { joins: None, ..row.clone() },
        ] {
            assert!(!agreed.is_only_transfer(7, std::slice::from_ref(&other)));
            assert!(!agreed.is_only_transfer(7, &[row.clone(), other]));
        }
    }

    #[test]
    fn cancellation_requires_the_whole_reviewed_batch() {
        let row = FutureTransfer {
            offer: 12,
            club_uid: Some(5),
            club: None,
            joins: Some(FmDate { year: 2028, month: 7, day: 1 }),
        };
        let other = FutureTransfer { offer: 13, ..row.clone() };
        let pending = |shown: &FutureTransfer| PendingTransfer { offer: 0, cancel: None, shown: shown.clone() };
        let expected = [row.clone(), other.clone()];
        assert!(matches_preview(&[pending(&row), pending(&other)], &expected));
        assert!(!matches_preview(&[pending(&row)], &expected));
        assert!(!matches_preview(&[pending(&row), pending(&other)], &expected[..1]));
        assert!(!matches_preview(&[pending(&row), pending(&row)], &[row.clone(), row.clone()]));
        assert!(!matches_preview(&[pending(&row), pending(&FutureTransfer { joins: None, ..other })], &expected));
    }

    /// A helper that does not list the view refresh skips it: the edit stands and nothing is reported.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_helper_without_the_refresh_function_skips_it() {
        let caps = fmlens_mem::bridge::Capabilities {
            plugin_uuid: [7; 16],
            functions: vec![0x100],
            indirect: true,
            max_steps: 12,
            scratch_size: fmlens_mem::call::SCRATCH_SIZE,
        };
        assert!(listed(Some(&caps), [7; 16], 0x100));
        assert!(!listed(Some(&caps), [7; 16], 0x200), "not listed");
        assert!(!listed(Some(&caps), [8; 16], 0x100), "another build of FM");
        assert!(listed(None, [7; 16], 0x200), "a helper too old to list its functions is tried");
    }

    #[test]
    fn the_terms_keys_are_spelt_as_the_game_reads_them() {
        // Four letters, the first in the high byte, as the game's editor passes them.
        assert_eq!(JOB_TERM.to_be_bytes()[4..], *b"Pcjo");
        assert_eq!(TRANSFER_DATE.to_be_bytes()[4..], *b"TrDt");
    }

    /// A loan with a future fee is ended only where the fee's condition is placed, so the fee can be taken out whole.
    #[test]
    fn both_layouts_place_a_loan_fee_s_condition() {
        let layout = |text| toml::from_str::<crate::profile::Layout>(text).expect("layout").loan.expect("loans");
        assert_eq!(layout(include_str!("../../../profiles/fm27/layout.toml")).fee_condition, Some(0xF7));
        assert_eq!(layout(include_str!("../../../profiles/fm27/layout-macos.toml")).fee_condition, Some(0xF7));
    }

    #[test]
    fn the_macos_layout_places_a_team_s_manager() {
        let layout: crate::profile::Layout =
            toml::from_str(include_str!("../../../profiles/fm27/layout-macos.toml")).expect("macOS layout");
        assert_eq!(layout.team.manager, Some(0x80));
    }

    #[test]
    fn a_revoked_esc_slot_keeps_the_day_it_began() {
        let since = FmDate { year: 2027, month: 2, day: 3 };
        let change = PermitChange {
            player: 12_092_701,
            granted: false,
            was_granted: true,
            was_esc: Some(packed_date(since)),
            parent: false,
        };
        assert_eq!(change.esc_since(), Some(since));
        assert_eq!(PermitChange { was_esc: None, ..change }.esc_since(), None);
        // The game's unset day, 1 January 1900.
        assert_eq!(PermitChange { was_esc: Some(0x076C_0001), ..change }.esc_since(), None);
    }
}
