//! Additional first-team staff places granted to the current human manager.
//! FM calculates the total separately. Its last notification snapshot is not the source of the limits.
use crate::{ClubSummary, Field, Session};
use fmlens_mem::is_user_pointer;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct StaffPlace {
    pub key: String,
    pub extra: u8,
}

// Relative to the manager's board adjustments. Squad arrays have senior, reserve and youth slots.
pub(crate) const ROLES: [(&str, u64, u8); 6] = [
    ("coaches", 0, 10),
    ("performance", 12, 5),
    ("scouts", 19, 15),
    ("recruitment", 20, 5),
    ("physios", 3, 10),
    ("sports", 9, 5),
];

fn decode(bytes: &[u8], manager: u32) -> Option<Vec<StaffPlace>> {
    if matches!(manager, 0 | u32::MAX) {
        return None;
    }
    ROLES
        .iter()
        .map(|(role, offset, max)| {
            let extra = *bytes.get(*offset as usize)?;
            (extra <= *max).then(|| StaffPlace { key: format!("places.{role}.{manager}"), extra })
        })
        .collect()
}

impl Session {
    pub(crate) fn senior_human_manager(&self, club: u64) -> Option<(u64, u32)> {
        let profile = self.profile.as_ref()?;
        let human = profile.human_manager.as_ref()?;
        if !self.known_build() || !self.current_career() {
            return None;
        }
        let p = &self.process;
        let pointer = |address| p.read_u64(address).ok().filter(|&v| is_user_pointer(v));
        let teams = pointer(club + self.layout.club.teams)?;
        let team = pointer(teams)?;
        let t = &self.layout.team;
        if pointer(team + t.club)? != club
            || p.read_bytes(team + t.kind, 1).ok()?[0] != 0
            || p.read_bytes(team + t.national?, 1).ok()?[0] != 0
        {
            return None;
        }
        let manager = pointer(team + t.manager?)?;
        if crate::rtti::class_of(p, &self.plugin, manager + human.class_at)? != human.class {
            return None;
        }
        let staff = &self.layout.staff;
        let uid = p.read_u32(manager + staff.at(staff.uid, human.person_shift)).ok()?;
        // A caretaker, former manager or account placeholder must never qualify.
        let contract = pointer(manager + staff.at(staff.contract, human.person_shift))?;
        let c = &self.layout.contract;
        if pointer(contract + c.team)? != team
            || pointer(contract + c.owner)? != manager + staff.identity() + human.person_shift
            || p.read_bytes(contract + c.job, 1).ok()?[0] != 16
        {
            return None;
        }
        (!matches!(uid, 0 | u32::MAX)).then_some((manager, uid))
    }

    pub(crate) fn staff_places_record(&self, club: u64) -> Option<(u64, u32, Vec<StaffPlace>)> {
        let [board_offset, extras] = self.profile.as_ref()?.staff_places?;
        let (manager, uid) = self.senior_human_manager(club)?;
        let p = &self.process;
        let board = p.read_u64(manager + board_offset).ok().filter(|&v| is_user_pointer(v))?;
        let start = board.checked_add(extras)?;
        let places = decode(&p.read_bytes(start, 21).ok()?, uid)?;
        Some((start, uid, places))
    }

    pub fn staff_place_fields(&self, club: &ClubSummary) -> Vec<Field> {
        self.staff_places_record(club.address)
            .into_iter()
            .flat_map(|(_, _, places)| places)
            .filter_map(|row| self.field(crate::Entity::Club, &row.key).ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn senior_places_skip_youth_and_unrelated_flags() {
        let mut board = [0; 21];
        board[3] = 2;
        board[4] = 4;
        board[15..18].fill(255);
        board[19] = 15;
        board[20] = 5;
        let places = decode(&board, 42).unwrap();
        assert_eq!(places.iter().map(|row| row.extra).collect::<Vec<_>>(), [0, 0, 15, 5, 2, 0]);
        assert_eq!(places[4].key, "places.physios.42");
        assert!(decode(&board[..20], 42).is_none());
        assert!(decode(&board, 0).is_none());
        for (_, offset, max) in ROLES {
            let mut invalid = board;
            invalid[offset as usize] = max + 1;
            assert!(decode(&invalid, 42).is_none());
        }
    }
}
