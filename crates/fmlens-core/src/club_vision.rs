//! Numeric board objectives of the current human manager's senior team.
use crate::{ClubSummary, Field, FmDate, Session};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisionTarget {
    pub kind: u8,
    pub value: u32,
    pub start: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Names the objective to the game's own actions, where they can act on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<String>,
    /// 1 once the objective is marked achieved, 2 failed. A settled objective is listed and can no longer be edited.
    #[serde(skip_serializing_if = "crate::board_objectives::open")]
    pub status: u8,
}

pub(crate) const OBJECTIVES: [(u8, &str, u32, u32); 5] = [
    (0x69, "future", 18, 23),
    (0x68, "firstTeam", 21, 23),
    (0x51, "oneYear", 30, 34),
    (0x52, "twoYears", 30, 32),
    (0x54, "minimum", 2, 4),
];

pub(crate) fn objective(bytes: &[u8], today: u32) -> Option<VisionTarget> {
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let kind = *bytes.get(0x2c)?;
    let value = word(0x28)?;
    let &(_, _, min, max) = OBJECTIVES.iter().find(|r| r.0 == kind)?;
    let range = min..=max;
    // These have no linked subject or expiry, and belong to the board (not supporters).
    if !crate::board_objectives::active(bytes)
        || word(8)? != 0xff7fffff
        || word(0x24)? != 0x076c0001
        || !range.contains(&value)
    {
        return None;
    }
    let raw = word(0x20)?;
    let start = FmDate::from_raw(raw as u16, (raw >> 16) as u16)?.to_number().try_into().ok()?;
    (start <= today).then_some(VisionTarget { kind, value, start, key: None, objective: None, status: 0 })
}

// Both maximum-term rules can coexist. The stricter term starts at the older age.
pub(crate) fn compatible_limit(kind: u8, value: i64, rows: &[(u64, VisionTarget)]) -> bool {
    rows.iter().all(|(_, other)| match (kind, other.kind) {
        (0x51, 0x52) => value > i64::from(other.value),
        (0x52, 0x51) => value < i64::from(other.value),
        _ => true,
    })
}

#[test]
fn one_year_threshold_stays_above_two_year_threshold() {
    let rows = [
        (0, VisionTarget { kind: 0x51, value: 32, start: 20270608, key: None, objective: None, status: 0 }),
        (0, VisionTarget { kind: 0x52, value: 30, start: 20270608, key: None, objective: None, status: 0 }),
    ];
    assert!(compatible_limit(0x51, 33, &rows));
    assert!(compatible_limit(0x52, 31, &rows));
    assert!(!compatible_limit(0x51, 30, &rows));
    assert!(!compatible_limit(0x52, 32, &rows));
    assert!(compatible_limit(0x54, 3, &rows));
}

/// The game's names for the record that owns a club's plan and for the two kinds of objective in it, as each
/// platform's compiler keeps them.
#[cfg(windows)]
pub(crate) const DETAILS_CLASS: &str = ".?AVCLUB_HUMAN_MANAGER_DETAILS@@";
#[cfg(target_os = "macos")]
pub(crate) const DETAILS_CLASS: &str = "26CLUB_HUMAN_MANAGER_DETAILS";
#[cfg(windows)]
pub(crate) const POLICY_CLASS: &str = ".?AVCLUB_VISION_OBJECTIVE@db@@";
#[cfg(target_os = "macos")]
pub(crate) const POLICY_CLASS: &str = "N2db21CLUB_VISION_OBJECTIVEE";
#[cfg(windows)]
pub(crate) const COMPETITION_CLASS: &str = ".?AVCLUB_COMPETITION_VISION_OBJECTIVE@db@@";
#[cfg(target_os = "macos")]
pub(crate) const COMPETITION_CLASS: &str = "N2db33CLUB_COMPETITION_VISION_OBJECTIVEE";

impl Session {
    pub(crate) fn board_plan(&self, team: u64, club: u64) -> Option<(u64, u64)> {
        let [management, details, vision] = self.profile.as_ref()?.club_vision?;
        let pointer = |address| self.process.read_u64(address).ok().filter(|&p| is_user_pointer(p));
        let class = |address| crate::rtti::class_of(&self.process, &self.plugin, address);
        let owner = pointer(pointer(team + management)? + details)?;
        if class(owner)?.as_str() != DETAILS_CLASS || pointer(owner + 0x40)? != team {
            return None;
        }
        let plan = pointer(owner + vision)?;
        if pointer(plan + 0x30)? != club {
            return None;
        }
        Some((owner, plan))
    }

    pub(crate) fn board_rows(&self, team: u64, club: u64) -> Option<Vec<u64>> {
        let (_, plan) = self.board_plan(team, club)?;
        let rows = self.pointer_list(plan, 128)?;
        rows.iter().all(|&row| is_user_pointer(row)).then_some(rows)
    }
    /// The open targets: the only ones an edit may name.
    fn board_targets(&self, team: u64, club: u64) -> Option<Vec<(u64, VisionTarget)>> {
        Some(self.listed_targets(team, club)?.into_iter().filter(|(_, target)| target.status == 0).collect())
    }

