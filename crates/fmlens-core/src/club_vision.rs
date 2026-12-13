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
}

const FUTURE: u8 = 0x69;

fn objective(bytes: &[u8]) -> Option<VisionTarget> {
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let kind = *bytes.get(0x2c)?;
    let value = word(0x28)?;
    let range = match kind {
        FUTURE => 18..=23,
        0x68 => 21..=23,
        0x51 => 30..=34,
        0x52 => 30..=32,
        0x54 => 2..=4,
        _ => return None,
    };
    // These have no linked subject or expiry, and belong to the board (not supporters).
    if *bytes.get(0x38)? != 1 || word(8)? != 0xff7fffff || word(0x24)? != 0x076c0001 || !range.contains(&value) {
        return None;
    }
    let raw = word(0x20)?;
    let start = FmDate::from_raw(raw as u16, (raw >> 16) as u16)?.to_number().try_into().ok()?;
    Some(VisionTarget { kind, value, start })
}

impl Session {
    fn board_targets(&self, team: u64, club: u64) -> Option<Vec<(u64, VisionTarget)>> {
        let [management, details, vision] = self.profile.as_ref()?.club_vision?;
        let pointer = |address| self.process.read_u64(address).ok().filter(|&p| is_user_pointer(p));
        let class = |address| crate::rtti::class_of(&self.process, &self.plugin, address);
        let owner = pointer(pointer(team + management)? + details)?;
        if class(owner)?.as_str() != "26CLUB_HUMAN_MANAGER_DETAILS" || pointer(owner + 0x40)? != team {
            return None;
        }
        let plan = pointer(owner + vision)?;
        if pointer(plan + 0x30)? != club {
            return None;
        }
        let mut found = Vec::new();
        let mut seen = [false; 256];
        for row in self.pointer_list(plan, 128)? {
            if !is_user_pointer(row) {
                return None;
            }
            match class(row)?.as_str() {
                "N2db33CLUB_COMPETITION_VISION_OBJECTIVEE" => continue,
                "N2db21CLUB_VISION_OBJECTIVEE" => {}
                _ => return None,
            }
            let bytes = self.process.read_bytes(row, 0x39).ok()?;
            let kind = bytes[0x2c];
            if !matches!(kind, 0x51 | 0x52 | 0x54 | 0x68 | FUTURE) {
                continue;
            }
            // Never select the first of multiple objectives of the same kind.
            if std::mem::replace(&mut seen[usize::from(kind)], true) {
                return None;
            }
            if let Some(target) = objective(&bytes) {
                found.push((row, target))
            }
        }
        Some(found)
    }

    pub(crate) fn club_vision(&self, club: &ClubSummary) -> Option<Vec<VisionTarget>> {
        self.profile.as_ref()?.club_vision?;
        self.check_uid(&club.target()).ok()?;
        let team = self.senior_team(club).ok()?;
        Some(self.board_targets(team, club.address)?.into_iter().map(|(_, target)| target).collect())
    }

    pub fn vision_field(&self, club: &ClubSummary) -> Option<Field> {
        if !self.profile.as_ref()?.edit_future_signing_age {
            return None;
        }
        let target = self.club_vision(club)?.into_iter().find(|t| t.kind == FUTURE)?;
        self.future_signing_field(target.start)
    }

    pub(crate) fn future_signing_record(&self, team: u64, club: u64, start: u32) -> Option<u64> {
        if !self.profile.as_ref()?.edit_future_signing_age || !self.writes_allowed() {
            return None;
        }
        self.board_targets(team, club)?
            .into_iter()
            .find(|(_, t)| t.kind == FUTURE && t.start == start)
            .map(|(row, _)| row)
    }
}

#[test]
fn board_target_requires_a_supported_kind_owner_date_and_parameter() {
    let mut bytes = [0u8; 0x3c];
    for (offset, word) in
        [(8, 0xff7fffffu32), (0x20, 0x07eb229f), (0x24, 0x076c0001), (0x28, 18), (0x2c, 0x10769), (0x38, 1)]
    {
        bytes[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
    }
    let t = objective(&bytes).unwrap();
    assert_eq!((t.kind, t.value, t.start), (0x69, 18, 20270608));
    for (offset, value) in [(8, 0), (0x23, 0), (0x24, 2), (0x28, 17), (0x28, 24), (0x2c, 0x68), (0x2c, 0xff), (0x38, 2)]
    {
        let mut bad = bytes;
        bad[offset] = value;
        assert!(objective(&bad).is_none());
    }
    assert!(objective(&bytes[..0x38]).is_none());
}
