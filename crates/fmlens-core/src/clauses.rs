//! A player's contract clauses and bonuses: changing what one pays or depends on, taking one out, and adding a
//! release clause.
//!
//! A contract lists them at `clauses` (see [`ContractLayout`]): 8-byte entries of a `u32` amount in pounds
//! (`0xFFFFFFFF` for none), a `u16` condition (`0xFFFF` for none: the goals, matches, years or percentage it depends
//! on, by kind) and a `u16` kind. The editor changes an amount or a condition an entry has, and never gives one to an
//! entry without; it takes an entry out, the ones after it moving up; and it adds a clause of a kind the contract
//! does not have where the list's block has room. Like the other lists, it allocates nothing: most lists are as long
//! as the game made them, so a clause can be added to few contracts until one is taken out.
//!
//! The condition of a minimum fee release clause (see [`expires`]) is when it runs out: days after the contract's
//! start date. The editor sets it to a day inside the contract or clears it, also on a clause without one.
//!
//! [`ContractLayout`]: crate::profile::ContractLayout

use std::collections::HashSet;

use fmlens_mem::is_user_pointer;

use crate::date::FmDate;
use crate::details::{
    BonusCondition, Clause, CompetitionBonus, bonus_entry, read_award_bonuses, read_competition_bonuses,
};
use crate::edit::Target;
use crate::players::PlayerSummary;
use crate::session::Session;
use crate::transfer::{MoveError, Patch, Patches};

/// The kind of a release clause (FMRTE's "Minimum Fee Release Clause"), the one the editor adds.
pub const RELEASE_CLAUSE: u16 = 0;

/// The most an amount may be, in pounds: the dearest release clause on the test save was 859,031,872 (a billion
/// euros), and the most a transfer fee may be is 2 billion.
pub const MOST_CLAUSE_AMOUNT: u32 = 2_000_000_000;

/// Upper guard for count-based conditions. Percentages and years have narrower limits.
pub const MOST_CLAUSE_CONDITION: u16 = 1_000;

/// A condition a clause does not have.
pub const NO_CONDITION: u16 = u16::MAX;

/// Whether the condition of a clause of `kind` is when it runs out, in days after the contract's start date: the
/// minimum fee release clauses. The game reads it as a signed number and takes a negative one for none.
pub fn expires(kind: u16) -> bool {
    matches!(kind, 0 | 16 | 17 | 18 | 27 | 31)
}

/// Whether a clause of `kind` is one of the two the game only keeps a day for, counted like a release clause's and
/// read by the same routine: it drops them when the day passes. What they are for is not known, so they are shown
/// with their day and not changed.
pub fn dated(kind: u16) -> bool {
    matches!(kind, 58 | 59)
}

/// The day a clause of `kind` with `condition` runs out, in a contract that started on `start`; none for other kinds,
/// and for a clause that does not run out.
pub fn expiry(kind: u16, condition: Option<u16>, start: Option<FmDate>) -> Option<FmDate> {
    let days = condition.filter(|&days| (expires(kind) || dated(kind)) && days < 0x8000)?;
    Some(start?.plus_days(days.into()))
}

/// Whether the editor adds a clause of `kind`: the release clauses and the bonuses that are an amount and nothing
/// else, as the game's own entries of these kinds are.
pub fn addable(kind: u16) -> bool {
    matches!(kind, 0..=2 | 16..=18 | 27 | 31..=34 | 37..=39 | 55)
}

/// Bytes per entry.
const ENTRY: usize = 8;

/// The longest list of clauses the editor reads.
const MOST_CLAUSES: u64 = 64;

/// A change to a player's clauses, worked out from the game as it is now and ready to be written.
#[derive(Debug, Clone)]
pub struct ClausePlan {
    pub player: u32,
    /// The clause before and after: none before for one added, none after for one taken out.
    pub before: Option<Clause>,
    pub after: Option<Clause>,
    list: Box<ClauseList>,
    patches: Vec<Patch>,
}

/// A change to a player's clauses that was written: what undoing it takes.
#[derive(Debug, Clone)]
pub struct ClauseSet {
    pub player: u32,
    pub before: Option<Clause>,
    pub after: Option<Clause>,
    list: Box<ClauseList>,
    patches: Vec<Patch>,
}

