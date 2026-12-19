//! A loaned player's loan: a contract of its own (`db::LOAN_CONTRACT` on macOS), besides the contract with his parent
//! club, which he keeps. The player points at a slot that points at it; it is laid out as a contract
//! ([`ContractLayout`]): its owner is the player, its team the borrowing club's, its wage what the borrower pays, and
//! its expiry when the loan ends.
//!
//! [`ContractLayout`]: crate::profile::ContractLayout

use fmlens_mem::is_user_pointer;
use serde::Serialize;

use crate::date::FmDate;
use crate::edit::{Change, EditError, Entity};
use crate::players::{PlayerSummary, club_of_team, club_uid_of_team};
use crate::profile::LoanAgreementLayout;
use crate::session::Session;

/// The terms of a player's loan, as the profile shows them; the club he plays for is the borrower.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanTerms {
    /// The club he is on loan from: the one his own contract is with.
    pub parent: Option<String>,
    pub parent_uid: Option<u32>,
    /// Pounds per week the borrowing club pays of his wage.
    pub wage: i32,
    pub starts: Option<FmDate>,
    pub ends: Option<FmDate>,
    /// The fee agreed for a permanent move when the loan ends, mandatory or an option.
    pub future_fee: Option<u32>,
    pub agreement: Option<LoanAgreement>,
}

/// A youth candidate's trial with the club whose intake he came in: the game gives him no contract until the club
/// signs him, and lets him go the day the trial ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YouthTrial {
    pub club: Option<String>,
    pub club_uid: Option<u32>,
    /// The day of the intake.
    pub started: Option<FmDate>,
    /// The day the trial ends.
    pub decide_by: Option<FmDate>,
}

