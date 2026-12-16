//! Removing, adding and settling the objectives of a club's vision, each through the game's own routine.
//!
//! The game's in-game editor has an action that removes an objective (`CLUB_REMOVE_BOARD_OBJECTIVE_ACTION` and its
//! supporters' twin): it finds the first objective of the plan with the kind, owner and subject it is given, records
//! it as removed so the board does not bring it back, and destroys it. FM Lens has the game run it with the arguments
//! its editor builds, and only for an objective that is the first match.
//!
//! The game has no action that adds one. It does have the routine every objective enters a plan through, with its own
//! checks for clashes, and a copy constructor. FM Lens has the game copy a template (one of the plan's own age or
//! contract policies with the kind, value and importance changed) and give the copy to the plan.
//!
//! The game's review marks an objective achieved or failed through a service that also tells the board's confidence.
//! FM Lens can have it do that for an open objective. Nothing reopens one, so there is no undo for any of the three.
//!
//! See docs/recon/fm27-club-vision.md.

use fmlens_mem::call::{Arg, Program, Step};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

use crate::board_objectives::SETTLED_ON;
use crate::club_vision::{OBJECTIVES, compatible_limit, objective};
use crate::clubs::ClubSummary;
use crate::session::Session;
use crate::tactics::{REFERENCE_KEY, TEAM_REFERENCE};
use crate::transfer::MoveError;

/// The keys of the removal action's map: the objective's kind ('eoid'), whose it is ('eost') and what it is about
/// ('eolr').
const KIND_KEY: u64 = 0x656f_6964;
const SCOPE_KEY: u64 = 0x656f_7374;
const SUBJECT_KEY: u64 = 0x656f_6c72;

/// An objective about nothing in particular holds this where its subject's reference would be.
const NO_SUBJECT: u32 = 0xff7f_ffff;
/// A date the game has not set.
const NO_DATE: u32 = 0x076c_0001;

const BOARD: u8 = 1;
const SUPPORTERS: u8 = 2;
pub const ACHIEVED: u8 = 1;
pub const FAILED: u8 = 2;

/// What a plain objective holds, and the size the game allocates for one.
const ROW: usize = 0x40;
const MOST_ROWS: u64 = 128;

/// Where the removal's arguments sit in the call's scratch memory: two maps (three qwords each) and five Values (two
/// qwords each).
const INNER_MAP: usize = 0;
const OUTER_MAP: usize = 0x20;
const TEAM_VALUE: usize = 0x40;
const TEAM_STRUCT: usize = 0x50;
const KIND_VALUE: usize = 0x60;
const SCOPE_VALUE: usize = 0x70;
const SUBJECT_VALUE: usize = 0x80;
const SUBJECT_STRUCT: usize = 0x90;
/// Where the template of a new objective sits, and the slot the game puts its copy's pointer in.
const TEMPLATE: usize = 0x100;
const SLOT: usize = 0x140;

/// One objective of a club's vision as the plan holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanObjective {
    /// Names the objective to the actions; `None` for one the plan holds a twin of.
    pub id: Option<String>,
    pub kind: u8,
    /// 1 the board's, 2 the supporters'.
    pub scope: u8,
    /// The packed reference of what it is about, when it is about something.
    pub subject: Option<u32>,
    pub value: u32,
    pub priority: u8,
    /// 0 open, 1 achieved, 2 failed.
    pub status: u8,
    pub start: u32,
    /// Whether the removal action would pick this objective for its kind, owner and subject.
    pub removable: bool,
    #[serde(skip)]
    address: u64,
}

struct Plan {
    plan: u64,
    team: u64,
    manager: u32,
    rows: Vec<(u64, [u8; ROW])>,
}