/// A change to what one of a contract's competition or award bonuses pays, or to what a competition bonus is paid
/// for, worked out or written: what writing and undoing it take. The bonus keeps its competition or award.
#[derive(Debug, Clone)]
pub struct BonusSet {
    pub player: u32,
    /// The bonus as it was, and the pounds it pays after.
    pub before: CompetitionBonus,
    pub amount: u32,
    /// The condition it had and the one it has after, where that is what changes.
    pub condition: Option<(BonusCondition, BonusCondition)>,
    target: Target,
    /// Where its entry was read; a list the game has rebuilt holds it elsewhere.
    entry: u64,
    patches: Vec<Patch>,
}

/// A contract's list of clauses, as read.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ClauseList {
    target: Target,
    header: u64,
    begin: u64,
    end: u64,
    capacity: u64,
    entries: Vec<[u8; ENTRY]>,
}

/// Keep unlabelled rows intact, including their amounts and hidden conditions.
fn editable_clause(index: usize, entry: &[u8; ENTRY]) -> Result<Clause, MoveError> {
    let clause = clause_at(index, entry);
    if matches!(clause.kind, 0..=34 | 37..=41 | 55) { Ok(clause) } else { Err(MoveError::CallUnavailable) }
}

/// Percentages, extension years and appearance or scoring milestones use distinct units.
fn check_condition(kind: u16, value: u16) -> Result<(), MoveError> {
    let max = match kind {
        3..=5 | 8 | 9 | 14 | 15 | 20 | 21 | 24 => 100,
        22 => 3,
        10 | 11 | 13 | 19 | 40 | 41 => MOST_CLAUSE_CONDITION,
        _ => return Err(MoveError::NotInClause { field: "clause.condition" }),
    };
    if (1..=max).contains(&value) {
        Ok(())
    } else {
        Err(MoveError::OutOfRange { field: "clause.condition", value: value.into(), min: 1, max: max.into() })
    }
}

impl ClauseList {
    fn expect(&self, current: &Self) -> Result<(), MoveError> {
        if self != current {
            return Err(MoveError::Changed { address: self.header });
        }
        Ok(())
    }

    fn after_change(&self, before: Option<&Clause>, after: Option<&Clause>) -> Result<Self, MoveError> {
        let mut next = self.clone();
        let stale = || MoveError::Changed { address: self.header };
        if let Some(old) = before {
            if self.entries.get(old.index) != Some(&entry_of(old)) {
                return Err(stale());
            }
            next.entries.remove(old.index);
        }
        if let Some(new) = after {
            if new.index > next.entries.len() {
                return Err(stale());
            }
            next.entries.insert(new.index, entry_of(new));
        }
        next.end = next.begin + (next.entries.len() * ENTRY) as u64;
        if next.end > next.capacity {
            return Err(MoveError::ClausesFull);
        }
        Ok(next)
    }
}

impl ClausePlan {
    /// Reject a stale dialog even when the new occupant of its row has the same amount.
    pub fn expect_clause(&self, expected: &Clause) -> Result<(), MoveError> {
        if self.before.as_ref() != Some(expected) {
            return Err(MoveError::Changed { address: self.list.header });
        }
        Ok(())
    }
}

impl Session {
    /// How many more clauses the contract of `player` has room for: up to the capacity of its list.
    pub fn clause_room(&self, player: &PlayerSummary) -> Result<usize, MoveError> {
        let list = self.clause_list(player)?;
        Ok(((list.capacity - list.end) / ENTRY as u64) as usize)
    }