    /// The open targets and the settled ones, which are read as they were when open.
    fn listed_targets(&self, team: u64, club: u64) -> Option<Vec<(u64, VisionTarget)>> {
        let today = u32::try_from(self.game_date()?.to_number()).ok()?;
        let mut found = Vec::new();
        let mut seen = [false; 256];
        for row in self.board_rows(team, club)? {
            if !is_user_pointer(row) {
                return None;
            }
            match crate::rtti::class_of(&self.process, &self.plugin, row)?.as_str() {
                COMPETITION_CLASS => continue,
                POLICY_CLASS => {}
                _ => return None,
            }
            let mut bytes = self.process.read_bytes(row, 0x3a).ok()?;
            let status = crate::board_objectives::settled(&mut bytes);
            let kind = bytes[0x2c];
            if !OBJECTIVES.iter().any(|r| r.0 == kind) {
                continue;
            }
            // Never select the first of multiple objectives of the same kind.
            if std::mem::replace(&mut seen[usize::from(kind)], true) {
                return None;
            }
            if let Some(target) = objective(&bytes, today) {
                found.push((row, VisionTarget { status, ..target }))
            }
        }
        Some(found)
    }

    pub(crate) fn club_vision(&self, club: &ClubSummary) -> Option<Vec<VisionTarget>> {
        self.profile.as_ref()?.club_vision?;
        self.check_uid(&club.target()).ok()?;
        let team = self.senior_team(club).ok()?;
        let ids = self.objective_ids(club);
        let mut rows: Vec<_> = self
            .listed_targets(team, club.address)?
            .into_iter()
            .map(|(row, target)| VisionTarget { objective: ids.get(&row).cloned(), ..target })
            .collect();
        let allowed = &self.profile.as_ref()?.editable_vision;
        if !allowed.is_empty()
            && let Some((_, manager)) = self.senior_human_manager(club.address)
        {
            for target in &mut rows {
                if target.status == 0 && allowed.contains(&target.kind) {
                    let &(_, name, _, _) = OBJECTIVES.iter().find(|r| r.0 == target.kind)?;
                    target.key = Some(format!("vision.{name}.{}.{manager}", target.start));
                }
            }
        }
        Some(rows)
    }

    pub fn vision_fields(&self, club: &ClubSummary) -> Vec<Field> {
        self.club_vision(club)
            .into_iter()
            .flatten()
            .filter_map(|row| self.field(crate::Entity::Club, &row.key?).ok())
            .collect()
    }

    pub(crate) fn vision_record(
        &self,
        team: u64,
        club: u64,
        kind: u8,
        start: u32,
        manager: u32,
        proposed: Option<i64>,
    ) -> Option<u64> {
        if !self.profile.as_ref()?.editable_vision.contains(&kind) || self.senior_human_manager(club)?.1 != manager {
            return None;
        }
        let rows = self.board_targets(team, club)?;
        if proposed.is_some_and(|v| !compatible_limit(kind, v, &rows)) {
            return None;
        }
        rows.into_iter().find(|(_, t)| t.kind == kind && t.start == start).map(|(row, _)| row)
    }
}

#[test]
fn board_target_requires_a_supported_kind_owner_date_and_parameter() {
    let mut bytes = [0u8; 0x3c];
    for (offset, word) in
        [(8, 0xff7fffffu32), (0x20, 0x07eb229f), (0x24, 0x076c0001), (0x28, 18), (0x2c, 0x0769), (0x38, 1)]
    {
        bytes[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
    }
    let settled_on = crate::board_objectives::SETTLED_ON;
    bytes[settled_on..settled_on + 4].copy_from_slice(&0x076c0001u32.to_le_bytes());
    let t = objective(&bytes, 20270608).unwrap();
    assert!(objective(&bytes, 20270607).is_none());
    assert!(objective(&bytes[..0x39], 20270608).is_none());
    for (offset, value) in
        [(0x2d, 0), (0x2d, 11), (settled_on, 2), (settled_on + 2, 0), (0x39, 1), (0x39, 2), (0x39, 3)]
    {
        let mut assessed = bytes;
        assessed[offset] = value;
        assert!(objective(&assessed, 20280706).is_none());
    }
    assert_eq!((t.kind, t.value, t.start), (0x69, 18, 20270608));
    for (offset, value) in [(8, 0), (0x23, 0), (0x24, 2), (0x28, 17), (0x28, 24), (0x2c, 0x68), (0x2c, 0xff), (0x38, 2)]
    {
        let mut bad = bytes;
        bad[offset] = value;
        assert!(objective(&bad, 20270608).is_none());
    }
    assert!(objective(&bytes[..0x38], 20270608).is_none());
}

/// Diagnostic grouping only. FM's board lookup omits the dates, priority and assessment.
/// Neither this key nor an empty collision list establishes permission to delete a row.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct BoardLookup {
    pub kind: u8,
    pub scope: u8,
    pub subject: u32,
}