fn word(bytes: &[u8; ROW], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Whether the removal's lookup, asked for `scope`, takes an objective that is `other`'s. Asked for the supporters'
/// it can take the board's in some game modes, so that counts as a match here.
fn lookup_takes(scope: u8, other: u8) -> bool {
    match scope {
        BOARD => other == BOARD,
        _ => matches!(other, BOARD | SUPPORTERS),
    }
}

/// The place of the objective the removal's lookup returns for what row `index` holds: the first with its kind, an
/// owner the lookup takes, and its subject when it has one.
fn first_match(rows: &[[u8; ROW]], index: usize) -> Option<usize> {
    let wanted = rows.get(index)?;
    let subject = word(wanted, 8);
    rows.iter().position(|row| {
        row[0x2c] == wanted[0x2c]
            && lookup_takes(wanted[0x38], row[0x38])
            && (subject == NO_SUBJECT || word(row, 8) == subject)
    })
}

fn describe(rows: &[(u64, [u8; ROW])], manager: u32) -> Vec<PlanObjective> {
    let bytes: Vec<[u8; ROW]> = rows.iter().map(|row| row.1).collect();
    let key = |row: &[u8; ROW]| (row[0x2c], row[0x38], word(row, 8), word(row, 0x20));
    rows.iter()
        .enumerate()
        .map(|(index, (address, row))| {
            let (kind, scope, subject, start) = key(row);
            let alone = bytes.iter().filter(|other| key(other) == key(row)).count() == 1;
            let owned = matches!(scope, BOARD | SUPPORTERS);
            PlanObjective {
                id: (alone && owned).then(|| format!("{kind}.{scope}.{subject}.{start}.{manager}")),
                kind,
                scope,
                subject: (subject != NO_SUBJECT).then_some(subject),
                value: word(row, 0x28),
                priority: row[0x2d],
                status: row[0x39],
                start,
                removable: alone && owned && first_match(&bytes, index) == Some(index),
                address: *address,
            }
        })
        .collect()
}

/// The template of a new objective: `source` with another kind, value and importance, open and not yet reviewed.
fn template(source: &[u8; ROW], kind: u8, value: u32, priority: u8) -> [u8; ROW] {
    let mut bytes = *source;
    bytes[0x28..0x2c].copy_from_slice(&value.to_le_bytes());
    bytes[0x2c] = kind;
    bytes[0x2d] = priority;
    bytes[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&NO_DATE.to_le_bytes());
    bytes[0x39] = 0;
    bytes
}

impl Session {
    fn plan(&self, club: &ClubSummary) -> Result<Plan, MoveError> {
        let unavailable = || MoveError::CallUnavailable;
        self.profile.as_ref().and_then(|p| p.club_vision).ok_or_else(unavailable)?;
        self.check_uid(&club.target()).map_err(|_| MoveError::NotAClub { uid: club.uid })?;
        let team = self.senior_team(club)?;
        let (_, manager) = self.senior_human_manager(club.address).ok_or_else(unavailable)?;
        let (_, plan) = self.board_plan(team, club.address).ok_or_else(unavailable)?;
        let mut rows = Vec::new();
        for address in self.pointer_list(plan, MOST_ROWS).ok_or(MoveError::ObjectiveChanged)? {
            if !is_user_pointer(address) {
                return Err(MoveError::ObjectiveChanged);
            }
            let bytes: [u8; ROW] =
                self.process.read_bytes(address, ROW)?.try_into().map_err(|_| MoveError::ObjectiveChanged)?;
            rows.push((address, bytes));
        }
        Ok(Plan { plan, team, manager, rows })
    }

    /// Every objective of the vision of a club you manage, as the plan holds them: the reviewed ones too.
    pub fn plan_objectives(&self, club: &ClubSummary) -> Option<Vec<PlanObjective>> {
        let plan = self.plan(club).ok()?;
        Some(describe(&plan.rows, plan.manager))
    }

    /// The objectives of the club's vision the actions can act on, by where the plan holds them; none on a build
    /// without the actions.
    pub(crate) fn objective_ids(&self, club: &ClubSummary) -> std::collections::HashMap<u64, String> {
        if !self.objective_actions() {
            return Default::default();
        }
        let Ok(plan) = self.plan(club) else { return Default::default() };
        describe(&plan.rows, plan.manager)
            .into_iter()
            .filter(|row| row.removable)
            .filter_map(|row| Some((row.address, row.id?)))
            .collect()
    }

    /// The kinds of policy `add_objective` would offer the plan: none of them has an objective there, settled ones
    /// included. The game can still decline one it has a removal on record for.
    pub(crate) fn addable_objectives(&self, club: &ClubSummary) -> Vec<u8> {
        let Some(profile) = self.profile.as_ref().filter(|_| self.objective_actions()) else { return Vec::new() };
        let Ok(plan) = self.plan(club) else { return Vec::new() };
        OBJECTIVES
            .iter()
            .map(|row| row.0)
            .filter(|kind| profile.editable_vision.contains(kind))
            .filter(|kind| plan.rows.iter().all(|(_, bytes)| bytes[0x2c] != *kind))
            .collect()
    }

    /// Whether this build can remove, add and settle objectives.
    pub fn objective_actions(&self) -> bool {
        self.profile.as_ref().is_some_and(|p| p.club_vision.is_some() && p.objective_service.is_some())
            && [
                self.game_function(|calls| calls.remove_objective),
                self.game_function(|calls| calls.clone_objective),
                self.game_function(|calls| calls.add_objective),
                self.game_function(|calls| calls.set_objective_status),
            ]
            .iter()
            .all(Result::is_ok)
    }

    fn find(&self, plan: &Plan, id: &str) -> Result<PlanObjective, MoveError> {
        describe(&plan.rows, plan.manager)
            .into_iter()
            .find(|row| row.id.as_deref() == Some(id))
            .ok_or(MoveError::ObjectiveChanged)
    }

    /// Has the game remove the objective `id` names from the club's vision, as its editor does. The game keeps a note
    /// of the removal, so the board does not set the objective again. There is no undo.
    pub fn remove_objective(&self, club: &ClubSummary, id: &str) -> Result<(), MoveError> {
        let (layout, editor) = self.tactics_layout()?;
        let action = self.game_function(|calls| calls.remove_objective)?;
        let struct_value = self.game_function(|calls| calls.struct_value)?;
        let map_new = self.game_function(|calls| calls.map_new)?;
        let map_insert = self.game_function(|calls| calls.map_insert)?;
        let map_drop = self.game_function(|calls| calls.map_drop)?;
        if self.process.read_bytes(self.plugin.base + editor.enabled, 1)?[0] != 1 {
            return Err(MoveError::CallUnavailable);
        }
        let types = self.process.read_u64(self.plugin.base + editor.value_types)?;
        if !is_user_pointer(types) {
            return Err(MoveError::CallUnavailable);
        }
        let plan = self.plan(club)?;
        let row = self.find(&plan, id)?;
        if !row.removable {
            return Err(MoveError::ObjectiveChanged);
        }
        let team = self.team_id(plan.team, layout, editor)?.ok_or(MoveError::NoTeam { index: 0 })?;

        // The arguments as the game's editor builds them. Making a struct Value empties the map it is made from, so
        // the inner map serves for the team's reference and then for the subject's.
        let integer = types + editor.integer_type;
        let mut program = Program::new();
        for (place, value) in [
            (TEAM_VALUE, u64::from(TEAM_REFERENCE | team)),
            (KIND_VALUE, u64::from(row.kind)),
            (SCOPE_VALUE, u64::from(row.scope)),
            (SUBJECT_VALUE, u64::from(row.subject.unwrap_or(0))),
        ] {
            program.write_u64(place, integer);
            program.write_u64(place + 8, value);
        }
        let insert = |map: usize, key: u64, value: usize| {
            Step::new(map_insert, &[Arg::scratch(map), Arg::value(key), Arg::scratch(value)])
        };
        program.push(Step::new(map_new, &[Arg::scratch(INNER_MAP)]));
        program.push(insert(INNER_MAP, REFERENCE_KEY, TEAM_VALUE));
        program.push(Step::new(struct_value, &[Arg::scratch(TEAM_STRUCT), Arg::scratch(INNER_MAP)]));
        program.push(insert(OUTER_MAP, REFERENCE_KEY, TEAM_STRUCT));
        program.push(insert(OUTER_MAP, KIND_KEY, KIND_VALUE));
        program.push(insert(OUTER_MAP, SCOPE_KEY, SCOPE_VALUE));
        if row.subject.is_some() {
            program.push(insert(INNER_MAP, REFERENCE_KEY, SUBJECT_VALUE));
            program.push(Step::new(struct_value, &[Arg::scratch(SUBJECT_STRUCT), Arg::scratch(INNER_MAP)]));
            program.push(insert(OUTER_MAP, SUBJECT_KEY, SUBJECT_STRUCT));
        }
        program.push(Step::new(action, &[Arg::scratch(OUTER_MAP)]));
        program.push(Step::new(map_drop, &[Arg::scratch(OUTER_MAP)]).cleanup());
        program.push(Step::new(map_drop, &[Arg::scratch(INNER_MAP)]).cleanup());

        // Nothing may have changed between the listing and the call.
        if self.plan(club)?.rows != plan.rows {
            return Err(MoveError::ObjectiveChanged);
        }
        self.call_game(&program)?;

        let after: Vec<u64> = self.plan(club)?.rows.iter().map(|r| r.0).collect();
        let expected: Vec<u64> = plan.rows.iter().map(|r| r.0).filter(|&a| a != row.address).collect();
        if after == expected { Ok(()) } else { Err(MoveError::CallDeclined) }
    }

    /// Has the game add one of the age or contract policies to the board's part of the club's vision, by copying one
    /// the plan already has and giving the copy to the plan. The game can refuse it. There is no undo but removing it.
    pub fn add_objective(
        &self,
        club: &ClubSummary,
        kind: u8,
        value: u32,
        priority: u8,
    ) -> Result<PlanObjective, MoveError> {
        let clone = self.game_function(|calls| calls.clone_objective)?;
        let add = self.game_function(|calls| calls.add_objective)?;
        let profile = self.profile.as_ref().ok_or(MoveError::CallUnavailable)?;
        let plan = self.plan(club)?;
        let today =
            self.game_date().and_then(|d| u32::try_from(d.to_number()).ok()).ok_or(MoveError::CallUnavailable)?;
        let plain = |address: u64| {
            crate::rtti::class_of(&self.process, &self.plugin, address).as_deref()
                == Some(crate::club_vision::POLICY_CLASS)
        };
        // The policies the plan has now, which the new one must not clash with, and the first of them as the template.
        let policies: Vec<_> = plan
            .rows
            .iter()
            .filter(|(address, _)| plain(*address))
            .filter_map(|(address, bytes)| Some((*address, objective(bytes, today)?, bytes)))
            .collect();
        let range = OBJECTIVES.iter().find(|r| r.0 == kind).map(|&(_, _, min, max)| min..=max);
        let allowed = profile.editable_vision.contains(&kind)
            && range.is_some_and(|range| range.contains(&value))
            && (1..=10).contains(&priority)
            && plan.rows.iter().all(|(_, bytes)| bytes[0x2c] != kind)
            && compatible_limit(
                kind,
                i64::from(value),
                &policies.iter().map(|(address, target, _)| (*address, target.clone())).collect::<Vec<_>>(),
            );
        let source = policies.iter().find(|(_, _, bytes)| bytes[0x3b] == 1 && bytes[0x38] == BOARD);
        let (true, Some((_, _, source))) = (allowed, source) else {
            return Err(MoveError::ObjectiveNotAllowed);
        };

        let mut program = Program::new();
        program.write(TEMPLATE, &template(source, kind, value, priority));
        // The copy comes back through a slot the caller names: a register of its own on macOS, the second argument
        // on Windows.
        #[cfg(target_os = "macos")]
        program.push(Step::new(clone, &[Arg::scratch(TEMPLATE)]).returning_into(Arg::scratch(SLOT)));
        #[cfg(windows)]
        program.push(Step::new(clone, &[Arg::scratch(TEMPLATE), Arg::scratch(SLOT)]));
        program.push(Step::new(add, &[Arg::value(plan.plan), Arg::scratch(SLOT)]));
        if self.plan(club)?.rows != plan.rows {
            return Err(MoveError::ObjectiveChanged);
        }
        self.call_game(&program)?;

        let after = self.plan(club)?;
        let old: Vec<u64> = plan.rows.iter().map(|r| r.0).collect();
        describe(&after.rows, after.manager)
            .into_iter()
            .find(|row| row.kind == kind && !old.contains(&row.address))
            .filter(|row| (row.value, row.priority, row.status) == (value, priority, 0))
            .ok_or(MoveError::CallDeclined)
    }

    /// Has the game mark an open objective achieved or failed, as its review does: the board's confidence hears of
    /// it and the objective is stamped with today. The game has no way back to open.
    pub fn settle_objective(&self, club: &ClubSummary, id: &str, status: u8) -> Result<(), MoveError> {
        let set = self.game_function(|calls| calls.set_objective_status)?;
        let service = self.profile.as_ref().and_then(|p| p.objective_service).ok_or(MoveError::CallUnavailable)?;
        let service = self.process.read_u64(self.plugin.base + service)?;
        if !is_user_pointer(service) {
            return Err(MoveError::CallUnavailable);
        }
        let plan = self.plan(club)?;
        let row = self.find(&plan, id)?;
        if !matches!(status, ACHIEVED | FAILED) || row.status != 0 {
            return Err(MoveError::ObjectiveNotAllowed);
        }
        let mut program = Program::new();
        program.push(Step::new(
            set,
            &[
                Arg::value(service),
                Arg::value(plan.plan),
                Arg::value(u64::from(status)),
                Arg::value(row.address),
                Arg::value(0),
            ],
        ));
        if self.plan(club)?.rows != plan.rows {
            return Err(MoveError::ObjectiveChanged);
        }
        self.call_game(&program)?;
        let after = self.plan(club)?;
        let now = after.rows.iter().find(|r| r.0 == row.address).map(|r| r.1[0x39]);
        if now == Some(status) { Ok(()) } else { Err(MoveError::CallDeclined) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: u8, scope: u8, subject: u32, start: u32) -> [u8; ROW] {
        let mut bytes = [0u8; ROW];
        bytes[8..12].copy_from_slice(&subject.to_le_bytes());
        bytes[0x20..0x24].copy_from_slice(&start.to_le_bytes());
        bytes[0x2c] = kind;
        bytes[0x38] = scope;
        bytes
    }

    #[test]
    fn only_the_objective_the_game_would_pick_is_removable() {
        let rows: Vec<(u64, [u8; ROW])> = [
            row(0x0a, BOARD, 0x1900_0001, 5),     // an old review of the same competition goal
            row(0x0a, BOARD, 0x1900_0001, 9),     // the open one: the lookup returns the first
            row(0x51, BOARD, NO_SUBJECT, 5),      // alone of its kind
            row(0x3c, BOARD, NO_SUBJECT, 5),      // the board's
            row(0x3c, SUPPORTERS, NO_SUBJECT, 5), // the supporters': a lookup for it can take the board's
            row(0x0a, BOARD, 0x1900_0002, 5),     // another competition, same kind
            row(0x69, 3, NO_SUBJECT, 5),          // an owner the action has no name for
        ]
        .into_iter()
        .enumerate()
        .map(|(i, bytes)| (0x1000 + i as u64, bytes))
        .collect();
        let listed = describe(&rows, 7);
        let removable: Vec<bool> = listed.iter().map(|r| r.removable).collect();
        assert_eq!(removable, [true, false, true, true, false, true, false]);
        assert_eq!(listed[2].id.as_deref(), Some("81.1.4286578687.5.7"));
        assert_eq!(listed[6].id, None);
        assert_eq!(listed[0].subject, Some(0x1900_0001));
        assert_eq!(listed[2].subject, None);
    }

    #[test]
    fn twins_have_no_id() {
        let rows = vec![(1, row(0x51, BOARD, NO_SUBJECT, 5)), (2, row(0x51, BOARD, NO_SUBJECT, 5))];
        assert!(describe(&rows, 7).iter().all(|r| r.id.is_none() && !r.removable));
    }

    #[test]
    fn a_template_is_open_and_unreviewed() {
        let mut source = row(0x69, BOARD, NO_SUBJECT, 5);
        source[0x39] = 1;
        source[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&7u32.to_le_bytes());
        source[0x3b] = 1;
        let made = template(&source, 0x54, 3, 6);
        assert_eq!((made[0x2c], word(&made, 0x28), made[0x2d], made[0x39]), (0x54, 3, 6, 0));
        assert_eq!(word(&made, SETTLED_ON), NO_DATE);
        assert_eq!((word(&made, 8), word(&made, 0x20), made[0x38], made[0x3b]), (NO_SUBJECT, 5, BOARD, 1));
    }
}