    /// Works out giving the clause at `index` in the contract of `player` the amount `amount` and the condition
    /// `condition`; what is left out stays. Only what the clause has can be changed. Nothing is written.
    pub fn plan_clause_change(
        &self,
        player: &PlayerSummary,
        index: usize,
        amount: Option<u32>,
        condition: Option<u16>,
    ) -> Result<ClausePlan, MoveError> {
        let list = self.clause_list(player)?;
        let entry = *list.entries.get(index).ok_or(MoveError::NoClause { index })?;
        let before = editable_clause(index, &entry)?;
        let mut after = before.clone();
        if let Some(amount) = amount {
            if before.amount.is_none() {
                return Err(MoveError::NotInClause { field: "clause.amount" });
            }
            check(amount.into(), "clause.amount", MOST_CLAUSE_AMOUNT.into())?;
            after.amount = Some(amount);
        }
        if let Some(condition) = condition {
            if expires(before.kind) {
                // When it runs out: a day inside the contract, or none.
                if condition != NO_CONDITION {
                    let most =
                        self.contract_days(player)?.ok_or(MoveError::NotInClause { field: "clause.condition" })?;
                    check_from(condition.into(), "clause.condition", 1, most)?;
                }
                after.condition = (condition != NO_CONDITION).then_some(condition);
            } else {
                if before.condition.is_none() {
                    return Err(MoveError::NotInClause { field: "clause.condition" });
                }
                check_condition(before.kind, condition)?;
                after.condition = Some(condition);
            }
        }
        let mut patches = Patches::default();
        patches.push(list.begin + (index * ENTRY) as u64, entry, entry_of(&after));
        if patches.0.is_empty() {
            return Err(MoveError::SameClause);
        }
        Ok(ClausePlan {
            player: player.uid,
            before: Some(before),
            after: Some(after),
            list: Box::new(list),
            patches: patches.0,
        })
    }

    /// Works out taking the clause at `index` out of the contract of `player`: the ones after it move up one. Nothing
    /// is written.
    pub fn plan_clause_removal(&self, player: &PlayerSummary, index: usize) -> Result<ClausePlan, MoveError> {
        let list = self.clause_list(player)?;
        let entry = list.entries.get(index).ok_or(MoveError::NoClause { index })?;
        let before = editable_clause(index, entry)?;
        let entries = &list.entries;
        let last = entries.len() - 1;
        let size = ENTRY as u64;
        let mut patches = Patches::default();
        // As in a squad list: the list repeats its last entry for a moment, then ends one earlier and clears it.
        patches.push(list.begin + index as u64 * size, entries[index..last].concat(), entries[index + 1..].concat());
        patches.push(list.header + 8, list.end.to_le_bytes(), (list.end - size).to_le_bytes());
        patches.push(list.begin + last as u64 * size, entries[last], [0; ENTRY]);
        Ok(ClausePlan {
            player: player.uid,
            before: Some(before),
            after: None,
            list: Box::new(list),
            patches: patches.0,
        })
    }

    /// Works out giving the contract of `player` a clause of `kind` (see [`addable`]) of `amount` pounds, where it
    /// has none of that kind and its list has room. Nothing is written.
    pub fn plan_clause_add(&self, player: &PlayerSummary, kind: u16, amount: u32) -> Result<ClausePlan, MoveError> {
        if !addable(kind) {
            return Err(MoveError::CallUnavailable);
        }
        check(amount.into(), "clause.amount", MOST_CLAUSE_AMOUNT.into())?;
        let list = self.clause_list(player)?;
        if list.entries.iter().any(|entry| clause_at(0, entry).kind == kind) {
            return Err(MoveError::SameClause);
        }
        if list.begin == 0 || list.capacity - list.end < ENTRY as u64 {
            return Err(MoveError::ClausesFull);
        }
        let after = Clause { index: list.entries.len(), kind, amount: Some(amount), condition: None };
        let mut patches = Patches::default();
        let slot = self.process.read_bytes(list.end, ENTRY)?;
        patches.push(list.end, slot, entry_of(&after));
        let end = list.end + ENTRY as u64;
        patches.push(list.header + 8, list.end.to_le_bytes(), end.to_le_bytes());
        Ok(ClausePlan {
            player: player.uid,
            before: None,
            after: Some(after),
            list: Box::new(list),
            patches: patches.0,
        })
    }