/// Compare only the five numeric policies, without interpreting a cached value as progress.
#[derive(Debug)]
pub struct BoardComparison {
    pub kind: u8,
    pub plan_target: u32,
    pub report_target: u32,
    pub plan_priority: u8,
    pub report_priority: u8,
    pub signing: Option<crate::SigningReport>,
}

#[derive(Debug)]
pub struct BoardAudit {
    pub dispatch_flag: u8,
    pub confidence_entries: Option<usize>,
    pub comparisons: Vec<BoardComparison>,
    pub rows: usize,
    pub collisions: Vec<BoardLookup>,
}

fn collisions(rows: &[BoardLookup]) -> Vec<BoardLookup> {
    let mut keys = std::collections::BTreeMap::new();
    for &key in rows {
        *keys.entry(key).or_insert(0usize) += 1;
    }
    keys.into_iter().filter_map(|(key, n)| (n > 1).then_some(key)).collect()
}

fn unique_snapshot<T>(snapshots: &[(u8, T)], kind: u8) -> Option<&T> {
    let mut matching = snapshots.iter().filter(|s| s.0 == kind);
    let (_, entry) = matching.next()?;
    matching.next().is_none().then_some(entry)
}

#[test]
fn report_comparison_requires_exactly_one_entry_for_the_policy() {
    let entries = [(0x69, 18), (0x68, 23), (0x69, 19)];
    assert_eq!(unique_snapshot(&entries, 0x68), Some(&23));
    assert_eq!(unique_snapshot(&entries, 0x69), None);
    assert_eq!(unique_snapshot(&entries, 0x51), None);
}

impl Session {
    /// Include historical rows. An absent report differs from one with no entries.
    pub fn board_audit(&self, club: &ClubSummary) -> Option<BoardAudit> {
        let [dispatch, report_offset, entries, mode_offset] = self.profile.as_ref()?.board_diagnostics?;
        self.check_uid(&club.target()).ok()?;
        let (manager, uid) = self.senior_human_manager(club.address)?;
        let team = self.senior_team(club).ok()?;
        let (owner, plan) = self.board_plan(team, club.address)?;
        let p = &self.process;
        let dispatch_flag = p.read_bytes(self.plugin.base + dispatch, 1).ok()?[0];
        let report = p.read_u64(owner + report_offset).ok()?;
        let rows = self.board_rows(team, club.address)?;
        let mut comparisons = Vec::new();
        let confidence_entries = if report == 0 {
            None
        } else {
            if !is_user_pointer(report) {
                return None;
            }
            let list = self.pointer_list(report + entries, 256)?;
            if list.iter().any(|&item| !is_user_pointer(item)) {
                return None;
            }
            let mode = p.read_bytes(self.plugin.base + mode_offset, 1).ok()?[0];
            let mut snapshots = Vec::new();
            for &item in &list {
                let b = p.read_bytes(item, 0x51).ok()?;
                if b[..4] == 0xff7fffffu32.to_le_bytes() {
                    snapshots.push((b[0x48], b));
                }
            }
            if let Some(targets) = self.board_targets(team, club.address) {
                for (row, target) in targets {
                    if let Some(entry) = unique_snapshot(&snapshots, target.kind) {
                        comparisons.push(BoardComparison {
                            kind: target.kind,
                            plan_target: target.value,
                            report_target: u32::from_le_bytes(entry[0x30..0x34].try_into().ok()?),
                            plan_priority: p.read_bytes(row + 0x2d, 1).ok()?[0],
                            report_priority: entry[0x4b],
                            signing: crate::signing_report::signing_report(entry, mode),
                        });
                    }
                }
            }
            if self.pointer_list(report + entries, 256)? != list {
                return None;
            }
            Some(list.len())
        };
        let mut keys = Vec::new();
        for &row in &rows {
            match crate::rtti::class_of(p, &self.plugin, row)?.as_str() {
                POLICY_CLASS | COMPETITION_CLASS => {}
                _ => return None,
            }
            let bytes = p.read_bytes(row, 0x39).ok()?;
            keys.push(BoardLookup {
                kind: bytes[0x2c],
                scope: bytes[0x38],
                subject: u32::from_le_bytes(bytes[8..12].try_into().ok()?),
            });
        }
        if self.senior_human_manager(club.address)? != (manager, uid)
            || self.board_plan(team, club.address)? != (owner, plan)
            || p.read_u64(owner + report_offset).ok()? != report
            || self.board_rows(team, club.address)? != rows
        {
            return None;
        }
        Some(BoardAudit {
            dispatch_flag,
            confidence_entries,
            comparisons,
            rows: rows.len(),
            collisions: collisions(&keys),
        })
    }
}

#[test]
fn historical_duplicates_count_once_per_subject_and_scope() {
    let cup = BoardLookup { kind: 1, scope: 1, subject: 0x19000295 };
    let other = BoardLookup { subject: 0x1900027d, ..cup };
    let supporters = BoardLookup { scope: 2, ..cup };
    let different_goal = BoardLookup { kind: 9, ..cup };
    assert!(collisions(&[cup, other, supporters, different_goal]).is_empty());
    assert_eq!(collisions(&[cup, other, cup, supporters, cup]), [cup]);
}
