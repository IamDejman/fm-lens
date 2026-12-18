//! Existing, unresolved board objectives. Keep competition goals consistent with their linked requirements.
use crate::{ClubSummary, Entity, Field, FmDate, Session, club_vision::OBJECTIVES};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardItem {
    pub name: String,
    pub priority: u8,
    pub priority_key: String,
    pub goal: Option<u8>,
    pub goal_key: Option<String>,
    pub expires: Option<u32>,
    /// Names the objective to the game's own actions, where they can act on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// 1 once the objective is marked achieved, 2 failed. A settled objective is listed and can no longer be edited.
    #[serde(skip_serializing_if = "open")]
    pub status: u8,
}

fn date(bytes: &[u8], at: usize) -> Option<u32> {
    let raw = word(bytes, at)?;
    FmDate::from_raw(raw as u16, (raw >> 16) as u16)?.to_number().try_into().ok()
}
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// Where a row keeps the day it was settled: the game's dates sit on a 2-byte boundary on macOS and a 4-byte one on
/// Windows. Everything else the rows are read by is at the same place on both.
#[cfg(windows)]
pub(crate) const SETTLED_ON: usize = 0x30;
#[cfg(target_os = "macos")]
pub(crate) const SETTLED_ON: usize = 0x2e;

pub(crate) fn open(status: &u8) -> bool {
    *status == 0
}

/// Clears a settled row's outcome and the day the game stamped on it, in this copy of the row, and returns that
/// outcome (1 achieved, 2 failed), so the row can be listed by the checks an open one passes. 0 leaves the copy
/// alone. Writes read the row itself, never this copy.
pub(crate) fn settled(bytes: &mut [u8]) -> u8 {
    let Some(&status @ (1 | 2)) = bytes.get(0x39) else { return 0 };
    if date(bytes, SETTLED_ON).is_none() {
        return 0;
    }
    bytes[0x39] = 0;
    bytes[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&0x076c0001u32.to_le_bytes());
    status
}

pub(crate) fn active(bytes: &[u8]) -> bool {
    bytes.get(0x38..0x3a) == Some(&[1, 0])
        && matches!(bytes.get(0x2d), Some(1..=10))
        && word(bytes, SETTLED_ON) == Some(0x076c0001)
}

const FA_CUP: u32 = 1301426;
const COMMUNITY_SHIELD: u32 = 1301428;

// Exact goal shapes observed in current-season board plans. Never infer a
// stage from a finishing position or copy another objective's pointers.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Requirement {
    parameter: u32,
    stage: u32,
    rule: u32,
    position: u32,
}

pub(crate) fn goal_choices(uid: u32, suffix: Option<&str>) -> Option<&'static [i64]> {
    if let Some(tag) = suffix {
        return (uid == FA_CUP && tag == "stage").then_some(&[9, 10]);
    }
    match uid {
        FA_CUP | COMMUNITY_SHIELD => Some(&[1, 33]),
        11 => Some(&[1, 7, 32, 36, 29]),
        1301394 => Some(&[1, 9, 10]),
        _ => None,
    }
}

fn requirement(uid: u32, kind: u8) -> Option<Requirement> {
    let (parameter, stage, rule, position) = match (uid, kind) {
        (COMMUNITY_SHIELD, 1 | 33) => (0, u32::MAX, 1, 255),
        (11, 1) => (0, u32::MAX, 1, 0),
        (11, 7) => (9, u32::MAX, 0x09040001, 9),
        (11, 32) => (13, u32::MAX, 0x0d070001, 13),
        (11, 36) => (16, u32::MAX, 0x10060001, 16),
        (11, 29) => (17, u32::MAX, 0x11050001, 17),
        (FA_CUP, 33) => (6, 8, 0x06010020, 255),
        (FA_CUP | 1301394, 1) => (0, 20, 1, 255),
        (FA_CUP | 1301394, 9) => (2, 18, 0x02010002, 255),
        (FA_CUP | 1301394, 10) => (3, 17, 0x03010004, 255),
        _ => return None,
    };
    Some(Requirement { parameter, stage, rule, position })
}

