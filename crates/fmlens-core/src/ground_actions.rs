//! Moving a club to the ground another club plays at, with the game's own routine for a move to a rented stadium;
//! see docs/recon/fm27-ground-moves.md. The game moves every team of the club that plays at the old ground, works
//! out the rent, writes the move into the club's history and, when the old ground is left empty, marks it unused
//! and takes the club's ownership off it.

use fmlens_mem::call::{Arg, Program, Step};
use fmlens_mem::is_user_pointer;

use crate::clubs::club_stadium;
use crate::{ClubSummary, MoveError, Session};

/// As much of a stadium's record as the game's routine changes: past the fields the layout names lie the pitch
/// sizes and the flags.
const RECORD: usize = 0xC0;
/// The parts of the record the routine writes: the day it opened, the pitch, the capacity, and from the owner on,
/// the pitch sizes and the flags. Undo puts back only these.
const WRITTEN: [std::ops::Range<usize>; 3] = [0x30..0x34, 0x70..0x80, 0x90..RECORD];

/// A move FM Lens had the game make, and what undoing it takes.
#[derive(Debug, Clone)]
pub struct GroundMove {
    pub club: u32,
    /// The club whose ground the club moved to.
    pub host: u32,
    team: u64,
    from: (u64, Vec<u8>),
    to: (u64, Vec<u8>),
}

impl Session {
    /// Whether this build can move a club to another ground.
    pub fn ground_actions(&self) -> bool {
        self.layout.stadium.is_some()
            && self.game_function(|calls| calls.stadium_rent).is_ok()
            && self.game_function(|calls| calls.move_to_stadium).is_ok()
    }

    /// The club's senior team, the stadium it plays at and that stadium's record.
    fn ground(&self, club: &ClubSummary) -> Result<(u64, u64, Vec<u8>), MoveError> {
        let not_a_club = || MoveError::NotAClub { uid: club.uid };
        if self.process.read_u32(club.address + self.layout.club.uid)? != club.uid {
            return Err(not_a_club());
        }
        let teams = self.process.read_u64(club.address + self.layout.club.teams)?;
        let team = if is_user_pointer(teams) { self.process.read_u64(teams)? } else { 0 };
        if !is_user_pointer(team) || self.process.read_u64(team + self.layout.team.club)? != club.address {
            return Err(not_a_club());
        }
        let (stadium, _) = club_stadium(&self.process, &self.layout, club.address).ok_or(MoveError::NoGround)?;
        Ok((team, stadium, self.process.read_bytes(stadium, RECORD)?))
    }

    /// Has the game move the club from `from` to `to` without a news item, at the rent the game works out when
    /// `rented`, and rent free otherwise.
    fn move_ground(&self, club: &ClubSummary, team: u64, from: u64, to: u64, rented: bool) -> Result<(), MoveError> {
        let move_to = self.game_function(|calls| calls.move_to_stadium)?;
        let mut program = Program::new();
        let mut rent = Arg::value(0);
        if rented {
            let work_out = self.game_function(|calls| calls.stadium_rent)?;
            program.push(Step::new(work_out, &[Arg::value(0), Arg::value(club.address), Arg::value(to)]));
            rent = Arg::result(0);
        }
        let club = Arg::value(club.address);
        let none = Arg::value(0);
        program.push(Step::new(move_to, &[club, Arg::value(from), Arg::value(to), none, rent, none, none]));
        self.call_game(&program)?;
        let pointer = team + self.layout.stadium.as_ref().ok_or(MoveError::CallUnavailable)?.team_pointer;
        if self.process.read_u64(pointer)? == to { Ok(()) } else { Err(MoveError::CallDeclined) }
    }

    /// Has the game move `club` to the ground `host` plays at, at the rent the game works out for it.
    pub fn share_ground(&self, club: &ClubSummary, host: &ClubSummary) -> Result<GroundMove, MoveError> {
        if let Some(lock) = self.session_lock() {
            return Err(MoveError::Locked(lock));
        }
        let (team, from, from_bytes) = self.ground(club)?;
        let (_, to, to_bytes) = self.ground(host)?;
        if from == to {
            return Err(MoveError::SameGround);
        }
        self.move_ground(club, team, from, to, true)?;
        Ok(GroundMove { club: club.uid, host: host.uid, team, from: (from, from_bytes), to: (to, to_bytes) })
    }

    /// Has the game move the club back, rent free, if it still plays where the move took it, then puts back what
    /// the moves changed in the two stadiums' records. The lines the game wrote in the club's history stay.
    pub fn undo_ground_move(&self, club: &ClubSummary, done: &GroundMove) -> Result<(), MoveError> {
        if let Some(lock) = self.session_lock() {
            return Err(MoveError::Locked(lock));
        }
        let (team, at, _) = self.ground(club)?;
        let pointer = team + self.layout.stadium.as_ref().ok_or(MoveError::CallUnavailable)?.team_pointer;
        if club.uid != done.club || team != done.team || at != done.to.0 {
            return Err(MoveError::Changed { address: pointer });
        }
        self.move_ground(club, team, done.to.0, done.from.0, false)?;

        let mut patches = crate::transfer::Patches::default();
        for (stadium, before) in [&done.from, &done.to] {
            let now = self.process.read_bytes(*stadium, RECORD)?;
            for range in WRITTEN {
                if now[range.clone()] != before[range.clone()] {
                    patches.push(stadium + range.start as u64, now[range.clone()].to_vec(), before[range].to_vec());
                }
            }
        }
        self.apply_patches(&patches.0)
    }
}
