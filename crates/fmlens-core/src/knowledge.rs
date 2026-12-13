//! What a member of staff knows of each nation, 0 to 100: the knowledge his scouting draws on.
//!
//! The game keeps it as a list of pointers to entries (see [`KnowledgeLayout`]), one for each nation he knows
//! anything of; a nation without an entry he knows nothing of. Only existing nonzero levels can be
//! changed on verified profiles. The game can still change them over time.
//!
//! [`KnowledgeLayout`]: crate::profile::KnowledgeLayout

use std::collections::BTreeMap;

use fmlens_mem::is_user_pointer;
use serde::Serialize;

use crate::edit::{Entity, Target};
use crate::players::{nation_name, nation_uid};
use crate::session::Session;
use crate::staff::StaffSummary;
use crate::transfer::MoveError;

/// The most nations the editor reads for one member of staff: more than the game has.
const MOST_NATIONS: u64 = 400;

/// The most a member of staff knows of a nation.
pub const MOST_KNOWLEDGE: u8 = 100;

/// What a member of staff knows of one nation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NationKnowledge {
    pub nation: Option<String>,
    pub nation_uid: u32,
    /// 0 to [`MOST_KNOWLEDGE`].
    pub level: u8,
}

/// Reject ambiguous or partly unreadable lists. A zero level may be an expired entry.
fn checked_entries(entries: impl Iterator<Item = Option<(u64, u32, u8)>>) -> Option<BTreeMap<u32, (u64, u8)>> {
    let mut by_nation = BTreeMap::new();
    let mut addresses = std::collections::HashSet::new();
    for item in entries {
        let (entry, uid, level) = item?;
        if uid == 0
            || uid == u32::MAX
            || level > MOST_KNOWLEDGE
            || !addresses.insert(entry)
            || by_nation.insert(uid, (entry, level)).is_some()
        {
            return None;
        }
    }
    by_nation.retain(|_, (_, level)| *level != 0);
    Some(by_nation)
}

impl Session {
    /// Resolve every editable level in one pass for a profile. No record address escapes the session.
    pub fn editable_knowledge(&self, target: &Target) -> BTreeMap<String, i64> {
        if target.entity != Entity::Staff || target.shift != 0 || self.check_uid(target).is_err() {
            return BTreeMap::new();
        }
        self.knowledge_records(target.address)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(uid, (_, level))| {
                let field = self.knowledge_field(uid)?;
                self.field_lock(&field).is_none().then_some((field.key, i64::from(level)))
            })
            .collect()
    }

    pub(crate) fn knowledge_entry(&self, staff: u64, wanted: u32) -> Option<u64> {
        self.knowledge_records(staff)?.get(&wanted).map(|&(entry, _)| entry)
    }

    fn knowledge_records(&self, staff: u64) -> Option<BTreeMap<u32, (u64, u8)>> {
        let k = self.layout.knowledge.as_ref()?;
        if !self.profile.as_ref()?.staff_knowledge_levels || !self.current_career() {
            return None;
        }
        let header = self.process.read_u64(staff + k.list).ok()?;
        if !is_user_pointer(header) {
            return None;
        }
        let entries = self.pointer_list(header, MOST_NATIONS)?;
        checked_entries(entries.into_iter().map(|entry| {
            if !is_user_pointer(entry) {
                return None;
            }
            let container = self.process.read_u64(entry + k.nation).ok()?;
            if !is_user_pointer(container) {
                return None;
            }
            let nation = self.nation_of_container(container)?;
            let uid = nation_uid(&self.process, &self.layout, nation)?;
            let level = self.process.read_bytes(entry + k.level, 1).ok()?[0];
            Some((entry, uid, level))
        }))
    }

    /// What `member` knows of nations, the best known first. Empty for one who knows of none, for one whose object is
    /// laid out as a player's (his list is not placed), and where the layout does not place the list. Only reads
    /// memory.
    pub fn nation_knowledge(&self, member: &StaffSummary) -> Result<Vec<NationKnowledge>, MoveError> {
        let Some(k) = self.layout.knowledge.as_ref() else {
            return Ok(Vec::new());
        };
        if member.shift != 0 {
            return Ok(Vec::new());
        }
        let st = &self.layout.staff;
        if self.process.read_u32(member.address + st.uid)? != member.uid {
            return Err(MoveError::Moved { uid: member.uid });
        }
        let header = self.process.read_u64(member.address + k.list)?;
        if !is_user_pointer(header) {
            return Ok(Vec::new());
        }
        let entries = self.pointer_list(header, MOST_NATIONS).ok_or(MoveError::NotListed)?;
        let mut known: Vec<NationKnowledge> = entries
            .into_iter()
            .filter_map(|entry| {
                let bytes = is_user_pointer(entry).then(|| self.process.read_bytes(entry, k.size as usize).ok())??;
                let container = u64::from_le_bytes(bytes[k.nation as usize..k.nation as usize + 8].try_into().ok()?);
                let nation = is_user_pointer(container).then(|| self.nation_of_container(container))??;
                let level = bytes[k.level as usize];
                let nation_uid = nation_uid(&self.process, &self.layout, nation)?;
                (level <= MOST_KNOWLEDGE).then(|| NationKnowledge {
                    nation: nation_name(&self.process, &self.layout, nation),
                    nation_uid,
                    level,
                })
            })
            .collect();
        // The game keeps them by the nation's id and lists the best known first, the rest as they are kept.
        known.sort_by_key(|known| std::cmp::Reverse(known.level));
        Ok(known)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editable_levels_follow_nations_and_exclude_expired_entries() {
        let england = Some((80, 765, 88));
        let france = Some((96, 769, 42));
        let expired = Some((104, 771, 0));
        for list in [[england, expired, france], [france, england, expired]] {
            assert_eq!(checked_entries(list.into_iter()), Some(BTreeMap::from([(765, (80, 88)), (769, (96, 42))])));
        }
    }

    #[test]
    fn ambiguous_or_damaged_records_disable_the_whole_list() {
        let france = Some((96, 769, 42));
        for bad in [
            None,
            Some((104, 769, 0)),
            Some((96, 765, 100)),
            Some((104, 765, 101)),
            Some((104, 0, 1)),
            Some((104, u32::MAX, 1)),
        ] {
            assert_eq!(checked_entries([france, bad].into_iter()), None);
        }
    }
}