/// Extra terms on supported Steam loan records. See docs/recon/fm27-contracts.md section 3.1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanAgreement {
    pub monthly_playing: u32,
    pub monthly_unused: u32,
    pub position: Option<&'static str>,
    pub role: Option<u16>,
    pub recall: Option<bool>,
    pub cups: Option<bool>,
    pub against_parent: Option<bool>,
    pub against_reserves: bool,
    pub barred_against_parent_in_cups: Option<bool>,
    pub cannot_terminate: bool,
    pub condition: Option<FeeCondition>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FeeCondition {
    Optional,
    Mandatory,
    Matches { required: u8, played: u8 },
    Win { competition: LoanCompetition },
    AvoidRelegation { competition: LoanCompetition },
    Qualify { competition: LoanCompetition },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LoanCompetition {
    /// Place in the competition table, never a UID.
    #[serde(skip)]
    pub index: u32,
    pub name: Option<String>,
}

impl LoanAgreement {
    pub fn competition_mut(&mut self) -> Option<&mut LoanCompetition> {
        match self.condition.as_mut()? {
            FeeCondition::Win { competition }
            | FeeCondition::AvoidRelegation { competition }
            | FeeCondition::Qualify { competition } => Some(competition),
            _ => None,
        }
    }

    fn decode(bytes: &[u8], future_fee: Option<u32>, layout: LoanAgreementLayout) -> Option<Self> {
        if bytes.len() < 0xf9 {
            return None;
        }
        let number = |at: usize| i32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
        // The extra read must describe the same fee as the base summary.
        if number(0xc0) != future_fee.map_or(-1, |fee| fee as i32) || number(0xc0) < -1 {
            return None;
        }
        let extended = layout == LoanAgreementLayout::Extended;
        // The game goes by the copy of the rules at 0xb8 once it is not 0, and by the first at 0xb0 until then.
        let word = |at: usize| u64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes"));
        let rules = if word(0xb8) != 0 { word(0xb8) } else { word(0xb0) };
        let rule = |bit: u32| rules >> bit & 1 != 0;
        let competition = |index: i32| LoanCompetition { index: index as u32, name: None };
        // A competition condition can also have the optional sentinel. Check both table references first.
        let condition = future_fee.and_then(|_| match (bytes[0x9c], number(0xc4), number(0x90), bytes[0xf7]) {
            (0, league @ 0.., -1, 254 | 255) => Some(FeeCondition::Win { competition: competition(league) }),
            (6, league @ 0.., -1, 254 | 255) => {
                Some(FeeCondition::AvoidRelegation { competition: competition(league) })
            }
            (10, 0.., target @ 0.., 254 | 255) => Some(FeeCondition::Qualify { competition: competition(target) }),
            (255, -1, -1, 254) => Some(FeeCondition::Optional),
            (255, -1, -1, 100) => Some(FeeCondition::Mandatory),
            (255, -1, -1, required @ 1..=99) => Some(FeeCondition::Matches { required, played: bytes[0xf8] }),
            _ => None,
        });
        let condition =
            condition.filter(|kind| extended || matches!(kind, FeeCondition::Optional | FeeCondition::Mandatory));
        let preferred = u16::from_le_bytes([bytes[0xa0], bytes[0xa1]]);
        let position = match preferred & 63 {
            49 => Some("gk"),
            51 => Some("dr"),
            53 => Some("dc"),
            55 => Some("dl"),
            56 => Some("wbr"),
            58 => Some("dm"),
            60 => Some("wbl"),
            61 => Some("mr"),
            63 => Some("mc"),
            1 => Some("ml"),
            2 => Some("amr"),
            4 => Some("amc"),
            6 => Some("aml"),
            9 => Some("st"),
            _ => None,
        };
        let position = position.filter(|_| extended);
        let role = preferred >> 6;
        Some(Self {
            monthly_playing: number(0xcc).try_into().ok()?,
            monthly_unused: number(0xd0).try_into().ok()?,
            position,
            role: position.and((role != 50).then_some(role)),
            recall: Some(rule(2)),
            cups: Some(rule(1)),
            against_parent: Some(rule(0)),
            against_reserves: rule(15),
            barred_against_parent_in_cups: extended.then_some(rule(37)),
            cannot_terminate: rule(12),
            condition,
        })
    }
}

impl Session {
    /// The loan contract of the player at `address`, whose person block is shifted by `shift`, where the layout
    /// places loans and every step checks out: the slot and the contract are the game's, the contract is of the loan
    /// class and its owner is the player. Only reads memory.
    pub(crate) fn loan_contract(&self, address: u64, shift: u64) -> Option<u64> {
        self.slot_contract(address, shift, &self.layout.loan.as_ref()?.class)
    }

    /// The first contract in the loan slot of the player at `address`, where it is of `class` and its owner is the
    /// player. Only reads memory.
    fn slot_contract(&self, address: u64, shift: u64, class: &str) -> Option<u64> {
        let (l, p) = (self.layout.loan.as_ref()?, &self.layout.player);
        let slot = self.process.read_u64(address + p.at(l.slot, shift)).ok().filter(|&s| is_user_pointer(s))?;
        let held = self.process.read_u64(slot).ok().filter(|&c| is_user_pointer(c))?;
        if crate::rtti::class_of(&self.process, &self.plugin, held).as_deref() != Some(class) {
            return None;
        }
        let owner = self.process.read_u64(held + self.layout.contract.owner).ok()?;
        (owner == address + p.identity() + shift).then_some(held)
    }

    /// The trial `player` is on as a youth candidate: he has no contract of his own, and the slot a loan sits in
    /// holds a contract of the trial class that is his. `None` for anyone else, and where the layout does not name
    /// the class. Only reads memory.
    pub fn youth_trial(&self, player: &PlayerSummary) -> Option<YouthTrial> {
        let (l, p, c) = (self.layout.loan.as_ref()?, &self.layout.player, &self.layout.contract);
        let own = self.process.read_u64(player.address + p.at(p.contract, player.shift)).ok()?;
        if own != 0 {
            return None;
        }
        let trial = self.slot_contract(player.address, player.shift, l.trial_class.as_deref()?)?;
        let bytes = self.process.read_bytes(trial, c.end() as usize).ok()?;
        let u16_at = |at: u64| u16::from_le_bytes([bytes[at as usize], bytes[at as usize + 1]]);
        let date = |at: u64| FmDate::from_raw(u16_at(at), u16_at(at + 2));
        let team = self.process.read_u64(trial + c.team).ok().filter(|&team| is_user_pointer(team));
        Some(YouthTrial {
            club: team.and_then(|team| club_of_team(&self.process, &self.layout, team)),
            club_uid: team.and_then(|team| club_uid_of_team(&self.process, &self.layout, team)),
            started: date(c.signed),
            decide_by: date(c.expires),
        })
    }

    /// Where the rules of the loan of the player at `address` are: the word of flags the game goes by. Only reads
    /// memory.
    pub(crate) fn loan_rules(&self, address: u64, shift: u64) -> Option<u64> {
        let loan = self.loan_contract(address, shift)?;
        let l = self.layout.loan.as_ref()?;
        let word = |at: u64| self.process.read_u64(loan + at).ok();
        let (at, _) = l.rules(word(l.flags?)?, word(l.current_flags?)?)?;
        Some(loan + at)
    }

    /// The loan of the player at `address` when it has a future fee that is mandatory or an option and depends on no
    /// competition. The game keeps a fee due after matches or on a competition's outcome in the borrowing club's
    /// finances as well, so those are left alone. Only reads memory.
    pub(crate) fn loan_with_plain_fee(&self, address: u64, shift: u64) -> Option<u64> {
        let loan = self.loan_contract(address, shift)?;
        let l = self.layout.loan.as_ref()?;
        let fee = self.process.read_u32(loan + l.future_fee).ok()? as i32;
        let condition = i64::from(self.process.read_bytes(loan + l.fee_condition?, 1).ok()?[0]);
        let competition = self.process.read_u32(loan + l.fee_competition?).ok()?;
        let plain = [crate::edit::LOAN_FEE_MANDATORY, crate::edit::LOAN_FEE_OPTIONAL].contains(&condition);
        (fee >= 1 && plain && competition == u32::MAX).then_some(loan)
    }

    /// The team of the club `player` is on loan from, if he is on loan. Only reads memory.
    pub(crate) fn parent_team(&self, player: &PlayerSummary) -> Option<u64> {
        self.loan_contract(player.address, player.shift)?;
        self.contract_team(player)
    }

    /// The team his own contract is with: the parent club's while he is on loan.
    fn contract_team(&self, player: &PlayerSummary) -> Option<u64> {
        let p = &self.layout.player;
        let contract = self.process.read_u64(player.address + p.at(p.contract, player.shift)).ok()?;
        let team = is_user_pointer(contract).then(|| self.process.read_u64(contract + self.layout.contract.team).ok());
        team.flatten().filter(|&team| is_user_pointer(team))
    }

    /// The terms of the loan `player` is on, if he is on one. Only reads memory.
    pub fn loan(&self, player: &PlayerSummary) -> Option<LoanTerms> {
        let loan = self.loan_contract(player.address, player.shift)?;
        let c = &self.layout.contract;
        let bytes = self.process.read_bytes(loan, c.end() as usize).ok()?;
        let u16_at = |at: u64| u16::from_le_bytes([bytes[at as usize], bytes[at as usize + 1]]);
        let date = |at: u64| FmDate::from_raw(u16_at(at), u16_at(at + 2));
        let team = self.contract_team(player).unwrap_or(0);
        let layout = self.layout.loan.as_ref()?;
        let future_fee = self.process.read_u32(loan + layout.future_fee).ok().filter(|&fee| fee != u32::MAX);
        let agreement = self.profile.as_ref().and_then(|profile| {
            let layout = profile.loan_agreement?;
            let terms = self.process.read_bytes(loan, 0xf9).ok()?;
            LoanAgreement::decode(&terms, future_fee, layout)
        });
        Some(LoanTerms {
            parent: (team != 0).then(|| club_of_team(&self.process, &self.layout, team)).flatten(),
            parent_uid: club_uid_of_team(&self.process, &self.layout, team),
            wage: i32::from_le_bytes(bytes[c.wage as usize..c.wage as usize + 4].try_into().expect("4 bytes")),
            starts: date(c.joined),
            ends: date(c.expires),
            future_fee,
            agreement,
        })
    }

    /// Has `player`'s loan end on the game's date today, which the game then ends on its next day: what undoes a loan
    /// it started, as no function of the game's that ends one at once is known. Written as an edit of `loan.ends`.
    pub fn end_loan_today(&self, player: &PlayerSummary) -> Result<Change, EditError> {
        let field = self.field(Entity::Player, "loan.ends")?;
        let Some(today) = self.game_date() else {
            return Err(EditError::Unsupported { field: field.key, reason: "the game's date could not be read" });
        };
        self.write_field(&player.target(), &field, today.to_number())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agreement() -> [u8; 0xf9] {
        let mut bytes = [0; 0xf9];
        bytes[0x90..0x94].fill(255);
        bytes[0x9c] = 255;
        bytes[0xc0..0xc4].copy_from_slice(&427440i32.to_le_bytes());
        bytes[0xc4..0xc8].fill(255);
        bytes[0xf7] = 254;
        bytes
    }

    #[test]
    fn limited_terms_hide_unverified_flags_roles_and_complex_conditions() {
        let mut bytes = agreement();
        bytes[0xcc..0xd0].copy_from_slice(&66649i32.to_le_bytes());
        bytes[0xd0..0xd4].copy_from_slice(&106069i32.to_le_bytes());
        bytes[0xa0..0xa2].copy_from_slice(&0x1871u16.to_le_bytes());
        bytes[0xb0] = 7;
        bytes[0xb1] = 0x91;
        bytes[0xb4] = 32;
        for (marker, expected) in
            [(100, Some(FeeCondition::Mandatory)), (254, Some(FeeCondition::Optional)), (10, None)]
        {
            bytes[0xf7] = marker;
            let a = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::MonthlyFees).unwrap();
            assert_eq!(a.condition, expected);
            assert_eq!((a.monthly_playing, a.monthly_unused), (66649, 106069));
            assert!(a.cannot_terminate && a.against_reserves);
            assert_eq!((a.position, a.role), (None, None));
            assert_eq!([a.cups, a.against_parent, a.recall], [Some(true); 3]);
            assert_eq!(a.barred_against_parent_in_cups, None);
        }
    }

    #[test]
    fn distinguishes_monthly_costs_and_packed_preferences() {
        let mut bytes = agreement();
        bytes[0xcc..0xd0].copy_from_slice(&7725i32.to_le_bytes());
        bytes[0xd0..0xd4].copy_from_slice(&15450i32.to_le_bytes());
        bytes[0xa0..0xa2].copy_from_slice(&6662u16.to_le_bytes());
        bytes[0xb0..0xb5].copy_from_slice(&[7, 0x20, 0x11, 9, 0x20]);
        let a = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap();
        assert_eq!((a.monthly_playing, a.monthly_unused), (7725, 15450));
        assert_eq!((a.position, a.role), (Some("aml"), Some(104)));
        assert_eq!([a.cups, a.against_parent, a.recall, a.barred_against_parent_in_cups], [Some(true); 4]);
        assert!(!a.cannot_terminate && !a.against_reserves);
        assert_eq!(a.condition, Some(FeeCondition::Optional));
        bytes[0xa0..0xa2].copy_from_slice(&3248u16.to_le_bytes());
        let none = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap();
        assert_eq!((none.position, none.role), (None, None));
    }

    #[test]
    fn rules_come_from_the_copy_once_the_game_has_made_one() {
        let mut bytes = agreement();
        // Recall, cups and the parent club in the first word; only "cannot end early" in the copy.
        bytes[0xb0] = 7;
        let first = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap();
        assert_eq!((first.recall, first.cannot_terminate), (Some(true), false));
        bytes[0xb9] = 0x10;
        let copy = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap();
        assert_eq!([copy.recall, copy.cups, copy.against_parent], [Some(false); 3]);
        assert!(copy.cannot_terminate && !copy.against_reserves);
    }

    #[test]
    fn qualification_uses_target_competition_and_never_falls_back_to_optional() {
        let mut bytes = agreement();
        bytes[0xc4..0xc8].copy_from_slice(&7i32.to_le_bytes());
        bytes[0x9c] = 10;
        assert_eq!(LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap().condition, None);
        bytes[0x90..0x94].copy_from_slice(&639i32.to_le_bytes());
        let mut a = LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap();
        let target = a.competition_mut().unwrap();
        assert_eq!(target.index, 639);
        target.name = Some("Europa League".into());
        let json = serde_json::to_value(a).unwrap();
        assert_eq!(json["condition"], serde_json::json!({"kind":"qualify","competition":{"name":"Europa League"}}));
    }

    #[test]
    fn handles_matches_past_threshold_and_absent_or_inconsistent_fees() {
        let mut bytes = agreement();
        bytes[0xf7] = 10;
        bytes[0xf8] = 16;
        assert_eq!(
            LoanAgreement::decode(&bytes, Some(427440), LoanAgreementLayout::Extended).unwrap().condition,
            Some(FeeCondition::Matches { required: 10, played: 16 })
        );
        assert!(LoanAgreement::decode(&bytes[..0xf8], Some(427440), LoanAgreementLayout::Extended).is_none());
        assert!(LoanAgreement::decode(&bytes, Some(1), LoanAgreementLayout::Extended).is_none());
        bytes[0xc0..0xc4].fill(255);
        assert_eq!(LoanAgreement::decode(&bytes, None, LoanAgreementLayout::Extended).unwrap().condition, None);
        bytes[0xcc..0xd0].fill(255);
        assert!(LoanAgreement::decode(&bytes, None, LoanAgreementLayout::Extended).is_none());
    }
}