fn matched_requirement(uid: u32, b: &[u8], linked: &[u8]) -> Option<Requirement> {
    let req = requirement(uid, *b.get(44)?)?;
    (word(b, 40)? == req.parameter
        && word(b, 52)? == u32::MAX
        && word(b, 56)? == 0x01000001
        && word(b, 60)? == 0
        && link_matches(linked, req)?)
    .then_some(req)
}

fn link_matches(linked: &[u8], req: Requirement) -> Option<bool> {
    Some(
        linked.get(8..16)? == [0; 8]
            && word(linked, 16)? == req.stage
            && word(linked, 20)? == u32::MAX
            && linked.get(24..32)? == [0; 8]
            && word(linked, 32)? == req.rule
            && word(linked, 36)? == req.position
            && word(linked, 40)? == 255
            && word(linked, 44)? == 0,
    )
}

fn fa_league_matches(bytes: &[u8], stage: bool) -> Option<bool> {
    let mut league = requirement(11, 1)?;
    if stage {
        league.rule = 0x07040001;
        league.position = 7;
    }
    link_matches(bytes, league)
}

impl Session {
    // Reconstruct from the current records on both apply and undo. No address is kept in history.
    pub(crate) fn goal_patches(
        &self,
        club: u64,
        key: &str,
        row: u64,
        old: u8,
        new: u8,
    ) -> Option<Vec<crate::transfer::Patch>> {
        let uid = key.strip_prefix("goal.")?.split('.').next()?.parse().ok()?;
        let b = self.process.read_bytes(row, 64).ok()?;
        let details = self.process.read_u64(row + 64).ok().filter(|&v| is_user_pointer(v))?;
        let linked = self.process.read_bytes(details, 48).ok()?;
        if b[44] != old
            || !active(&b)
            || self.competition_identity(word(&b, 8)?, self.process.read_u64(details).ok()?)?.0 != uid
        {
            return None;
        }
        let choices = goal_choices(uid, key.split('.').nth(5))?;
        if !choices.contains(&i64::from(old)) || !choices.contains(&i64::from(new)) {
            return None;
        }
        let from = matched_requirement(uid, &b, &linked)?;
        let to = requirement(uid, new)?;
        if self.board_record(club, key)? != row || self.process.read_u64(row + 64).ok()? != details {
            return None;
        }
        let mut patches = crate::transfer::Patches(Vec::new());
        for (addr, before, after) in [
            (details + 16, from.stage, to.stage),
            (details + 32, from.rule, to.rule),
            (details + 36, from.position, to.position),
            (row + 40, from.parameter, to.parameter),
        ] {
            patches.push(addr, before.to_le_bytes(), after.to_le_bytes());
        }
        patches.push(row + 44, [old], [new]);
        Some(patches.0)
    }

    fn competition_identity(&self, subject: u32, object: u64) -> Option<(u32, String)> {
        if subject >> 24 != 0x19 || !is_user_pointer(object) {
            return None;
        }
        let l = self.layout.competition.as_ref()?;
        let p = &self.process;
        let ptr = |a| p.read_u64(a).ok().filter(|&v| is_user_pointer(v));
        let index = subject & 0xffffff;
        let table = ptr(self.plugin.base + self.profile.as_ref()?.competitions?)?;
        let list = ptr(table + l.table_items)?;
        let begin = ptr(list)?;
        let end = ptr(list + 8)?;
        let len = end.checked_sub(begin)?;
        if !len.is_multiple_of(8)
            || len > 800_000
            || u64::from(index) >= len / 8
            || ptr(begin + 8 * u64::from(index))? != object
            || crate::rtti::class_of(p, &self.plugin, object)? != l.class
            || p.read_u32(object + l.index).ok()? != index
        {
            return None;
        }
        let uid = p.read_u32(object + l.uid).ok()?;
        let name = crate::text::read_fm_string(p, p.read_u64(object + l.name).ok()?)?;
        (!matches!(uid, 0 | u32::MAX) && !name.trim().is_empty()).then_some((uid, name))
    }