    /// Writes a planned change to a player's clauses, each write over the bytes it expects, after checking them all.
    pub fn apply_clause(&self, plan: &ClausePlan) -> Result<ClauseSet, MoveError> {
        let ClausePlan { player, before, after, list, patches } = plan;
        list.expect(&self.clause_list_for(list.target)?)?;
        let next = list.after_change(before.as_ref(), after.as_ref())?;
        self.apply_patches(patches)?;
        Ok(ClauseSet {
            player: *player,
            before: before.clone(),
            after: after.clone(),
            list: Box::new(next),
            patches: patches.clone(),
        })
    }

    /// Puts the clauses back as they were, provided the list still holds what the change wrote.
    pub fn undo_clause(&self, done: &ClauseSet) -> Result<(), MoveError> {
        done.list.expect(&self.clause_list_for(done.list.target)?)?;
        self.undo_patches(&done.patches)
    }

    /// Works out paying `amount` pounds for the bonus at `index` of the contract of `player`, which the caller saw as
    /// the one for `key` paying `expected`. Only a bonus with an amount can be changed. Nothing is written.
    pub fn plan_bonus_amount(
        &self,
        player: &PlayerSummary,
        index: usize,
        key: u32,
        expected: u32,
        amount: u32,
    ) -> Result<BonusSet, MoveError> {
        let target = player.target();
        let (address, entry, at, before) = self.bonus_for(target, index)?;
        if before.key != key || before.amount != Some(expected) {
            return Err(MoveError::Changed { address });
        }
        check_from(amount.into(), "bonus.amount", 1, MOST_CLAUSE_AMOUNT.into())?;
        let mut after = entry.clone();
        after[at..at + 4].copy_from_slice(&amount.to_le_bytes());
        let mut patches = Patches::default();
        patches.push(address, entry, after);
        Ok(BonusSet { player: player.uid, before, amount, condition: None, target, entry: address, patches: patches.0 })
    }

    /// Works out paying the competition bonus at `index` of the contract of `player` for `to`, which the caller saw
    /// as the one for `key` paid for `expected`. A qualification bonus names the competition qualified for by
    /// `target`, its place in the game's table. The entry must hold the terms `expected` is read from and takes the
    /// ones `to` is read from: its code, and nothing else but the target of a qualification, as the game's own
    /// promotion and relegation bonuses are made. Reaching the league phase is neither changed nor given. Nothing is
    /// written.
    pub fn plan_bonus_condition(
        &self,
        player: &PlayerSummary,
        index: usize,
        key: u32,
        expected: BonusCondition,
        to: BonusCondition,
        target: Option<u32>,
    ) -> Result<BonusSet, MoveError> {
        use BonusCondition::{AvoidRelegation, LeaguePhase, Promotion, Qualify, Win};
        const NONE: u32 = u32::MAX;
        let of = player.target();
        let (address, entry, _, before) = self.bonus_for(of, index)?;
        if before.award || entry.len() < 20 {
            return Err(MoveError::CallUnavailable);
        }
        let word = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().expect("4 bytes"));
        let held = match expected {
            Win => word(4) == NONE && matches!(word(8), 20 | NONE) && word(12) == NONE,
            AvoidRelegation | Promotion => [word(4), word(8), word(12)] == [NONE; 3],
            Qualify => word(4) != NONE && word(4) != key && [word(8), word(12)] == [NONE; 2],
            LeaguePhase => return Err(MoveError::CallUnavailable),
        };
        if before.key != key || entry[16] != expected.code() || !held {
            return Err(MoveError::Changed { address });
        }
        let first = match (to, target) {
            (LeaguePhase, _) => return Err(MoveError::CallUnavailable),
            (Qualify, Some(target)) if target != NONE && target != key => target,
            (Qualify, _) => return Err(MoveError::WrongTarget),
            _ => NONE,
        };
        let mut after = entry.clone();
        after[4..8].copy_from_slice(&first.to_le_bytes());
        after[8..16].fill(0xFF);
        after[16] = to.code();
        let mut patches = Patches::default();
        patches.push(address, entry, after);
        // The same condition with the same terms: there is nothing to write.
        if patches.0.is_empty() || (to == expected && to != Qualify) {
            return Err(MoveError::CallUnavailable);
        }
        let amount = before.amount.unwrap_or(0);
        Ok(BonusSet {
            player: player.uid,
            before,
            amount,
            condition: Some((expected, to)),
            target: of,
            entry: address,
            patches: patches.0,
        })
    }

    /// The competitions the qualification bonuses of `players` are for, by their place in the game's table: the ones
    /// the game makes such a bonus for. Read once for the session.
    pub fn qualification_places<'a>(&self, players: impl Iterator<Item = &'a PlayerSummary>) -> &HashSet<u32> {
        self.qualification_places.get_or_init(|| {
            let p = &self.layout.player;
            players
                .filter_map(|player| self.process.read_u64(player.address + p.at(p.contract, player.shift)).ok())
                .filter(|&contract| is_user_pointer(contract))
                .flat_map(|contract| read_competition_bonuses(&self.process, &self.layout, contract))
                .filter_map(|bonus| bonus.qualification_place())
                .collect()
        })
    }

    /// Writes a planned bonus amount over the entry it was worked out from, where the contract still holds it there.
    pub fn apply_bonus(&self, plan: &BonusSet) -> Result<(), MoveError> {
        self.expect_bonus(plan)?;
        self.apply_patches(&plan.patches)
    }

    /// Puts the bonus back as it was, provided its entry still holds what the change wrote.
    pub fn undo_bonus(&self, done: &BonusSet) -> Result<(), MoveError> {
        self.expect_bonus(done)?;
        self.undo_patches(&done.patches)
    }

    fn expect_bonus(&self, bonus: &BonusSet) -> Result<(), MoveError> {
        let (address, ..) = self.bonus_for(bonus.target, bonus.before.index)?;
        if address == bonus.entry { Ok(()) } else { Err(MoveError::Changed { address: bonus.entry }) }
    }

    /// The bonus at `index` of the contract of `player`, once the contract is checked to point back at him: where
    /// its entry is, the entry, where in it the amount is, and what it says.
    fn bonus_for(&self, player: Target, index: usize) -> Result<(u64, Vec<u8>, usize, CompetitionBonus), MoveError> {
        let contract = self.clause_contract(player)?;
        let mut bonuses = read_competition_bonuses(&self.process, &self.layout, contract);
        bonuses.extend(read_award_bonuses(&self.process, &self.layout, contract, bonuses.len()));
        let bonus = bonuses.into_iter().nth(index).ok_or(MoveError::NoClause { index })?;
        let (address, entry, at) =
            bonus_entry(&self.process, &self.layout, contract, index).ok_or(MoveError::NotListed)?;
        Ok((address, entry, at, bonus))
    }

    /// The list of clauses of the contract of `player`, once the contract is checked to point back at him.
    fn clause_list(&self, player: &PlayerSummary) -> Result<ClauseList, MoveError> {
        self.clause_list_for(player.target())
    }

    /// How many days the contract of `player` runs, from its start date to its end; none where either is not a date.
    fn contract_days(&self, player: &PlayerSummary) -> Result<Option<i64>, MoveError> {
        let contract = self.clause_contract(player.target())?;
        let c = &self.layout.contract;
        let date = |at: u64| -> Result<Option<FmDate>, MoveError> {
            let raw = self.process.read_u32(contract + at)?;
            Ok(FmDate::from_raw(raw as u16, (raw >> 16) as u16))
        };
        let (Some(start), Some(end)) = (date(c.signed)?, date(c.expires)?) else {
            return Ok(None);
        };
        // A condition is read as a signed number: the most days one holds.
        Ok(Some(start.days_to(end).min(0x7FFF)).filter(|&days| days >= 1))
    }

    /// The contract of `player`, once it is checked to point back at him.
    fn clause_contract(&self, player: Target) -> Result<u64, MoveError> {
        let p = &self.layout.player;
        if self.process.read_u32(player.address + p.at(p.uid, player.shift))? != player.uid {
            return Err(MoveError::Moved { uid: player.uid });
        }
        let contract = self.process.read_u64(player.address + p.at(p.contract, player.shift))?;
        if !is_user_pointer(contract) {
            return Err(MoveError::NoContract);
        }
        let owner = self.process.read_u64(contract + self.layout.contract.owner)?;
        if owner != player.address + p.identity() + player.shift {
            return Err(MoveError::UnusualContract);
        }
        Ok(contract)
    }

    fn clause_list_for(&self, player: Target) -> Result<ClauseList, MoveError> {
        let contract = self.clause_contract(player)?;
        let header = contract + self.layout.contract.clauses;
        let words = self.process.read_bytes(header, 24)?;
        let word = |i: usize| u64::from_le_bytes(words[i * 8..i * 8 + 8].try_into().expect("8 bytes"));
        let (begin, end, capacity) = (word(0), word(1), word(2));
        if begin == 0 && end == 0 && capacity == 0 {
            return Ok(ClauseList { target: player, header, begin, end, capacity, entries: Vec::new() });
        }
        let size = ENTRY as u64;
        let sane = is_user_pointer(begin)
            && begin <= end
            && end <= capacity
            && (end - begin).is_multiple_of(size)
            && (capacity - begin).is_multiple_of(size)
            && capacity - begin <= size * MOST_CLAUSES;
        if !sane {
            return Err(MoveError::NotListed);
        }
        let bytes = self.process.read_bytes(begin, (end - begin) as usize)?;
        let entries = bytes.as_chunks::<ENTRY>().0.to_vec();
        Ok(ClauseList { target: player, header, begin, end, capacity, entries })
    }
}