    // Keep the separate league requirement intact. Each goal pair has a distinct validated shape.
    fn fa_cup_league(&self, row: u64, stage: bool) -> Option<bool> {
        let link = self.process.read_u64(row + 0x48).ok().filter(|&v| is_user_pointer(v))?;
        let bytes = self.process.read_bytes(link, 48).ok()?;
        let object = u64::from_le_bytes(bytes.get(..8)?.try_into().ok()?);
        let layout = self.layout.competition.as_ref()?;
        if !is_user_pointer(object) {
            return None;
        }
        let index = self.process.read_u32(object + layout.index).ok()?;
        if index > 0xffffff || self.competition_identity(0x19000000 | index, object)?.0 != 11 {
            return None;
        }
        fa_league_matches(&bytes, stage)
    }

    // FM can close kinds 9 and 10 when a higher-rated competition takes precedence.
    // Only the observed case with neither reference populated is eligible here.
    fn no_stage_competition(&self, team: u64) -> Option<bool> {
        let profile = self.profile.as_ref()?;
        let [primary, fallback] = profile.board_stage_competition?;
        let management = self.process.read_u64(team + profile.club_vision?[0]).ok()?;
        if !is_user_pointer(management) {
            return None;
        }
        Some(
            self.process.read_u64(team + primary).ok()? == 0 && self.process.read_u64(management + fallback).ok()? == 0,
        )
    }

    /// The open objectives: the only ones an edit may name.
    pub(crate) fn board_items(&self, club: u64) -> Option<Vec<(u64, BoardItem)>> {
        Some(self.listed_items(club)?.into_iter().filter(|(_, item)| item.status == 0).collect())
    }

    /// The open objectives and the settled ones, which are read as they were when open and carry no goal to edit.
    pub(crate) fn listed_items(&self, club: u64) -> Option<Vec<(u64, BoardItem)>> {
        let profile = self.profile.as_ref()?;
        if !profile.board_priorities {
            return None;
        }
        let (_, manager) = self.senior_human_manager(club)?;
        let team = self.process.read_u64(self.process.read_u64(club + self.layout.club.teams).ok()?).ok()?;
        let today = u32::try_from(self.game_date()?.to_number()).ok()?;
        let mut result = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for row in self.board_rows(team, club)? {
            let class = crate::rtti::class_of(&self.process, &self.plugin, row)?;
            let mut b = self.process.read_bytes(row, 0x40).ok()?;
            let status = settled(&mut b);
            if !active(&b) {
                continue;
            }
            let kind = b[0x2c];
            let Some(start) = date(&b, 32) else { continue };
            let (name, id, expires, goal, goal_key) = match class.as_str() {
                crate::club_vision::POLICY_CLASS => {
                    let Some((_, name, _, _)) = OBJECTIVES.iter().find(|r| r.0 == kind) else { continue };
                    if crate::club_vision::objective(&b, today).is_none() || !profile.editable_vision.contains(&kind) {
                        continue;
                    }
                    (name.to_string(), format!("{name}.{start}.{manager}"), None, None, None)
                }
                crate::club_vision::COMPETITION_CLASS => {
                    let Some(end) = date(&b, 36) else { continue };
                    if end < today || end < start || b[0x3b] != 1 {
                        continue;
                    }
                    let Some(details) = self.process.read_u64(row + 0x40).ok().filter(|&v| is_user_pointer(v)) else {
                        continue;
                    };
                    let linked = self.process.read_bytes(details, 48).ok()?;
                    let Some((uid, name)) =
                        self.competition_identity(word(&b, 8)?, self.process.read_u64(details).ok()?)
                    else {
                        continue;
                    };
                    if !seen.insert((uid, start, end)) {
                        return None;
                    }
                    let id = format!("{uid}.{start}.{end}.{manager}");
                    let stage = uid == FA_CUP && matches!(kind, 9 | 10);
                    let supported = (uid == COMMUNITY_SHIELD || profile.board_competition_targets)
                        && matched_requirement(uid, &b, &linked).is_some()
                        && (uid != FA_CUP
                            || (start <= today
                                && self.fa_cup_league(row, stage) == Some(true)
                                && (!stage || self.no_stage_competition(team) == Some(true))));
                    if !supported && !matches!(kind, 1 | 33) {
                        continue;
                    }
                    // FM attaches a separate outcome record when assessing a competition.
                    // Never retarget an objective with an existing outcome.
                    let goal_key =
                        (profile.board_goals && supported && self.process.read_u64(row + 0x50).ok() == Some(0))
                            .then(|| if stage { format!("goal.{id}.stage") } else { format!("goal.{id}") });
                    (name, id, Some(end), Some(kind), goal_key)
                }
                _ => return None,
            };
            let priority_key = format!("importance.{id}");
            if result.iter().any(|(_, item): &(u64, BoardItem)| item.priority_key == priority_key) {
                return None;
            }
            result.push((
                row,
                BoardItem {
                    name,
                    priority: b[0x2d],
                    priority_key,
                    goal,
                    goal_key: goal_key.filter(|_| status == 0),
                    expires,
                    objective: None,
                    status,
                },
            ));
        }
        Some(result)
    }

    pub fn board_fields(&self, club: &ClubSummary) -> Vec<Field> {
        self.board_items(club.address)
            .into_iter()
            .flatten()
            .flat_map(|(_, item)| [Some(item.priority_key), item.goal_key])
            .flatten()
            .filter_map(|key| self.field(Entity::Club, &key).ok())
            .collect()
    }
    pub(crate) fn board_record(&self, club: u64, key: &str) -> Option<u64> {
        let mut matches = self
            .board_items(club)?
            .into_iter()
            .filter(|(_, r)| r.priority_key == key || r.goal_key.as_deref() == Some(key));
        let row = matches.next()?.0;
        matches.next().is_none().then_some(row)
    }
}

#[test]
fn goal_change_rejects_linked_stages_and_closed_rows() {
    let mut b = [0; 64];
    let mut l = [0; 48];
    b[44] = 33;
    b[45] = 1;
    b[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&0x076c0001u32.to_le_bytes());
    b[52..56].fill(255);
    b[56] = 1;
    b[59] = 1;
    l[40] = 255;
    l[16..24].fill(255);
    l[32] = 1;
    l[36] = 255;
    for kind in [1, 33] {
        b[44] = kind;
        assert!(active(&b) && matched_requirement(COMMUNITY_SHIELD, &b, &l).is_some());
        for uid in [11, 1301394, 1301426, 999] {
            assert!(matched_requirement(uid, &b, &l).is_none());
        }
    }
    for at in [8, 16, 20, 24, 32, 35, 36, 40, 44] {
        let mut bad = l;
        bad[at] ^= 1;
        assert!(matched_requirement(COMMUNITY_SHIELD, &b, &bad).is_none());
    }
    for at in [40, 44] {
        let mut bad = b;
        bad[at] ^= 1;
        assert!(matched_requirement(COMMUNITY_SHIELD, &bad, &l).is_none());
    }
    for at in [45, SETTLED_ON, 56, 57] {
        let mut bad = b;
        bad[at] ^= 1;
        assert!(!active(&bad));
    }
}