/// The clause `entry` at `index` says.
fn clause_at(index: usize, entry: &[u8; ENTRY]) -> Clause {
    let amount = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
    let condition = u16::from_le_bytes([entry[4], entry[5]]);
    Clause {
        index,
        kind: u16::from_le_bytes([entry[6], entry[7]]),
        amount: (amount != u32::MAX).then_some(amount),
        condition: (condition != u16::MAX).then_some(condition),
    }
}

/// The bytes of `clause`.
fn entry_of(clause: &Clause) -> [u8; ENTRY] {
    let mut entry = [0; ENTRY];
    entry[..4].copy_from_slice(&clause.amount.unwrap_or(u32::MAX).to_le_bytes());
    entry[4..6].copy_from_slice(&clause.condition.unwrap_or(u16::MAX).to_le_bytes());
    entry[6..].copy_from_slice(&clause.kind.to_le_bytes());
    entry
}

/// `value` for the field `field`, which takes 0 to `max`.
fn check(value: i64, field: &'static str, max: i64) -> Result<(), MoveError> {
    check_from(value, field, 0, max)
}

fn check_from(value: i64, field: &'static str, min: i64, max: i64) -> Result<(), MoveError> {
    if (min..=max).contains(&value) { Ok(()) } else { Err(MoveError::OutOfRange { field, value, min, max }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clause_snapshots_follow_removal_and_insertion_and_refuse_replaced_storage() {
        let first = Clause { index: 0, kind: 32, amount: Some(3000), condition: None };
        let second = Clause { index: 1, kind: 33, ..first.clone() };
        let list = ClauseList {
            target: Target { entity: crate::edit::Entity::Player, uid: 7, address: 16, shift: 0 },
            header: 64,
            begin: 128,
            end: 144,
            capacity: 144,
            entries: vec![entry_of(&first), entry_of(&second)],
        };
        let removed = list.after_change(Some(&first), None).unwrap();
        assert_eq!(removed.end, 136);
        assert_eq!(removed.entries, [entry_of(&second)]);
        assert!(removed.after_change(Some(&first), None).is_err());
        let restored = removed.after_change(None, Some(&first)).unwrap();
        assert!(list.expect(&restored).is_ok());
        for changed in [
            ClauseList { header: 72, ..list.clone() },
            ClauseList { begin: 256, end: 272, capacity: 272, ..list.clone() },
            ClauseList { entries: vec![entry_of(&second), entry_of(&first)], ..list.clone() },
        ] {
            assert!(matches!(list.expect(&changed), Err(MoveError::Changed { .. })));
        }
        let increased = Clause { amount: Some(4000), ..first.clone() };
        let changed = list.after_change(Some(&first), Some(&increased)).unwrap();
        assert_eq!(changed.entries, [entry_of(&increased), entry_of(&second)]);
        assert!(changed.expect(&list).is_err());
    }

    #[test]
    fn release_conditions_and_unknown_units_are_not_editable() {
        for kind in [0, 1, 2, 16, 17, 18, 27, 31, 32, u16::MAX] {
            assert!(check_condition(kind, 1).is_err());
        }
        for kind in [3, 10, 11, 19, 22, 40, 41] {
            assert!(check_condition(kind, 1).is_ok());
        }
    }

    #[test]
    fn release_clauses_run_out_days_after_the_contract_starts() {
        let start = Some(FmDate { year: 2027, month: 7, day: 4 });
        let day = FmDate { year: 2029, month: 2, day: 1 };
        for kind in [0, 16, 17, 18, 27, 31] {
            assert_eq!(expiry(kind, Some(578), start), Some(day));
            assert_eq!(expiry(kind, None, start), None);
            assert_eq!(expiry(kind, Some(0xFFEF), start), None); // negative to the game: none
            assert_eq!(expiry(kind, Some(578), None), None);
        }
        assert_eq!(expiry(3, Some(50), start), None);
        // The two dated kinds count their day the same way, and stay out of the kinds whose day is changed.
        for kind in [58, 59] {
            assert_eq!(expiry(kind, Some(578), start), Some(day));
            assert!(!expires(kind));
        }
    }

    #[test]
    fn added_clauses_are_an_amount_and_nothing_else() {
        for kind in [0, 1, 2, 16, 17, 18, 27, 31, 32, 33, 34, 37, 38, 39, 55] {
            assert!(addable(kind), "{kind}");
        }
        for kind in [3, 15, 19, 22, 30, 35, 36, 40, 41, 54, 56, 57, 58, 59, 63, u16::MAX] {
            assert!(!addable(kind), "{kind}");
        }
    }

    #[test]
    fn clause_limits_follow_units_and_preserve_unmapped_records() {
        for (kind, max) in [(3, 100), (9, 100), (15, 100), (22, 3), (40, 1000)] {
            assert!(check_condition(kind, 0).is_err());
            assert!(check_condition(kind, max).is_ok());
            assert!(check_condition(kind, max + 1).is_err());
        }
        let mut row = Clause { index: 0, kind: 56, amount: Some(36312892), condition: None };
        for kind in [35, 36, 54, 56, 58, 59, 63, u16::MAX] {
            row.kind = kind;
            assert!(editable_clause(0, &entry_of(&row)).is_err());
        }
        row.kind = 17;
        row.condition = Some(749);
        assert_eq!(editable_clause(0, &entry_of(&row)).unwrap(), row);
    }

    #[test]
    fn entries_read_back_as_written() {
        // Mbappé's release clause, a billion euros in pounds, and a yearly wage rise of 10%.
        let release: [u8; ENTRY] = [0x40, 0xC9, 0x33, 0x33, 0xFF, 0xFF, 0x00, 0x00];
        let clause = clause_at(2, &release);
        assert_eq!((clause.index, clause.kind, clause.amount, clause.condition), (2, 0, Some(859_031_872), None));
        assert_eq!(entry_of(&clause), release);
        let rise: [u8; ENTRY] = [0xFF, 0xFF, 0xFF, 0xFF, 10, 0, 3, 0];
        let clause = clause_at(0, &rise);
        assert_eq!((clause.kind, clause.amount, clause.condition), (3, None, Some(10)));
        assert_eq!(entry_of(&clause), rise);
    }

    #[test]
    fn amounts_and_conditions_are_checked() {
        assert!(check(0, "clause.amount", MOST_CLAUSE_AMOUNT.into()).is_ok());
        assert!(check(MOST_CLAUSE_AMOUNT.into(), "clause.amount", MOST_CLAUSE_AMOUNT.into()).is_ok());
        assert!(check(i64::from(MOST_CLAUSE_AMOUNT) + 1, "clause.amount", MOST_CLAUSE_AMOUNT.into()).is_err());
        assert!(check(1_001, "clause.condition", MOST_CLAUSE_CONDITION.into()).is_err());
    }
}