#[test]
fn linked_goals_reject_stale_positions_stages_and_qualification_links() {
    for (uid, kind, parameter, stage, rule, position) in [
        (11, 7, 9u32, u32::MAX, 0x09040001u32, 9u32),
        (1301394, 1, 0, 20, 1, 255),
        (1301394, 9, 2, 18, 0x02010002, 255),
        (1301394, 10, 3, 17, 0x03010004, 255),
    ] {
        let mut b = [0; 64];
        b[40..44].copy_from_slice(&parameter.to_le_bytes());
        b[44] = kind;
        b[52..56].fill(255);
        b[56] = 1;
        b[59] = 1;
        let mut l = [0; 48];
        l[16..20].copy_from_slice(&stage.to_le_bytes());
        l[20..24].fill(255);
        l[32..36].copy_from_slice(&rule.to_le_bytes());
        l[36..40].copy_from_slice(&position.to_le_bytes());
        l[40] = 255;
        assert!(matched_requirement(uid, &b, &l).is_some());
        assert_eq!(matched_requirement(FA_CUP, &b, &l).is_some(), uid == 1301394);
        for at in [8, 16, 20, 24, 32, 35, 36, 40, 44] {
            let mut stale = l;
            stale[at] ^= 1;
            assert!(matched_requirement(uid, &b, &stale).is_none());
        }
        for at in [40, 44, 52, 56, 57, 59, 60] {
            let mut stale = b;
            stale[at] ^= 1;
            assert!(matched_requirement(uid, &stale, &l).is_none());
        }
    }
}

#[test]
fn fa_cup_requires_its_own_competitive_stage_and_unqualified_league_link() {
    let mut link = [0; 48];
    link[16] = 8;
    link[20..24].fill(255);
    link[32..36].copy_from_slice(&0x06010020u32.to_le_bytes());
    link[36] = 255;
    link[40] = 255;
    let goal = requirement(FA_CUP, 33).unwrap();
    assert_eq!(goal.parameter, 6);
    assert_eq!(link_matches(&link, goal), Some(true));
    link[34] = 12;
    assert_eq!(link_matches(&link, goal), Some(false));
    let league = requirement(11, 1).unwrap();
    link[16..20].fill(255);
    link[32..36].copy_from_slice(&1u32.to_le_bytes());
    link[36] = 0;
    assert_eq!(link_matches(&link, league), Some(true));
    for at in [16, 24, 32, 36] {
        let mut stale = link;
        stale[at] ^= 1;
        assert_eq!(link_matches(&stale, league), Some(false));
    }
}

#[test]
fn fa_stage_pair_rejects_title_qualification_and_other_positions() {
    let mut league = [0; 48];
    league[16..24].fill(255);
    league[32] = 1;
    league[40] = 255;
    assert_eq!(fa_league_matches(&league, false), Some(true));
    assert_eq!(fa_league_matches(&league, true), Some(false));
    league[32..36].copy_from_slice(&0x07040001u32.to_le_bytes());
    league[36] = 7;
    assert_eq!(fa_league_matches(&league, true), Some(true));
    assert_eq!(fa_league_matches(&league, false), Some(false));
    for at in [8, 16, 20, 24, 32, 35, 36, 40, 44] {
        let mut stale = league;
        stale[at] ^= 1;
        assert_eq!(fa_league_matches(&stale, true), Some(false));
    }
    assert_eq!(fa_league_matches(&league[..47], true), None);
}

#[test]
fn a_settled_row_lists_as_it_was_when_open_and_keeps_its_outcome() {
    let mut row = [0u8; 0x40];
    row[0x38] = 1;
    row[0x2d] = 5;
    row[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&0x076c0001u32.to_le_bytes());
    for outcome in [1, 2] {
        let mut copy = row;
        copy[0x39] = outcome;
        copy[SETTLED_ON..SETTLED_ON + 4].copy_from_slice(&0x07ec009au32.to_le_bytes());
        assert!(!active(&copy));
        assert_eq!(settled(&mut copy), outcome);
        assert!(active(&copy));
    }
    let mut open_row = row;
    assert_eq!(settled(&mut open_row), 0);
    let mut unknown = row;
    unknown[0x39] = 3;
    assert_eq!(settled(&mut unknown), 0);
    assert!(!active(&unknown));
}
