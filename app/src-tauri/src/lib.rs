mod audit;
mod bridge;
mod scout_card;
mod scouting;
mod update;

// The build script's, here for its tests.
#[cfg(test)]
#[path = "../profile_dir.rs"]
mod profile_dir;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use fmlens_core::{
    AddedInjury, AgreedSigning, ArraySource, AwardFilter, AwardSort, AwardSummary, BestFor, Bid, BoardPlan, BoardSwap,
    BonusCondition, BonusSet, CaptainRole, CaptainSet, Change, Clause, ClauseSet, ClubDetails, ClubFilter, ClubIndex,
    ClubLinkDeal, ClubLinkPlan, ClubMove, ClubRenamed, ClubSort, Coded, Cohered, CompetitionBonus, CompetitionFilter,
    CompetitionRule, CompetitionSort, CompetitionSummary, ConcernsEnded, DIRECTOR_JOB, DebtPlan, EditError, EndedLoan,
    Entity, EntityArrays, ExportFormat, ExportHeader, FeePlan, Field, Fit, FmDate, FutureTransfer, GAME_EXE,
    GAME_PLUGIN, GameActions, GameInfo, GameNames, GameRelease, GraphicsCounts, GraphicsIndex, GroundMove,
    HOMEGROWN_RULES, Healed, Health, Injury, InjuryKind, InjurySet, InterestChange, Kind, KitPlan, Language,
    LanguageChoice, LanguageSet, Lifted, Listed, Lists, Loan, MANAGER_JOB, MoveError, MovePlan, MoveTerms,
    MovedManager, Nation, NationDetails, NationFilter, NationSort, NationSummary, NationalJob, OfficialFilter,
    OfficialSort, OfficialSummary, Operation, Order, Paid, PermitChange, PersonRef, PersonTie, Picture, Planned,
    PlayerDetails, PlayerFilter, PlayerIndex, PlayerOrder, PlayerSummary, PlayerTemplate, Preference, PreferenceKind,
    PreferenceSet, PreferenceTarget, Promise, PromiseClosed, RelationSet, RetirementSet, RivalPlan, STAFF_JOBS,
    SearchIndex, Session, SessionError, SignedPlayer, Skipped, SortColumn, SponsorshipDeal, SponsorshipPlan,
    StadiumFilter, StadiumRenamed, StadiumSort, StadiumSummary, StaffChange, StaffDetails, StaffFilter, StaffIndex,
    StaffPlan, StaffSigning, StaffSort, StartedLoan, Target, TeamId, TemplateGroup, Tie, TieTarget, TransferPlan,
    TransferredPlayer, find_game, nation_summaries, nations, read_player_details, read_stadiums, sort_players,
    sort_rows, stadium_owner,
};
use fmlens_core::{Likeness, PlayerSort, Scores, SimilarTo, scores, sort_by_likeness};
use fmlens_mem::{Process, find_processes, is_current_process_elevated, list_modules};
use scouting::Histories;
use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager, State};

/// The environment variable that names the graphics folder to read packs from, instead of
/// `Documents\Sports Interactive\Football Manager 27\graphics` on Windows and
/// `~/Library/Application Support/Sports Interactive/Football Manager 27/graphics` on macOS.
const GRAPHICS_FOLDER: &str = "FMLENS_GRAPHICS";

/// The environment variable that names the folder the app keeps its own files in, instead of its data folder
/// (`%APPDATA%\local.fm.lens` on Windows): for now, what was frozen in each save.
const DATA_FOLDER: &str = "FMLENS_DATA";

/// The identifier of a debug build, so that it keeps its files apart from the installed app's (see `context`).
const DEBUG_IDENTIFIER: &str = "local.fm.lens.dev";

/// The file in that folder that remembers what was frozen in each save (see `Remembered`).
const FROZEN_FILE: &str = "frozen.json";

/// The environment variable that names the folder exports are written to, instead of `FM Lens\Exports` in the
/// documents folder.
const EXPORTS_FOLDER: &str = "FMLENS_EXPORTS";

/// The connected game, the people read from it and the changes written this session.
struct Connection {
    session: Session,
    players: PlayerIndex,
    staff: StaffIndex,
    clubs: ClubIndex,
    /// The clubs human managers run.
    human_clubs: Vec<u32>,
    log: Vec<LoggedChange>,
    pending_refresh: Vec<(Entity, u32)>,
    pending_contract_refresh: bool,
    /// The mass edit last previewed, until it is applied or replaced.
    mass: Option<PendingMass>,
    cancellation: Option<CancelPreview>,
    /// The next id for a mass-edit preview or batch.
    next_id: u32,
    frozen: Frozen,
    /// Which save the game has loaded (see `save_of`); none when the lists name no human manager.
    save: Option<String>,
    /// Who the user is in that save, to show which career is connected; none when no career is loaded.
    career: Option<Career>,
    /// Senior stadiums, read once from the clubs already loaded. Cleared when the connection is loaded again.
    stadiums: Option<SearchIndex<StadiumSummary>>,
    /// Match officials, read once. Cleared when the connection is loaded again.
    officials: Option<SearchIndex<OfficialSummary>>,
    /// Competitions and awards, read once. Cleared when the connection is loaded again.
    competitions: Option<SearchIndex<CompetitionSummary>>,
    awards: Option<SearchIndex<AwardSummary>>,
    /// Every nation of the game's table of them, read once; empty where the build does not place the table. Cleared
    /// when the connection is loaded again.
    nation_table: Option<Vec<Nation>>,
}

/// How often the balances of frozen clubs and the attributes of frozen players are looked at.
const FREEZE_EVERY: Duration = Duration::from_secs(2);

/// How many holds pass between two looks at the players of the protected clubs: every ten seconds.
const PROTECT_EVERY: u32 = 5;

/// How long the hold of frozen values waits after failing to read the game again before it tries once more.
const READ_AGAIN_RETRY: Duration = Duration::from_secs(30);

/// The least time between two reads of the game for players FM has added: on holiday it adds some day after day, and
/// reading takes a while.
const READ_AGAIN_REST: Duration = Duration::from_secs(30);

/// The event that tells the window the game was read again without it (see `read_again_once_changed`), with what a
/// Reload returns.
const READ_AGAIN_EVENT: &str = "game-read-again";

/// Tells when FM has finished changing its lists: it adds a day's new players one after another (a youth intake,
/// say), and a read in the middle would miss the rest.
#[derive(Default)]
struct Settling(Option<Lists>);

impl Settling {
    /// `changed` is the game's lists now, while they are not as the connection read them (see
    /// `Session::changed_lists`). True once they are as they were at the look before.
    fn settled(&mut self, changed: Option<Lists>) -> bool {
        let settled = changed.is_some() && changed == self.0;
        self.0 = changed;
        settled
    }
}

/// The attributes of a player that are at their best at 1, not at 20.
const LOWER_IS_BETTER: [&str; 2] = ["attribute.injury_proneness", "attribute.dirtiness"];
/// What Max attributes raises to 200 with the attributes, and Min attributes lowers to 1.
const ABILITY: [&str; 2] = ["current_ability", "potential_ability"];

/// What falls as a player's attributes do, so a freeze of his attributes holds it with them.
const CURRENT_ABILITY: &str = "current_ability";

/// Of a player's `fields`, what a freeze holds: the attributes the editor can change, then his current ability, which
/// the game lowers as it lowers them. The attributes come first, for the check they share.
fn held_fields(fields: Vec<Field>) -> Vec<Field> {
    let (mut held, rest): (Vec<Field>, Vec<Field>) =
        fields.into_iter().partition(|field| field.key.starts_with("attribute."));
    held.extend(rest.into_iter().find(|field| field.key == CURRENT_ABILITY));
    held
}

/// What a money freeze holds of a club: its balance, then its transfer budget, which the game lowers on its own too.
const BALANCE: &str = "finance.balance";
const TRANSFER_BUDGET: &str = "finance.transfer_budget";
/// What a money freeze holds as it is, not from below: the game sets a ticket price anew each season, up or down.
const TICKET_PRICE: &str = "finance.ticket_price";

/// What the app keeps from getting worse while it is connected (see `Connection::hold_frozen`).
#[derive(Default)]
struct Frozen {
    /// The clubs whose money is frozen, with the least their balance and their transfer budget may be: what each was
    /// when it was frozen, or more once the club had more.
    money: BTreeMap<u32, BTreeMap<String, i64>>,
    /// The players whose attributes are frozen, with the worst each attribute and his current ability may be, as
    /// stored: what it was when it was frozen, or better once he improved. Worse is lower, or higher where lower is
    /// better.
    attributes: BTreeMap<u32, BTreeMap<String, i64>>,
    /// The members of staff whose attributes are frozen, held the same way on the staff's own attribute scales.
    staff_attributes: BTreeMap<u32, BTreeMap<String, i64>>,
    /// The clubs whose players are protected: healed, their bans lifted and their unhappiness removed as each comes
    /// (see `Connection::hold_protected`).
    protected: BTreeSet<u32>,
    /// How many holds there were since the protected clubs were last looked at.
    since_protected: u32,
    /// The holds the editor's checks refused, as logged: each is logged once.
    refused: BTreeSet<String>,
    /// What each mass edit froze or unfroze, by its batch, for `undo_batch` to take back with its values.
    batches: BTreeMap<u32, BatchFreeze>,
}

/// A freeze or an unfreeze of several at once, as a mass edit plans it, makes it and undoes it.
struct BatchFreeze {
    entity: Entity,
    /// Whether they are frozen by it, or unfrozen.
    frozen: bool,
    /// The players, staff or clubs it changes: not those that are frozen, or not, already.
    uids: Vec<u32>,
}

/// What `Connection::freeze_all` did.
struct Froze {
    /// Those it froze or unfroze.
    done: Vec<u32>,
    /// How many could not be frozen, and why the first of them was refused.
    failed: usize,
    error: Option<Failure>,
}

impl Frozen {
    fn is_empty(&self) -> bool {
        self.money.is_empty()
            && self.attributes.is_empty()
            && self.staff_attributes.is_empty()
            && self.protected.is_empty()
    }

    /// What a connection just made holds of `old`, the one before it: in the same game all of it, at what it was held
    /// at (a balance the club earned since, an attribute that improved), not at what the game holds now; in another
    /// game none of it, and the file freezes that save's afresh.
    fn carry_over(old: &mut Frozen, same_game: bool) -> Option<Frozen> {
        same_game.then(|| std::mem::take(old))
    }

    /// A value the editor just wrote to a frozen field becomes what it is held at, so it is not taken back as if the
    /// game had changed it.
    fn note(&mut self, change: &Change, value: i64) {
        let held = match change.entity {
            Entity::Club => self.money.get_mut(&change.uid).and_then(|held| held.get_mut(&change.field)),
            Entity::Player => self.attributes.get_mut(&change.uid).and_then(|held| held.get_mut(&change.field)),
            Entity::Staff => self.staff_attributes.get_mut(&change.uid).and_then(|held| held.get_mut(&change.field)),
            _ => None,
        };
        if let Some(held) = held {
            *held = value;
        }
    }
}

/// What was frozen in each save, kept in a file so that it is frozen again when the app connects to that save another
/// time: after the app, the game or the computer was restarted.
#[derive(Default, Serialize, Deserialize)]
struct Remembered {
    /// By save (see `save_of`).
    saves: BTreeMap<String, RememberedSave>,
}

#[derive(Default, Serialize, Deserialize)]
struct RememberedSave {
    /// The players whose attributes are frozen.
    players: BTreeSet<u32>,
    /// The clubs whose money is frozen.
    clubs: BTreeSet<u32>,
    /// The members of staff whose attributes are frozen. Files from before staff freezes were remembered have none.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    staff: BTreeSet<u32>,
    /// The clubs whose players are protected. Files from before there was such a thing have none.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    protected: BTreeSet<u32>,
}

impl RememberedSave {
    fn is_empty(&self) -> bool {
        self.players.is_empty() && self.clubs.is_empty() && self.staff.is_empty() && self.protected.is_empty()
    }
}

impl Remembered {
    /// What the file at `path` holds: nothing when there is none, or it cannot be read.
    fn read(path: &Path) -> Self {
        std::fs::read(path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    /// Writes it whole to `path`, through a file beside it, so that a write cut short never leaves half a file.
    fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let part = path.with_extension("json.part");
        std::fs::write(&part, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&part, path)
    }
}

/// Where the app remembers what was frozen in each save; none when it has no data folder.
struct FrozenFile(Option<PathBuf>);

/// The folder exports are written to; none when there is no documents folder.
struct ExportsFolder(Option<PathBuf>);

/// What an export wrote, and where.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ExportReport {
    /// The file, and its name and folder apart.
    path: PathBuf,
    file: String,
    folder: PathBuf,
    players: usize,
    /// Players whose objects changed while they were read: left out.
    skipped: usize,
}

/// What connecting froze again of what was frozen in the save before (see `Connection::restore_frozen`).
#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Refrozen {
    /// The players whose attributes are frozen again, by name.
    players: Vec<String>,
    /// The clubs whose money is frozen again, by name.
    clubs: Vec<String>,
    /// The members of staff whose attributes are frozen again, by name.
    staff: Vec<String>,
    /// The clubs whose players are protected again, by name.
    protected: Vec<String>,
    /// How many are left for later, still remembered: the editor has no profile for this version of the game, or a
    /// check did not pass.
    waiting: usize,
}

impl Refrozen {
    fn is_empty(&self) -> bool {
        self.players.is_empty() && self.clubs.is_empty() && self.staff.is_empty() && self.waiting == 0
    }
}

/// What tells one save from another: the storefront, and the managers that human players control in it, whom each
/// new save makes afresh. None when the lists name no human manager.
fn save_of(session: &Session, humans: &[u32]) -> Option<String> {
    if humans.is_empty() {
        return None;
    }
    let managers: Vec<String> = humans.iter().map(u32::to_string).collect();
    Some(format!("{:?}:{}", session.game.storefront, managers.join("+")))
}

/// What a thread of a scope came to; a panic in it carries on here.
fn joined<T>(thread: std::thread::ScopedJoinHandle<'_, T>) -> T {
    thread.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// A mass edit that was worked out and shown, waiting to be applied as it was shown.
struct PendingMass {
    id: u32,
    entity: Entity,
    planned: Vec<Planned>,
    /// The freeze or unfreeze to make with it, when its freeze box was changed.
    freeze: Option<BatchFreeze>,
}

impl Connection {
    /// Adds `logged` to this session's changes and to the edit log (see `audit`).
    fn keep_change(&mut self, logged: LoggedChange) {
        audit::record(audit::Event::Write, self.save.as_deref(), &logged);
        self.log.push(logged);
    }

    /// Reads every list, with an empty change log (see `carry_log`); a mass edit previewed before is dropped, since its
    /// people may have moved. Nothing is frozen yet.
    fn load(session: Session) -> Result<Self, Failure> {
        // The game may have loaded a save or moved on since the checks last ran; the date the lists' ages are worked
        // out from is one of them.
        session.recheck();
        // The game's memory is kept as the lists read it: a piece at a time, not a field at a time.
        let kept = session.process.keep_reads();
        // The lists are read side by side, and with them those a section used to read at its first opening, so that
        // none is read while the window waits. One of those that cannot be read is left for its section to report.
        let (players, staff, clubs, stadiums, officials, competitions, awards) = std::thread::scope(|scope| {
            let players = scope.spawn(|| session.players());
            let staff = scope.spawn(|| (session.staff(), session.officials().ok(), session.awards().ok()));
            let others = scope.spawn(|| (session.competitions().ok(), session.stadium_table().unwrap_or_default()));
            let clubs = session.clubs().map(ClubIndex::new);
            let (competitions, table) = joined(others);
            let stadiums =
                clubs.as_ref().ok().map(|clubs| read_stadiums(&session.process, &session.layout, clubs.iter(), table));
            let (staff, officials, awards) = joined(staff);
            (joined(players), staff, clubs, stadiums, officials, competitions, awards)
        });
        let players = PlayerIndex::new(players?);
        let mut staff = staff?;
        let clubs = clubs?;
        // A national team's manager has no club contract: the teams say who manages them.
        let national = session.national_managers(
            players
                .iter()
                .map(|p| (p.nation_address, p.nation.as_deref(), p.nation_uid))
                .chain(staff.iter().map(|s| (s.nation_address, s.nation.as_deref(), s.nation_uid))),
        );
        drop(kept);
        for member in &mut staff {
            member.national = national.get(&member.address).cloned();
        }
        let human_clubs = staff.iter().filter(|member| member.is_human).filter_map(|member| member.club_uid).collect();
        let mut humans: Vec<u32> = staff.iter().filter(|member| member.is_human).map(|member| member.uid).collect();
        humans.sort_unstable();
        let save = save_of(&session, &humans);
        let career =
            staff.iter().filter(|member| member.is_human).min_by_key(|member| member.uid).map(|member| Career {
                uid: member.uid,
                manager: member.name.clone(),
                club: member.club.clone(),
                club_uid: member.club_uid,
                save_name: None,
                key: save.clone().unwrap_or_default(),
            });
        let staff = StaffIndex::new(staff);
        let frozen = Frozen::default();
        Ok(Self {
            session,
            players,
            staff,
            clubs,
            human_clubs,
            log: Vec::new(),
            pending_refresh: Vec::new(),
            pending_contract_refresh: false,
            mass: None,
            cancellation: None,
            next_id: 1,
            frozen,
            save,
            career,
            stadiums: stadiums.map(SearchIndex::new),
            officials: officials.map(SearchIndex::new),
            competitions: competitions.map(SearchIndex::new),
            awards: awards.map(SearchIndex::new),
            nation_table: None,
        })
    }

    /// Whether this connection, just made, reads the game `before` read, moved on: the same process and save, and the
    /// players still in it the objects they were.
    fn same_game_as(&self, before: &Connection) -> bool {
        self.session.process.pid() == before.session.process.pid()
            && self.save == before.save
            && same_objects(
                before
                    .players
                    .iter()
                    .map(|player| (player.target(), self.players.get(player.uid).map(PlayerSummary::target))),
            )
    }

    /// Takes over the change log of the connection before this one, just made. In the same game its changes can still
    /// be undone; from another (FM closed, or a save loaded since) they stay listed, but the objects they were written
    /// to are gone, so they are no longer undone.
    fn carry_log(&mut self, mut log: Vec<LoggedChange>, same_game: bool) {
        if !same_game {
            for logged in &mut log {
                logged.earlier_game = true;
                logged.undo = None;
            }
        }
        self.next_id = log.iter().filter_map(|logged| logged.batch).max().unwrap_or(0) + 1;
        self.log = log;
    }

    /// Takes over what is frozen from `old`, the connection read before this one, just made, and says whether it read
    /// the same game: there what was frozen stays frozen, at what it was held at. After another save was loaded, what
    /// was frozen in that one before is frozen again instead.
    fn take_frozen(&mut self, old: &mut Connection, path: Option<&Path>) -> (Option<Refrozen>, bool) {
        let same_game = self.same_game_as(old);
        if let Some(frozen) = Frozen::carry_over(&mut old.frozen, same_game) {
            self.frozen = frozen;
            return (None, true);
        }
        let refrozen = self.restore_frozen(path);
        ((!refrozen.is_empty()).then_some(refrozen), false)
    }

    /// Freezes again what was frozen in this save before, as the file at `path` remembers it: the attributes of its
    /// players and the money of its clubs, each held from what it is now. Only on a build the editor has a profile
    /// for and only where its checks let it write: on any other, after an update of the game say, nothing is frozen,
    /// and the file keeps them for later. What is no longer in the lists (a player who retired) is forgotten.
    fn restore_frozen(&mut self, path: Option<&Path>) -> Refrozen {
        let mut refrozen = Refrozen::default();
        let (Some(path), Some(save)) = (path, self.save.clone()) else {
            return refrozen;
        };
        let mut remembered = Remembered::read(path);
        let Some(entry) = remembered.saves.get_mut(&save) else {
            return refrozen;
        };
        let count = entry.players.len() + entry.clubs.len() + entry.staff.len() + entry.protected.len();
        entry.players.retain(|&uid| self.players.get(uid).is_some());
        entry.clubs.retain(|&uid| self.clubs.get(uid).is_some());
        entry.staff.retain(|&uid| self.staff.get(uid).is_some());
        entry.protected.retain(|&uid| self.clubs.get(uid).is_some());
        let (players, clubs, staff) = (entry.players.clone(), entry.clubs.clone(), entry.staff.clone());
        let protected = entry.protected.clone();
        if players.len() + clubs.len() + staff.len() + protected.len() < count {
            remembered.saves.retain(|_, save| !save.is_empty());
            let _ = remembered.write(path);
        }
        let safe = self.session.known_build() && self.session.process.can_write();
        for uid in players {
            match safe.then(|| self.freeze_player(uid)) {
                Some(Ok(())) => refrozen.players.push(self.player_name(uid)),
                _ => refrozen.waiting += 1,
            }
        }
        for uid in clubs {
            match safe.then(|| self.freeze_club(uid)) {
                Some(Ok(())) => refrozen.clubs.push(self.club_name(uid)),
                _ => refrozen.waiting += 1,
            }
        }
        for uid in staff {
            match safe.then(|| self.freeze_staff(uid)) {
                Some(Ok(())) => refrozen.staff.push(self.staff_name(uid)),
                _ => refrozen.waiting += 1,
            }
        }
        for uid in protected {
            if safe {
                self.frozen.protected.insert(uid);
                refrozen.protected.push(self.club_name(uid));
            } else {
                refrozen.waiting += 1;
            }
        }
        refrozen
    }

    /// Changes, with `change`, what the file at `path` remembers as frozen in this save. Without a file or a known
    /// save nothing is remembered, and a file that cannot be written only means that this is not.
    fn remember(&self, path: Option<&Path>, change: impl FnOnce(&mut RememberedSave)) {
        let (Some(path), Some(save)) = (path, &self.save) else {
            return;
        };
        let mut remembered = Remembered::read(path);
        change(remembered.saves.entry(save.clone()).or_default());
        remembered.saves.retain(|_, save| !save.is_empty());
        let _ = remembered.write(path);
    }

    /// Whether the attributes of the player or member of staff `uid`, or the money of the club `uid`, are frozen.
    fn is_frozen(&self, entity: Entity, uid: u32) -> bool {
        match entity {
            Entity::Player => self.frozen.attributes.contains_key(&uid),
            Entity::Staff => self.frozen.staff_attributes.contains_key(&uid),
            Entity::Club => self.frozen.money.contains_key(&uid),
            Entity::Nation | Entity::Official | Entity::Award | Entity::Competition => false,
        }
    }

    /// Ends the freeze of the attributes of the player or member of staff `uid`, or of the money of the club `uid`.
    fn unfreeze(&mut self, entity: Entity, uid: u32) {
        match entity {
            Entity::Player => drop(self.frozen.attributes.remove(&uid)),
            Entity::Staff => drop(self.frozen.staff_attributes.remove(&uid)),
            Entity::Club => drop(self.frozen.money.remove(&uid)),
            Entity::Nation | Entity::Official | Entity::Award | Entity::Competition => {}
        }
    }

    /// Freezes the attributes of the player or member of staff `uid`, or the money of the club `uid`, at what they are
    /// now.
    fn freeze(&mut self, entity: Entity, uid: u32) -> Result<(), Failure> {
        match entity {
            Entity::Player => self.freeze_player(uid),
            Entity::Staff => self.freeze_staff(uid),
            Entity::Club => self.freeze_club(uid),
            Entity::Nation | Entity::Official | Entity::Award | Entity::Competition => Ok(()),
        }
    }

    /// Freezes `uids` together, or unfreezes them, and has the file at `path` remember it for this save. Those that
    /// are that way already are left as they are, and one that cannot be frozen does not stop the rest.
    fn freeze_all(&mut self, path: Option<&Path>, entity: Entity, uids: &[u32], frozen: bool) -> Froze {
        let mut froze = Froze { done: Vec::new(), failed: 0, error: None };
        for &uid in uids {
            if self.is_frozen(entity, uid) == frozen {
                continue;
            }
            if !frozen {
                self.unfreeze(entity, uid);
            } else if let Err(err) = self.freeze(entity, uid) {
                froze.failed += 1;
                froze.error.get_or_insert(err);
                continue;
            }
            froze.done.push(uid);
        }
        self.remember(path, |save| {
            let kept = match entity {
                Entity::Player => &mut save.players,
                Entity::Staff => &mut save.staff,
                Entity::Club => &mut save.clubs,
                Entity::Nation | Entity::Official | Entity::Award | Entity::Competition => return,
            };
            if frozen {
                kept.extend(&froze.done);
            } else {
                for uid in &froze.done {
                    kept.remove(uid);
                }
            }
        });
        froze
    }

    /// Freezes the attributes of the player `uid`, and his current ability, at what they are now (see
    /// `hold_attributes`). Refused while the attributes may not be written.
    fn freeze_player(&mut self, uid: u32) -> Result<(), Failure> {
        let target = self.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?.target();
        let mut fields = self.held_fields();
        // The attributes share one check: what holds for the first holds for all.
        if let Some(field) = fields.first()
            && let Some(lock) = self.session.field_lock(field)
        {
            return Err(EditError::Locked { field: field.key.clone(), lock }.into());
        }
        // His current ability has its own: where that fails he is frozen without it.
        fields.retain(|field| field.key != CURRENT_ABILITY || self.session.field_lock(field).is_none());
        let values = self.session.read_fields(&target, &fields)?;
        let held = fields.into_iter().zip(values).filter_map(|(field, value)| Some((field.key, value?))).collect();
        self.frozen.attributes.insert(uid, held);
        Ok(())
    }

    /// Freezes the money of the club `uid` at its balance and its transfer budget now (see `hold_money`). Refused
    /// while the balance may not be written.
    fn freeze_club(&mut self, uid: u32) -> Result<(), Failure> {
        let target = self.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?.target();
        let field = self.session.field(Entity::Club, BALANCE)?;
        if let Some(lock) = self.session.field_lock(&field) {
            return Err(EditError::Locked { field: field.key.clone(), lock }.into());
        }
        let mut held = BTreeMap::from([(field.key.clone(), self.session.read_field(&target, &field)?)]);
        // The transfer budget has its own check: where that fails, or the budget holds what the editor would not
        // write (a club that overspent), the club is frozen without it.
        if let Ok(budget) = self.session.field(Entity::Club, TRANSFER_BUDGET)
            && self.session.field_lock(&budget).is_none()
            && let Ok(value) = self.session.read_field(&target, &budget)
            && budget.takes(value)
        {
            held.insert(budget.key, value);
        }
        // The ticket price likewise: a build that does not place it freezes the club without it.
        if let Ok(price) = self.session.field(Entity::Club, TICKET_PRICE)
            && self.session.field_lock(&price).is_none()
            && let Ok(value) = self.session.read_field(&target, &price)
            && price.takes(value)
        {
            held.insert(price.key, value);
        }
        self.frozen.money.insert(uid, held);
        Ok(())
    }

    /// Freezes the attributes of the member of staff `uid` at what they are now (see `hold_staff_attributes`).
    /// Refused while they may not be written, or one of them holds what the editor would not write.
    fn freeze_staff(&mut self, uid: u32) -> Result<(), Failure> {
        if !self.session.process.can_write() {
            return Err(Failure::new("memory.readOnly", "This connection cannot write to the game."));
        }
        let target = self.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?.target();
        let fields = self.staff_attribute_fields();
        for field in &fields {
            if let Some(lock) = self.session.field_lock(field) {
                return Err(EditError::Locked { field: field.key.clone(), lock }.into());
            }
        }
        let values = self.session.read_fields(&target, &fields)?;
        let mut held = BTreeMap::new();
        for (field, value) in fields.into_iter().zip(values) {
            let value = value.filter(|value| field.takes(*value)).ok_or_else(|| {
                Failure::new("freeze.invalid", format!("Cannot freeze {}: its current value is invalid.", field.key))
            })?;
            held.insert(field.key, value);
        }
        self.frozen.staff_attributes.insert(uid, held);
        Ok(())
    }

    fn staff_name(&self, uid: u32) -> String {
        self.staff.get(uid).map(|member| member.name.clone()).unwrap_or_default()
    }

    /// Whether FM has moved its lists since this connection read them (it does at times as the game goes on, and on
    /// loading a save): the editor then writes nothing until the game is read again.
    fn stale(&self) -> bool {
        self.session.known_build() && self.session.process.can_write() && !self.session.current_career()
    }

    /// The career with its save's name as the game holds it now: Save As in FM renames it.
    fn career_now(&self) -> Option<Career> {
        let mut career = self.career.clone()?;
        career.save_name = self.session.save_name();
        Some(career)
    }

    /// What the window learns of a connection just read again; `refrozen` and `same_game` as `take_frozen` gave them.
    fn reload_info(&self, refrozen: Option<Refrozen>, same_game: bool) -> ReloadInfo {
        ReloadInfo {
            editable: self.session.process.can_write() && self.session.writes_allowed(),
            writable: self.session.process.can_write(),
            known_build: self.session.known_build(),
            players: self.players.len(),
            staff: self.staff.len(),
            clubs: self.clubs.len(),
            game_date: self.session.game_date(),
            health: Health::clone(&self.session.health()),
            career: self.career_now(),
            same_game,
            refrozen,
        }
    }

    /// What the window shows about the connection; `load_ms` is how long reading took.
    fn info(&self, load_ms: u128) -> ConnectionInfo {
        ConnectionInfo {
            game: self.session.game.clone(),
            profile: self.session.profile.as_ref().map(|p| p.name.clone()),
            plugin: self.session.fingerprint.id(),
            arrays: self.session.arrays.clone(),
            players: self.players.len(),
            staff: self.staff.len(),
            clubs: self.clubs.len(),
            game_date: self.session.game_date(),
            load_ms,
            editable: self.session.process.can_write() && self.session.writes_allowed(),
            writable: self.session.process.can_write(),
            known_build: self.session.known_build(),
            health: Health::clone(&self.session.health()),
            career: self.career_now(),
            game_actions: self.session.game_actions(),
            refrozen: None,
        }
    }

    fn fresh_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// Marks the changes of `batch` as made by the team action `done`.
    fn name_batch(&mut self, batch: u32, done: &TeamDone) {
        for logged in self.log.iter_mut().filter(|logged| logged.batch == Some(batch)) {
            logged.team = Some(done.clone());
        }
    }

    /// The players, staff or clubs a search and its filter select, as edit targets with names.
    fn select(&self, entity: Entity, query: &str, filters: Filters) -> Vec<(Target, String)> {
        match entity {
            Entity::Player => {
                let filter = filters.player_filter.unwrap_or_default();
                let best = filters.best.unwrap_or_default();
                let listed = |p: &&PlayerSummary| player_listed(p, &filter, &best, filters.left_out);
                let hits = self.players.search(query).into_iter().filter(listed);
                hits.map(|p| (p.target(), p.name.clone())).collect()
            }
            Entity::Staff => {
                let filter = filters.staff_filter.unwrap_or_default();
                let hits = self.staff.search(query).into_iter().filter(|s| filter.matches(s));
                hits.map(|s| (s.target(), s.name.clone())).collect()
            }
            Entity::Club => {
                let filter = filters.club_filter.unwrap_or_default();
                let hits = self.clubs.search(query).into_iter().filter(|c| filter.matches(c));
                hits.map(|c| (c.target(), c.name.clone())).collect()
            }
            // A nation, an official, an award or a competition is edited one at a time.
            Entity::Nation | Entity::Official | Entity::Award | Entity::Competition => Vec::new(),
        }
    }

    /// Logs a change just written; `batch` groups the changes of one mass edit.
    fn log_change(&mut self, change: Change, name: String, batch: Option<u32>) -> LoggedChange {
        self.pending_contract_refresh |= change.field.starts_with("contract.");
        self.note_change(&change, change.new);
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: None,
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Writes changes a mass edit worked out, each only while the game still holds the value it
    /// was planned from, and logs them as the batch `batch`.
    fn write_planned(&mut self, entity: Entity, planned: Vec<Planned>, batch: u32) -> MassReport {
        let fields: BTreeMap<String, Field> =
            self.session.fields(entity).into_iter().map(|field| (field.key.clone(), field)).collect();
        let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
        for planned in planned {
            let field = &fields[&planned.field];
            match self.session.write_field_if(&planned.target, field, planned.old, planned.new) {
                Ok(change) => {
                    self.log_change(change, planned.name, Some(batch));
                    report.applied += 1;
                }
                Err(err) => report.failed.push(MassFailure {
                    uid: planned.uid,
                    name: planned.name,
                    field: planned.field,
                    error: err.into(),
                }),
            }
        }
        report
    }

    /// Removes the unhappiness of the player `uid`: every reason to be unhappy that lasts ends today, as the game's own
    /// "Remove unhappiness" ends them, and what they held down is lifted: his morale, happiness and playing time
    /// happiness go to their most, and the manager of his club leaves the people he dislikes. The reasons are logged as
    /// one change of his `contract.unhappiness`, which comes back first; each of the rest is a change of its own that
    /// goes back with it (see `LoggedChange::holds`), and what could not be written comes back with its field.
    fn lift_mood(&mut self, uid: u32, batch: Option<u32>) -> Result<(Vec<LoggedChange>, Vec<FailedEdit>), Failure> {
        let player = self.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
        let (target, name) = (player.target(), player.name.clone());
        let plan = self.session.plan_end_concerns(player)?;
        let done = self.session.apply_end_concerns(&plan)?;
        let ended = self.log_concerns(done, batch);
        let removal = ended.id;
        let (mut logged, mut failed) = (vec![ended], Vec::new());
        // Morale first: with no reason to be unhappy left, it is what the game holds his happiness by.
        for key in MOOD_LIFTED {
            let field = match self.session.field(Entity::Player, key) {
                Ok(field) => field,
                Err(err) => {
                    failed.push(FailedEdit { field: key.to_owned(), value: 0, error: err.into() });
                    continue;
                }
            };
            match self.session.write_field(&target, &field, field.max) {
                Ok(change) if change.old == change.new => {}
                Ok(change) => {
                    let lifted = self.log_change(change, name.clone(), batch);
                    logged.push(self.holding(lifted, removal, batch));
                }
                Err(err) => {
                    let error = self.with_names(err.into());
                    failed.push(FailedEdit { field: key.to_owned(), value: field.max, error });
                }
            }
        }
        // Taking one out moves the ones after it up: the last goes first, each planned from the list as it then is.
        for index in self.disliked_managers(uid).into_iter().rev() {
            let Some(player) = self.players.get(uid) else {
                break;
            };
            let removed = self
                .session
                .plan_preference_removal(PersonRef::Player(player), index)
                .and_then(|plan| self.session.apply_preference(&plan));
            match removed {
                Ok(done) => {
                    let removed = self.log_preference(done);
                    logged.push(self.holding(removed, removal, batch));
                }
                Err(err) => {
                    failed.push(FailedEdit {
                        field: "preference.dislikedPerson".to_owned(),
                        value: 0,
                        error: err.into(),
                    });
                }
            }
        }
        Ok((logged, failed))
    }

    /// Where the managers of the club of the player `uid` are among the people he dislikes, as places in his list of
    /// relations, in its order. Empty where his preferences cannot be read.
    fn disliked_managers(&self, uid: u32) -> Vec<usize> {
        let Some(player) = self.players.get(uid) else {
            return Vec::new();
        };
        let manages_him = |member: &fmlens_core::StaffSummary| {
            member.job == Some(MANAGER_JOB) && member.club_uid.is_some() && member.club_uid == player.club_uid
        };
        self.session
            .preferences(player)
            .unwrap_or_default()
            .into_iter()
            .filter(|preference| preference.kind == PreferenceKind::DislikedPerson)
            .filter(|preference| self.staff.get(preference.target_uid).is_some_and(manages_him))
            .map(|preference| preference.index)
            .collect()
    }

    /// Marks the change just logged as one made by the removal of unhappiness logged as `removal` (see
    /// `LoggedChange::holds`), in its batch.
    fn holding(&mut self, mut logged: LoggedChange, removal: usize, batch: Option<u32>) -> LoggedChange {
        logged.holds = Some(removal);
        logged.batch = batch;
        if let Some(last) = self.log.last_mut().filter(|last| last.id == logged.id) {
            last.holds = Some(removal);
            last.batch = batch;
        }
        logged
    }

    /// Logs a captaincy just written, as a change of the club's `captain` or `vice_captain`
    /// from one player's UID to the other's (0 for nobody).
    fn log_captain(&mut self, done: CaptainSet) -> LoggedChange {
        let field = match done.role {
            CaptainRole::Captain => "captain",
            CaptainRole::ViceCaptain => "vice_captain",
        };
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field: field.to_owned(),
            old: i64::from(done.old.unwrap_or(0)),
            new: i64::from(done.new),
            record: Vec::new(),
        };
        let captaincy = Captaincy {
            team: done.team,
            kind: done.kind,
            age_limit: done.age_limit,
            from: done.old.map(|uid| self.player_name(uid)),
            to: self.player_name(done.new),
            swapped: done.swapped,
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: Some(captaincy),
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Captain(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs healing just written, as a change of the player's `injuries` from how many he had to none.
    fn log_heal(&mut self, done: Healed, batch: Option<u32>) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "injuries".to_owned(),
            old: done.injuries as i64,
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Heal(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change the game made itself to the player `uid`, as one of his `field` from `old` to `new`.
    fn log_game_change(&mut self, uid: u32, field: &str, old: i64, new: i64, undo: Undo) -> LoggedChange {
        let change = Change { entity: Entity::Player, uid, field: field.to_owned(), old, new, record: Vec::new() };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(uid),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(undo),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a loan the game started, as a change of the player's `loan` from his club's UID to the borrower's, with
    /// the clubs' names.
    fn log_loan(&mut self, started: StartedLoan) -> LoggedChange {
        let (from, to) = (i64::from(started.from_club), i64::from(started.to_club));
        // His row names the club he plays for, the one he is loaned to.
        let club = self.club_name(started.to_club);
        self.players.update(started.player, |player| {
            player.club = Some(club);
            player.club_uid = Some(started.to_club);
        });
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(started.player),
            change: Change {
                entity: Entity::Player,
                uid: started.player,
                field: "loan".to_owned(),
                old: from,
                new: to,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: Some(self.club_name(started.from_club)),
                to: Some(self.club_name(started.to_club)),
                with: None,
                fee: None,
                joins: None,
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Loan(started)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a loan the game ended, as a change of the player's `loan` from the borrower's UID to his own club's, with
    /// the clubs' names.
    fn log_loan_end(&mut self, ended: EndedLoan) -> LoggedChange {
        let club = self.club_name(ended.to_club);
        self.players.update(ended.player, |player| {
            player.club = Some(club);
            player.club_uid = Some(ended.to_club);
        });
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(ended.player),
            change: Change {
                entity: Entity::Player,
                uid: ended.player,
                field: "loan".to_owned(),
                old: i64::from(ended.from_club),
                new: i64::from(ended.to_club),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: Some(self.club_name(ended.from_club)),
                to: Some(self.club_name(ended.to_club)),
                with: None,
                fee: None,
                joins: None,
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::LoanEnded(ended)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Gives the player `uid` back the squad number `was`, once the undo of a loan has moved him. The undo is done by
    /// then, so a number that cannot go back leaves him without one, as the game does.
    fn restore_squad_number(&mut self, uid: u32, was: Option<i64>) {
        let (Some(number), Some(player)) = (was, self.players.get(uid)) else {
            return;
        };
        if let Ok(Some(change)) = self.session.restore_squad_number(player, number) {
            self.pending_contract_refresh = true;
            self.note_change(&change, change.new);
        }
    }

    /// Reads again what the row of the player `uid` keeps of his contract and his valuation for the list's filters,
    /// after a move gave him another contract or none. A read that fails leaves the row as it was. Only reads memory.
    fn resync_contract(&mut self, uid: u32) {
        let Some(row) = self.players.get(uid) else {
            return;
        };
        let Ok(Some(details)) = read_player_details(&self.session.process, &self.session.layout, row) else {
            return;
        };
        let contract = details.contract.as_ref();
        let wage = contract.map(|contract| contract.wage);
        let (transfer_listed, loan_listed) =
            contract.map_or((false, false), |contract| (contract.transfer_listed, contract.loan_listed));
        self.players.update(uid, |player| {
            player.wage = wage;
            player.transfer_listed = transfer_listed;
            player.loan_listed = loan_listed;
            player.transfer_value = details.transfer_value;
        });
    }

    /// Logs a free agent's signing, as a change of his `club` from none; undone by releasing him again.
    fn log_signing(&mut self, signed: SignedPlayer) -> LoggedChange {
        let to = self.club_name(signed.club);
        self.players.update(signed.player, |player| {
            player.club = Some(to.clone());
            player.club_uid = Some(signed.club);
            player.contract_expires = signed.expires;
        });
        self.resync_contract(signed.player);
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(signed.player),
            change: Change {
                entity: Entity::Player,
                uid: signed.player,
                field: "club".to_owned(),
                old: 0,
                new: i64::from(signed.club),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from: None, to: Some(to), with: None, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Signed(signed)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a transfer the game made, as a change of the player's `club` from one club UID to the other. Nothing undoes
    /// it.
    fn log_transfer(&mut self, moved: TransferredPlayer) -> LoggedChange {
        let (from, to) = (self.club_name(moved.from_club), self.club_name(moved.to_club));
        self.players.update(moved.player, |player| {
            player.club = Some(to.clone());
            player.club_uid = Some(moved.to_club);
            player.contract_expires = moved.expires;
        });
        self.resync_contract(moved.player);
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(moved.player),
            change: Change {
                entity: Entity::Player,
                uid: moved.player,
                field: "club".to_owned(),
                old: i64::from(moved.from_club),
                new: i64::from(moved.to_club),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: Some(from),
                to: Some(to),
                with: None,
                fee: Some(moved.fee).filter(|&fee| fee > 0),
                joins: None,
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs an offer for a player the game withdrew, as a change of his `offer` from the bidding club (its UID; 0 when
    /// the game names none) to none, with that club. Nothing undoes it.
    fn log_withdrawn_offer(&mut self, player: u32, bid: Bid) -> LoggedChange {
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(player),
            change: Change {
                entity: Entity::Player,
                uid: player,
                field: "offer".to_owned(),
                old: bid.club_uid.map_or(0, i64::from),
                new: 0,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from: None, to: bid.club, with: None, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a transfer agreed for a later day the game cancelled, as a change of the player's `future_transfer` from
    /// the club he was to join (its UID; 0 when the game names none) to none, with that club and the day. A signing
    /// the editor agreed in this game is undone by agreeing it again; nothing undoes any other.
    fn log_cancelled_transfer(&mut self, player: u32, cancelled: FutureTransfer) -> LoggedChange {
        let undo = retire_cancelled_signing(&mut self.log, player, &cancelled)
            .map_or(Undo::Permanent, |(signed, agreed)| Undo::CancelledSigning { signed, agreed });
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(player),
            change: Change {
                entity: Entity::Player,
                uid: player,
                field: "future_transfer".to_owned(),
                old: cancelled.club_uid.map_or(0, i64::from),
                new: 0,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: None,
                to: cancelled.club,
                with: None,
                fee: None,
                joins: cancelled.joins.map(FmDate::to_number),
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(undo),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a free agent's signing the game agreed for a later day, as a change of his `club` from none with the day
    /// he joins; undone by cancelling it. He stays a free agent until then, so his list row does not change.
    fn log_signing_later(&mut self, agreed: AgreedSigning) -> LoggedChange {
        let to = self.club_name(agreed.club);
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(agreed.player),
            change: Change {
                entity: Entity::Player,
                uid: agreed.player,
                field: "club".to_owned(),
                old: 0,
                new: i64::from(agreed.club),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: None,
                to: Some(to),
                with: None,
                fee: None,
                joins: Some(agreed.joins.to_number()),
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::SignedLater(agreed)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a promise just closed, as a change of the player's `promise` from FM's number for it to none.
    fn log_promise(&mut self, done: PromiseClosed) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "promise".to_owned(),
            old: i64::from(done.promise.id),
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Promise(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs lifting just written, as a change of the player's `bans` from how many he had to none.
    fn log_lift(&mut self, done: Lifted, batch: Option<u32>) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "bans".to_owned(),
            old: done.bans as i64,
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Lift(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs reasons to be unhappy just ended, as a change of the player's `contract.unhappiness` from how many lasted
    /// to none.
    fn log_concerns(&mut self, done: ConcernsEnded, batch: Option<u32>) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "contract.unhappiness".to_owned(),
            old: done.concerns as i64,
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Concerns(done)),
        };
        self.pending_contract_refresh = true;
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Names the people and clubs of `preferences` the game's records leave unnamed, from the lists read at connect.
    fn name_preferences(&self, preferences: &mut [Preference]) {
        for preference in preferences.iter_mut().filter(|preference| preference.name.is_none()) {
            let uid = preference.target_uid;
            preference.name = match preference.kind {
                PreferenceKind::FavouredPerson | PreferenceKind::DislikedPerson => self
                    .players
                    .get(uid)
                    .map(|player| player.name.clone())
                    .or_else(|| self.staff.get(uid).map(|member| member.name.clone())),
                PreferenceKind::FavouredClub | PreferenceKind::DislikedClub => {
                    self.clubs.get(uid).map(|club| club.name.clone())
                }
            };
        }
    }

    /// Names the competitions of a contract's competition bonuses, from the competitions read once (or the awards, where
    /// no competition has the UID). A table that cannot be read leaves them unnamed rather than failing the profile.
    fn name_competition_bonuses(&mut self, bonuses: &mut Vec<CompetitionBonus>) {
        if bonuses.is_empty() {
            return;
        }
        // A competition bonus names the competition by its place in the game's table, an award bonus by the award's UID.
        let verified = self.session.profile.as_ref().is_some_and(|p| p.bonus_conditions);
        for bonus in bonuses.iter_mut() {
            let key = bonus.key;
            if bonus.award {
                bonus.competition = self.award_index().ok().and_then(|index| index.get(key)).map(|a| a.name.clone());
                continue;
            }
            let Ok(index) = self.competition_index() else { continue };
            let Some(competition) = index.iter().find(|c| c.index == key) else { continue };
            bonus.competition = Some(competition.name.clone());
            bonus.resolve_condition(verified, competition.uid, |target| {
                index.iter().find(|c| c.index == target).map(|c| c.name.clone())
            });
            bonus.offer_conditions(competition.uid, competition.nation_uid.is_some());
        }
        // An award bonus is read through a pointer: one that names no award is not shown.
        bonuses.retain(|bonus| !bonus.award || bonus.competition.is_some());
    }

    /// Logs a change to a person's preferences just written, as a change of his field `preference.favouredClub`,
    /// `preference.dislikedClub`, `preference.favouredPerson` or `preference.dislikedPerson` from one strength to the
    /// other (0 for one added or taken out), with the person or club and its strength before and after.
    fn log_preference(&mut self, done: PreferenceSet) -> LoggedChange {
        let field = match done.kind() {
            PreferenceKind::FavouredClub => "preference.favouredClub",
            PreferenceKind::DislikedClub => "preference.dislikedClub",
            PreferenceKind::FavouredPerson => "preference.favouredPerson",
            PreferenceKind::DislikedPerson => "preference.dislikedPerson",
        };
        // The person's or club's name, before and after: the game's records name only clubs.
        let (mut before, mut after) = (done.before.clone(), done.after.clone());
        self.name_preferences(before.as_mut_slice());
        self.name_preferences(after.as_mut_slice());
        let end = |preference: Option<&Preference>| {
            preference.map(|preference| TieEnd {
                name: preference.name.clone().unwrap_or_default(),
                rule: None,
                value: Some(i64::from(preference.strength)),
            })
        };
        let change = Change {
            entity: done.entity,
            uid: done.person,
            field: field.to_owned(),
            old: before.as_ref().map_or(0, |before| i64::from(before.strength)),
            new: after.as_ref().map_or(0, |after| i64::from(after.strength)),
            record: Vec::new(),
        };
        let name = match done.entity {
            Entity::Staff => self.staff.get(done.person).map_or_else(|| done.person.to_string(), |m| m.name.clone()),
            _ => self.player_name(done.person),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(before.as_ref()), to: end(after.as_ref()) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Preference(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to a person's languages just written, as a change of his field `language` from one level to the
    /// other (0 for one added or taken out), with the language and its level before and after.
    fn log_language(&mut self, done: LanguageSet) -> LoggedChange {
        let end = |language: Option<&Language>| {
            language.map(|language| TieEnd {
                name: language.name.clone().unwrap_or_else(|| "-".to_owned()),
                rule: None,
                value: Some(i64::from(language.level)),
            })
        };
        let change = Change {
            entity: done.entity,
            uid: done.person,
            field: "language".to_owned(),
            old: done.before.as_ref().map_or(0, |before| i64::from(before.level)),
            new: done.after.as_ref().map_or(0, |after| i64::from(after.level)),
            record: Vec::new(),
        };
        let name = match done.entity {
            Entity::Staff => self.staff.get(done.person).map_or_else(|| done.person.to_string(), |m| m.name.clone()),
            _ => self.player_name(done.person),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(done.before.as_ref()), to: end(done.after.as_ref()) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Language(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to one of a player's injuries just written, as a change of his field `injury` from the days it
    /// lasted at the most to the days it lasts now (0 for one taken out), with the injury's name.
    fn log_injury(&mut self, done: InjurySet) -> LoggedChange {
        let end = |injury: Option<&Injury>| {
            injury.map(|injury| TieEnd {
                name: injury.name.clone().unwrap_or_else(|| "-".to_owned()),
                rule: None,
                value: Some(i64::from(injury.days)),
            })
        };
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "injury".to_owned(),
            old: i64::from(done.before.days),
            new: done.after.as_ref().map_or(0, |after| i64::from(after.days)),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(Some(&done.before)), to: end(done.after.as_ref()) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Injury(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a player's familiarity with his club just written, as a change of his `cohesion` from what it was to the
    /// most or the least.
    fn log_cohesion(&mut self, done: Cohered, batch: Option<u32>) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "cohesion".to_owned(),
            old: i64::from(done.before),
            new: i64::from(done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Cohesion(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a player the game made fully familiar with his team's tactic, or FM Lens made unfamiliar with it, as a
    /// change of his `tactics` from how familiar he was with the parts that changed to how familiar he is now, as
    /// percentages.
    fn log_tactics(&mut self, done: fmlens_core::RaisedTactics, batch: Option<u32>) -> LoggedChange {
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "tactics".to_owned(),
            old: i64::from(done.before),
            new: i64::from(done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Tactics(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs keeping a player from retiring just written, as a change of his `retirement` from the date he was to retire
    /// on (0 when the game had planned none) to 0.
    fn log_retirement(&mut self, done: RetirementSet, entity: Entity) -> LoggedChange {
        let change = Change {
            entity,
            uid: done.player,
            field: "retirement".to_owned(),
            old: done.date.map_or(0, FmDate::to_number),
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: if entity == Entity::Staff { self.staff_name(done.player) } else { self.player_name(done.player) },
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Retirement(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to a player's ties just written, as a change of his field `tie.nationality`,
    /// `tie.trainedInNation` or `tie.trainedAtClub` from one nation's or club's UID to the other's (0 for none).
    /// Logs a change of a kit's colour, `field` naming the kit, its part and which colour: the colour before and after.
    fn log_kit(&mut self, done: KitPlan, field: String) -> LoggedChange {
        let end = |colour: &str| Some(TieEnd { name: colour.to_owned(), rule: None, value: None });
        let number = |colour: &str| i64::from_str_radix(colour.trim_start_matches('#'), 16).unwrap_or(0);
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field,
            old: number(&done.before),
            new: number(&done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(&done.before), to: end(&done.after) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Kit(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change of one field of a club's debt, as its `debt.<index>.<field>`: pounds, or for `ends` a date as a
    /// number.
    fn log_debt(&mut self, done: DebtPlan) -> LoggedChange {
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field: format!("debt.{}.{}", done.index, done.field),
            old: done.before,
            new: done.after,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Debt(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change of one field of a club's sponsorship, as its `sponsorship.<index>.<field>`: pounds, or for
    /// `expires` a date as a number.
    fn log_sponsorship(&mut self, done: SponsorshipPlan) -> LoggedChange {
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field: format!("sponsorship.{}.{}", done.index, done.field),
            old: done.before,
            new: done.after,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Sponsorship(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs an agreement added to a club's sponsorships or removed from them, as its `sponsorship.added.<kind>` or
    /// `sponsorship.removed.<kind>`: the amount per season, before and after.
    fn log_sponsorship_deal(&mut self, done: SponsorshipDeal) -> LoggedChange {
        let (way, old, new) = if done.added { ("added", 0, done.annual) } else { ("removed", done.annual, 0) };
        let field = format!("sponsorship.{way}.{}", done.kind);
        self.log_objective(done.club, field, i64::from(old), i64::from(new));
        let logged = self.log.last_mut().expect("the change just logged");
        logged.undo = Some(Undo::SponsorshipDeal(done));
        logged.clone()
    }

    /// Logs a club the game listed as interested in a player, or took out of that list, as his `interest.added` or
    /// `interest.removed`: the club, before and after.
    fn log_interest(&mut self, done: InterestChange) -> LoggedChange {
        let club = Some(TieEnd { name: self.club_name(done.club), rule: None, value: None });
        let (way, from, to) = if done.added { ("added", None, club) } else { ("removed", club, None) };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change: Change {
                entity: Entity::Player,
                uid: done.player,
                field: format!("interest.{way}"),
                old: 0,
                new: 0,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from, to }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Interest(done)),
        };
        self.pending_refresh.push((Entity::Player, done.player));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs an affiliation added between two clubs or removed, as `link.added` or `link.removed` of the club it was
    /// done from: the other club, before and after.
    fn log_club_link_deal(&mut self, done: ClubLinkDeal) -> LoggedChange {
        let other = Some(TieEnd { name: self.club_name(done.other), rule: None, value: None });
        let (way, from, to) = if done.added { ("added", None, other) } else { ("removed", other, None) };
        self.log_objective(done.club, format!("link.{way}"), 0, 0);
        self.pending_refresh.push((Entity::Club, done.other));
        let logged = self.log.last_mut().expect("the change just logged");
        logged.tie = Some(TieChange { from, to });
        logged.undo = Some(Undo::ClubLinkDeal(done));
        logged.clone()
    }

    /// Logs a change of one term of an affiliation, as `link.<field>` of the club it was done from, named with the
    /// other club: pounds, 0 or 1, or for `ends` a date as a number.
    fn log_club_link(&mut self, done: ClubLinkPlan) -> LoggedChange {
        let other = self.club_name(done.other);
        self.log_objective(done.club, format!("link.{}", done.field), done.before, done.after);
        self.pending_refresh.push((Entity::Club, done.other));
        let logged = self.log.last_mut().expect("the change just logged");
        logged.name = format!("{}, {other}", logged.name);
        logged.undo = Some(Undo::ClubLink(done));
        logged.clone()
    }

    /// Logs a change of the name of the stadium the club `club` plays at (`stadium.name`): the name before and after.
    fn log_stadium(&mut self, club: u32, field: &str, before: &str, after: &str, undo: Undo) -> LoggedChange {
        let end = |name: &str| Some(TieEnd { name: name.to_owned(), rule: None, value: None });
        let change =
            Change { entity: Entity::Club, uid: club, field: field.to_owned(), old: 0, new: 0, record: Vec::new() };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(before), to: end(after) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(undo),
        };
        self.stadiums = None;
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to a club's rivals: the rival before and after, each with how strong the rivalry is.
    fn log_rival(&mut self, done: RivalPlan) -> LoggedChange {
        let end = |rival: &Option<fmlens_core::Related>| {
            rival.as_ref().map(|rival| TieEnd {
                name: rival.name.clone().unwrap_or_default(),
                rule: None,
                value: rival.strength.map(i64::from),
            })
        };
        let strength =
            |rival: &Option<fmlens_core::Related>| rival.as_ref().and_then(|rival| rival.strength).map_or(0, i64::from);
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field: "rival".to_owned(),
            old: strength(&done.before),
            new: strength(&done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(&done.before), to: end(&done.after) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Rival(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    fn log_tie(&mut self, done: RelationSet) -> LoggedChange {
        let tie = done.before.as_ref().or(done.after.as_ref()).map_or(Tie::Nationality, |relation| relation.tie);
        let field = match tie {
            Tie::Nationality => "tie.nationality",
            Tie::TrainedInNation => "tie.trainedInNation",
            Tie::TrainedAtClub => "tie.trainedAtClub",
        };
        let end = |relation: &Option<fmlens_core::Relation>| {
            relation.as_ref().map(|relation| TieEnd {
                name: relation.name.clone().unwrap_or_default(),
                rule: relation.rule,
                value: None,
            })
        };
        let uid = |relation: &Option<fmlens_core::Relation>| relation.as_ref().map_or(0, |r| i64::from(r.target_uid));
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: field.to_owned(),
            old: uid(&done.before),
            new: uid(&done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: Some(TieChange { from: end(&done.before), to: end(&done.after) }),
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Tie(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to what one of a player's contract bonuses pays, as a change of his field `bonus`, or to what it
    /// is paid for, as a change of `bonus.condition` from one of the game's codes to another.
    fn log_bonus(&mut self, done: BonusSet) -> LoggedChange {
        let (field, old, new) = match done.condition {
            Some((from, to)) => ("bonus.condition", from.code().into(), to.code().into()),
            None => ("bonus", done.before.amount.map_or(0, i64::from), done.amount.into()),
        };
        let change =
            Change { entity: Entity::Player, uid: done.player, field: field.to_owned(), old, new, record: Vec::new() };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Bonus(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a change to a player's contract clauses just written, as a change of his field `clause` from one amount to
    /// the other (0 for none, or for a clause added or taken out), with the clause before and after.
    fn log_clause(&mut self, done: ClauseSet) -> LoggedChange {
        let amount = |clause: &Option<Clause>| clause.as_ref().and_then(|c| c.amount).map_or(0, i64::from);
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "clause".to_owned(),
            old: amount(&done.before),
            new: amount(&done.after),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(done.player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: Some(ClauseChange { from: done.before.clone(), to: done.after.clone() }),
            renamed: None,
            holds: None,
            undo: Some(Undo::Clause(done)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// The nation with the UID `uid`, among the nations of the people in the lists.
    fn nation(&self, uid: u32) -> Result<Nation, Failure> {
        self.nations()
            .into_iter()
            .find(|nation| nation.uid == Some(uid))
            .ok_or_else(|| Failure::new("app.notFound", format!("No nation with UID {uid}")).with("uid", uid))
    }

    /// Works out moving the member of staff `uid` to the club `club`, in the job `job` or the one he has. The editor's
    /// own writes, which can be undone, where he keeps his job and the club's lists have room; the game's signing
    /// where they have none, or he has no club.
    fn plan_staff_move(&self, uid: u32, club: u32, job: Option<u8>) -> Result<StaffRoute, Failure> {
        let member = self.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
        let to = self.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
        let refused = match self.session.plan_staff_move(member, to) {
            Ok(plan) if job.is_none_or(|job| job == plan.job.0) => return Ok(StaffRoute::Written(plan)),
            Ok(_) => None,
            Err(error @ (MoveError::DepartmentFull { .. } | MoveError::Unemployed)) => Some(error),
            Err(error) => return Err(error.into()),
        };
        self.plan_staff_signing(member, to, job, refused)
    }

    /// Works out giving the member of staff `uid` the job `job` at his club: the editor's own writes, or the game's
    /// signing where the job's department has no room.
    fn plan_staff_job(&self, uid: u32, job: u8) -> Result<StaffRoute, Failure> {
        let member = self.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
        let refused = match self.session.plan_staff_job(member, job) {
            Ok(plan) => return Ok(StaffRoute::Written(plan)),
            Err(error @ MoveError::DepartmentFull { .. }) => error,
            Err(error) => return Err(error.into()),
        };
        match member.club_uid.and_then(|uid| self.clubs.get(uid)) {
            Some(club) => self.plan_staff_signing(member, club, Some(job), Some(refused)),
            None => Err(refused.into()),
        }
    }

    /// Works out the game's signing of `member` for `to`. Where this build cannot ask the game, the answer is why the
    /// editor's own writes were `refused`.
    fn plan_staff_signing(
        &self,
        member: &fmlens_core::StaffSummary,
        to: &fmlens_core::ClubSummary,
        job: Option<u8>,
        refused: Option<MoveError>,
    ) -> Result<StaffRoute, Failure> {
        match (self.session.plan_staff_signing(member, to, job), refused) {
            (Ok(signing), _) => Ok(StaffRoute::Signed(signing)),
            (Err(MoveError::CallUnavailable), Some(refused)) => Err(refused.into()),
            (Err(error), _) => Err(error.into()),
        }
    }

    /// Makes a member of staff's move or new job the way it was worked out, and logs it.
    fn make_staff_route(&mut self, route: StaffRoute) -> Result<LoggedChange, Failure> {
        match route {
            StaffRoute::Written(plan) => {
                let done = self.session.apply_staff_plan(&plan)?;
                Ok(self.log_staff(done))
            }
            StaffRoute::Signed(signing) => {
                let done = self.session.sign_staff(&signing)?;
                Ok(self.log_staff_signing(done))
            }
        }
    }

    /// Logs a signing of staff the game made, as a change of his `club`, or of `contract.job` at the club he was at,
    /// that nothing undoes, and brings his list row and that of the director the game released up to date.
    fn log_staff_signing(&mut self, done: fmlens_core::SignedStaff) -> LoggedChange {
        let name = self.staff.get(done.member).map_or_else(String::new, |s| s.name.clone());
        let moved = done.from_club != Some(done.to_club);
        let from = done.from_club.map(|uid| self.club_name(uid));
        let to = self.club_name(done.to_club);
        self.staff.update(done.member, |member| {
            member.club = Some(to.clone());
            member.club_uid = Some(done.to_club);
            member.team = Some(TeamId::SENIOR);
            member.job = Some(done.job.1);
        });
        if let Some(uid) = done.displaced {
            self.staff.update(uid, |member| {
                member.club = None;
                member.club_uid = None;
                member.team = None;
                member.job = None;
            });
            self.pending_refresh.push((Entity::Staff, uid));
        }
        let (field, old, new) = if moved {
            ("club", done.from_club.map_or(0, i64::from), i64::from(done.to_club))
        } else {
            ("contract.job", done.job.0.map_or(0, i64::from), i64::from(done.job.1))
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change: Change {
                entity: Entity::Staff,
                uid: done.member,
                field: field.to_owned(),
                old,
                new,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: moved.then_some(MovedClubs { from, to: Some(to), with: None, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a member of staff's move, as a change of his `club`, or his new job, as a change of `contract.job`, and
    /// brings his list row up to date; and that of the Director of Football who took his place, whom the change names.
    fn log_staff(&mut self, done: StaffChange) -> LoggedChange {
        let row = self.staff.get(done.member);
        let (club, club_uid, staff_team, job) =
            row.map_or((None, None, None, None), |s| (s.club.clone(), s.club_uid, s.team, s.job));
        let name = row.map_or_else(String::new, |s| s.name.clone());
        let moved = done.from_club != done.to_club;
        let (from, to) = (self.club_name(done.from_club), self.club_name(done.to_club));
        let displaced = done.displaced.map(|uid| {
            let found = self.staff.get(uid);
            StaffRow {
                uid,
                club: found.and_then(|s| s.club.clone()),
                club_uid: found.and_then(|s| s.club_uid),
                team: found.and_then(|s| s.team),
                job: found.and_then(|s| s.job),
            }
        });
        let with = displaced.as_ref().map(|row| self.staff.get(row.uid).map_or_else(String::new, |s| s.name.clone()));
        if let Some(row) = &displaced {
            self.staff.update(row.uid, |member| {
                member.club = Some(from.clone());
                member.club_uid = Some(done.from_club);
                member.team = Some(TeamId::SENIOR);
            });
            self.pending_refresh.push((Entity::Staff, row.uid));
        }
        self.staff.update(done.member, |member| {
            if moved {
                member.club = Some(to.clone());
                member.club_uid = Some(done.to_club);
                member.team = Some(TeamId::SENIOR);
            }
            member.job = Some(done.job.1);
        });
        let (field, old, new) = if moved {
            ("club", i64::from(done.from_club), i64::from(done.to_club))
        } else {
            ("contract.job", i64::from(done.job.0), i64::from(done.job.1))
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change: Change {
                entity: Entity::Staff,
                uid: done.member,
                field: field.to_owned(),
                old,
                new,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: moved.then_some(MovedClubs { from: Some(from), to: Some(to), with, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Staff(LoggedStaff { done, club, club_uid, team: staff_team, job, displaced })),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Works out the board members `uid` and `other` swapping seats.
    fn plan_board_swap(&self, uid: u32, other: u32) -> Result<BoardPlan, Failure> {
        let member = self.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
        let with = self.staff.get(other).ok_or_else(|| not_found(Entity::Staff, other))?;
        Ok(self.session.plan_board_swap(member, with)?)
    }

    /// Logs two board members' swap of seats as one change, which names the other: of the first's `club`, or of his
    /// `contract.job` for a swap within a board. Brings both list rows up to date.
    fn log_board(&mut self, done: BoardSwap) -> LoggedChange {
        let row = |uid: u32| {
            let found = self.staff.get(uid);
            StaffRow {
                uid,
                club: found.and_then(|s| s.club.clone()),
                club_uid: found.and_then(|s| s.club_uid),
                team: found.and_then(|s| s.team),
                job: found.and_then(|s| s.job),
            }
        };
        let rows = [row(done.member), row(done.other)];
        let other = done.other;
        let named = |uid: u32| self.staff.get(uid).map_or_else(String::new, |s| s.name.clone());
        let (name, with) = (named(done.member), named(done.other));
        let moved = done.from_club != done.to_club;
        let (from, to) = (self.club_name(done.from_club), self.club_name(done.to_club));
        for (uid, club, club_uid, job) in
            [(done.member, &to, done.to_club, done.job.1), (done.other, &from, done.from_club, done.job.0)]
        {
            self.staff.update(uid, |member| {
                member.club = Some(club.clone());
                member.club_uid = Some(club_uid);
                member.team = Some(TeamId::SENIOR);
                member.job = Some(job);
            });
        }
        let (field, old, new) = if moved {
            ("club", i64::from(done.from_club), i64::from(done.to_club))
        } else {
            ("contract.job", i64::from(done.job.0), i64::from(done.job.1))
        };
        let clubs = |club: String| moved.then_some(club);
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change: Change {
                entity: Entity::Staff,
                uid: done.member,
                field: field.to_owned(),
                old,
                new,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from: clubs(from), to: clubs(to), with: Some(with), fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Board(LoggedBoard { done, rows })),
        };
        self.pending_refresh.extend([(Entity::Staff, logged.change.uid), (Entity::Staff, other)]);
        self.keep_change(logged.clone());
        logged
    }

    /// Works out what the fee `fee` of moving the player from the club `from` to the club `to` does to their money:
    /// none for no fee.
    fn plan_fee(&self, from: u32, to: u32, fee: Option<i64>) -> Result<Option<FeePlan>, Failure> {
        let Some(fee) = fee.filter(|&fee| fee > 0) else {
            return Ok(None);
        };
        let buyer = self.clubs.get(to).ok_or_else(|| not_found(Entity::Club, to))?;
        let seller = self.clubs.get(from).ok_or_else(|| not_found(Entity::Club, from))?;
        Ok(Some(self.session.plan_fee(buyer, seller, fee)?))
    }

    /// Works out moving the player `uid` to the club `club` on the contract `terms`: a transfer the game makes itself,
    /// with its history and fee, where it can; else written by FM Lens.
    fn plan_move(&self, uid: u32, club: u32, terms: MoveTerms) -> Result<MoveRoute, Failure> {
        let player = self.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
        let to = self.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
        if self.session.game_actions().transfer {
            return Ok(MoveRoute::Game(self.session.plan_transfer(player, to, terms)?));
        }
        Ok(MoveRoute::Write(self.session.plan_club_move(player, to, terms)?))
    }

    /// Works out releasing the player `uid` from his club. Where the game releases players itself, it does so at your
    /// club too, as its editor does; FM Lens writes no release there.
    fn plan_release(&self, uid: u32) -> Result<MovePlan, Failure> {
        let player = self.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
        Ok(self.session.plan_release(player)?)
    }

    /// Works out the players `uid` and `other` swapping clubs: two transfers the game makes itself, without a fee,
    /// where it can; else written by FM Lens.
    fn plan_swap(&self, uid: u32, other: u32) -> Result<SwapRoute, Failure> {
        let player = self.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
        let partner = self.players.get(other).ok_or_else(|| not_found(Entity::Player, other))?;
        if !self.session.game_actions().transfer {
            return Ok(SwapRoute::Write(self.session.plan_club_swap(player, partner)?));
        }
        let club_of = |player: &PlayerSummary| -> Result<&fmlens_core::ClubSummary, Failure> {
            let uid = player.club_uid.ok_or(MoveError::FreeAgent)?;
            self.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))
        };
        let first = self.session.plan_transfer(player, club_of(partner)?, MoveTerms::default())?;
        let second = self.session.plan_transfer(partner, club_of(player)?, MoveTerms::default())?;
        let leg = |plan: &TransferPlan| (plan.player, plan.from_club, plan.to_club);
        if let Some(uid) = stale_swap_row(leg(&first), leg(&second)) {
            return Err(MoveError::Moved { uid }.into());
        }
        Ok(SwapRoute::Game(first, second))
    }

    /// What the list row of the player `uid` says about his club and contract end now.
    fn row_before(&self, uid: u32) -> RowBefore {
        let row = self.players.get(uid);
        RowBefore {
            uid,
            club: row.and_then(|player| player.club.clone()),
            club_uid: row.and_then(|player| player.club_uid),
            contract_expires: row.and_then(|player| player.contract_expires),
        }
    }

    fn player_name(&self, uid: u32) -> String {
        self.players.get(uid).map(|player| player.name.clone()).unwrap_or_default()
    }

    /// `failure` with the name of the player it names by UID, for the window to say who.
    fn with_names(&self, failure: Failure) -> Failure {
        let holder = failure.params.get("uid").and_then(|uid| uid.parse().ok());
        match holder.and_then(|uid| self.players.get(uid)) {
            Some(player) if failure.code == "edit.taken" => {
                let name = player.name.clone();
                failure.with("name", name)
            }
            _ => failure,
        }
    }

    /// Logs the human manager's move, as a change of his `club` that nothing undoes, and brings his list row and that of
    /// the manager the game dismissed (`displaced`) up to date.
    fn log_manager_move(&mut self, moved: MovedManager, displaced: Option<u32>) -> LoggedChange {
        let name = self.staff.get(moved.member).map_or_else(String::new, |s| s.name.clone());
        let from = moved.from_club.map(|uid| self.club_name(uid));
        let to = self.club_name(moved.to_club);
        self.staff.update(moved.member, |member| {
            member.club = Some(to.clone());
            member.club_uid = Some(moved.to_club);
            member.team = Some(TeamId::SENIOR);
            member.job = Some(MANAGER_JOB);
        });
        // His club is the one a human manages now, and the career's.
        self.human_clubs.retain(|&uid| Some(uid) != moved.from_club);
        self.human_clubs.push(moved.to_club);
        if let Some(career) = self.career.as_mut().filter(|career| career.uid == moved.member) {
            career.club = Some(to.clone());
        }
        if let Some(uid) = displaced {
            self.staff.update(uid, |member| {
                member.club = None;
                member.club_uid = None;
                member.team = None;
                member.job = None;
            });
        }
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change: Change {
                entity: Entity::Staff,
                uid: moved.member,
                field: "club".to_owned(),
                old: moved.from_club.map_or(0, i64::from),
                new: i64::from(moved.to_club),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from, to: Some(to), with: None, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs the human manager's move to a national team, as a change nothing undoes, and brings his list row and that
    /// of the manager the game dismissed (`displaced`) up to date. The job he has at a club stays.
    fn log_national_move(&mut self, uid: u32, nation: &Nation, women: bool, displaced: Option<u32>) -> LoggedChange {
        let (name, left) = self
            .staff
            .get(uid)
            .map_or_else(Default::default, |s| (s.name.clone(), s.national.as_ref().map(|job| job.nation.clone())));
        let job = NationalJob { nation: nation.name.clone(), nation_uid: nation.uid, age_limit: None, women };
        self.staff.update(uid, |member| member.national = Some(job));
        if let Some(uid) = displaced {
            self.staff.update(uid, |member| member.national = None);
        }
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change: Change {
                entity: Entity::Staff,
                uid,
                field: if women { "nationalTeam.women" } else { "nationalTeam" }.to_owned(),
                old: 0,
                new: nation.uid.map_or(0, i64::from),
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from: left, to: Some(nation.name.clone()), with: None, fee: None, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a club's rename just written, as a change of its `name` (of its `short_name` when only that changed),
    /// under the name it had.
    /// Logs what one of the game's own routines did to an objective of a club's vision. Nothing undoes it.
    fn log_objective(&mut self, club: u32, field: String, old: i64, new: i64) -> LoggedChange {
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(club),
            change: Change { entity: Entity::Club, uid: club, field, old, new, record: Vec::new() },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Permanent),
        };
        self.pending_refresh.push((Entity::Club, club));
        self.keep_change(logged.clone());
        logged
    }

    fn log_rename(&mut self, done: ClubRenamed) -> LoggedChange {
        let change = Change {
            entity: Entity::Club,
            uid: done.club,
            field: if done.name.is_some() { "name" } else { "short_name" }.to_owned(),
            old: 0,
            new: 0,
            record: Vec::new(),
        };
        let ends = |change: &Option<(String, String)>| {
            change.as_ref().map(|(from, to)| NameChange { from: from.clone(), to: to.clone() })
        };
        let now = |change: &Option<(String, String)>| change.as_ref().map(|(_, now)| now.clone());
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.club_name(done.club),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: Some(Renamed { name: ends(&done.name), short_name: ends(&done.short_name) }),
            holds: None,
            undo: None,
        };
        self.note_club_names(done.club, now(&done.name), now(&done.short_name));
        let logged = LoggedChange { undo: Some(Undo::Renamed(done)), ..logged };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Has the lists name the club `uid` as the game does now: its own row, found by its new names, and the rows of
    /// its players and staff, which name their club in full.
    fn note_club_names(&mut self, uid: u32, name: Option<String>, short_name: Option<String>) {
        if let Some(name) = &name {
            let at_club = |club: Option<u32>| club == Some(uid);
            let players: Vec<u32> = self.players.iter().filter(|p| at_club(p.club_uid)).map(|p| p.uid).collect();
            for player in players {
                self.players.update(player, |row| row.club = Some(name.clone()));
            }
            let staff: Vec<u32> = self.staff.iter().filter(|m| at_club(m.club_uid)).map(|m| m.uid).collect();
            for member in staff {
                self.staff.update(member, |row| row.club = Some(name.clone()));
            }
            if let Some(career) = self.career.as_mut().filter(|career| at_club(career.club_uid)) {
                career.club = Some(name.clone());
            }
            // Stadiums name the clubs that play in them: read again when next asked for.
            self.stadiums = None;
        }
        self.clubs.rename(uid, |club| {
            if let Some(name) = name {
                club.name = name;
            }
            if let Some(short_name) = short_name {
                club.short_name = Some(short_name);
            }
        });
    }

    fn club_name(&self, uid: u32) -> String {
        self.clubs.get(uid).map(|club| club.name.clone()).unwrap_or_default()
    }

    /// Logs a move just written, as a change of the player's `club` from one club UID to the
    /// other; a swap is one change too, which names the player who went the other way.
    fn log_move(&mut self, done: ClubMove, terms: MoveTerms, paid: Vec<Paid>, fee: Option<i64>) -> LoggedChange {
        let (from, to) = (self.club_name(done.from_club), self.club_name(done.to_club));
        let name = self.player_name(done.player);
        let mut rows = vec![self.row_before(done.player)];
        self.players.update(done.player, |player| {
            player.club = Some(to.clone());
            player.club_uid = Some(done.to_club);
            if let Some(expires) = terms.expires {
                player.contract_expires = FmDate::from_number(expires);
            }
        });
        self.resync_contract(done.player);
        let with = done.other.map(|other| {
            rows.push(self.row_before(other));
            self.players.update(other, |player| {
                player.club = Some(from.clone());
                player.club_uid = Some(done.from_club);
            });
            self.resync_contract(other);
            self.player_name(other)
        });
        let before = LoggedMove { done: done.clone(), rows, paid };
        let change = Change {
            entity: Entity::Player,
            uid: done.player,
            field: "club".to_owned(),
            old: i64::from(done.from_club),
            new: i64::from(done.to_club),
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name,
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs { from: Some(from), to: Some(to), with, fee, joins: None }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::Move(before)),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Logs a release just written, as a change of the player's `club` from his club's UID
    /// to 0, and brings his list row up to date: no club and no contract. It is undone like a
    /// move.
    fn log_release(&mut self, done: ClubMove) -> LoggedChange {
        let rows = vec![self.row_before(done.player)];
        let (player, from_club) = (done.player, done.from_club);
        self.log_left_club(player, from_club, Undo::Move(LoggedMove { done, rows, paid: Vec::new() }))
    }

    /// Logs a release the game made, as one FM Lens writes is logged. Nothing undoes it.
    fn log_game_release(&mut self, released: GameRelease) -> LoggedChange {
        self.log_left_club(released.player, released.from_club, Undo::Permanent)
    }

    /// Logs the player `player` leaving the club `from_club` as a free agent, as a change of his `club` from its UID
    /// to 0, undone by `undo`, and brings his list row up to date: no club and no contract.
    fn log_left_club(&mut self, player: u32, from_club: u32, undo: Undo) -> LoggedChange {
        self.players.update(player, |player| {
            player.club = None;
            player.club_uid = None;
            player.contract_expires = None;
        });
        self.resync_contract(player);
        let change = Change {
            entity: Entity::Player,
            uid: player,
            field: "club".to_owned(),
            old: i64::from(from_club),
            new: 0,
            record: Vec::new(),
        };
        let logged = LoggedChange {
            id: self.log.len() + 1,
            at: now_ms(),
            name: self.player_name(player),
            change,
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: Some(MovedClubs {
                from: Some(self.club_name(from_club)),
                to: None,
                with: None,
                fee: None,
                joins: None,
            }),
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(undo),
        };
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.keep_change(logged.clone());
        logged
    }

    /// Undoes the logged change `id` (see `undo_one`), and with it the rest of a removal of unhappiness: the reasons
    /// that ended and what was lifted with them (see `lift_mood`). The game holds a happiness by his morale and his
    /// reasons to be unhappy, so with one of them undone alone it moves the happiness, which then no longer goes back.
    /// The change asked for has to go back; another the game has changed since stays as it is, listed as not undone.
    fn undo(&mut self, id: usize) -> Result<LoggedChange, Failure> {
        let with = undone_with(&self.log, id);
        let edit = self.log.iter().find(|logged| logged.id == id).and_then(|logged| logged.holds);
        let undone = self.undo_one(id)?;
        for other in with {
            // Where the reasons themselves no longer come back, the rest of what was lifted stays too.
            if self.undo_one(other).is_err() && Some(other) == edit {
                break;
            }
        }
        Ok(undone)
    }

    /// Writes back the old value of the logged change `id`, if the game still holds the new
    /// one; a move or healing goes back if the game still holds everything it wrote.
    fn undo_one(&mut self, id: usize) -> Result<LoggedChange, Failure> {
        let at = place_of(&self.log, id)
            .ok_or_else(|| Failure::new("app.noChange", format!("No change {id}")).with("id", id))?;
        let entry = self.log[at].clone();
        if entry.undone_at.is_some() {
            return Err(Failure::new("app.alreadyUndone", "This change has already been undone."));
        }
        if entry.earlier_game {
            return Err(Failure::new(
                "app.earlierGame",
                "This change was made before FM was closed or loaded a save, so it can no longer be undone.",
            ));
        }
        match entry.undo {
            Some(Undo::Permanent) => {
                return Err(Failure::new("app.permanent", "This change cannot be undone."));
            }
            Some(Undo::Move(moved)) => {
                // The fee goes back first, by what it changed; if the player cannot go back, it is paid again.
                self.session.refund_fee(&moved.paid)?;
                if let Err(err) = self.session.undo_club_move(&moved.done) {
                    let _ = self.session.repay_fee(&moved.paid);
                    return Err(err.into());
                }
                for row in moved.rows {
                    self.players.update(row.uid, |player| {
                        player.club = row.club;
                        player.club_uid = row.club_uid;
                        player.contract_expires = row.contract_expires;
                    });
                    self.resync_contract(row.uid);
                }
            }
            Some(Undo::Heal(healed)) => self.session.undo_heal(&healed)?,
            Some(Undo::Injury(injury)) => self.session.undo_injury(&injury)?,
            Some(Undo::Lift(lifted)) => self.session.undo_lift_bans(&lifted)?,
            Some(Undo::Concerns(ended)) => self.session.undo_end_concerns(&ended)?,
            Some(Undo::Promise(closed)) => self.session.undo_close_promise(&closed)?,
            Some(Undo::Cohesion(cohered)) => self.session.undo_cohesion(&cohered)?,
            Some(Undo::Tactics(raised)) => self.session.undo_tactics(&raised)?,
            Some(Undo::Retirement(retirement)) => self.session.undo_retirement(&retirement)?,
            Some(Undo::Tie(tie)) => self.session.undo_relation(&tie)?,
            Some(Undo::Rival(rival)) => self.session.undo_rival(&rival)?,
            Some(Undo::Kit(kit)) => self.session.undo_kit_colour(&kit)?,
            Some(Undo::Debt(debt)) => self.session.undo_debt(&debt)?,
            Some(Undo::Sponsorship(deal)) => {
                let club = self.clubs.get(deal.club).ok_or_else(|| not_found(Entity::Club, deal.club))?;
                self.session.undo_sponsorship(club, &deal)?;
            }
            Some(Undo::SponsorshipDeal(deal)) => {
                let club = self.clubs.get(deal.club).ok_or_else(|| not_found(Entity::Club, deal.club))?;
                self.session.undo_sponsorship_deal(club, &deal)?;
            }
            Some(Undo::ClubLinkDeal(deal)) => {
                let club = |uid: u32| self.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid));
                self.session.undo_club_link(club(deal.first)?, club(deal.second)?, &deal)?;
            }
            Some(Undo::Interest(done)) => {
                let player = self.players.get(done.player).ok_or_else(|| not_found(Entity::Player, done.player))?;
                let club = self.clubs.get(done.club).ok_or_else(|| not_found(Entity::Club, done.club))?;
                self.session.undo_interest(player, club, &done)?;
            }
            Some(Undo::ClubLink(done)) => {
                let club = self.clubs.get(done.club).ok_or_else(|| not_found(Entity::Club, done.club))?;
                self.session.undo_club_link_terms(club, &done)?;
            }
            Some(Undo::StadiumName(done)) => {
                self.session.undo_stadium_rename(&done)?;
                self.stadiums = None;
            }
            Some(Undo::Ground(done)) => {
                let club = self.clubs.get(done.club).ok_or_else(|| not_found(Entity::Club, done.club))?;
                self.session.undo_ground_move(club, &done)?;
                self.stadiums = None;
            }
            Some(Undo::Preference(preference)) => self.session.undo_preference(&preference)?,
            Some(Undo::Language(language)) => self.session.undo_language(&language)?,
            Some(Undo::Clause(clause)) => self.session.undo_clause(&clause)?,
            Some(Undo::Bonus(bonus)) => self.session.undo_bonus(&bonus)?,
            Some(Undo::Staff(logged)) => {
                self.session.undo_staff_change(&logged.done)?;
                self.staff.update(logged.done.member, |member| {
                    member.club = logged.club;
                    member.club_uid = logged.club_uid;
                    member.team = logged.team;
                    member.job = logged.job;
                });
                if let Some(row) = logged.displaced {
                    self.staff.update(row.uid, |member| {
                        member.club = row.club;
                        member.club_uid = row.club_uid;
                        member.team = row.team;
                        member.job = row.job;
                    });
                    self.pending_refresh.push((Entity::Staff, row.uid));
                }
            }
            Some(Undo::Board(logged)) => {
                self.session.undo_board_swap(&logged.done)?;
                for row in logged.rows {
                    self.staff.update(row.uid, |member| {
                        member.club = row.club;
                        member.club_uid = row.club_uid;
                        member.team = row.team;
                        member.job = row.job;
                    });
                    self.pending_refresh.push((Entity::Staff, row.uid));
                }
            }
            Some(Undo::Captain(captaincy)) => self.session.undo_captain(&captaincy)?,
            Some(Undo::Injured(added)) => {
                self.session.apply_heal(&added.undo)?;
            }
            Some(Undo::Renamed(done)) => {
                self.session.undo_club_rename(&done)?;
                let was = |change: &Option<(String, String)>| change.as_ref().map(|(was, _)| was.clone());
                self.note_club_names(done.club, was(&done.name), was(&done.short_name));
            }
            Some(Undo::Permit(change)) => {
                let player = self.players.get(change.player).ok_or_else(|| not_found(Entity::Player, change.player))?;
                self.session.undo_work_permit(player, &change)?;
            }
            Some(Undo::Loan(started)) => {
                let player =
                    self.players.get(started.player).ok_or_else(|| not_found(Entity::Player, started.player))?;
                // Where the game ends loans at once, he goes back now; elsewhere the loan ends on the game's next day.
                if self.session.game_actions().end_loan {
                    self.session.end_loan(player, &self.human_clubs)?;
                    let club = self.club_name(started.from_club);
                    self.players.update(started.player, |player| {
                        player.club = Some(club);
                        player.club_uid = Some(started.from_club);
                    });
                    self.restore_squad_number(started.player, started.squad_number);
                } else {
                    self.session.end_loan_today(player)?;
                }
            }
            Some(Undo::LoanEnded(ended)) => {
                let player = self.players.get(ended.player).ok_or_else(|| not_found(Entity::Player, ended.player))?;
                let club = self.clubs.get(ended.from_club).ok_or_else(|| not_found(Entity::Club, ended.from_club))?;
                let wage = self.session.field(Entity::Player, "loan.wage")?;
                let listed = match ended.loan_listed {
                    Some(was) => Some((self.session.field(Entity::Player, "contract.loan_listed")?, was)),
                    None => None,
                };
                let target = player.target();
                self.session.restart_loan(player, club, &ended)?;
                // The game's loan has the borrower pay nothing, and its end may have put him on his club's loan
                // list: both go back as they were.
                if ended.wage != 0 {
                    let change = self.session.write_field(&target, &wage, i64::from(ended.wage))?;
                    self.pending_contract_refresh |= change.field.starts_with("contract.");
                    self.note_change(&change, change.new);
                }
                if let Some((field, was)) = listed {
                    let change = self.session.write_field(&target, &field, i64::from(was))?;
                    self.pending_contract_refresh |= change.field.starts_with("contract.");
                    self.note_change(&change, change.new);
                }
                let name = self.club_name(ended.from_club);
                self.players.update(ended.player, |player| {
                    player.club = Some(name);
                    player.club_uid = Some(ended.from_club);
                });
                self.restore_squad_number(ended.player, ended.squad_number);
            }
            Some(Undo::SignedLater(agreed)) => {
                let player = self.players.get(agreed.player).ok_or_else(|| not_found(Entity::Player, agreed.player))?;
                self.session.cancel_signing(player, agreed)?;
            }
            Some(Undo::CancelledSigning { signed, agreed }) => {
                let player = self.players.get(agreed.player).ok_or_else(|| not_found(Entity::Player, agreed.player))?;
                let club = self.clubs.get(agreed.club).ok_or_else(|| not_found(Entity::Club, agreed.club))?;
                let again = self.session.sign_free_agent_later(player, club, agreed.joins)?;
                // The signing's own row undoes the new offer, as it did the one cancelled.
                let live = |row: &&mut LoggedChange| row.id == signed && row.undone_at.is_none() && !row.earlier_game;
                if let Some(row) = self.log.iter_mut().find(live) {
                    row.undo = Some(Undo::SignedLater(again));
                }
            }
            Some(Undo::Signed(signed)) => {
                let plan = self.plan_release(signed.player)?;
                self.session.apply_club_move(&plan)?;
                self.players.update(signed.player, |player| {
                    player.club = None;
                    player.club_uid = None;
                    player.contract_expires = None;
                });
            }
            None => {
                let (target, _) = self.target(entry.change.entity, entry.change.uid)?;
                self.session.revert(&target, &entry.change)?;
                self.note_change(&entry.change, entry.change.old);
            }
        }
        let logged = &mut self.log[at];
        self.pending_refresh.push((logged.change.entity, logged.change.uid));
        self.pending_contract_refresh |= logged.change.field.starts_with("contract.");
        logged.undone_at = Some(now_ms());
        audit::record(audit::Event::Undo, self.save.as_deref(), logged);
        Ok(logged.clone())
    }

    /// Where the player, member of staff, club, nation or official with `uid` lives in the game, and its name. A
    /// nation is found by its own UID, and only where no other nation has it.
    fn target(&self, entity: Entity, uid: u32) -> Result<(Target, String), Failure> {
        match entity {
            Entity::Player => self.players.get(uid).map(|p| (p.target(), p.name.clone())),
            Entity::Staff => self.staff.get(uid).map(|s| (s.target(), s.name.clone())),
            Entity::Club => self.clubs.get(uid).map(|c| (c.target(), c.name.clone())),
            Entity::Nation => {
                self.known_nation(uid).and_then(|nation| nation.target().map(|target| (target, nation.name)))
            }
            Entity::Official => match self.officials.as_ref() {
                Some(index) => index.get(uid).map(|o| (o.target(), o.name.clone())),
                // Not listed yet on this connection: read them.
                None => {
                    let officials = self.session.officials().unwrap_or_default();
                    officials.into_iter().find(|o| o.uid == uid).map(|o| (o.target(), o.name))
                }
            },
            Entity::Award => match self.awards.as_ref() {
                Some(index) => index.get(uid).map(|a| (a.target(), a.name.clone())),
                None => {
                    let awards = self.session.awards().unwrap_or_default();
                    awards.into_iter().find(|a| a.uid == uid).map(|a| (a.target(), a.name))
                }
            },
            Entity::Competition => match self.competitions.as_ref() {
                Some(index) => index.get(uid).map(|c| (c.target(), c.name.clone())),
                None => {
                    let competitions = self.session.competitions().unwrap_or_default();
                    competitions.into_iter().find(|c| c.uid == uid).map(|c| (c.target(), c.name))
                }
            },
        }
        .ok_or_else(|| not_found(entity, uid))
    }

    /// Keeps the balance and transfer budget of every frozen club and the attributes and current ability of every
    /// frozen player from getting worse: what the game took is put back, and what it gave raises what they are held at. These writes are
    /// not logged; unfreezing ends them.
    fn hold_frozen(&mut self) {
        self.hold_money();
        self.hold_attributes();
        self.hold_staff_attributes();
        self.hold_protected();
    }

    /// Heals the players of every protected club, lifts their bans and removes their unhappiness, as the team's own
    /// buttons do and logged the same way. Looked at every `PROTECT_EVERY` holds, and not while the game is working
    /// out a day.
    fn hold_protected(&mut self) {
        if self.frozen.protected.is_empty() {
            return;
        }
        self.frozen.since_protected += 1;
        if self.frozen.since_protected < PROTECT_EVERY || self.session.structure_lock().is_some() {
            return;
        }
        self.frozen.since_protected = 0;
        for uid in self.frozen.protected.clone() {
            let Some(summary) = self.clubs.get(uid).cloned() else {
                continue;
            };
            let Ok(teams) = self.session.club_teams(&summary, &self.players) else {
                continue;
            };
            for team in teams {
                let members: Vec<_> = team.players.iter().filter(|member| member.plays_here).cloned().collect();
                for action in [TeamAction::Heal, TeamAction::LiftBans, TeamAction::RemoveUnhappiness] {
                    let needed = members.iter().any(|member| match action {
                        TeamAction::Heal => member.injuries > 0,
                        TeamAction::LiftBans => member.bans > 0,
                        _ => member.unhappy,
                    });
                    if !needed {
                        continue;
                    }
                    let batch = self.fresh_id();
                    let done = TeamDone {
                        action,
                        club: summary.name.clone(),
                        team: team.index,
                        kind: team.kind,
                        age_limit: team.age_limit,
                    };
                    if let Err(err) = act_on_team(self, &summary, team.index, &members, action, batch) {
                        eprintln!("FM Lens could not protect {}: {}", summary.name, err.message);
                    }
                    self.name_batch(batch, &done);
                }
            }
        }
    }

    fn hold_money(&mut self) {
        if self.frozen.money.is_empty() {
            return;
        }
        let fields: Vec<Field> = [BALANCE, TRANSFER_BUDGET, TICKET_PRICE]
            .iter()
            .filter_map(|key| self.session.field(Entity::Club, key).ok())
            .collect();
        for (&uid, held) in self.frozen.money.iter_mut() {
            let Some(target) = self.clubs.get(uid).map(|club| club.target()) else {
                continue;
            };
            for field in &fields {
                let Some(floor) = held.get_mut(&field.key) else {
                    continue;
                };
                match self.session.read_field(&target, field) {
                    Ok(now) if now < *floor || (field.key == TICKET_PRICE && now != *floor) => {
                        // Only while the game still holds what was read: a day it is working out is left to it.
                        let written = self.session.write_field_if(&target, field, now, *floor);
                        log_refused(&mut self.frozen.refused, &target, written.err());
                    }
                    Ok(now) => *floor = now,
                    Err(err) => log_refused(&mut self.frozen.refused, &target, Some(err)),
                }
            }
        }
    }

    fn hold_attributes(&mut self) {
        if self.frozen.attributes.is_empty() {
            return;
        }
        let fields = self.held_fields();
        for (&uid, held) in self.frozen.attributes.iter_mut() {
            let Some(target) = self.players.get(uid).map(|player| player.target()) else {
                continue;
            };
            let values = match self.session.read_fields(&target, &fields) {
                Ok(values) => values,
                Err(err) => {
                    log_refused(&mut self.frozen.refused, &target, Some(err));
                    continue;
                }
            };
            for (field, now) in fields.iter().zip(values) {
                let (Some(now), Some(limit)) = (now, held.get_mut(&field.key)) else {
                    continue;
                };
                let worse = if LOWER_IS_BETTER.contains(&field.key.as_str()) { now > *limit } else { now < *limit };
                if worse {
                    // Only while the game still holds what was read: a day it is working out is left to it.
                    let written = self.session.write_field_if(&target, field, now, *limit);
                    log_refused(&mut self.frozen.refused, &target, written.err());
                } else {
                    *limit = now;
                }
            }
        }
    }

    /// What a frozen player is held at (see `held_fields`).
    fn held_fields(&self) -> Vec<Field> {
        held_fields(self.session.fields(Entity::Player))
    }

    /// The attributes of staff the editor can change.
    fn staff_attribute_fields(&self) -> Vec<Field> {
        let fields = self.session.fields(Entity::Staff).into_iter();
        fields.filter(|field| field.key.starts_with("attribute.")).collect()
    }

    fn hold_staff_attributes(&mut self) {
        if self.frozen.staff_attributes.is_empty() {
            return;
        }
        let fields = self.staff_attribute_fields();
        for (&uid, held) in self.frozen.staff_attributes.iter_mut() {
            let Some(target) = self.staff.get(uid).map(|staff| staff.target()) else {
                continue;
            };
            let values = match self.session.read_fields(&target, &fields) {
                Ok(values) => values,
                Err(err) => {
                    log_refused(&mut self.frozen.refused, &target, Some(err));
                    continue;
                }
            };
            for (field, now) in fields.iter().zip(values) {
                let (Some(now), Some(limit)) = (now, held.get_mut(&field.key)) else {
                    continue;
                };
                if now < *limit {
                    let written = self.session.write_field_if(&target, field, now, *limit);
                    log_refused(&mut self.frozen.refused, &target, written.err());
                } else {
                    *limit = now;
                }
            }
        }
    }

    /// Every attribute at `level` (1 to 20); where lower is better (injury proneness, dirtiness) at the same quality the
    /// other way round, 21 - `level`. At 20 this is every attribute at its best, with current and potential ability at
    /// 200: left at his old ability, the game would fit the attributes back down to it. At 1 it is every attribute at
    /// its worst, with both abilities at 1, or the game would fit the attributes back up.
    fn attributes_at(&self, level: i64) -> Vec<(Field, Operation)> {
        self.session
            .fields(Entity::Player)
            .into_iter()
            .filter_map(|field| {
                let shown = if field.key.starts_with("attribute.") {
                    if LOWER_IS_BETTER.contains(&field.key.as_str()) { 21 - level } else { level }
                } else if level == 20 && ABILITY.contains(&field.key.as_str()) {
                    200
                } else if level == 1 && ABILITY.contains(&field.key.as_str()) {
                    1
                } else {
                    return None;
                };
                let value = field.scale.stored(shown);
                Some((field, Operation::Set { value }))
            })
            .collect()
    }

    /// The stadiums, read once: the loaded clubs' senior stadiums, then every other stadium of the game's table where
    /// the build places it. Empty when this build has no stadium layout.
    fn stadium_index(&mut self) -> &SearchIndex<StadiumSummary> {
        if self.stadiums.is_none() {
            // Without the table, the clubs' stadiums are still listed.
            let table = self.session.stadium_table().unwrap_or_default();
            let rows = read_stadiums(&self.session.process, &self.session.layout, self.clubs.iter(), table);
            self.stadiums = Some(SearchIndex::new(rows));
        }
        self.stadiums.as_ref().expect("stadium index just stored")
    }

    /// The name of the ground the club plays at, or the club's own name where the ground has none.
    fn ground_name(&mut self, club: u32) -> String {
        let named = self
            .stadium_index()
            .iter()
            .find(|ground| ground.clubs.iter().any(|at| at.uid == club))
            .and_then(|ground| ground.name.clone());
        named.unwrap_or_else(|| self.club_name(club))
    }

    /// The match officials, read once. Empty when this build's profile does not place them.
    fn official_index(&mut self) -> Result<&SearchIndex<OfficialSummary>, Failure> {
        if self.officials.is_none() {
            self.officials = Some(SearchIndex::new(self.session.officials()?));
        }
        Ok(self.officials.as_ref().expect("official index just stored"))
    }

    /// The competitions, read once. Empty when this build's profile does not place them.
    fn competition_index(&mut self) -> Result<&SearchIndex<CompetitionSummary>, Failure> {
        if self.competitions.is_none() {
            self.competitions = Some(SearchIndex::new(self.session.competitions()?));
        }
        Ok(self.competitions.as_ref().expect("competition index just stored"))
    }

    /// The awards, read once. Empty when this build's profile does not place them.
    fn award_index(&mut self) -> Result<&SearchIndex<AwardSummary>, Failure> {
        if self.awards.is_none() {
            self.awards = Some(SearchIndex::new(self.session.awards()?));
        }
        Ok(self.awards.as_ref().expect("award index just stored"))
    }

    /// The nations of the players and staff in the lists.
    fn nations(&self) -> Vec<Nation> {
        nations(self.people_nations())
    }

    /// The (nation address, name, UID) of each player and member of staff in the lists.
    fn people_nations(&self) -> impl Iterator<Item = (u64, Option<&str>, Option<u32>)> {
        let players = self.players.iter().map(|p| (p.nation_address, p.nation.as_deref(), p.nation_uid));
        let staff = self.staff.iter().map(|s| (s.nation_address, s.nation.as_deref(), s.nation_uid));
        players.chain(staff)
    }

    /// The nations list: every nation of the game's table of them, where the build places it, with those of the
    /// people in the lists and of the competitions. Just the people's where neither table can be read.
    fn listed_nations(&mut self) -> Vec<Nation> {
        // Read once; a nation's own fields are found among these too (see `target`).
        let _ = self.competition_index();
        if self.nation_table.is_none() {
            self.nation_table = Some(self.session.nation_table().unwrap_or_default());
        }
        self.known_nations()
    }

    /// The nation with the UID `uid`, where only one of the known nations has it.
    fn known_nation(&self, uid: u32) -> Option<Nation> {
        let mut found = self.known_nations().into_iter().filter(|nation| nation.uid == Some(uid));
        found.next().filter(|_| found.next().is_none())
    }

    /// The nations of the people in the lists, and of the competitions and the nations' table once they are read.
    fn known_nations(&self) -> Vec<Nation> {
        let competitions = self
            .competitions
            .iter()
            .flat_map(|index| index.iter())
            .map(|c| (c.nation_address, c.nation.as_deref(), c.nation_uid));
        let table = self.nation_table.iter().flatten().map(|n| (n.address, Some(n.name.as_str()), n.uid));
        nations(self.people_nations().chain(competitions).chain(table))
    }

    /// Keeps the list rows in step with `value`, just written to the field `change` names.
    fn note_change(&mut self, change: &Change, value: i64) {
        self.frozen.note(change, value);
        // A new nation: its name and flag, as the rows of its other people have them.
        let nation = (change.field == "nation")
            .then(|| self.nations().into_iter().find(|n| n.address == value as u64))
            .flatten();
        // The rows keep attributes as FM shows them (1–20), for the lists' filters.
        let value = if change.field.starts_with("attribute.") {
            self.session.field(change.entity, &change.field).map_or(value, |field| field.scale.shown(value))
        } else {
            value
        };
        let today = self.session.game_date();
        match change.entity {
            Entity::Player => self.players.update(change.uid, |p| {
                p.note_change(&change.field, value);
                if change.field == "date_of_birth" {
                    p.note_birth(today);
                }
                if let Some(nation) = nation {
                    (p.nation, p.nation_uid) = (Some(nation.name), nation.uid);
                }
            }),
            Entity::Staff => self.staff.update(change.uid, |s| {
                s.note_change(&change.field, value);
                if change.field == "date_of_birth" {
                    s.note_birth(today);
                }
                if let Some(nation) = nation {
                    (s.nation, s.nation_uid) = (Some(nation.name), nation.uid);
                }
            }),
            Entity::Club => self.clubs.update(change.uid, |c| c.note_change(&change.field, value)),
            // The nations list shows only names, which no edit changes.
            Entity::Nation => false,
            Entity::Official => self
                .officials
                .as_mut()
                .is_some_and(|index| index.update(change.uid, |o| o.note_change(&change.field, value, today))),
            Entity::Award => self
                .awards
                .as_mut()
                .is_some_and(|index| index.update(change.uid, |a| a.note_change(&change.field, value))),
            // No row of the list shows what an edit changes.
            Entity::Competition => false,
        };
    }
}

/// A change written to the game this session.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LoggedChange {
    id: usize,
    /// When it was written, in milliseconds since 1970.
    at: u64,
    /// The person's name when it was written.
    name: String,
    #[serde(flatten)]
    change: Change,
    /// When it was undone, if it was.
    undone_at: Option<u64>,
    /// Written to a game FM has since closed or loaded a save into: still listed, but no longer undone.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    earlier_game: bool,
    /// The mass edit it was part of, if any.
    batch: Option<u32>,
    /// For a change a team action made: the action and the team.
    #[serde(skip_serializing_if = "Option::is_none")]
    team: Option<TeamDone>,
    /// For a move to another club, logged as a change of the field `club` from one club UID
    /// to the other: the clubs' names.
    #[serde(skip_serializing_if = "Option::is_none")]
    moved: Option<MovedClubs>,
    /// For a captaincy, logged as a change of the club's `captain` or `vice_captain` from one
    /// player's UID to the other's: the team and the players' names.
    #[serde(skip_serializing_if = "Option::is_none")]
    captaincy: Option<Captaincy>,
    /// For a change to a player's ties: the nations or clubs, and their homegrown rules.
    #[serde(skip_serializing_if = "Option::is_none")]
    tie: Option<TieChange>,
    /// For a change to a player's contract clauses: the clause before and after.
    #[serde(skip_serializing_if = "Option::is_none")]
    clause: Option<ClauseChange>,
    /// For a club's rename, logged as a change of its `name`: its names before and after.
    #[serde(skip_serializing_if = "Option::is_none")]
    renamed: Option<Renamed>,
    /// For a change made by a removal of unhappiness (his mood lifted, his manager no longer disliked; see
    /// `Connection::lift_mood`): the id of the change that ended his reasons to be unhappy. They are undone together
    /// (see `Connection::undo`).
    #[serde(skip)]
    holds: Option<usize>,
    /// For a move, healing, lifting bans, a captaincy, a tie or a clause: what undoing it takes. Other changes write
    /// back `old`. The app is told only of a change nothing undoes, as `permanent: true`.
    #[serde(rename = "permanent", serialize_with = "serialize_permanent", skip_serializing_if = "is_undoable")]
    undo: Option<Undo>,
}

/// Where the change `id` is in `log`, which holds them in the order they were numbered. Undoing a large mass edit looks
/// up tens of thousands of them, so the log is not read through for each.
fn place_of(log: &[LoggedChange], id: usize) -> Option<usize> {
    log.binary_search_by_key(&id, |logged| logged.id).ok()
}

/// The changes that go back with the logged change `id`, in the order they are undone: with a removal of unhappiness
/// what was lifted with it, newest first, and with one of those the removal, then the rest. Only what can still be
/// undone is named.
fn undone_with(log: &[LoggedChange], id: usize) -> Vec<usize> {
    let Some(asked) = log.iter().find(|logged| logged.id == id) else {
        return Vec::new();
    };
    let edit = asked.holds.unwrap_or(id);
    let open = |logged: &&LoggedChange| logged.id != id && logged.undone_at.is_none() && !logged.earlier_game;
    let held = log.iter().rev().filter(|logged| logged.holds == Some(edit));
    log.iter().filter(|logged| logged.id == edit).chain(held).filter(open).map(|logged| logged.id).collect()
}

/// A cancelled offer can no longer be undone through its original Sign row. Keep the history,
/// but retire only that offer's live signing undo; other players, offers and careers are untouched.
/// Says which row it was and what it agreed, for the cancellation to agree again when undone.
fn retire_cancelled_signing(
    log: &mut [LoggedChange],
    player: u32,
    transfer: &FutureTransfer,
) -> Option<(usize, AgreedSigning)> {
    let entry = log.iter_mut().find(|entry| live_signing(entry, player, transfer))?;
    let Some(Undo::SignedLater(agreed)) = entry.undo.replace(Undo::Permanent) else {
        return None;
    };
    Some((entry.id, agreed))
}

/// Whether `entry` is the editor's signing of `player` for a later day, the pending `offer`, made in this game and
/// not undone: the one signing whose cancellation can be undone.
fn live_signing(entry: &LoggedChange, player: u32, transfer: &FutureTransfer) -> bool {
    !entry.earlier_game
        && entry.undone_at.is_none()
        && matches!(&entry.undo, Some(Undo::SignedLater(agreed)) if agreed.matches(player, transfer))
}

/// Whether undoing a change can be tried: all but a [`Undo::Permanent`] one.
fn is_undoable(undo: &Option<Undo>) -> bool {
    !matches!(undo, Some(Undo::Permanent))
}

/// A [`Undo::Permanent`] change's `undo`, as the app is told of it.
fn serialize_permanent<S: serde::Serializer>(_: &Option<Undo>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(true)
}

/// What undoing a change takes when writing back its old value is not enough.
#[derive(Clone)]
enum Undo {
    Move(LoggedMove),
    Heal(Healed),
    /// One injury made longer or shorter, or taken out of the list.
    Injury(InjurySet),
    Lift(Lifted),
    /// Reasons to be unhappy ended today, as the game ends them.
    Concerns(ConcernsEnded),
    Promise(PromiseClosed),
    Cohesion(Cohered),
    Retirement(RetirementSet),
    Tie(RelationSet),
    Rival(RivalPlan),
    Kit(KitPlan),
    Debt(DebtPlan),
    Sponsorship(SponsorshipPlan),
    SponsorshipDeal(SponsorshipDeal),
    ClubLinkDeal(ClubLinkDeal),
    ClubLink(ClubLinkPlan),
    /// A club listed as interested in a player, or taken out: undone by having the game do the other.
    Interest(InterestChange),
    StadiumName(StadiumRenamed),
    /// A club's move to another club's ground: undone by having the game move it back.
    Ground(GroundMove),
    Preference(PreferenceSet),
    Language(LanguageSet),
    Clause(ClauseSet),
    Bonus(BonusSet),
    Captain(CaptainSet),
    Staff(LoggedStaff),
    /// Two board members' swap of seats.
    Board(LoggedBoard),
    /// An injury the game gave: undone by healing it.
    Injured(AddedInjury),
    /// A work permit the game gave or took away: undone by having it take the permit away or give it back.
    Permit(PermitChange),
    /// A club's rename: undone by pointing the club back at the names it had.
    Renamed(ClubRenamed),
    /// A loan the game started: undone by having the game end it, or where it cannot, end today, which the game does
    /// on its next day.
    Loan(StartedLoan),
    /// A loan the game ended: undone by having it start the loan again, until the same day.
    LoanEnded(EndedLoan),
    /// A free agent the game signed: undone by releasing him again.
    Signed(SignedPlayer),
    /// A free agent the game agreed to sign on a later day: undone by having it cancel the signing.
    SignedLater(AgreedSigning),
    /// A signing the editor agreed for a later day, the log's change `signed`, which the game then cancelled: undone
    /// by having it agree the signing again, for the same club and day.
    CancelledSigning {
        signed: usize,
        agreed: AgreedSigning,
    },
    /// A player the game made fully familiar with his team's tactic: undone by putting his familiarity back.
    Tactics(fmlens_core::RaisedTactics),
    /// A change nothing undoes: a transfer the game made, or a cancelled transfer FM Lens did not agree, which only the
    /// clubs' own negotiation agrees again.
    Permanent,
}

/// A member of staff's move or new job as the log keeps it: the writes to undo, and what his list row said before.
#[derive(Clone)]
struct LoggedStaff {
    done: StaffChange,
    club: Option<String>,
    club_uid: Option<u32>,
    team: Option<TeamId>,
    job: Option<u8>,
    /// The Director of Football who took his place, as his list row said.
    displaced: Option<StaffRow>,
}

/// Two board members' swap of seats as the log keeps it: the writes to undo, and what their list rows said before.
#[derive(Clone)]
struct LoggedBoard {
    done: BoardSwap,
    rows: [StaffRow; 2],
}

/// What a member of staff's list row said about his club and job.
#[derive(Clone)]
struct StaffRow {
    uid: u32,
    club: Option<String>,
    club_uid: Option<u32>,
    team: Option<TeamId>,
    job: Option<u8>,
}

/// A tie before and after a change: none before for one added, none after for one taken out.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TieChange {
    from: Option<TieEnd>,
    to: Option<TieEnd>,
}

/// The nation or club of a tie, and its homegrown rule for a training; the person or club of a preference, and its
/// strength; or a language, and its level.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TieEnd {
    name: String,
    rule: Option<u8>,
    /// A preference's strength, or a language's level.
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<i64>,
}

/// A contract clause before and after a change: none before for one added, none after for one taken out.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ClauseChange {
    from: Option<Clause>,
    to: Option<Clause>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Captaincy {
    /// Where the team is in its club's list of teams; 0 is the senior team.
    team: usize,
    /// The team's kind and age limit, to name it by (see `TeamView`).
    kind: u8,
    age_limit: Option<u8>,
    /// Who held the role, and who took it.
    from: Option<String>,
    to: String,
    /// Whether the player who took the role held the other one, which `from` now holds.
    swapped: bool,
}

/// One of a club's teams as its squad screen shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TeamView {
    index: usize,
    /// The game's code for the kind of team: 0 for the first team.
    kind: u8,
    age_limit: Option<u8>,
    captain: Option<u32>,
    vice_captain: Option<u32>,
    players: Vec<SquadRow>,
}

/// A player of a team: his list row and the live values the squad screen shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SquadRow {
    #[serde(flatten)]
    player: PlayerSummary,
    plays_here: bool,
    loan: Option<Loan>,
    condition: u16,
    match_sharpness: u16,
    jadedness: i16,
    morale: u8,
    injuries: usize,
    bans: usize,
    unhappy: bool,
}

/// What a team-wide action does to every player of the team.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum TeamAction {
    /// Heals every current injury.
    Heal,
    /// Lifts every current ban.
    LiftBans,
    /// Morale to the top.
    MaxMorale,
    /// Every reason to be unhappy gone, as the profile's Remove all does for one player.
    RemoveUnhappiness,
    /// Energy and match sharpness to 100%.
    Refresh,
    /// Every attribute to its best: 20, or 1 where lower is better.
    MaxAttributes,
    /// Every player fully familiar with the club, as the game's Max cohesion does. Only players the game
    /// has given a familiarity with the club already are raised.
    MaxCohesion,
    /// Every player fully familiar with the team's tactic, as the game's own editor does it.
    MaxTactics,
    /// Morale to the bottom.
    MinMorale,
    /// Morale, happiness and happiness with playing time to the bottom. No reason to be unhappy is added.
    MinHappiness,
    /// Energy and match sharpness to 0%, and jadedness to its most.
    MinFitness,
    /// Every attribute to its worst: 1, or 20 where lower is better, and current and potential ability to 1.
    MinAttributes,
    /// Every player's familiarity with the club to 0, where the game has given him one.
    MinCohesion,
    /// Every familiarity with a tactic the players hold to 0.
    MinTactics,
}

/// A team action as the log keeps it, for the Changes view to name its changes by.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TeamDone {
    action: TeamAction,
    club: String,
    /// Where the team is in its club's list of teams, and its kind and age limit, to name it by (see `TeamView`).
    team: usize,
    kind: u8,
    age_limit: Option<u8>,
}

/// A club's names before and after a rename, each where it changed.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Renamed {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<NameChange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    short_name: Option<NameChange>,
}

#[derive(Clone, Serialize)]
struct NameChange {
    from: String,
    to: String,
}

#[derive(Clone, Serialize)]
struct MovedClubs {
    /// None for a free agent's signing, before which he had no club.
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    /// None for a release, after which he has no club.
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    /// In a swap, the player who went the other way.
    #[serde(skip_serializing_if = "Option::is_none")]
    with: Option<String>,
    /// The fee the buying club paid the selling one, in pounds, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    fee: Option<i64>,
    /// For a signing the game agreed for a later day, that day, as a number like 20270701.
    #[serde(skip_serializing_if = "Option::is_none")]
    joins: Option<i64>,
}

/// A move as the log keeps it: the writes to undo, and what the list rows of the players it
/// moved said before.
#[derive(Clone)]
struct LoggedMove {
    done: ClubMove,
    rows: Vec<RowBefore>,
    /// What the fee changed, if one was paid.
    paid: Vec<Paid>,
}

/// What a player's list row said about his club and contract end.
#[derive(Clone)]
struct RowBefore {
    uid: u32,
    club: Option<String>,
    club_uid: Option<u32>,
    contract_expires: Option<FmDate>,
}

/// The clubs a loan would end between, and the future fee ending it gives up.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoanEndPreview {
    from: ClubName,
    to: ClubName,
    #[serde(skip_serializing_if = "Option::is_none")]
    future_fee: Option<u32>,
}

/// How a member of staff's move or new job is made.
enum StaffRoute {
    /// By the editor's own writes, which the change log undoes.
    Written(StaffPlan),
    /// By the game's signing, which nothing undoes.
    Signed(StaffSigning),
}

/// The clubs a move is between.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MovePreview {
    /// None for the human manager without a job.
    from: Option<ClubName>,
    to: ClubName,
    /// What the fee does to the two clubs' money, when one is to be paid.
    #[serde(skip_serializing_if = "Option::is_none")]
    fee: Option<FeePlan>,
    /// The name of who makes way at the club: for the human manager's move, its manager, whom the game dismisses; for
    /// a Director of Football's, its director, who takes his place at the club he leaves, or whom the game releases
    /// where the move is `permanent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    displaced: Option<String>,
    /// The game makes the move itself, and nothing undoes it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    permanent: bool,
    /// For a swap of board seats, the job he has and the one he takes, as contract codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    jobs: Option<(u8, u8)>,
}

/// How a move to another club is made: written by FM Lens, or made by the game itself.
enum MoveRoute {
    Write(MovePlan),
    Game(TransferPlan),
}

/// Of the two transfers of a swap, each `(player, club he leaves, club he joins)`, the player whose list row named a club
/// the game no longer has him at: each joins the club the other's row names, which must be the one the other leaves.
fn stale_swap_row(first: (u32, u32, u32), second: (u32, u32, u32)) -> Option<u32> {
    if first.2 != second.1 {
        Some(second.0)
    } else if second.2 != first.1 {
        Some(first.0)
    } else {
        None
    }
}

/// How two players swap clubs: written by FM Lens, or as two transfers the game makes itself, the first player's
/// first.
enum SwapRoute {
    Write(MovePlan),
    Game(TransferPlan, TransferPlan),
}

impl MoveRoute {
    /// The UIDs of the club the player leaves and the club he joins.
    fn clubs(&self) -> (u32, u32) {
        match self {
            MoveRoute::Write(plan) => (plan.from_club, plan.to_club),
            MoveRoute::Game(plan) => (plan.from_club, plan.to_club),
        }
    }
}

#[derive(Serialize)]
struct ClubName {
    uid: u32,
    name: String,
}

/// The filter of the list a mass edit applies to; only the one for its entity is used.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Filters {
    player_filter: Option<PlayerFilter>,
    staff_filter: Option<StaffFilter>,
    club_filter: Option<ClubFilter>,
    /// The player list's "Best for": only the players who play its positions are listed.
    best: Option<BestFor>,
    /// The player a player list is compared with, whom it leaves out.
    left_out: Option<u32>,
}

/// One field of a mass edit and what to do with it.
#[derive(Deserialize)]
struct MassOperation {
    field: String,
    operation: Operation,
}

/// Most players, staff or clubs one mass edit may change.
const MASS_LIMIT: usize = 10_000;

/// What a removal of unhappiness lifts to its most, in the order it is written: morale first, which the game then
/// holds happiness by.
const MOOD_LIFTED: [&str; 3] = ["morale", "contract.happiness", "contract.playing_time_happiness"];

/// Most changes and skipped fields a preview lists; the counts cover all of them.
const PREVIEW_ROWS: usize = 500;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MassPreview {
    /// What `apply_mass_edit` takes to write exactly these changes.
    id: u32,
    /// How many players, staff or clubs the search and filters selected.
    targets: usize,
    /// How many of them already have the values the edit would give them.
    unchanged: usize,
    /// How many values would change, in all.
    changes: usize,
    /// The first changes.
    rows: Vec<Planned>,
    /// How many values are left alone, and the first of them with the reason.
    skipped_count: usize,
    skipped: Vec<Skipped>,
    /// How many it would freeze or unfreeze, when its freeze box was changed.
    freeze: Option<FreezeCount>,
}

/// How many a mass edit freezes (`frozen`) or unfreezes.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct FreezeCount {
    frozen: bool,
    count: usize,
}

/// What a mass edit froze (`frozen`) or unfroze.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FreezeReport {
    frozen: bool,
    count: usize,
    /// How many could not be frozen, and why the first of them was refused.
    failed: usize,
    error: Option<Failure>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MassReport {
    /// Groups the changes in the log; `undo_batch` undoes them together.
    batch: u32,
    applied: usize,
    failed: Vec<MassFailure>,
    /// What it froze or unfroze, when its freeze box was changed.
    freeze: Option<FreezeReport>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MassFailure {
    uid: u32,
    name: String,
    field: String,
    error: Failure,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchUndo {
    undone: usize,
    /// Changes the game has changed since, which were left as they are.
    failed: Vec<BatchUndoFailure>,
    /// What was frozen again (`frozen`) or unfrozen, when the mass edit had unfrozen or frozen it.
    freeze: Option<FreezeCount>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchUndoFailure {
    id: usize,
    error: Failure,
}

/// One value to write, as stored.
#[derive(Deserialize)]
struct FieldEdit {
    field: String,
    expected: i64,
    value: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FailedEdit {
    field: String,
    value: i64,
    error: Failure,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApplyReport {
    applied: Vec<LoggedChange>,
    failed: Vec<FailedEdit>,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}

/// The connected game, and the change log of the one before it while no game is connected (FM was closed or
/// restarted): the next connection lists those changes.
#[derive(Default)]
struct AppState(Mutex<Option<Connection>>, Mutex<Vec<LoggedChange>>);

/// Logs, once each, the holds of frozen values the editor refused, and why. A conflict is not one: the game was
/// working out a day, and the next look puts the value back.
fn log_refused(logged: &mut BTreeSet<String>, target: &Target, err: Option<EditError>) {
    let Some(err) = err.filter(|err| !matches!(err, EditError::Conflict { .. })) else {
        return;
    };
    let line = format!("FM Lens could not hold the {} with id {}: {err}", target.entity, target.uid);
    if logged.insert(line.clone()) {
        eprintln!("{line}");
    }
}

/// Whether a game read again holds the same objects: `players` gives each player read before, at the address he had
/// then and the one he has now if he is still there. Loading a save makes every object afresh; playing on adds some
/// players, removes others and gives a few of those still there a new place (one who becomes a player-coach, say), so
/// nearly all of them must be where they were, and some must be there.
fn same_objects(players: impl IntoIterator<Item = (Target, Option<Target>)>) -> bool {
    let (mut kept, mut moved) = (0_usize, 0_usize);
    for (then, now) in players {
        match now {
            Some(now) if now == then => kept += 1,
            Some(_) => moved += 1,
            None => {}
        }
    }
    // Fewer than one in ten moved.
    kept > 0 && moved * 10 < kept + moved
}

/// The pictures of the user's graphics packs, once the packs have been read.
#[derive(Default)]
struct Graphics(Arc<Mutex<Option<Arc<GraphicsIndex>>>>);

impl Graphics {
    fn index(&self) -> Option<Arc<GraphicsIndex>> {
        self.0.lock().ok()?.clone()
    }
}

/// The pictures built into the game (logos, faces, flags and kits), shown where no pack has one. They are
/// found beside the game's executable, so they are known from the first connection on.
#[derive(Default, Clone)]
struct GamePictures(Arc<GamePicturesState>);

#[derive(Default)]
struct GamePicturesState {
    /// The folder the pictures were opened from, and the pictures.
    opened: Mutex<Option<(PathBuf, Arc<fmlens_gfx::GameGraphics>)>>,
    made: Mutex<MadePictures>,
}

/// The pictures already made, as PNG files.
type MadePictures = HashMap<(fmlens_gfx::Kind, u32), Arc<Vec<u8>>>;

/// The tiles behind the game's one-shade logos: the app's dark and light raised surfaces (`--raised` in App.css).
const LOGO_TILES: fmlens_gfx::Tiles = fmlens_gfx::Tiles { dark: [0x26, 0x2a, 0x39], light: [0xf4, 0xf5, 0xf9] };

/// How many made pictures are kept: past it they are all forgotten, and made again when asked for.
const GAME_PICTURES_KEPT: usize = 1500;

impl GamePictures {
    /// Opens the pictures of the install `game_executable` runs from, unless they are open already. An install
    /// without them, or with pictures in a format this app does not know, leaves the packs as the only pictures.
    fn open_for(&self, game_executable: &Path) {
        let Some(folder) = fmlens_gfx::addr_data_for(game_executable) else {
            return;
        };
        let Ok(mut opened) = self.0.opened.lock() else {
            return;
        };
        if opened.as_ref().is_some_and(|(open, _)| *open == folder) {
            return;
        }
        match fmlens_gfx::GameGraphics::open(&folder) {
            Ok(pictures) => {
                *opened = Some((folder, Arc::new(pictures)));
                if let Ok(mut made) = self.0.made.lock() {
                    made.clear();
                }
            }
            Err(err) => eprintln!("FM Lens could not read the game's own pictures: {err}"),
        }
    }

    fn pictures(&self) -> Option<Arc<fmlens_gfx::GameGraphics>> {
        self.0.opened.lock().ok()?.as_ref().map(|(_, pictures)| pictures.clone())
    }

    /// Whether the game has this picture: nothing is decoded.
    fn has(&self, picture: Picture, id: u32) -> bool {
        self.pictures().is_some_and(|pictures| pictures.has(game_kind(picture), id))
    }

    /// The game's picture as a PNG file, no bigger than the app shows it; None where the game has none or it
    /// cannot be read.
    fn png(&self, picture: Picture, id: u32) -> Option<Arc<Vec<u8>>> {
        let kind = game_kind(picture);
        if let Some(png) = self.0.made.lock().ok()?.get(&(kind, id)) {
            return Some(png.clone());
        }
        let (pictures, side) = (self.pictures()?, game_picture_side(picture));
        let made = match picture {
            Picture::ClubLogo | Picture::CompetitionLogo => pictures.logo_png(kind, id, side, LOGO_TILES),
            _ => pictures.png(kind, id, side),
        };
        let png = Arc::new(made.ok()??);
        let mut made = self.0.made.lock().ok()?;
        if made.len() >= GAME_PICTURES_KEPT {
            made.clear();
        }
        made.insert((kind, id), png.clone());
        Some(png)
    }
}

/// The game's family of pictures a picture of the packs belongs to.
fn game_kind(picture: Picture) -> fmlens_gfx::Kind {
    match picture {
        Picture::ClubLogo => fmlens_gfx::Kind::Club,
        Picture::Face => fmlens_gfx::Kind::Face,
        Picture::Flag => fmlens_gfx::Kind::Flag,
        Picture::CompetitionLogo => fmlens_gfx::Kind::Competition,
        Picture::HomeKit => fmlens_gfx::Kind::KitHome,
        Picture::AwayKit => fmlens_gfx::Kind::KitAway,
        Picture::ThirdKit => fmlens_gfx::Kind::KitThird,
    }
}

/// The longer side a picture of the game is cut down to, in pixels: about three times the biggest box the app
/// shows it in, so it stays sharp on a dense screen.
fn game_picture_side(picture: Picture) -> u32 {
    match picture {
        Picture::ClubLogo | Picture::CompetitionLogo => 160,
        Picture::Face => 192,
        Picture::Flag => 96,
        Picture::HomeKit | Picture::AwayKit | Picture::ThirdKit => 256,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GraphicsInfo {
    /// Where the packs are looked for.
    root: Option<String>,
    /// False while the packs are still being read.
    ready: bool,
    counts: GraphicsCounts,
}

/// Where the graphics packs are and how many pictures they hold.
#[tauri::command]
fn graphics_info(graphics: State<'_, Graphics>) -> GraphicsInfo {
    match graphics.index() {
        Some(index) => GraphicsInfo {
            root: Some(index.root().display().to_string()).filter(|root| !root.is_empty()),
            ready: true,
            counts: index.counts(),
        },
        None => GraphicsInfo { root: None, ready: false, counts: GraphicsCounts::default() },
    }
}

/// The kits of the club with `uid` the graphics packs or the game have: "home", "away" and "third", in that order.
#[tauri::command]
fn club_kits(graphics: State<'_, Graphics>, game: State<'_, GamePictures>, uid: u32) -> Vec<&'static str> {
    let index = graphics.index();
    [(Picture::HomeKit, "home"), (Picture::AwayKit, "away"), (Picture::ThirdKit, "third")]
        .into_iter()
        .filter(|&(picture, _)| {
            index.as_ref().is_some_and(|index| index.file(picture, uid).is_some()) || game.has(picture, uid)
        })
        .map(|(_, kind)| kind)
        .collect()
}

/// Whether this copy of the app can update itself from FM Lens's own releases (the updater's endpoint in
/// tauri.conf.json): download a new version, check its signature and put it in place. The macOS app run from its
/// bundle, unless macOS runs it from a read-only copy, as it does an app opened where it was downloaded (App
/// Translocation), and the Windows app its installer put in place, which leaves its uninstaller beside it. A
/// development build, and a bare FM Lens.exe, open the website's download page instead.
#[tauri::command]
fn can_self_update() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    if cfg!(debug_assertions) {
        false
    } else if cfg!(target_os = "macos") {
        app_bundle(&exe).is_some_and(|bundle| !bundle.to_string_lossy().contains("/AppTranslocation/"))
    } else {
        cfg!(windows) && exe.with_file_name("uninstall.exe").is_file()
    }
}

/// Whether this is a debug build. The colophon tags it DEBUG, so that it is never taken for a release: it cannot update
/// itself (see `can_self_update`).
#[tauri::command]
fn debug_build() -> bool {
    cfg!(debug_assertions)
}

/// The system the app runs on, for a problem report (see report.ts): "macOS 27.2, Apple Silicon" or "Windows 11 Pro
/// 24H2 (26100), x64". When the system's version cannot be read, its name and the processor's.
#[tauri::command]
fn system_version() -> String {
    let processor = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "Apple Silicon",
        ("macos", "x86_64") => "Intel",
        (_, "x86_64") => "x64",
        (_, "aarch64") => "Arm64",
        (_, other) => other,
    };
    #[cfg(windows)]
    let system = windows_version();
    #[cfg(not(windows))]
    let system = macos_version().map(|version| format!("macOS {version}"));
    match system {
        Some(system) => format!("{system}, {processor}"),
        None => format!("{}, {processor}", std::env::consts::OS),
    }
}

/// Windows's edition, release and build, "Windows 11 Pro 24H2 (26100)", from the registry.
#[cfg(windows)]
fn windows_version() -> Option<String> {
    let name = windows_version_text("ProductName")?;
    let build = windows_version_text("CurrentBuildNumber")?;
    // Windows 11 still names itself Windows 10 there; its builds start at 22000.
    let name = match name.strip_prefix("Windows 10") {
        Some(edition) if build.parse::<u32>().is_ok_and(|number| number >= 22000) => format!("Windows 11{edition}"),
        _ => name,
    };
    Some(match windows_version_text("DisplayVersion") {
        Some(release) => format!("{name} {release} ({build})"),
        None => format!("{name} ({build})"),
    })
}

/// The text `value` of `HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows NT\CurrentVersion`; none when it is missing,
/// empty or longer than 255 characters.
#[cfg(windows)]
fn windows_version_text(value: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    let wide = |text: &str| text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = wide(value);
    let mut text = [0u16; 256];
    let mut bytes = std::mem::size_of_val(&text) as u32;
    // SAFETY: both names end in a nul, and `bytes` is the size of `text`, which RegGetValueW writes no further than.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            text.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let length = (bytes as usize / 2).min(text.len());
    let text = String::from_utf16_lossy(&text[..length]);
    let text = text.trim_end_matches('\0').trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// macOS's version, "27.2", from the file macOS keeps it in.
#[cfg(not(windows))]
fn macos_version() -> Option<String> {
    let plist = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
    let (_, after) = plist.split_once("<key>ProductVersion</key>")?;
    let (_, value) = after.split_once("<string>")?;
    let (version, _) = value.split_once("</string>")?;
    Some(version.trim().to_owned())
}

/// The macOS app bundle the executable `exe` is in (`FM Lens.app/Contents/MacOS/FM Lens`); none for a
/// development build, which runs from the target folder.
fn app_bundle(exe: &Path) -> Option<&Path> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    let inside = macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && bundle.extension()? == "app";
    inside.then_some(bundle)
}

/// Serves `fmgfx` requests such as `/club/728`, `/kit-home/728`, `/face/7458500` or `/flag/765`: the picture of
/// the graphics packs, or else the game's own; anything unknown or missing is a 404.
fn picture_response(graphics: &Graphics, game: &GamePictures, path: &str) -> tauri::http::Response<Vec<u8>> {
    // The window's own origin differs from fmgfx's, so let it read the answers, not only show them.
    let not_found = || {
        tauri::http::Response::builder()
            .status(404)
            .header("Access-Control-Allow-Origin", "*")
            .body(Vec::new())
            .expect("a plain response")
    };
    let mut parts = path.trim_matches('/').split('/');
    let picture = match parts.next() {
        Some("club") => Picture::ClubLogo,
        Some("face") => Picture::Face,
        Some("flag") => Picture::Flag,
        Some("competition") => Picture::CompetitionLogo,
        Some("kit-home") => Picture::HomeKit,
        Some("kit-away") => Picture::AwayKit,
        Some("kit-third") => Picture::ThirdKit,
        _ => return not_found(),
    };
    let Some(id) = parts.next().and_then(|id| id.parse().ok()) else {
        return not_found();
    };
    let index = graphics.index();
    let packed = index.as_ref().and_then(|index| index.file(picture, id)).and_then(|file| {
        let png = file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
        std::fs::read(file).ok().map(|bytes| (bytes, png))
    });
    let Some((bytes, png)) = packed.or_else(|| game.png(picture, id).map(|png| (png.to_vec(), true))) else {
        return not_found();
    };
    tauri::http::Response::builder()
        .header("Content-Type", if png { "image/png" } else { "image/jpeg" })
        .header("Cache-Control", "max-age=3600")
        .header("Access-Control-Allow-Origin", "*")
        .body(bytes)
        .expect("a picture response")
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Detection {
    elevated: bool,
    games: Vec<DetectedGame>,
    /// macOS: whether the game loads the bridge, without which the app cannot reach it.
    bridge: Option<bridge::BridgeInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DetectedGame {
    pid: u32,
    info: Option<GameInfo>,
    plugin_loaded: bool,
    error: Option<Failure>,
}

/// Who the user manages in the loaded career: what FM names a save after by default.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Career {
    uid: u32,
    manager: String,
    club: Option<String>,
    club_uid: Option<u32>,
    /// The loaded save's name as FM lists it, read when the career is asked for (`Connection::career_now`); none
    /// where the build does not place it.
    save_name: Option<String>,
    /// What tells this career from another (`save_of`), whatever its save is named: what the app keeps its notes on
    /// a career under.
    key: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConnectionInfo {
    game: GameInfo,
    profile: Option<String>,
    /// The game plugin's fingerprint as one word (`PluginFingerprint::id`), for the usage counts.
    plugin: String,
    arrays: EntityArrays,
    players: usize,
    staff: usize,
    clubs: usize,
    game_date: Option<FmDate>,
    load_ms: u128,
    /// Whether this is a writable, fingerprinted connection to the current career.
    editable: bool,
    /// Whether the system let the app open the game for writing.
    writable: bool,
    /// Whether the editor has a profile for this build of the game: one it was checked with.
    known_build: bool,
    /// What the checks the editor makes before it writes found on this game.
    health: Health,
    /// The human manager and club of the loaded career.
    career: Option<Career>,
    /// The edits the game can make itself on this build, through the bridge.
    game_actions: GameActions,
    /// Only from `connect`: what it froze again of what was frozen in this save before, when there was any.
    #[serde(skip_serializing_if = "Option::is_none")]
    refrozen: Option<Refrozen>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ReloadInfo {
    editable: bool,
    writable: bool,
    known_build: bool,
    players: usize,
    staff: usize,
    clubs: usize,
    game_date: Option<FmDate>,
    /// The checks, run again with the game as it is now.
    health: Health,
    /// The human manager and club of the career loaded now.
    career: Option<Career>,
    /// Whether the game read is the one read before: no save loaded and no FM restart since.
    same_game: bool,
    /// Only when the game has loaded another save since: what was frozen in that one before and is frozen again,
    /// when there was any. What was frozen in the save before is not held in this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    refrozen: Option<Refrozen>,
}

/// One page of search results.
#[derive(Serialize)]
struct Page<T> {
    total: usize,
    rows: Vec<T>,
}

/// Searches `index`, keeps the hits `keep` accepts and returns at most `limit` of them.
fn page<T: Listed + Clone>(
    index: &SearchIndex<T>,
    query: &str,
    limit: usize,
    offset: usize,
    keep: impl Fn(&T) -> bool,
    sort: impl FnOnce(&mut Vec<&T>),
) -> Page<T> {
    let mut hits = index.search(query);
    hits.retain(|item| keep(item));
    sort(&mut hits);
    Page { total: hits.len(), rows: hits.into_iter().skip(offset).take(limit.min(200)).cloned().collect() }
}

/// A row of a list and, where the list is ranked for something, how well it fits.
#[derive(Serialize)]
struct Ranked<T> {
    #[serde(flatten)]
    row: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    fit: Option<Fit>,
}

/// The best fit at your club for what a list is ranked for: what the fits of the list are read against.
#[derive(Serialize)]
struct Yours {
    uid: u32,
    name: String,
    score: f32,
}

/// One page of a list that can be ranked.
#[derive(Serialize)]
struct RankedPage<T> {
    total: usize,
    rows: Vec<Ranked<T>>,
    /// Only while the list is ranked and someone at your club fits.
    #[serde(skip_serializing_if = "Option::is_none")]
    yours: Option<Yours>,
}

/// A page as [`page`] makes it, each row with its `fit`; `yours` is left to the command (see [`best_of`]).
fn ranked_page<T: Listed + Clone>(
    index: &SearchIndex<T>,
    query: &str,
    limit: usize,
    offset: usize,
    keep: impl Fn(&T) -> bool,
    sort: impl FnOnce(&mut Vec<&T>),
    fit: impl Fn(&T) -> Option<Fit>,
) -> RankedPage<T> {
    let mut hits = index.search(query);
    hits.retain(|item| keep(item));
    sort(&mut hits);
    let rows = hits.iter().skip(offset).take(limit.min(200)).map(|&row| Ranked { row: row.clone(), fit: fit(row) });
    RankedPage { total: hits.len(), rows: rows.collect(), yours: None }
}

/// The best fit among all that `index` holds that are `own`, whatever a search and its filters keep.
fn best_of<T: Listed>(
    index: &SearchIndex<T>,
    fit: impl Fn(&T) -> Option<Fit>,
    own: impl Fn(&T) -> bool,
) -> Option<Yours> {
    index
        .iter()
        .filter(|item| own(item))
        .filter_map(|item| Some((item, fit(item)?.score)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(item, score)| Yours { uid: item.uid(), name: item.display_name().to_owned(), score })
}

/// Sorts `hits` by their `fit`, the best first and those with none last; equal fits stay as the search found them.
fn best_first<T>(hits: &mut [&T], fit: impl Fn(&T) -> Option<Fit>) {
    hits.sort_by_cached_key(|&item| std::cmp::Reverse(fit(item).map_or(-1, |fit| (fit.score * 1000.0) as i32)));
}

/// The sort of a page: by the column `order` names, or as the search found the rows (best first) without one.
fn by_column<S: SortColumn>(order: Option<Order<S>>) -> impl FnOnce(&mut Vec<&S::Row>) {
    move |hits| {
        if let Some(order) = order {
            sort_rows(hits, order);
        }
    }
}

/// What a command reports when it fails: a code the window says in its own language, the
/// values the message names, and the message in English for a code the window does not know.
#[derive(Debug, Clone, Serialize)]
struct Failure {
    code: &'static str,
    params: BTreeMap<&'static str, String>,
    message: String,
}

impl Failure {
    /// A failure of the app's own, rather than of the game or of an edit.
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self { code, params: BTreeMap::new(), message: message.into() }
    }

    fn with(mut self, name: &'static str, value: impl ToString) -> Self {
        self.params.insert(name, value.to_string());
        self
    }

    fn coded(err: &impl Coded) -> Self {
        Self { code: err.code(), params: err.params().into_iter().collect(), message: err.to_string() }
    }
}

macro_rules! coded_failures {
    ($($error:ty),*) => {$(
        impl From<$error> for Failure {
            fn from(err: $error) -> Self {
                Failure::coded(&err)
            }
        }
    )*};
}

coded_failures!(EditError, MoveError, SessionError, fmlens_mem::Error);

impl<T> From<std::sync::PoisonError<T>> for Failure {
    fn from(err: std::sync::PoisonError<T>) -> Self {
        Failure::new("app.internal", err.to_string())
    }
}

impl From<tauri::Error> for Failure {
    fn from(err: tauri::Error) -> Self {
        Failure::new("app.internal", err.to_string())
    }
}

fn not_connected() -> Failure {
    Failure::new("app.notConnected", "Not connected to the game")
}

/// The game is running but no career is loaded in it (FM's main menu, say): nothing to read or edit yet.
fn no_career() -> Failure {
    Failure::new("session.noCareer", "No career is loaded in FM27. Load a save, then connect.")
}

/// No player, member of staff or club with `uid` in the lists read from the game.
fn not_found(entity: Entity, uid: u32) -> Failure {
    Failure::new("app.notFound", format!("No {entity} with id {uid}")).with("entity", entity).with("uid", uid)
}

/// A profile could not be read whole, as the game changed it meanwhile.
fn data_changed() -> Failure {
    Failure::new("app.dataChanged", "This data has changed in the game; reload and try again.")
}

/// Lists running Football Manager processes and whether they can be opened for reading.
#[tauri::command]
async fn detect_game(app: tauri::AppHandle) -> Result<Detection, Failure> {
    let running = find_processes(GAME_EXE)?;
    let games = running.into_iter().map(|entry| inspect(entry.pid)).collect();
    Ok(Detection { elevated: is_current_process_elevated(), games, bridge: bridge::status(&app) })
}

fn inspect(pid: u32) -> DetectedGame {
    let result = Process::open_read(pid).and_then(|process| {
        let info = GameInfo::inspect(&process)?;
        let plugin_loaded = list_modules(&process)?.iter().any(|m| m.name.eq_ignore_ascii_case(GAME_PLUGIN));
        Ok((info, plugin_loaded))
    });
    match result {
        Ok((info, plugin_loaded)) => DetectedGame { pid, info: Some(info), plugin_loaded, error: None },
        Err(err) => DetectedGame { pid, info: None, plugin_loaded: false, error: Some(err.into()) },
    }
}

/// Inspect with read access first. Unknown builds and read-only binaries remain usable
/// for scouting; only a fingerprinted build can acquire a writable handle.
fn connect_session(pid: u32) -> Result<Session, Failure> {
    let mut session = Session::connect(Process::open_read(pid)?, ArraySource::ProfileFirst)?;
    if session.known_build()
        && let Ok(process) = Process::open_read_write(pid)
    {
        session.process = process;
    }
    Ok(session)
}

/// Reads every player, member of staff and club, with editing only on a known build.
#[tauri::command]
async fn connect(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    histories: State<'_, Histories>,
    pictures: State<'_, GamePictures>,
) -> Result<ConnectionInfo, Failure> {
    let started = Instant::now();
    let path = file.0.clone();
    let pictures = pictures.inner().clone();
    let (mut connection, refrozen) = tauri::async_runtime::spawn_blocking(move || -> Result<_, Failure> {
        let pid = find_game(None)?;
        let mut connection = Connection::load(connect_session(pid)?)?;
        // Before the lists are shown, so that their first pictures are not asked for too early.
        pictures.open_for(&connection.session.game.exe_path);
        // Without a human manager the lists are not a career the user can recognise or should edit.
        if connection.career.is_none() {
            return Err(no_career());
        }
        let refrozen = connection.restore_frozen(path.as_deref());
        Ok((connection, refrozen))
    })
    .await??;

    // The changes of the connection before: undone still in the same game, only listed from another.
    let mut guard = state.0.lock()?;
    let (log, same_game) = match guard.take() {
        Some(before) => {
            let same_game = connection.same_game_as(&before);
            (before.log, same_game)
        }
        None => (std::mem::take(&mut *state.1.lock()?), false),
    };
    connection.carry_log(log, same_game);
    let mut info = connection.info(started.elapsed().as_millis());
    info.refrozen = (!refrozen.is_empty()).then_some(refrozen);
    histories.record(&connection);
    *guard = Some(connection);
    Ok(info)
}

/// The connection made before, if the app is still attached, without reading the game
/// again: lets the window pick it up after a reload (e.g. to change the language) with
/// the lists and the change log as they were. Once the game it was made to has quit (e.g.
/// FM was restarted), drops it and says so; the next connection lists its changes.
#[tauri::command]
fn current_connection(state: State<'_, AppState>) -> Result<Option<ConnectionInfo>, Failure> {
    let mut guard = state.0.lock()?;
    if let Some(connection) = guard.as_ref()
        && let Err(quit @ SessionError::NoSuchProcess(_)) = find_game(Some(connection.session.process.pid()))
    {
        if let Some(gone) = guard.take() {
            *state.1.lock()? = gone.log;
        }
        return Err(quit.into());
    }
    Ok(guard.as_ref().map(|connection| connection.info(0)))
}

/// Kept for older clients; never allows an unknown fingerprint to bypass the guard.
#[tauri::command]
fn allow_editing(state: State<'_, AppState>) -> Result<ConnectionInfo, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if !connection.session.process.can_write() {
        return Err(Failure::new("memory.readOnly", "This build cannot write to the game."));
    }
    if !connection.session.known_build() {
        return Err(Failure::new("memory.unknownBuild", "This game build has not been validated for editing."));
    }
    Ok(connection.info(0))
}

/// Reads again the game of the process `pid`, as connecting does.
fn load_again(pid: u32) -> Result<Connection, Failure> {
    // A game that has quit says so plainly, rather than as whatever opening its process gives.
    let pid = find_game(Some(pid))?;
    // Loading a different career replaces the arrays and cached class identities.
    let connection = Connection::load(connect_session(pid)?)?;
    if connection.career.is_none() {
        return Err(no_career());
    }
    Ok(connection)
}

/// Reads the game again once FM has changed its lists: moved them, which stops every write, e.g. on loading another
/// save, or added players to them where they are, as a youth intake does. So that the lists follow the game and what
/// is frozen stays held. As Reload does, without waiting for the window, which is told as it is of a Reload. Left
/// alone when the connection was read again or let go meanwhile.
fn read_again_once_changed(app: &tauri::AppHandle, pid: u32) -> Result<(), Failure> {
    let path = app.state::<FrozenFile>().0.clone();
    let mut connection = load_again(pid)?;
    let state = app.state::<AppState>();
    let mut guard = state.0.lock()?;
    let Some(old) =
        guard.as_mut().filter(|old| old.session.process.pid() == pid && old.session.changed_lists().is_some())
    else {
        return Ok(());
    };
    let (refrozen, same_game) = connection.take_frozen(old, path.as_deref());
    connection.carry_log(std::mem::take(&mut old.log), same_game);
    eprintln!("FM Lens read the game again after FM changed its lists (same game: {same_game}).");
    connection.hold_frozen();
    let info = connection.reload_info(refrozen, same_game);
    app.state::<Histories>().record(&connection);
    *guard = Some(connection);
    drop(guard);
    if let Err(err) = app.emit(READ_AGAIN_EVENT, info) {
        eprintln!("FM Lens could not tell the window the game was read again: {err}");
    }
    Ok(())
}

/// Reads everything again, e.g. after the game has moved on. Drops the connection when that fails. What is frozen
/// stays frozen, unless the game has loaded another save: then what was frozen in that one before is frozen instead.
#[tauri::command]
async fn reload(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    histories: State<'_, Histories>,
) -> Result<ReloadInfo, Failure> {
    let mut old = state.0.lock()?.take().ok_or_else(not_connected)?;
    // Kept apart while the game is read, so that a reload that fails loses no change.
    let log = std::mem::take(&mut old.log);
    let path = file.0.clone();
    let loaded = tauri::async_runtime::spawn_blocking(move || -> Result<_, Failure> {
        let mut connection = load_again(old.session.process.pid())?;
        let (refrozen, same_game) = connection.take_frozen(&mut old, path.as_deref());
        Ok((connection, refrozen, same_game))
    })
    .await
    .map_err(Failure::from)
    .and_then(|loaded| loaded);
    let (mut connection, refrozen, same_game) = match loaded {
        Ok(loaded) => loaded,
        Err(err) => {
            // The connection is dropped; the next one lists its changes.
            *state.1.lock()? = log;
            return Err(err);
        }
    };
    // Old addresses must never be used to undo changes in another game: there they are only listed.
    connection.carry_log(log, same_game);
    let info = connection.reload_info(refrozen, same_game);
    histories.record(&connection);
    *state.0.lock()? = Some(connection);
    Ok(info)
}

/// A row of the player list: the player, the attributes the list was asked to show beside him, and his scores.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayerRow {
    #[serde(flatten)]
    player: fmlens_core::PlayerSummary,
    /// As FM shows them (1–20), by key; an attribute the layout does not place is left out.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    attribute_values: BTreeMap<String, u8>,
    #[serde(flatten)]
    scores: Scores,
}

/// The most attribute columns a page of players carries.
const MOST_ATTRIBUTE_COLUMNS: usize = 12;

/// The most roles a player list rates its players in at once.
const MOST_ROLE_COLUMNS: usize = 6;

/// Whether the player list shows `p`: he matches the filter, plays a position of "Best for", and is not the player
/// the list is compared with. A mass edit or a template of the list changes the same players.
fn player_listed(p: &PlayerSummary, filter: &PlayerFilter, best: &BestFor, left_out: Option<u32>) -> bool {
    Some(p.uid) != left_out && filter.matches(p) && best.plays(p)
}

/// How like the player of `similar` each player is, for a list compared with him.
fn likeness_to(connection: &Connection, similar: Option<SimilarTo>) -> Result<Option<Likeness>, Failure> {
    let Some(similar) = similar else { return Ok(None) };
    let target = connection.players.get(similar.uid).ok_or_else(|| not_found(Entity::Player, similar.uid))?;
    Ok(Some(Likeness::new(&target.scouted(), similar.peak)))
}

/// Puts the player list's `hits` in the order it shows them: `order` when one is asked for, else the most alike first
/// while it is compared, or the best fit first while `best` ranks it.
fn sort_listed(hits: &mut [&PlayerSummary], order: Option<PlayerOrder>, likeness: Option<&Likeness>, best: &BestFor) {
    match (order, likeness) {
        (Some(order), Some(likeness)) if order.by == PlayerSort::Similarity => {
            sort_by_likeness(hits, likeness, order.ascending)
        }
        (Some(order), _) => sort_players(hits, order),
        (None, Some(likeness)) => sort_by_likeness(hits, likeness, false),
        (None, None) if best.ranks() => best_first(hits, |p| best.player(p)),
        (None, None) => {}
    }
}

/// Players matching `query`, highest current ability first; at most `limit` rows. With `best`, only those who play
/// its positions, each with their fit, and the best fit first unless `order` asks otherwise; and the best fit among
/// your club's players who play them. `attributes` are the keys of the attributes to send with each row, for the
/// list's attribute columns. Each row carries his rating in `roles` and, with `similar`, how like that player he is:
/// the player himself is left out, and the most alike come first unless `order` asks otherwise.
// The window names each argument, so they stay arguments.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
fn search_players(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<PlayerFilter>,
    order: Option<PlayerOrder>,
    best: Option<BestFor>,
    attributes: Option<Vec<String>>,
    similar: Option<SimilarTo>,
    roles: Option<Vec<String>>,
) -> Result<RankedPage<PlayerRow>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let best = best.unwrap_or_default();
    let likeness = likeness_to(connection, similar)?;
    let left_out = similar.map(|similar| similar.uid);
    let yours = best_of(
        &connection.players,
        |p| best.player(p),
        |p| best.plays(p) && p.club_uid.is_some_and(|club| connection.human_clubs.contains(&club)),
    );
    let found = ranked_page(
        &connection.players,
        &query,
        limit,
        offset.unwrap_or(0),
        |p| player_listed(p, &filter, &best, left_out),
        |hits| sort_listed(hits, order, likeness.as_ref(), &best),
        |p| best.player(p),
    );
    let columns: Vec<(String, usize)> = attributes
        .unwrap_or_default()
        .into_iter()
        .filter_map(|key| fmlens_core::player_attribute(&key).map(|place| (key, place)))
        .take(MOST_ATTRIBUTE_COLUMNS)
        .collect();
    let mut roles = roles.unwrap_or_default();
    roles.truncate(MOST_ROLE_COLUMNS);
    let rows = found
        .rows
        .into_iter()
        .map(|Ranked { row: player, fit }| {
            let attribute_values = columns
                .iter()
                .filter_map(|(key, place)| {
                    player.attributes.get(*place).filter(|&&value| value > 0).map(|&value| (key.clone(), value))
                })
                .collect();
            let scores = scores(&player, &roles, likeness.as_ref(), None);
            Ranked { row: PlayerRow { player, attribute_values, scores }, fit }
        })
        .collect();
    Ok(RankedPage { total: found.total, rows, yours })
}

/// Staff matching `query`, the human manager first, then by current ability, or in `order`; at most `limit` rows.
/// With `best`, each with their fit, and the best fit first unless `order` asks otherwise; and the best fit among
/// your club's staff.
#[tauri::command]
fn search_staff(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<StaffFilter>,
    order: Option<Order<StaffSort>>,
    best: Option<BestFor>,
) -> Result<RankedPage<fmlens_core::StaffSummary>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let best = best.unwrap_or_default();
    // You are not your own staff, and the board is not ranked.
    let yours = best_of(
        &connection.staff,
        |s| best.staff(s),
        |s| {
            !s.is_human
                && !fmlens_core::board_job(s.job)
                && s.club_uid.is_some_and(|club| connection.human_clubs.contains(&club))
        },
    );
    // A search by name or ID finds the board too, so a seat can be swapped.
    let searched = !query.trim().is_empty();
    let page = ranked_page(
        &connection.staff,
        &query,
        limit,
        offset.unwrap_or(0),
        |s| filter.matches(s) && (!best.ranks() || filter.job.is_some() || searched || !fmlens_core::board_job(s.job)),
        |hits| match order {
            Some(order) => sort_rows(hits, order),
            None if best.ranks() => best_first(hits, |s| best.staff(s)),
            None => {}
        },
        |s| best.staff(s),
    );
    Ok(RankedPage { yours, ..page })
}

/// The person a list of clubs is picked for.
#[derive(Debug, Clone, Copy, Deserialize)]
struct PickedFor {
    uid: u32,
    staff: bool,
}

/// Whether the clubs of the women's game come first in a list picked for a person at a women's club (or managing a
/// women's national team) and `women` says so; the men's come first for everyone else, a person with no club included.
fn own_side_first(hits: &mut [&fmlens_core::ClubSummary], women: bool) {
    // A stable sort: each side stays in the order it was found in, highest reputation first.
    hits.sort_by_key(|club| club.women != women);
}

/// The clubs you manage (`yours`) first in a list picked for a person, but for the club that person is `at`.
fn your_clubs_first(hits: &mut [&fmlens_core::ClubSummary], yours: &[u32], at: Option<u32>) {
    // A stable sort: the rest stay in the order they were in.
    hits.sort_by_key(|club| !yours.contains(&club.uid) || Some(club.uid) == at);
}

/// Clubs matching `query`, highest reputation first, or in `order`; at most `limit` rows. With `picked_for`, a
/// picker's list for that person: the clubs you manage first, then the clubs of their own side of the game (men's or
/// women's) before the others.
#[tauri::command]
fn search_clubs(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<ClubFilter>,
    order: Option<Order<ClubSort>>,
    picked_for: Option<PickedFor>,
) -> Result<Page<fmlens_core::ClubSummary>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    // The club the person is at, and whether theirs is the women's game.
    let picked = picked_for.map(|person| {
        let (club, national) = if person.staff {
            let member = connection.staff.get(person.uid);
            (member.and_then(|s| s.club_uid), member.and_then(|s| s.national.as_ref()).map(|job| job.women))
        } else {
            (connection.players.get(person.uid).and_then(|p| p.club_uid), None)
        };
        (club, club.and_then(|uid| connection.clubs.get(uid)).map(|club| club.women).or(national).unwrap_or(false))
    });
    Ok(page(
        &connection.clubs,
        &query,
        limit,
        offset.unwrap_or(0),
        |c| filter.matches(c),
        |hits| {
            by_column(order)(hits);
            if let Some((at, women)) = picked {
                own_side_first(hits, women);
                your_clubs_first(hits, &connection.human_clubs, at);
            }
        },
    ))
}

/// Writes the players the list shows for `query`, `filter`, `best` and `similar`, in its order, to a new file in the
/// exports folder as `format`: what their profiles hold, with the in-game date in the file and in its name
/// ("players-2027-01-02.csv"; a second export that day "players-2027-01-02-2.csv"). Only reads memory.
// The window names each argument, so they stay arguments.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn export_players(
    app: tauri::AppHandle,
    query: String,
    filter: Option<PlayerFilter>,
    order: Option<PlayerOrder>,
    best: Option<BestFor>,
    similar: Option<SimilarTo>,
    format: ExportFormat,
) -> Result<ExportReport, Failure> {
    tauri::async_runtime::spawn_blocking(move || -> Result<ExportReport, Failure> {
        let folder = app.state::<ExportsFolder>().0.clone();
        let folder = folder.ok_or_else(|| Failure::new("export.noFolder", "There is no folder to export to."))?;
        let failed = |err: std::io::Error| write_failure(&folder, err);
        let state = app.state::<AppState>();
        let guard = state.0.lock()?;
        let connection = guard.as_ref().ok_or_else(not_connected)?;
        let filter = filter.unwrap_or_default();
        let best = best.unwrap_or_default();
        let likeness = likeness_to(connection, similar)?;
        let left_out = similar.map(|similar| similar.uid);
        let mut hits = connection.players.search(&query);
        hits.retain(|player| player_listed(player, &filter, &best, left_out));
        sort_listed(&mut hits, order, likeness.as_ref(), &best);
        let header = ExportHeader {
            writer: format!("FM Lens {}", app.package_info().version),
            game: connection.session.game.name(),
            game_date: connection.session.game_date(),
        };
        std::fs::create_dir_all(&folder).map_err(failed)?;
        let (path, file) = new_export_file(&folder, header.game_date, format.extension()).map_err(failed)?;
        let mut out = std::io::BufWriter::new(file);
        let exported = connection.session.export_players(&hits, format, &header, &mut out).map_err(failed)?;
        std::io::Write::flush(&mut out).map_err(failed)?;
        let file = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(ExportReport { path, file, folder, players: exported.players, skipped: exported.skipped })
    })
    .await?
}

/// Why a file could not be written to the exports `folder`. macOS may ask the user before an app first writes to the
/// Documents folder (see Info.plist), and Windows Security's Controlled folder access may block it: a no is said as
/// such, with where to change it.
fn write_failure(folder: &Path, err: std::io::Error) -> Failure {
    let refused = match err.kind() {
        std::io::ErrorKind::PermissionDenied if cfg!(target_os = "macos") => Some("export.notAllowed"),
        std::io::ErrorKind::PermissionDenied if cfg!(windows) => Some("export.blocked"),
        _ => None,
    };
    match refused {
        Some(code) => Failure::new(code, format!("FM Lens may not write to {}: {err}", folder.display()))
            .with("folder", folder.display()),
        None => Failure::new("export.failed", err.to_string()).with("reason", err),
    }
}

/// A new file for an export in `folder`, named after the in-game date: the first of "players-2027-01-02.json",
/// "players-2027-01-02-2.json", ... that is not there yet.
fn new_export_file(folder: &Path, date: Option<FmDate>, extension: &str) -> std::io::Result<(PathBuf, std::fs::File)> {
    let stem = date.map_or_else(
        || "players".to_owned(),
        |date| format!("players-{:04}-{:02}-{:02}", date.year, date.month, date.day),
    );
    new_file(folder, &stem, extension)
}

/// The first of "{stem}.{extension}", "{stem}-2.{extension}", ... in `folder` that is not there yet, created.
fn new_file(folder: &Path, stem: &str, extension: &str) -> std::io::Result<(PathBuf, std::fs::File)> {
    for n in 1.. {
        let name = if n == 1 { format!("{stem}.{extension}") } else { format!("{stem}-{n}.{extension}") };
        let path = folder.join(name);
        match std::fs::File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => continue,
            Err(err) => return Err(err),
        }
    }
    unreachable!("the loop returns")
}

/// Where a share card was saved.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SavedCard {
    /// The file, and its name and folder apart.
    path: PathBuf,
    file: String,
    folder: PathBuf,
}

/// The largest card saved: a 1080 x 1920 PNG is well under 10 MB.
const MAX_CARD_BYTES: usize = 32 << 20;

/// Saves the PNG of a player's share card to the exports folder. The body of the call is the file as it is, and the
/// `Card-Stem` header names it ("lamine-yamal-post-2026-07-18"); a number is added when the name is taken.
#[tauri::command]
async fn save_card(app: tauri::AppHandle, request: tauri::ipc::Request<'_>) -> Result<SavedCard, Failure> {
    let not_png = || Failure::new("card.notPng", "The card was not sent as a PNG.");
    let tauri::ipc::InvokeBody::Raw(png) = request.body() else {
        return Err(not_png());
    };
    if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.len() > MAX_CARD_BYTES {
        return Err(not_png());
    }
    let stem = request.headers().get("card-stem").and_then(|value| value.to_str().ok());
    let stem = stem.filter(|stem| card_stem_ok(stem)).unwrap_or("card").to_owned();
    let png = png.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<SavedCard, Failure> {
        let folder = app.state::<ExportsFolder>().0.clone();
        let folder = folder.ok_or_else(|| Failure::new("export.noFolder", "There is no folder to export to."))?;
        std::fs::create_dir_all(&folder).map_err(|err| write_failure(&folder, err))?;
        let (path, mut file) = new_file(&folder, &stem, "png").map_err(|err| write_failure(&folder, err))?;
        if let Err(err) = std::io::Write::write_all(&mut file, &png) {
            drop(file);
            // Half a card is no card.
            let _ = std::fs::remove_file(&path);
            return Err(write_failure(&folder, err));
        }
        let file = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(SavedCard { path, file, folder })
    })
    .await?
}

/// Whether `stem` is a name the app gives a card: lower-case ASCII letters, digits and hyphens, so it can never
/// leave the exports folder or be a name Windows keeps for itself.
fn card_stem_ok(stem: &str) -> bool {
    (1..=96).contains(&stem.len())
        && stem.contains('-')
        && stem.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// The kinds of file an export writes: a list of players, a share card, or the edit log.
const EXPORTED: [&str; 4] = ["csv", "json", "png", "log"];

/// `path`, when it is a file an export wrote: the only files the app opens or shows. Anything else put in the
/// exports folder, a program or a link to one, is not opened.
fn exported_file(folder: &ExportsFolder, path: &Path) -> Result<PathBuf, Failure> {
    let inside = folder.0.as_deref().is_some_and(|folder| path.parent() == Some(folder));
    let kind = path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| EXPORTED.contains(&ext));
    // Not through a link: the system would open what it points at.
    let file = path.symlink_metadata().is_ok_and(|file| file.is_file());
    if inside && kind && file {
        Ok(path.to_owned())
    } else {
        Err(Failure::new("export.notExported", "That is not a file FM Lens exported."))
    }
}

/// Opens the file `path`, which an export wrote, in the app the system opens such files with (a spreadsheet, say).
#[tauri::command]
fn open_export(folder: State<'_, ExportsFolder>, path: PathBuf) -> Result<(), Failure> {
    let path = exported_file(&folder, &path)?;
    tauri_plugin_opener::open_path(path, None::<&str>)
        .map_err(|err| Failure::new("export.openFailed", err.to_string()).with("reason", err))
}

/// Shows the file `path`, which an export wrote, in its folder: in Explorer, or in Finder on macOS.
#[tauri::command]
fn show_export(folder: State<'_, ExportsFolder>, path: PathBuf) -> Result<(), Failure> {
    let path = exported_file(&folder, &path)?;
    tauri_plugin_opener::reveal_item_in_dir(path)
        .map_err(|err| Failure::new("export.openFailed", err.to_string()).with("reason", err))
}

/// How many changes the edit log holds, and whether every line of it checks; none when the app keeps no log.
#[tauri::command]
async fn edit_log_status() -> Result<Option<audit::Status>, Failure> {
    // It reads the whole file, so it keeps off the window's thread.
    Ok(tauri::async_runtime::spawn_blocking(audit::status).await?)
}

/// Copies the edit log to the exports folder and says where. The copy is named after the hash of its last line, which a
/// later log can be checked against.
#[tauri::command]
async fn export_edit_log(app: tauri::AppHandle) -> Result<PathBuf, Failure> {
    tauri::async_runtime::spawn_blocking(move || -> Result<PathBuf, Failure> {
        let folder = app.state::<ExportsFolder>().0.clone();
        let folder = folder.ok_or_else(|| Failure::new("export.noFolder", "There is no folder to export to."))?;
        let failed = |err: std::io::Error| write_failure(&folder, err);
        let (bytes, status) = audit::snapshot()
            .map_err(|err| Failure::new("export.failed", err.to_string()).with("reason", err))?
            .ok_or_else(|| Failure::new("editLog.empty", "No change has been logged yet."))?;
        std::fs::create_dir_all(&folder).map_err(failed)?;
        // Only its hex digits: a line changed outside FM Lens can hold anything, a path too.
        let head: String = status.head.chars().filter(char::is_ascii_hexdigit).take(12).collect();
        let stem = format!("edit-log-{head}");
        let (path, mut file) = new_file(&folder, &stem, "log").map_err(failed)?;
        std::io::Write::write_all(&mut file, &bytes).map_err(failed)?;
        Ok(path)
    })
    .await?
}

/// The full profile of the club with `uid`. Only reads memory.
#[tauri::command]
fn club_details(state: State<'_, AppState>, uid: u32) -> Result<ClubDetails, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    let mut details = connection.session.club_details(club)?.ok_or_else(data_changed)?;
    // The owner of its stadium is named from the clubs the app read; an owner that is none of them is left out.
    if let Some(stadium) = details.stadium.as_mut() {
        stadium.owner = stadium_owner(stadium.owner_address, connection.clubs.iter());
    }
    Ok(details)
}

/// The full profile of the player with `uid`. Only reads memory.
#[tauri::command]
fn player_details(state: State<'_, AppState>, uid: u32) -> Result<PlayerDetails, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let mut details = connection.session.player_details(player)?.ok_or_else(data_changed)?;
    // The game keeps a club's name with the club; a person's comes from the lists.
    connection.name_preferences(&mut details.preferences);
    if let Some(contract) = details.contract.as_mut() {
        connection.name_competition_bonuses(&mut contract.competition_bonuses);
    }
    if let Some(target) =
        details.loan.as_mut().and_then(|loan| loan.agreement.as_mut()).and_then(|a| a.competition_mut())
    {
        target.name = connection
            .competition_index()
            .ok()
            .and_then(|index| index.iter().find(|c| c.index == target.index))
            .map(|c| c.name.clone());
    }
    Ok(details)
}

/// The full profile of the member of staff with `uid`. Only reads memory.
#[tauri::command]
fn staff_details(state: State<'_, AppState>, uid: u32) -> Result<StaffDetails, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let mut details = connection.session.staff_details(member)?.ok_or_else(data_changed)?;
    connection.name_preferences(&mut details.preferences);
    Ok(details)
}

/// Senior stadiums matching `query` (stadium or club name), highest capacity first, or in `order`; at most `limit`
/// rows.
#[tauri::command]
fn search_stadiums(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<StadiumFilter>,
    order: Option<Order<StadiumSort>>,
) -> Result<Page<StadiumSummary>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let index = connection.stadium_index();
    Ok(page(index, &query, limit, offset.unwrap_or(0), |stadium| filter.matches(stadium), by_column(order)))
}

/// Look up a club through the senior tenants. The stadium row ID only names the first tenant.
#[tauri::command]
fn stadium_clubs(state: State<'_, AppState>, uid: u32) -> Result<Option<Vec<fmlens_core::StadiumClub>>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let index = connection.stadium_index();
    Ok(index.iter().find(|ground| ground.clubs.iter().any(|club| club.uid == uid)).map(|ground| ground.clubs.clone()))
}

/// Match officials matching `query` by name or UID, best current ability first, or in `order`; at most `limit` rows.
/// Only reads memory.
#[tauri::command]
fn search_officials(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<OfficialFilter>,
    order: Option<Order<OfficialSort>>,
) -> Result<Page<OfficialSummary>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let index = connection.official_index()?;
    Ok(page(index, &query, limit, offset.unwrap_or(0), |official| filter.matches(official), by_column(order)))
}

/// Competitions matching `query` by name or UID, highest reputation first, or in `order`; at most `limit` rows. Only
/// reads memory.
#[tauri::command]
fn search_competitions(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<CompetitionFilter>,
    order: Option<Order<CompetitionSort>>,
) -> Result<Page<CompetitionSummary>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let index = connection.competition_index()?;
    Ok(page(index, &query, limit, offset.unwrap_or(0), |competition| filter.matches(competition), by_column(order)))
}

/// The rules of the competition with the UID `uid` that FM keeps as plain numbers and yes-or-no values; `None` where
/// this build's layout does not place them. Only reads memory.
#[tauri::command]
fn competition_rules(state: State<'_, AppState>, uid: u32) -> Result<Option<Vec<CompetitionRule>>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let rules = |connection: &mut Connection| {
        let competition =
            connection.competition_index()?.get(uid).cloned().ok_or_else(|| {
                Failure::new("app.notFound", format!("No competition with UID {uid}")).with("uid", uid)
            })?;
        Ok::<_, Failure>(connection.session.competition_rules(&competition))
    };
    match rules(connection)? {
        // FM moved its competitions since the list was read: read it again, once.
        Err(MoveError::Changed { .. }) => {
            connection.competitions = None;
            Ok(rules(connection)??)
        }
        read => Ok(read?),
    }
}

/// Awards matching `query` by name, competition or UID, most prestigious first, or in `order`; at most `limit` rows.
/// Only reads memory.
#[tauri::command]
fn search_awards(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<AwardFilter>,
    order: Option<Order<AwardSort>>,
) -> Result<Page<AwardSummary>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let index = connection.award_index()?;
    Ok(page(index, &query, limit, offset.unwrap_or(0), |award| filter.matches(award), by_column(order)))
}

/// The nations of the list (see `Connection::listed_nations`) matching `query` by name, by name or in `order`; at
/// most `limit` rows.
#[tauri::command]
fn search_nations(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
    offset: Option<usize>,
    filter: Option<NationFilter>,
    order: Option<Order<NationSort>>,
) -> Result<Page<NationSummary>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let filter = filter.unwrap_or_default();
    let nations = connection.listed_nations();
    let mut rows = nation_summaries(nations.clone());
    for (row, nation) in rows.iter_mut().zip(&nations) {
        row.continent = connection.session.nation_continent(nation.address);
    }
    Ok(page(
        &SearchIndex::new(rows),
        &query,
        limit,
        offset.unwrap_or(0),
        |nation| filter.matches(nation),
        by_column(order),
    ))
}

/// Whether this build's layout places nations' details (see `nation_details`): without them the nations list opens no
/// profile, as it would only repeat the row.
#[tauri::command]
fn nations_detailed(state: State<'_, AppState>) -> Result<bool, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(connection.session.places_nation_details())
}

/// The profile of the nation in the nations list with the row id `uid`; `None` where this build's layout does not place
/// nations' details. Only reads memory.
#[tauri::command]
fn nation_details(state: State<'_, AppState>, uid: u32) -> Result<Option<NationDetails>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let nations = connection.listed_nations();
    // The list's row ids stand in for the nations whose own UID is missing or shared, so match by row.
    let rows = nation_summaries(nations.clone());
    let nation = rows
        .iter()
        .zip(&nations)
        .find_map(|(row, nation)| (row.uid == uid).then_some(nation))
        .ok_or_else(|| Failure::new("app.notFound", format!("No nation with UID {uid}")).with("uid", uid))?;
    Ok(connection.session.nation_details(nation, &connection.players, &connection.staff)?)
}

/// The nations of the players and staff in the lists, by name: what a nation field can be set to.
#[tauri::command]
fn list_nations(state: State<'_, AppState>) -> Result<Vec<Nation>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(connection.nations())
}

/// Freezes the money of the club `club`, or unfreezes it: while the app is connected, a frozen club's balance and
/// transfer budget do not go down. Refused while the balance may not be written. The app remembers it for this save, and freezes it again
/// when it connects to the save another time. Returns the clubs frozen now.
#[tauri::command]
fn freeze_money(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    club: u32,
    frozen: bool,
) -> Result<Vec<u32>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if frozen {
        connection.freeze_club(club)?;
    } else {
        connection.frozen.money.remove(&club);
    }
    connection.remember(file.0.as_deref(), |save| {
        if frozen {
            save.clubs.insert(club);
        } else {
            save.clubs.remove(&club);
        }
    });
    Ok(connection.frozen.money.keys().copied().collect())
}

/// Protects the players of the club `club`, or stops: while the app is connected, a protected club's players are
/// healed, their bans lifted and their unhappiness removed as each comes. The app remembers it for this save.
/// Returns the clubs protected now.
#[tauri::command]
fn protect_squad(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    club: u32,
    protected: bool,
) -> Result<Vec<u32>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if protected {
        connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
        if !(connection.session.known_build() && connection.session.process.can_write()) {
            return Err(Failure::new("memory.readOnly", "This connection cannot write to the game."));
        }
        connection.frozen.protected.insert(club);
        // Looked at on the next hold, not ten seconds on.
        connection.frozen.since_protected = PROTECT_EVERY;
    } else {
        connection.frozen.protected.remove(&club);
    }
    connection.remember(file.0.as_deref(), |save| {
        if protected {
            save.protected.insert(club);
        } else {
            save.protected.remove(&club);
        }
    });
    Ok(connection.frozen.protected.iter().copied().collect())
}

/// The clubs whose players are protected.
#[tauri::command]
fn protected_clubs(state: State<'_, AppState>) -> Result<Vec<u32>, Failure> {
    let guard = state.0.lock()?;
    Ok(guard.as_ref().map(|connection| connection.frozen.protected.iter().copied().collect()).unwrap_or_default())
}

/// The clubs whose money is frozen.
#[tauri::command]
fn frozen_clubs(state: State<'_, AppState>) -> Result<Vec<u32>, Failure> {
    let guard = state.0.lock()?;
    Ok(guard.as_ref().map(|connection| connection.frozen.money.keys().copied().collect()).unwrap_or_default())
}

/// Freezes the attributes of the player `uid`, or unfreezes them: while the app is connected, a frozen player's
/// attributes do not get worse. Refused while the attributes may not be written. The app remembers it for this save,
/// and freezes them again when it connects to the save another time. Returns the players frozen now.
#[tauri::command]
fn freeze_attributes(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    uid: u32,
    frozen: bool,
) -> Result<Vec<u32>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if frozen {
        connection.freeze_player(uid)?;
    } else {
        connection.frozen.attributes.remove(&uid);
    }
    connection.remember(file.0.as_deref(), |save| {
        if frozen {
            save.players.insert(uid);
        } else {
            save.players.remove(&uid);
        }
    });
    Ok(connection.frozen.attributes.keys().copied().collect())
}

/// The players whose attributes are frozen.
#[tauri::command]
fn frozen_players(state: State<'_, AppState>) -> Result<Vec<u32>, Failure> {
    let guard = state.0.lock()?;
    Ok(guard.as_ref().map(|connection| connection.frozen.attributes.keys().copied().collect()).unwrap_or_default())
}

/// Freezes the attributes of the member of staff `uid`, or unfreezes them, as `freeze_attributes` does for a player.
/// The app remembers it for this save. Returns the staff frozen now.
#[tauri::command]
fn freeze_staff_attributes(
    state: State<'_, AppState>,
    file: State<'_, FrozenFile>,
    uid: u32,
    frozen: bool,
) -> Result<Vec<u32>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if frozen {
        connection.freeze_staff(uid)?;
    } else {
        connection.frozen.staff_attributes.remove(&uid);
    }
    connection.remember(file.0.as_deref(), |save| {
        if frozen {
            save.staff.insert(uid);
        } else {
            save.staff.remove(&uid);
        }
    });
    Ok(connection.frozen.staff_attributes.keys().copied().collect())
}

#[tauri::command]
fn frozen_staff(state: State<'_, AppState>) -> Result<Vec<u32>, Failure> {
    let guard = state.0.lock()?;
    Ok(guard
        .as_ref()
        .map(|connection| connection.frozen.staff_attributes.keys().copied().collect())
        .unwrap_or_default())
}

/// How much of what a list selects is frozen: its players' or staff's attributes, or its clubs' money.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SelectionFreeze {
    /// How many the search and the filter select.
    selected: usize,
    /// How many of them are frozen now.
    frozen: usize,
}

/// How much of what `query` and the entity's filter select, or of the `selected` UIDs of them, is frozen: what the
/// freeze box of a mass edit starts from.
#[tauri::command]
fn frozen_selection(
    state: State<'_, AppState>,
    entity: Entity,
    query: String,
    filters: Filters,
    selected: Option<Vec<u32>>,
) -> Result<SelectionFreeze, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let mut targets = connection.select(entity, &query, filters);
    if let Some(selected) = selected {
        keep_selected(&mut targets, selected)?;
    }
    let frozen = targets.iter().filter(|(target, _)| connection.is_frozen(entity, target.uid)).count();
    Ok(SelectionFreeze { selected: targets.len(), frozen })
}

/// The fields of players or of staff that the editor can change.
#[tauri::command]
fn edit_fields(state: State<'_, AppState>, entity: Entity) -> Result<Vec<Field>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let mut fields = connection.session.fields(entity);
    if entity == Entity::Club {
        for uid in &connection.human_clubs {
            if let Some(club) = connection.clubs.get(*uid) {
                fields.extend(connection.session.staff_place_fields(club));
                fields.extend(connection.session.vision_fields(club));
                fields.extend(connection.session.board_fields(club));
            }
        }
    }
    if entity == Entity::Staff && connection.session.profile.as_ref().is_some_and(|p| p.staff_knowledge_levels) {
        let mut nations = BTreeMap::new();
        for uid in connection.listed_nations().into_iter().filter_map(|n| n.uid) {
            *nations.entry(uid).or_insert(0) += 1;
        }
        fields.extend(
            nations
                .into_iter()
                .filter(|(_, count)| *count == 1)
                .filter_map(|(uid, _)| connection.session.knowledge_field(uid)),
        );
    }
    Ok(fields)
}

/// The value of every field of one player, member of staff or club that can be edited
/// now, as stored, read now. Fields without their record (no contract, a club without
/// full finances), dates the game has not set and fields whose check did not pass are
/// left out.
#[tauri::command]
fn read_values(state: State<'_, AppState>, entity: Entity, uid: u32) -> Result<BTreeMap<String, i64>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let (target, _) = connection.target(entity, uid)?;
    let mut available = connection.session.fields(entity);
    if entity == Entity::Club
        && let Some(club) = connection.clubs.get(uid)
    {
        available.extend(connection.session.staff_place_fields(club));
        available.extend(connection.session.vision_fields(club));
        available.extend(connection.session.board_fields(club));
    }
    let fields: Vec<Field> =
        available.into_iter().filter(|field| connection.session.field_lock(field).is_none()).collect();
    let values = connection.session.read_fields(&target, &fields)?;
    let mut result: BTreeMap<_, _> = fields
        .into_iter()
        .zip(values)
        .filter_map(|(field, value)| {
            // A value the editor cannot name is left read-only.
            let value = value.filter(|&value| field.is_plausible(value) && field.replaceable(value))?;
            (field.kind != Kind::Date || value != 0).then_some((field.key, value))
        })
        .collect();
    if entity == Entity::Staff {
        result.extend(connection.session.editable_knowledge(&target));
    }
    Ok(result)
}

/// Writes `edits` (values as stored) to one player or member of staff. Each edit is
/// checked and written on its own: the ones that fail change nothing and are reported.
#[tauri::command]
fn apply_edits(
    state: State<'_, AppState>,
    entity: Entity,
    uid: u32,
    edits: Vec<FieldEdit>,
) -> Result<ApplyReport, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let (target, name) = connection.target(entity, uid)?;
    let mut report = ApplyReport { applied: Vec::new(), failed: Vec::new() };
    for edit in edits {
        let written = connection
            .session
            .field(entity, &edit.field)
            .and_then(|field| connection.session.write_field_if(&target, &field, edit.expected, edit.value));
        match written {
            // Already the value asked for: nothing was written.
            Ok(change) if change.old == change.new => {}
            Ok(change) => report.applied.push(connection.log_change(change, name.clone(), None)),
            Err(err) => {
                let error = connection.with_names(err.into());
                report.failed.push(FailedEdit { field: edit.field, value: edit.value, error });
            }
        }
    }
    Ok(report)
}

/// Most players, staff, clubs and the like whose screens FM is asked to refresh one by one after an edit. Each is a call
/// of its own on FM's main thread, some 80 ms on Windows, and the window waits for them all.
const REFRESH_SINGLY_LIMIT: usize = 20;

/// Which of the `pending` to refresh one by one, each once and in the order they were edited. None of more than
/// [`REFRESH_SINGLY_LIMIT`]: the one refresh of every open view that follows covers them.
fn refreshed_singly(mut pending: Vec<(Entity, u32)>) -> Vec<(Entity, u32)> {
    let mut seen = HashSet::new();
    pending.retain(|&one| seen.insert(one));
    if pending.len() > REFRESH_SINGLY_LIMIT { Vec::new() } else { pending }
}

/// Flush successful Apply/Undo notifications once per entity and refresh active views, separately from the data write.
/// A failed refresh must never turn a successful mutation into an invitation to apply it again.
#[tauri::command]
fn refresh_game_ui(state: State<'_, AppState>) -> Result<(), Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let pending = std::mem::take(&mut connection.pending_refresh);
    let contract = std::mem::take(&mut connection.pending_contract_refresh);
    let mut refresh_views = !pending.is_empty() || contract;
    let mut errors: Vec<String> = Vec::new();
    let mut note = |error: Failure| {
        // Unsupported optional refresh functions are skipped in core. A transport/protocol
        // failure is still an error; stop this flush instead of repeating it for every entity.
        let refused = error.code == "memory.bridge";
        if !errors.contains(&error.message) {
            errors.push(error.message);
        }
        refused
    };
    for (entity, uid) in refreshed_singly(pending) {
        let result = connection
            .target(entity, uid)
            .and_then(|(target, _)| connection.session.refresh_entity(&target).map(|_| ()).map_err(Failure::from));
        if let Err(error) = result
            && note(error)
        {
            refresh_views = false;
            break;
        }
    }
    if refresh_views && let Err(error) = connection.session.refresh_views() {
        note(Failure::from(error));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(Failure::new(
            "app.refreshFailed",
            format!("Changes applied, but FM's screen could not refresh: {}", errors.join("; ")),
        ))
    }
}

/// Every change written this session, newest first.
#[tauri::command]
fn change_log(state: State<'_, AppState>) -> Result<Vec<LoggedChange>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(connection.log.iter().rev().cloned().collect())
}

/// Writes back the old value of the logged change `id`, provided the game still holds the
/// value that change wrote.
#[tauri::command]
fn undo_change(state: State<'_, AppState>, id: usize) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    connection.undo(id)
}

/// Checks that the player `uid` can move to the club `club` on the contract `terms`, and
/// names the clubs; the error says why he cannot. Nothing is written.
#[tauri::command]
fn plan_club_move(
    state: State<'_, AppState>,
    uid: u32,
    club: u32,
    terms: MoveTerms,
    fee: Option<i64>,
) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let route = connection.plan_move(uid, club, terms)?;
    let (from, to) = route.clubs();
    let fee = connection.plan_fee(from, to, fee)?;
    let name = |uid: u32| ClubName { uid, name: connection.club_name(uid) };
    Ok(MovePreview {
        jobs: None,
        from: Some(name(from)),
        to: name(to),
        fee,
        displaced: None,
        permanent: matches!(route, MoveRoute::Game(_)),
    })
}

/// Moves the player `uid` to the senior team of the club `club` on the contract `terms`, the club paying his old
/// one `fee` pounds if given, worked out again from the game as it is now, and logs the move. Where it can, the game
/// makes the transfer itself, with its history and fee, which nothing undoes. Else FM Lens writes it, and when the fee
/// cannot be paid, the player is moved back.
#[tauri::command]
fn move_player(
    state: State<'_, AppState>,
    uid: u32,
    club: u32,
    terms: MoveTerms,
    fee: Option<i64>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let plan = match connection.plan_move(uid, club, terms)? {
        MoveRoute::Write(plan) => plan,
        MoveRoute::Game(plan) => return transfer_player(connection, &plan, terms, fee),
    };
    let fee_plan = connection.plan_fee(plan.from_club, plan.to_club, fee)?;
    let club = |uid: u32| connection.clubs.get(uid).cloned().ok_or_else(|| not_found(Entity::Club, uid));
    let (buyer, seller) = (club(plan.to_club)?, club(plan.from_club)?);
    let done = connection.session.apply_club_move(&plan)?;
    let paid = match fee_plan {
        Some(fee_plan) => match connection.session.pay_fee(&fee_plan, &buyer, &seller) {
            Ok(paid) => paid,
            Err(err) => {
                let _ = connection.session.undo_club_move(&done);
                return Err(err.into());
            }
        },
        None => Vec::new(),
    };
    Ok(connection.log_move(done, terms, paid, fee_plan.map(|plan| plan.fee)))
}

/// Has the game transfer the player of `plan` for `fee` pounds, or none, and logs it. The game gives him a contract of
/// its own, so his wage and contract end are then written back over it, or those of `terms` where given, as when
/// FM Lens moves a player.
fn transfer_player(
    connection: &mut Connection,
    plan: &TransferPlan,
    terms: MoveTerms,
    fee: Option<i64>,
) -> Result<LoggedChange, Failure> {
    let player = connection.players.get(plan.player).ok_or_else(|| not_found(Entity::Player, plan.player))?;
    let to = connection.clubs.get(plan.to_club).ok_or_else(|| not_found(Entity::Club, plan.to_club))?;
    let target = player.target();
    let session = &connection.session;
    let kept = |key: &str, given: Option<i64>| -> Result<Option<i64>, Failure> {
        match given {
            Some(value) => Ok(Some(value)),
            None => Ok(Some(session.read_field(&target, &session.field(Entity::Player, key)?)?)),
        }
    };
    let terms =
        MoveTerms { wage: kept("contract.wage", terms.wage)?, expires: kept("contract.expires", terms.expires)? };
    let moved = connection.session.transfer_player(player, to, terms, fee.unwrap_or(0))?;
    let logged = connection.log_transfer(moved);
    write_terms(connection, &target, terms)?;
    Ok(logged)
}

/// Writes the wage and contract end of `terms`, where given, over those of the contract the game just made for the
/// player `target`, and notes each change. The move is logged already, so a term that does not land leaves him on the
/// game's.
fn write_terms(connection: &mut Connection, target: &Target, terms: MoveTerms) -> Result<(), Failure> {
    for (key, value) in [("contract.wage", terms.wage), ("contract.expires", terms.expires)] {
        if let Some(value) = value {
            let field = connection.session.field(Entity::Player, key)?;
            let change = connection.session.write_field(target, &field, value)?;
            connection.note_change(&change, change.new);
        }
    }
    Ok(())
}

/// From `plan_release`: the club the player leaves, and whether the game releases him itself, which nothing undoes.
#[derive(Serialize)]
struct ReleasePreview {
    #[serde(flatten)]
    from: ClubName,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    permanent: bool,
}

/// Checks that the player `uid` can be released from his club, and names it; the error says why he cannot. Nothing is
/// written.
#[tauri::command]
fn plan_release(state: State<'_, AppState>, uid: u32) -> Result<ReleasePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let plan = connection.plan_release(uid)?;
    Ok(ReleasePreview {
        from: ClubName { uid: plan.from_club, name: connection.club_name(plan.from_club) },
        permanent: connection.session.game_actions().release,
    })
}

/// Releases the player `uid` from his club, worked out again from the game as it is now, and logs it: he becomes a
/// free agent. Where it can, the game releases him itself, as its editor does, which nothing undoes.
#[tauri::command]
fn release_player(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if connection.session.game_actions().release {
        let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
        let released = connection.session.release_through_game(player)?;
        if released.club_after.is_some() {
            return Err(MoveError::CallDeclined.into());
        }
        return Ok(connection.log_game_release(released));
    }
    let plan = connection.plan_release(uid)?;
    let done = connection.session.apply_club_move(&plan)?;
    Ok(connection.log_release(done))
}

/// Checks that the member of staff `uid` can move to the club `club`, and names the clubs; the error says why he
/// cannot. Nothing is written.
#[tauri::command]
fn plan_staff_move(state: State<'_, AppState>, uid: u32, club: u32, job: Option<u8>) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let name = |uid: u32| ClubName { uid, name: connection.club_name(uid) };
    let (from, to, displaced, permanent) = match connection.plan_staff_move(uid, club, job)? {
        StaffRoute::Written(plan) => (Some(plan.from_club), plan.to_club, plan.displaced, false),
        StaffRoute::Signed(signing) => (signing.from_club, signing.to_club, signing.displaced, true),
    };
    Ok(MovePreview {
        jobs: None,
        from: from.map(name),
        to: name(to),
        fee: None,
        displaced: displaced.and_then(|uid| connection.staff.get(uid)).map(|found| found.name.clone()),
        permanent,
    })
}

/// Moves the member of staff `uid` to the club `club`, in the job `job` or the one he has, worked out again from the
/// game as it is now, and logs the move.
#[tauri::command]
fn move_staff(state: State<'_, AppState>, uid: u32, club: u32, job: Option<u8>) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let route = connection.plan_staff_move(uid, club, job)?;
    connection.make_staff_route(route)
}

/// A member of a club's board, to swap seats with.
#[derive(Serialize)]
struct BoardMember {
    uid: u32,
    name: String,
    /// His seat's job, a contract code.
    job: u8,
}

/// The board of the club `club`, the most senior seats first, for choosing whose seat to swap for. Only reads memory.
#[tauri::command]
fn board_members(state: State<'_, AppState>, club: u32) -> Result<Vec<BoardMember>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let club = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let seats = connection.session.board(club)?;
    Ok(seats
        .into_iter()
        .filter_map(|seat| {
            let member = connection.staff.get(seat.member)?;
            Some(BoardMember { uid: seat.member, name: member.name.clone(), job: seat.job })
        })
        .collect())
}

/// Checks that the board members `uid` and `other` can swap seats, and names their clubs (`from` is the club of
/// `uid`); the error says why they cannot. Nothing is written.
#[tauri::command]
fn plan_board_swap(state: State<'_, AppState>, uid: u32, other: u32) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let plan = connection.plan_board_swap(uid, other)?;
    let name = |uid: u32| ClubName { uid, name: connection.club_name(uid) };
    Ok(MovePreview {
        jobs: Some(plan.job),
        from: Some(name(plan.from_club)),
        to: name(plan.to_club),
        fee: None,
        displaced: None,
        permanent: false,
    })
}

/// Swaps the seats of the board members `uid` and `other`, worked out again from the game as it is now: each takes
/// the other's club, job and wage. Logged as one change.
#[tauri::command]
fn swap_board(state: State<'_, AppState>, uid: u32, other: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let plan = connection.plan_board_swap(uid, other)?;
    let done = connection.session.apply_board_plan(&plan)?;
    Ok(connection.log_board(done))
}

/// The human manager and club of the career connected now, as edited since it was read: the human manager may have
/// changed clubs. The save's name is read from the game again.
#[tauri::command]
fn career(state: State<'_, AppState>) -> Result<Option<Career>, Failure> {
    let guard = state.0.lock()?;
    Ok(guard.as_ref().and_then(Connection::career_now))
}

/// Checks that the human manager `uid` can be made the manager of the club `club`, and names the clubs and the manager
/// the game dismisses; the error says why he cannot. Nothing is written.
#[tauri::command]
fn plan_manager_move(state: State<'_, AppState>, uid: u32, club: u32) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let to = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let plan = connection.session.plan_manager_move(member, to, &connection.staff)?;
    let name = |uid: u32| ClubName { uid, name: connection.club_name(uid) };
    Ok(MovePreview {
        jobs: None,
        from: plan.from_club.map(name),
        to: name(plan.to_club),
        fee: None,
        displaced: plan.displaced.and_then(|uid| connection.staff.get(uid)).map(|found| found.name.clone()),
        permanent: true,
    })
}

/// Has the game make the human manager `uid` the manager of the club `club`, as its own editor does: it ends the job
/// he has and dismisses the club's manager. Logged as a change of his `club`, which nothing undoes.
#[tauri::command]
fn move_manager(state: State<'_, AppState>, uid: u32, club: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let to = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let displaced = connection.session.plan_manager_move(member, to, &connection.staff)?.displaced;
    let moved = connection.session.move_manager(member, to)?;
    Ok(connection.log_manager_move(moved, displaced))
}

/// A senior national team the human manager can be given: the row of `search_national_teams`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NationalTeamRow {
    /// Row id: the two teams of a nation have the same `nation_uid`.
    uid: u64,
    nation_uid: u32,
    name: String,
    women: bool,
}

/// The senior national teams, the men's and the women's, of the nations matching `query` by name; at most `limit`.
#[tauri::command]
fn search_national_teams(
    state: State<'_, AppState>,
    query: String,
    limit: usize,
) -> Result<Page<NationalTeamRow>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let nations = connection.listed_nations();
    let found = page(&SearchIndex::new(nation_summaries(nations.clone())), &query, limit, 0, |_| true, |_| ());
    let mut rows = Vec::new();
    for row in &found.rows {
        let nation = row.nation_uid.and_then(|uid| nations.iter().find(|nation| nation.uid == Some(uid)));
        for women in [false, true] {
            if let (Some(nation), Some(nation_uid)) = (nation, row.nation_uid)
                && connection.session.has_national_team(nation, women)
            {
                let uid = u64::from(nation_uid) * 2 + u64::from(women);
                rows.push(NationalTeamRow { uid, nation_uid, name: row.name.clone(), women });
            }
        }
    }
    rows.truncate(limit);
    Ok(Page { total: rows.len() + found.total - found.rows.len(), rows })
}

/// Checks that the human manager `uid` can be made the manager of the senior national team of the nation `nation`,
/// the women's or the men's, and names the manager the game dismisses; the error says why he cannot. Nothing is
/// written.
#[tauri::command]
fn plan_national_move(state: State<'_, AppState>, uid: u32, nation: u32, women: bool) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let to = connection.known_nation(nation).ok_or_else(|| not_found(Entity::Nation, nation))?;
    let plan = connection.session.plan_national_move(member, &to, women, &connection.staff)?;
    Ok(MovePreview {
        jobs: None,
        from: None,
        to: ClubName { uid: nation, name: to.name },
        fee: None,
        displaced: plan.displaced.and_then(|uid| connection.staff.get(uid)).map(|found| found.name.clone()),
        permanent: true,
    })
}

/// Has the game make the human manager `uid` the manager of the senior national team of the nation `nation`, as its
/// own editor does: it dismisses the team's manager. Logged as a change nothing undoes.
#[tauri::command]
fn move_to_nation(state: State<'_, AppState>, uid: u32, nation: u32, women: bool) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let to = connection.known_nation(nation).ok_or_else(|| not_found(Entity::Nation, nation))?;
    let displaced = connection.session.plan_national_move(member, &to, women, &connection.staff)?.displaced;
    connection.session.move_to_nation(member, &to, women)?;
    Ok(connection.log_national_move(uid, &to, women, displaced))
}

/// Gives the member of staff `uid` the job `job` (a contract code) at his club, and logs it.
#[tauri::command]
fn change_staff_job(state: State<'_, AppState>, uid: u32, job: u8) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let route = connection.plan_staff_job(uid, job)?;
    connection.make_staff_route(route)
}

/// Whether giving the member of staff `uid` the job `job` is the game's to make, which nothing undoes; the error
/// says why he cannot have it. Nothing is written.
#[tauri::command]
fn plan_staff_job(state: State<'_, AppState>, uid: u32, job: u8) -> Result<bool, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(matches!(connection.plan_staff_job(uid, job)?, StaffRoute::Signed(_)))
}

/// The jobs `change_staff_job` gives in the game connected now, by contract code: Director of Football where the
/// editor knows how a club holds one.
#[tauri::command]
fn staff_jobs(state: State<'_, AppState>) -> Result<Vec<u8>, Failure> {
    let guard = state.0.lock()?;
    let director = guard.as_ref().and_then(|connection| connection.session.layout.club.director_of_football);
    Ok(STAFF_JOBS.iter().map(|&(code, _)| code).chain(director.map(|_| DIRECTOR_JOB)).collect())
}

/// Checks that the players `uid` and `other` can swap clubs, and names the clubs (`from` is
/// the club of `uid`); the error says why they cannot. Nothing is written.
#[tauri::command]
fn plan_club_swap(state: State<'_, AppState>, uid: u32, other: u32) -> Result<MovePreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let (from, to, permanent) = match connection.plan_swap(uid, other)? {
        SwapRoute::Write(plan) => (plan.from_club, plan.to_club, false),
        SwapRoute::Game(first, _) => (first.from_club, first.to_club, true),
    };
    let name = |uid: u32| ClubName { uid, name: connection.club_name(uid) };
    Ok(MovePreview { from: Some(name(from)), to: name(to), fee: None, displaced: None, permanent, jobs: None })
}

/// Swaps the clubs of the players `uid` and `other`, worked out again from the game as it is
/// now; each keeps his contract's terms. Written by FM Lens, it is logged as one change of `uid`'s club. Made by the
/// game, it is two transfers, each logged as his own change, which nothing undoes: when the second fails, the first
/// stands.
#[tauri::command]
fn swap_players(state: State<'_, AppState>, uid: u32, other: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    match connection.plan_swap(uid, other)? {
        SwapRoute::Write(plan) => {
            let done = connection.session.apply_club_move(&plan)?;
            Ok(connection.log_move(done, MoveTerms::default(), Vec::new(), None))
        }
        SwapRoute::Game(first, second) => {
            transfer_player(connection, &first, MoveTerms::default(), None)?;
            transfer_player(connection, &second, MoveTerms::default(), None)
        }
    }
}

/// Closes the open promise at `index` in the promises of the player `uid`, as FM ends one that is not held against
/// him, and logs it as one change of his `promise`. FM drops it 31 days later; until then Undo opens it again.
#[tauri::command]
fn close_promise(
    state: State<'_, AppState>,
    uid: u32,
    index: usize,
    promise: Promise,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_close_promise(player, index, &promise)?;
    let done = connection.session.apply_close_promise(&plan)?;
    Ok(connection.log_promise(done))
}

/// Heals every current injury of the player `uid`, as the game does when he gets over them, and rests him (see
/// `RESTED`). Logged as one batch: a change of his `injuries` to none, which is returned, and the values that rest him.
#[tauri::command]
fn heal_player(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let rested = [(player.target(), player.name.clone())];
    let plan = connection.session.plan_heal(player)?;
    let done = connection.session.apply_heal(&plan)?;
    // Fit to play at once: rested as Refresh fitness rests him, in one batch with the heal. A value that will not
    // write leaves him healed.
    let batch = connection.fresh_id();
    let healed = connection.log_heal(done, Some(batch));
    if let Ok(plan) = connection.session.plan_mass_edit(&rested, &rest_operations(connection)?) {
        connection.write_planned(Entity::Player, plan.planned, batch);
    }
    Ok(healed)
}

/// The kinds of injury the game knows, in its order, for adding one. Only reads memory.
#[tauri::command]
fn injury_kinds(state: State<'_, AppState>) -> Result<Vec<InjuryKind>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(connection.session.injury_kinds()?)
}

/// Has the game give the player `uid` an injury of the kind with UID `kind`, as its training injuries do; the game
/// picks how long it lasts. Logged as a change of his `injuries` from none to one, and undone by healing it.
#[tauri::command]
fn add_injury(state: State<'_, AppState>, uid: u32, kind: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let added = connection.session.add_injury(player, kind)?;
    Ok(connection.log_game_change(uid, "injuries", 0, 1, Undo::Injured(added)))
}

/// Has the game give the player `uid` a work permit for his club's country, or take his away. Logged as a change of
/// his `work_permit`: 0 for none, 1 for a work permit, or for an ESC slot the day it began as a number like 20270203.
/// Undone by the opposite call.
#[tauri::command]
fn set_work_permit(state: State<'_, AppState>, uid: u32, granted: bool) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let change = connection.session.set_work_permit(player, granted)?;
    let old = change.esc_since().map_or(i64::from(change.was_granted), FmDate::to_number);
    let new = i64::from(change.granted);
    Ok(connection.log_game_change(uid, "work_permit", old, new, Undo::Permit(change)))
}

/// Gives the club `uid` the full name `name` and the short name `short_name`, each where one is given and differs
/// from the one it has. Logged as a change of its `name`, and undone by giving it back the names it had.
#[tauri::command]
fn rename_club(
    state: State<'_, AppState>,
    uid: u32,
    name: Option<String>,
    short_name: Option<String>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    let done = connection.session.rename_club(club, name.as_deref(), short_name.as_deref())?;
    Ok(connection.log_rename(done))
}

/// Has the game remove the objective `id` from the vision of the club `uid`, as its editor does. `name` is what the
/// app calls it. Logged as a change of the club's `objective.<name>` to none; nothing undoes it.
#[tauri::command]
fn remove_objective(state: State<'_, AppState>, uid: u32, id: String, name: String) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    let listed = connection.session.plan_objectives(club).unwrap_or_default();
    let value = listed.iter().find(|row| row.id.as_deref() == Some(&id)).ok_or(MoveError::ObjectiveChanged)?.value;
    connection.session.remove_objective(club, &id)?;
    Ok(connection.log_objective(uid, format!("objective.{name}"), i64::from(value), -1))
}

/// Has the game add the age or contract policy `kind` to the board's part of the vision of the club `uid`, with the
/// value and importance given. Logged as a change of the club's `objective.<name>` from none; removing it undoes it.
#[tauri::command]
fn add_objective(
    state: State<'_, AppState>,
    uid: u32,
    kind: u8,
    value: u32,
    priority: u8,
    name: String,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    let added = connection.session.add_objective(club, kind, value, priority)?;
    Ok(connection.log_objective(uid, format!("objective.{name}"), -1, i64::from(added.value)))
}

/// Has the game mark the open objective `id` of the club `uid` achieved (1) or failed (2), as its review does.
/// Logged as a change of the club's `settled.<name>`; the game has no way back, so nothing undoes it.
#[tauri::command]
fn settle_objective(
    state: State<'_, AppState>,
    uid: u32,
    id: String,
    status: u8,
    name: String,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    connection.session.settle_objective(club, &id, status)?;
    Ok(connection.log_objective(uid, format!("settled.{name}"), 0, i64::from(status)))
}

/// The names the game gives the club `uid` without FM Lens's file of club names, where the file gives it others;
/// null where it gives none. Nothing is written.
#[tauri::command]
fn game_club_names(state: State<'_, AppState>, uid: u32) -> Result<Option<GameNames>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    Ok(connection.session.game_club_names(uid)?)
}

/// Whether the game's rules say the player `uid` needs a work permit to play for his club, as the game asks before it
/// gives one; null where it cannot be asked. Nothing is written.
#[tauri::command]
fn work_permit_needed(state: State<'_, AppState>, uid: u32) -> Result<Option<bool>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    Ok(connection.session.needs_work_permit(player)?)
}

/// Has the game loan the player `uid` to the senior team of the club `club` from today until `ends` (a number like
/// 20270630). Logged as a change of his `loan` from his club to that one, and undone by ending the loan.
#[tauri::command]
fn start_loan(state: State<'_, AppState>, uid: u32, club: u32, ends: i64) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let to = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let ends = FmDate::from_number(ends).ok_or(MoveError::OutOfRange {
        field: "loan.ends",
        value: ends,
        min: 20000101,
        max: 21001231,
    })?;
    let started = connection.session.start_loan(player, to, ends)?;
    Ok(connection.log_loan(started))
}

/// The clubs the loan of the player `uid` would end between: the one he is loaned to, then his own, and the future
/// fee ending it gives up. Only reads.
#[tauri::command]
fn plan_end_loan(state: State<'_, AppState>, uid: u32) -> Result<LoanEndPreview, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let (from, to) = connection.session.plan_end_loan(player)?;
    Ok(LoanEndPreview {
        from: ClubName { uid: from, name: connection.club_name(from) },
        to: ClubName { uid: to, name: connection.club_name(to) },
        future_fee: connection.session.loan(player).and_then(|loan| loan.future_fee),
    })
}

/// Has the game end the loan of the player `uid` today: he goes back to his own club, and a future fee the loan had
/// is given up. Logged as a change of his `loan`
/// from the borrower to his club, and undone by starting the loan again until the same day.
#[tauri::command]
fn end_loan(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let ended = connection.session.end_loan(player, &connection.human_clubs)?;
    Ok(connection.log_loan_end(ended))
}

/// Has the game agree to sign the free agent `uid` for the senior team of the club `club` on `joins` (a number like
/// 20270701), a day after today: he joins then, on its own terms. Logged as a change of his `club` from none, and
/// undone by cancelling it.
#[tauri::command]
fn sign_free_agent_later(state: State<'_, AppState>, uid: u32, club: u32, joins: i64) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let to = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let day = FmDate::from_number(joins).ok_or(MoveError::OutOfRange {
        field: "transfer.joins",
        value: joins,
        min: 20000101,
        max: 21001231,
    })?;
    let agreed = connection.session.sign_free_agent_later(player, to, day)?;
    Ok(connection.log_signing_later(agreed))
}

/// The transfers the game agreed for the player `uid` on a later day, as cancelling them finds them; the error says why
/// they cannot be cancelled. Each says whether its cancellation can be undone. Nothing is written.
#[tauri::command]
fn plan_cancel_future_transfers(state: State<'_, AppState>, uid: u32) -> Result<CancelPreview, Failure> {
    // IDs must not repeat when the connection is replaced and the same player exists in another save.
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    connection.cancellation = None;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let transfers = connection.session.plan_cancel_future_transfers(player)?;
    let planned = |transfer: FutureTransfer| PlannedCancel {
        undoable: connection.log.iter().any(|entry| live_signing(entry, uid, &transfer)),
        transfer,
    };
    let preview = CancelPreview {
        id: NEXT.fetch_add(1, Ordering::Relaxed),
        uid,
        transfers: transfers.into_iter().map(planned).collect(),
    };
    connection.cancellation = Some(preview.clone());
    Ok(preview)
}

#[derive(Clone, Serialize)]
struct CancelPreview {
    id: u32,
    uid: u32,
    transfers: Vec<PlannedCancel>,
}

impl CancelPreview {
    fn confirmed(self, id: u32, uid: u32, log: &[LoggedChange]) -> Result<Vec<FutureTransfer>, Failure> {
        if self.id != id
            || self.uid != uid
            || self
                .transfers
                .iter()
                .any(|row| row.undoable != log.iter().any(|entry| live_signing(entry, uid, &row.transfer)))
        {
            return Err(data_changed());
        }
        Ok(self.transfers.into_iter().map(|row| row.transfer).collect())
    }
}

/// A transfer agreed for a later day that cancelling would cancel, and whether that can be undone: only a signing the
/// editor agreed in this game can, by agreeing it again.
#[derive(Clone, Serialize)]
struct PlannedCancel {
    #[serde(flatten)]
    transfer: FutureTransfer,
    undoable: bool,
}

/// Has the game cancel every transfer it agreed for the player `uid` on a later day, as its own editor does. Each is
/// logged as a change of his `future_transfer` to none; a signing the editor agreed in this game is undone by
/// agreeing it again, and nothing undoes any other.
#[tauri::command]
fn cancel_future_transfers(state: State<'_, AppState>, uid: u32, preview: u32) -> Result<Vec<LoggedChange>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let expected = connection.cancellation.take().ok_or_else(data_changed)?.confirmed(preview, uid, &connection.log)?;
    let cancelled = connection.session.cancel_future_transfers(player, &expected)?;
    Ok(cancelled.into_iter().map(|transfer| connection.log_cancelled_transfer(uid, transfer)).collect())
}

/// The live offers for the player `uid` that withdrawing would withdraw; the error says why they cannot be. Nothing
/// is written.
#[tauri::command]
fn plan_withdraw_offers(state: State<'_, AppState>, uid: u32) -> Result<Vec<Bid>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    Ok(connection.session.plan_withdraw_offers(player)?)
}

/// Has the game withdraw the offers made for the player `uid`, as its own editor does before a release. `offers` are
/// the ids the user was shown: any other set of live offers is refused. Each withdrawn offer is logged as a change of
/// his `offer` to none, and nothing undoes it.
#[tauri::command]
fn withdraw_offers(state: State<'_, AppState>, uid: u32, offers: Vec<u32>) -> Result<Vec<LoggedChange>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let withdrawn = connection.session.withdraw_offers(player, &offers)?;
    Ok(withdrawn.into_iter().map(|bid| connection.log_withdrawn_offer(uid, bid)).collect())
}

/// Has the game end the one offer `offer` for the player `uid`: withdrawn by the bidding club, or with `reject`
/// rejected. Logged as a change of his `offer` to none, and nothing undoes it.
#[tauri::command]
fn end_offer(state: State<'_, AppState>, uid: u32, offer: u32, reject: bool) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let ended = connection.session.end_offer(player, offer, reject)?;
    Ok(connection.log_withdrawn_offer(uid, ended))
}

/// Has the game list the club `club` as interested in the player `uid`, or take it out of that list. Refused when
/// the list already says so, or the club is his own. Undone by having the game do the other.
#[tauri::command]
fn set_interest(state: State<'_, AppState>, uid: u32, club: u32, interested: bool) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let done = connection.session.set_interest(player, summary, interested)?;
    Ok(connection.log_interest(done))
}

/// Has the game sign the free agent `uid` for the senior team of the club `club`, on its own terms; `terms` then replace
/// its wage and contract end where given. Logged as a change of his `club` from none, and undone by releasing him again.
#[tauri::command]
fn sign_free_agent(state: State<'_, AppState>, uid: u32, club: u32, terms: MoveTerms) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let to = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let target = player.target();
    let signed = connection.session.sign_free_agent(player, to, terms)?;
    let logged = connection.log_signing(signed);
    write_terms(connection, &target, terms)?;
    Ok(logged)
}

/// Lifts every current ban of the player `uid`, as the game does once he has served them, and
/// logs it as one change of his `bans` to none.
#[tauri::command]
fn lift_bans(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_lift_bans(player)?;
    let done = connection.session.apply_lift_bans(&plan)?;
    Ok(connection.log_lift(done, None))
}

/// Ends today every reason to be unhappy of the player `uid` that lasts, as the game's own "Remove unhappiness" does,
/// and lifts his mood with them (see `Connection::lift_mood`). The reasons stay listed as over, which keeps the game
/// from raising them again the next day. What was lifted is undone with them.
#[tauri::command]
fn remove_unhappiness(state: State<'_, AppState>, uid: u32) -> Result<ApplyReport, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let (applied, failed) = connection.lift_mood(uid, None)?;
    Ok(ApplyReport { applied, failed })
}

/// Keeps the player `uid` from retiring: the retirement the game has planned for him is taken out of its plans, and he
/// gets the trait "Will play football as long as possible" in place of "Will retire at top". Logged as one change of
/// his `retirement` to none, and undone as one.
#[tauri::command]
fn keep_playing(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_keep_playing(player)?;
    let done = connection.session.apply_retirement(&plan)?;
    Ok(connection.log_retirement(done, Entity::Player))
}

/// Keeps the member of staff `uid` from retiring: the retirement the game has planned for them is taken out of its
/// plans. Logged as one change of their `retirement` to none, and undone as one.
#[tauri::command]
fn keep_working(state: State<'_, AppState>, uid: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let member = connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?;
    let plan = connection.session.plan_keep_working(member)?;
    let done = connection.session.apply_retirement(&plan)?;
    Ok(connection.log_retirement(done, Entity::Staff))
}

/// Points the tie `index` of the player `uid` at the nation `nation` or the club `club` (by UID), and gives a
/// training the homegrown rule `rule`; what is left out stays. Logged and undone like any change.
#[tauri::command]
fn change_tie(
    state: State<'_, AppState>,
    uid: u32,
    index: usize,
    nation: Option<u32>,
    club: Option<u32>,
    rule: Option<u8>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let nation = nation.map(|nation| connection.nation(nation)).transpose()?;
    let club = club.map(|club| connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))).transpose()?;
    let target = nation.as_ref().map(TieTarget::Nation).or(club.map(TieTarget::Club));
    let plan = connection.session.plan_relation_change(player, index, target, rule)?;
    let done = connection.session.apply_relation(&plan)?;
    Ok(connection.log_tie(done))
}

/// Gives the rivalry of the club `club` with the club `rival` (by UID) the strength `strength`, 1 to 100; without a
/// strength, takes it out of the club's list. Logged and undone like any change.
#[tauri::command]
fn change_rival(
    state: State<'_, AppState>,
    club: u32,
    rival: u32,
    strength: Option<u8>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let plan = match strength {
        Some(strength) => connection.session.plan_rival_strength(summary, rival, strength)?,
        None => connection.session.plan_rival_removal(summary, rival)?,
    };
    let done = connection.session.apply_rival(&plan)?;
    Ok(connection.log_rival(done))
}

/// Gives the `part` (shirt, shorts or socks) of the `kit` (home, away or third) of the club `club` the colour
/// `colour`, as `#RRGGBB`: its main colour, or for `trim` its trim. Logged and undone like any change.
#[tauri::command]
fn set_kit_colour(
    state: State<'_, AppState>,
    club: u32,
    kit: String,
    part: String,
    trim: bool,
    colour: String,
) -> Result<LoggedChange, Failure> {
    let digits = colour.strip_prefix('#').filter(|digits| digits.len() == 6);
    let rgb = digits
        .and_then(|digits| u32::from_str_radix(digits, 16).ok())
        .map(|rgb| [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
        .ok_or_else(|| Failure::new("kit.colour", format!("{colour} is not a colour.")))?;
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let plan = connection.session.plan_kit_colour(summary, &kit, &part, trim, rgb)?;
    let done = connection.session.apply_kit_colour(&plan)?;
    Ok(connection.log_kit(done, format!("kit.{kit}.{part}.{}", if trim { "trim" } else { "main" })))
}

/// Sets `field` (amount, monthly, interest or ends) of the debt at `index` in the list of the club `club` to `value`:
/// pounds, or for `ends` a date as a number like 20520601. `from` is the value shown; a debt that holds something
/// else by now is refused. Logged and undone like any change.
#[tauri::command]
fn set_club_debt(
    state: State<'_, AppState>,
    club: u32,
    index: usize,
    field: String,
    from: i64,
    value: i64,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let plan = connection.session.plan_debt(summary, index, &field, from, value)?;
    let done = connection.session.apply_debt(&plan)?;
    Ok(connection.log_debt(done))
}

/// Has the game add a sponsorship of `kind` to the club `club`: £1m a season for three seasons, ending on 30 June,
/// for the profile's inputs to change. Undone by having the game remove it.
#[tauri::command]
fn add_sponsorship(state: State<'_, AppState>, club: u32, kind: u8) -> Result<LoggedChange, Failure> {
    const ANNUAL: i64 = 1_000_000;
    const SEASONS: i64 = 3;
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let today = connection.session.game_date().ok_or(MoveError::CallUnavailable)?;
    let expires = (i64::from(today.year) + SEASONS) * 10_000 + 630;
    let done = connection.session.add_sponsorship(summary, kind, ANNUAL, ANNUAL * SEASONS, expires)?;
    Ok(connection.log_sponsorship_deal(done))
}

/// Has the game remove the sponsorship at `index` in the list of the club `club`, shown as worth `annual` a season
/// and `total` in all. Undone by having the game add one that holds the same.
#[tauri::command]
fn remove_sponsorship(
    state: State<'_, AppState>,
    club: u32,
    index: usize,
    annual: i64,
    total: i64,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let done = connection.session.remove_sponsorship(summary, index, annual, total)?;
    Ok(connection.log_sponsorship_deal(done))
}

/// Has the game add an affiliation between the clubs `club` and `other` that begins today, with `club` as the senior
/// club when `senior` is set and as the other end when not. Undone by having the game remove it.
#[tauri::command]
fn add_club_link(state: State<'_, AppState>, club: u32, other: u32, senior: bool) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let far = connection.clubs.get(other).ok_or_else(|| not_found(Entity::Club, other))?;
    let done = connection.session.add_club_link(summary, far, senior)?;
    Ok(connection.log_club_link_deal(done))
}

/// Has the game remove the affiliation between the clubs `club` and `other`. Undone by having the game make one
/// that holds the same.
#[tauri::command]
fn remove_club_link(state: State<'_, AppState>, club: u32, other: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let far = connection.clubs.get(other).ok_or_else(|| not_found(Entity::Club, other))?;
    let done = connection.session.remove_club_link(summary, far)?;
    Ok(connection.log_club_link_deal(done))
}

/// Sets `field` (fee, loans, firstOption or ends) of the affiliation between the clubs `club` and `other` to
/// `value`: pounds a year, 0 or 1, or for `ends` a date as a number like 20300630, 0 for none. `from` is the value
/// shown; a link that holds something else by now is refused. Logged and undone like any change.
#[tauri::command]
fn set_club_link(
    state: State<'_, AppState>,
    club: u32,
    other: u32,
    field: String,
    from: i64,
    value: i64,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let far = connection.clubs.get(other).ok_or_else(|| not_found(Entity::Club, other))?;
    let plan = connection.session.plan_club_link(summary, far, &field, from, value)?;
    let done = connection.session.apply_club_link(summary, &plan)?;
    Ok(connection.log_club_link(done))
}

/// Sets `field` (annual, total or expires) of the sponsorship at `index` in the list of the club `club` to `value`:
/// pounds, or for `expires` a date as a number like 20300630. `from` is the value shown; an agreement that holds
/// something else by now is refused. Logged and undone like any change.
#[tauri::command]
fn set_club_sponsorship(
    state: State<'_, AppState>,
    club: u32,
    index: usize,
    field: String,
    from: i64,
    value: i64,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let plan = connection.session.plan_sponsorship(summary, index, &field, from, value)?;
    let done = connection.session.apply_sponsorship(&plan)?;
    Ok(connection.log_sponsorship(done))
}

/// Gives the stadium the club `club` plays at the name `name`. Logged as a change of its `stadium.name`.
#[tauri::command]
fn rename_stadium(state: State<'_, AppState>, club: u32, name: String) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let done = connection.session.rename_stadium(summary, &name)?;
    let (before, after) = (done.before.clone(), done.after.clone());
    Ok(connection.log_stadium(club, "stadium.name", &before, &after, Undo::StadiumName(done)))
}

/// Has the game move the club `club` to the ground the club `host` plays at, as a tenant at the rent the game works
/// out. Undone by having the game move it back.
#[tauri::command]
fn share_ground(state: State<'_, AppState>, club: u32, host: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let (before, after) = (connection.ground_name(club), connection.ground_name(host));
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let far = connection.clubs.get(host).ok_or_else(|| not_found(Entity::Club, host))?;
    let done = connection.session.share_ground(summary, far)?;
    connection.pending_refresh.push((Entity::Club, host));
    Ok(connection.log_stadium(club, "stadium.ground", &before, &after, Undo::Ground(done)))
}

/// Makes the club `rival` a rival of the club `club`, at `strength`, 1 to 100, where the club's list has room.
/// Logged and undone like any change.
#[tauri::command]
fn add_rival(state: State<'_, AppState>, club: u32, rival: u32, strength: u8) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let other = connection.clubs.get(rival).ok_or_else(|| not_found(Entity::Club, rival))?;
    let plan = connection.session.plan_rival_add(summary, other, strength)?;
    let done = connection.session.apply_rival(&plan)?;
    Ok(connection.log_rival(done))
}

/// Takes the tie `index` of the player `uid` out of his list. Logged and undone like any change.
#[tauri::command]
fn remove_tie(state: State<'_, AppState>, uid: u32, index: usize) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_relation_removal(player, index)?;
    let done = connection.session.apply_relation(&plan)?;
    Ok(connection.log_tie(done))
}

/// Gives the player `uid` a tie of `tie` to the nation or club with the UID `target`, under the homegrown rule
/// `rule` for a training, where his list has room. Logged and undone like any change.
#[tauri::command]
fn add_tie(
    state: State<'_, AppState>,
    uid: u32,
    tie: Tie,
    target: u32,
    rule: Option<u8>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let nation;
    let target = if tie == Tie::TrainedAtClub {
        TieTarget::Club(connection.clubs.get(target).ok_or_else(|| not_found(Entity::Club, target))?)
    } else {
        nation = connection.nation(target)?;
        TieTarget::Nation(&nation)
    };
    let plan = connection.session.plan_relation_add(player, tie, target, rule)?;
    let done = connection.session.apply_relation(&plan)?;
    Ok(connection.log_tie(done))
}

/// The player `uid`, or the member of staff `uid` for `staff`, as the owner of preferences.
fn person_ref(connection: &Connection, uid: u32, staff: bool) -> Result<PersonRef<'_>, Failure> {
    Ok(if staff {
        PersonRef::Staff(connection.staff.get(uid).ok_or_else(|| not_found(Entity::Staff, uid))?)
    } else {
        PersonRef::Player(connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?)
    })
}

/// Gives the preference `index` of the player `uid`, or of the member of staff `uid` for `staff`, the strength
/// `strength`, 1 to 100. Logged and undone like any change.
#[tauri::command]
fn change_preference(
    state: State<'_, AppState>,
    uid: u32,
    staff: bool,
    index: usize,
    strength: i8,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let owner = person_ref(connection, uid, staff)?;
    let plan = connection.session.plan_preference_strength(owner, index, strength)?;
    let done = connection.session.apply_preference(&plan)?;
    Ok(connection.log_preference(done))
}

/// What a like or dislike is pointed at: a club, a player or a member of staff.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum PreferenceTargetKind {
    Club,
    Player,
    Staff,
}

/// The club, player or member of staff `uid`, as what a like or dislike is pointed at.
fn preference_target(
    connection: &Connection,
    kind: PreferenceTargetKind,
    uid: u32,
) -> Result<PreferenceTarget<'_>, Failure> {
    Ok(match kind {
        PreferenceTargetKind::Club => {
            PreferenceTarget::Club(connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?)
        }
        PreferenceTargetKind::Player => PreferenceTarget::Person(person_ref(connection, uid, false)?),
        PreferenceTargetKind::Staff => PreferenceTarget::Person(person_ref(connection, uid, true)?),
    })
}

/// Points the preference `index` of the player `uid`, or of the member of staff `uid` for `staff`, at the club,
/// player or member of staff `target_uid`, keeping its strength. Logged and undone like any change.
#[tauri::command]
fn point_preference(
    state: State<'_, AppState>,
    uid: u32,
    staff: bool,
    index: usize,
    target_kind: PreferenceTargetKind,
    target_uid: u32,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let owner = person_ref(connection, uid, staff)?;
    let target = preference_target(connection, target_kind, target_uid)?;
    let plan = connection.session.plan_preference_target(owner, index, target)?;
    let done = connection.session.apply_preference(&plan)?;
    Ok(connection.log_preference(done))
}

/// Has the game add a preference of `kind` for the club, player or member of staff `target_uid` to the list of the
/// player `uid`, or of the member of staff `uid` for `staff`, at `strength`, 1 to 100; a favoured person as his
/// father, brother, son or relative for `tie`. Logged and undone like any change: undoing it takes the preference out
/// again.
// The window names each argument, so they stay arguments.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
fn add_preference(
    state: State<'_, AppState>,
    uid: u32,
    staff: bool,
    kind: PreferenceKind,
    target_kind: PreferenceTargetKind,
    target_uid: u32,
    strength: i8,
    tie: Option<PersonTie>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let owner = person_ref(connection, uid, staff)?;
    let target = preference_target(connection, target_kind, target_uid)?;
    let done = connection.session.add_preference(owner, kind, target, strength, tie)?;
    Ok(connection.log_preference(done))
}

/// Takes the preference `index` out of the list of the player `uid`, or of the member of staff `uid` for `staff`.
/// Logged and undone like any change.
#[tauri::command]
fn remove_preference(state: State<'_, AppState>, uid: u32, staff: bool, index: usize) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let owner = person_ref(connection, uid, staff)?;
    let plan = connection.session.plan_preference_removal(owner, index)?;
    let done = connection.session.apply_preference(&plan)?;
    Ok(connection.log_preference(done))
}

/// Gives the language `index` of the player `uid`, or of the member of staff `uid` for `staff`, the level `level`, 1
/// to 10. Logged and undone like any change.
#[tauri::command]
fn change_language(
    state: State<'_, AppState>,
    uid: u32,
    staff: bool,
    index: usize,
    level: u8,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let person = person_ref(connection, uid, staff)?;
    let plan = connection.session.plan_language_level(person, index, level)?;
    let done = connection.session.apply_language(&plan)?;
    Ok(connection.log_language(done))
}

/// Takes the language `index` out of the list of the player `uid`, or of the member of staff `uid` for `staff`. Logged
/// and undone like any change.
#[tauri::command]
fn remove_language(state: State<'_, AppState>, uid: u32, staff: bool, index: usize) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let person = person_ref(connection, uid, staff)?;
    let plan = connection.session.plan_language_removal(person, index)?;
    let done = connection.session.apply_language(&plan)?;
    Ok(connection.log_language(done))
}

/// The languages of the game that a person can be given, by name.
fn language_list(connection: &mut Connection) -> Vec<LanguageChoice> {
    let nations: Vec<u64> = connection.listed_nations().iter().map(|nation| nation.address).collect();
    connection.session.language_choices(&nations)
}

/// The names of the languages a person can be given, in order.
#[tauri::command]
fn language_choices(state: State<'_, AppState>) -> Result<Vec<String>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    Ok(language_list(connection).into_iter().map(|language| language.name).collect())
}

/// Has the game give the player `uid`, or the member of staff `uid` for `staff`, the language named `name`, one of
/// `language_choices`, at `level`, 1 to 10. Logged and undone like any change: undoing it takes the language out
/// again.
#[tauri::command]
fn add_language(
    state: State<'_, AppState>,
    uid: u32,
    staff: bool,
    name: String,
    level: u8,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let language = language_list(connection).into_iter().find(|language| language.name == name);
    let language = language.ok_or_else(data_changed)?;
    let person = person_ref(connection, uid, staff)?;
    let done = connection.session.add_language(person, &language, level)?;
    Ok(connection.log_language(done))
}

/// Makes the injury `index` of the player `uid` last `days` days from when it began, at the most. Logged and undone like
/// any change.
#[tauri::command]
fn change_injury(state: State<'_, AppState>, uid: u32, index: usize, days: u16) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_injury_length(player, index, days)?;
    let done = connection.session.apply_injury(&plan)?;
    Ok(connection.log_injury(done))
}

/// Takes the injury `index` out of the list of the player `uid`; his others stay. Logged and undone like any change.
#[tauri::command]
fn remove_injury(state: State<'_, AppState>, uid: u32, index: usize) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_injury_removal(player, index)?;
    let done = connection.session.apply_injury(&plan)?;
    Ok(connection.log_injury(done))
}

/// Gives the clause shown as `expected` of the contract of the player `uid` the amount `amount` and the condition `condition`;
/// what is left out stays, and only what the clause has can be changed. Logged and undone like any change.
#[tauri::command]
fn change_clause(
    state: State<'_, AppState>,
    uid: u32,
    expected: Clause,
    amount: Option<u32>,
    condition: Option<u16>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_clause_change(player, expected.index, amount, condition)?;
    plan.expect_clause(&expected)?;
    let done = connection.session.apply_clause(&plan)?;
    Ok(connection.log_clause(done))
}

/// Pays `amount` pounds for the bonus at `index` of the contract of the player `uid`, shown as the one for `key`
/// paying `expected`. Logged and undone like any change.
#[tauri::command]
fn change_bonus(
    state: State<'_, AppState>,
    uid: u32,
    index: usize,
    key: u32,
    expected: u32,
    amount: u32,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_bonus_amount(player, index, key, expected, amount)?;
    connection.session.apply_bonus(&plan)?;
    Ok(connection.log_bonus(plan))
}

/// Pays the competition bonus at `index` of the contract of the player `uid` for `to`, which the caller saw as the one
/// for the competition `key` paid for `expected`. `target` is the UID of the competition a qualification bonus is for.
/// Only on a build whose bonus terms are checked, and only a condition the bonus offers. Logged and undone like any
/// change.
#[tauri::command]
fn change_bonus_condition(
    state: State<'_, AppState>,
    uid: u32,
    index: usize,
    key: u32,
    expected: BonusCondition,
    to: BonusCondition,
    target: Option<u32>,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if !connection.session.profile.as_ref().is_some_and(|p| p.bonus_conditions) {
        return Err(MoveError::CallUnavailable.into());
    }
    let places = connection.session.qualification_places(connection.players.iter()).clone();
    let competitions = connection.competition_index()?;
    let competition = competitions.iter().find(|c| c.index == key).ok_or(MoveError::CallUnavailable)?;
    if !BonusCondition::offered(competition.uid, competition.nation_uid.is_some()).contains(&to) {
        return Err(MoveError::CallUnavailable.into());
    }
    let target = match target {
        Some(target) => Some(
            qualification_targets(competitions, &places, key)
                .find(|c| c.uid == target)
                .ok_or(MoveError::WrongTarget)?
                .index,
        ),
        None => None,
    };
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_bonus_condition(player, index, key, expected, to, target)?;
    connection.session.apply_bonus(&plan)?;
    Ok(connection.log_bonus(plan))
}

/// A competition a qualification bonus can be for.
#[derive(Serialize)]
struct BonusTarget {
    uid: u32,
    name: String,
}

/// The competitions a qualification bonus of the competition `key` can be for, the best known first.
#[tauri::command]
fn bonus_targets(state: State<'_, AppState>, key: u32) -> Result<Vec<BonusTarget>, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let places = connection.session.qualification_places(connection.players.iter()).clone();
    let competitions = connection.competition_index()?;
    let mut targets: Vec<&CompetitionSummary> = qualification_targets(competitions, &places, key).collect();
    targets.sort_by(|a, b| b.reputation.cmp(&a.reputation).then_with(|| a.name.cmp(&b.name)));
    Ok(targets.into_iter().map(|c| BonusTarget { uid: c.uid, name: c.name.clone() }).collect())
}

/// The international competitions of the continent of the competition at `key` of the game's table, for the same
/// sex, that the career's own qualification bonuses are for (`places`): where a place in that competition can lead.
fn qualification_targets<'a>(
    competitions: &'a SearchIndex<CompetitionSummary>,
    places: &'a HashSet<u32>,
    key: u32,
) -> impl Iterator<Item = &'a CompetitionSummary> {
    let of = competitions.iter().find(|c| c.index == key);
    competitions.iter().filter(move |c| {
        of.is_some_and(|of| {
            of.nation_uid.is_some()
                && places.contains(&c.index)
                && c.nation_uid.is_none()
                && c.continent.is_some()
                && c.continent == of.continent
                && c.women == of.women
        })
    })
}

/// Takes the clause shown as `expected` out of the contract of the player `uid`. Logged and undone like any change.
#[tauri::command]
fn remove_clause(state: State<'_, AppState>, uid: u32, expected: Clause) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_clause_removal(player, expected.index)?;
    plan.expect_clause(&expected)?;
    let done = connection.session.apply_clause(&plan)?;
    Ok(connection.log_clause(done))
}

/// Gives the contract of the player `uid` a clause of `kind` of `amount` pounds, where it has none of that kind and
/// its list has room. Logged and undone like any change.
#[tauri::command]
fn add_clause(state: State<'_, AppState>, uid: u32, kind: u16, amount: u32) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_clause_add(player, kind, amount)?;
    let done = connection.session.apply_clause(&plan)?;
    Ok(connection.log_clause(done))
}

/// The homegrown rules `change_tie` and `add_tie` write, by the game's code.
#[tauri::command]
fn homegrown_rules() -> Vec<u8> {
    HOMEGROWN_RULES.to_vec()
}

/// The teams of the club `uid`, the senior team first, with their players: each one's list
/// row and the live values a squad screen shows, read now.
#[tauri::command]
fn club_squads(state: State<'_, AppState>, uid: u32) -> Result<Vec<TeamView>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let club = connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    let teams = connection.session.club_teams(club, &connection.players)?;
    Ok(teams
        .into_iter()
        .map(|team| TeamView {
            index: team.index,
            kind: team.kind,
            age_limit: team.age_limit,
            captain: team.captain,
            vice_captain: team.vice_captain,
            players: team
                .players
                .into_iter()
                .filter_map(|member| {
                    let player = connection.players.get(member.uid)?.clone();
                    Some(SquadRow {
                        player,
                        plays_here: member.plays_here,
                        loan: member.loan,
                        condition: member.condition,
                        match_sharpness: member.match_sharpness,
                        jadedness: member.jadedness,
                        morale: member.morale,
                        injuries: member.injuries,
                        bans: member.bans,
                        unhappy: member.unhappy,
                    })
                })
                .collect(),
        })
        .collect())
}

/// The staff of the club `uid`: everyone whose contract is with one of its teams. The window puts
/// them in order. Only reads what the staff list already holds.
#[tauri::command]
fn club_staff(state: State<'_, AppState>, uid: u32) -> Result<Vec<fmlens_core::StaffSummary>, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    connection.clubs.get(uid).ok_or_else(|| not_found(Entity::Club, uid))?;
    Ok(connection.staff.iter().filter(|member| member.club_uid == Some(uid)).cloned().collect())
}

/// Makes the player `uid` the captain or vice-captain of the team `team` of the club `club`;
/// he must play for that team. When he held the other role, the two captains swap.
#[tauri::command]
fn set_captain(
    state: State<'_, AppState>,
    club: u32,
    team: usize,
    role: CaptainRole,
    uid: u32,
) -> Result<LoggedChange, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let plan = connection.session.plan_captain(summary, team, role, player, &connection.players)?;
    if plan.writes() == 0 {
        return Err(Failure::new("captain.unchanged", "The player holds that role already."));
    }
    let done = connection.session.apply_captain(&plan)?;
    Ok(connection.log_captain(done))
}

/// Does `action` to every player of the team `team` of the club `club`, read now: those out
/// on loan too. The changes are logged as one batch, which `undo_batch` undoes.
#[tauri::command]
fn team_action(state: State<'_, AppState>, club: u32, team: usize, action: TeamAction) -> Result<MassReport, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let summary = connection.clubs.get(club).ok_or_else(|| not_found(Entity::Club, club))?.clone();
    let found = connection
        .session
        .club_teams(&summary, &connection.players)?
        .into_iter()
        .find(|found| found.index == team)
        .ok_or(MoveError::NoTeam { index: team })?;
    // Healing and lifting bans change the players' records: refused once, not once for every player.
    if matches!(action, TeamAction::Heal | TeamAction::LiftBans)
        && let Some(lock) = connection.session.structure_lock()
    {
        return Err(MoveError::Locked(lock).into());
    }
    let done = TeamDone { action, club: summary.name.clone(), team, kind: found.kind, age_limit: found.age_limit };
    let batch = connection.fresh_id();
    let report = act_on_team(connection, &summary, team, &found.players, action, batch);
    connection.name_batch(batch, &done);
    report
}

/// A player rested as the game rests him: full energy and sharpness, and jadedness at its least.
const RESTED: &[(&str, i64)] = &[("condition", 10_000), ("match_sharpness", 10_000), ("jadedness", -500)];

/// A player worn out: no energy or sharpness, and jadedness at the most the editor takes.
const DRAINED: &[(&str, i64)] = &[("condition", 0), ("match_sharpness", 0), ("jadedness", 1_000)];

/// A player as low as his mood goes, in the order it is written: morale first, which the game holds happiness by.
const MOOD_SUNK: &[(&str, i64)] =
    &[("morale", 1), ("contract.happiness", -100), ("contract.playing_time_happiness", -100)];

/// The edits that rest a player (see `RESTED`).
fn rest_operations(connection: &Connection) -> Result<Vec<(Field, Operation)>, EditError> {
    RESTED
        .iter()
        .map(|&(key, value)| Ok((connection.session.field(Entity::Player, key)?, Operation::Set { value })))
        .collect()
}

/// Does `action` to `members`, the players of the team `team` of the club `summary`, logging the changes as `batch`.
fn act_on_team(
    connection: &mut Connection,
    summary: &fmlens_core::ClubSummary,
    team: usize,
    members: &[fmlens_core::SquadMember],
    action: TeamAction,
    batch: u32,
) -> Result<MassReport, Failure> {
    let values: &[(&str, i64)] = match action {
        TeamAction::Heal => {
            let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
            let mut healed: Vec<(Target, String)> = Vec::new();
            for member in members.iter().filter(|member| member.injuries > 0) {
                let Some(player) = connection.players.get(member.uid) else {
                    continue;
                };
                let (target, name) = (player.target(), player.name.clone());
                match connection.session.plan_heal(player).and_then(|plan| connection.session.apply_heal(&plan)) {
                    Ok(done) => {
                        connection.log_heal(done, Some(batch));
                        report.applied += 1;
                        healed.push((target, name));
                    }
                    Err(err) => report.failed.push(MassFailure {
                        uid: member.uid,
                        name,
                        field: "injuries".to_owned(),
                        error: err.into(),
                    }),
                }
            }
            // A healed player is fit to play at once: rested as Refresh fitness rests him, in the same batch.
            if !healed.is_empty() {
                let plan = connection.session.plan_mass_edit(&healed, &rest_operations(connection)?)?;
                report.failed.extend(connection.write_planned(Entity::Player, plan.planned, batch).failed);
            }
            return Ok(report);
        }
        TeamAction::LiftBans => {
            let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
            for member in members.iter().filter(|member| member.bans > 0) {
                let Some(player) = connection.players.get(member.uid) else {
                    continue;
                };
                let name = player.name.clone();
                let lifted = connection
                    .session
                    .plan_lift_bans(player)
                    .and_then(|plan| connection.session.apply_lift_bans(&plan));
                match lifted {
                    Ok(done) => {
                        connection.log_lift(done, Some(batch));
                        report.applied += 1;
                    }
                    Err(err) => report.failed.push(MassFailure {
                        uid: member.uid,
                        name,
                        field: "bans".to_owned(),
                        error: err.into(),
                    }),
                }
            }
            return Ok(report);
        }
        TeamAction::MaxCohesion | TeamAction::MinCohesion => {
            let after = if action == TeamAction::MaxCohesion {
                fmlens_core::MOST_FAMILIARITY
            } else {
                fmlens_core::LEAST_FAMILIARITY
            };
            let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
            for member in members {
                let Some(player) = connection.players.get(member.uid) else {
                    continue;
                };
                let name = player.name.clone();
                let raised = connection
                    .session
                    .plan_cohesion(player, summary, after)
                    .and_then(|plan| plan.map(|plan| connection.session.apply_cohesion(&plan)).transpose());
                match raised {
                    Ok(Some(done)) => {
                        connection.log_cohesion(done, Some(batch));
                        report.applied += 1;
                    }
                    Ok(None) => {}
                    Err(err) => report.failed.push(MassFailure {
                        uid: member.uid,
                        name,
                        field: "cohesion".to_owned(),
                        error: err.into(),
                    }),
                }
            }
            return Ok(report);
        }
        TeamAction::MaxTactics => {
            let raised = connection.session.maximise_tactics(summary, team, &connection.players)?;
            let applied = raised.len();
            for done in raised {
                connection.log_tactics(done, Some(batch));
            }
            return Ok(MassReport { batch, applied, failed: Vec::new(), freeze: None });
        }
        TeamAction::MinTactics => {
            let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
            for member in members {
                let Some(player) = connection.players.get(member.uid) else {
                    continue;
                };
                let name = player.name.clone();
                match connection.session.minimise_tactics(player) {
                    Ok(Some(done)) => {
                        connection.log_tactics(done, Some(batch));
                        report.applied += 1;
                    }
                    Ok(None) => {}
                    Err(err) => report.failed.push(MassFailure {
                        uid: member.uid,
                        name,
                        field: "tactics".to_owned(),
                        error: err.into(),
                    }),
                }
            }
            return Ok(report);
        }
        TeamAction::RemoveUnhappiness => {
            let mut report = MassReport { batch, applied: 0, failed: Vec::new(), freeze: None };
            for member in members.iter().filter(|member| member.unhappy) {
                let name = connection.player_name(member.uid);
                let failure =
                    |field: String, error: Failure| MassFailure { uid: member.uid, name: name.clone(), field, error };
                match connection.lift_mood(member.uid, Some(batch)) {
                    Ok((logged, failed)) => {
                        report.applied += logged.len();
                        report.failed.extend(failed.into_iter().map(|failed| failure(failed.field, failed.error)));
                    }
                    Err(error) => report.failed.push(failure("contract.unhappiness".to_owned(), error)),
                }
            }
            return Ok(report);
        }
        TeamAction::MaxMorale => &[("morale", 20)],
        TeamAction::MinMorale => &[("morale", 1)],
        TeamAction::MinHappiness => MOOD_SUNK,
        TeamAction::MinFitness => DRAINED,
        TeamAction::Refresh => RESTED,
        TeamAction::MaxAttributes | TeamAction::MinAttributes => &[],
    };
    let targets: Vec<(Target, String)> = members
        .iter()
        .filter_map(|member| connection.players.get(member.uid))
        .map(|player| (player.target(), player.name.clone()))
        .collect();
    let operations = if action == TeamAction::MaxAttributes {
        connection.attributes_at(20)
    } else if action == TeamAction::MinAttributes {
        connection.attributes_at(1)
    } else {
        values
            .iter()
            .map(|&(key, value)| Ok((connection.session.field(Entity::Player, key)?, Operation::Set { value })))
            .collect::<Result<Vec<_>, EditError>>()?
    };
    let plan = connection.session.plan_mass_edit(&targets, &operations)?;
    Ok(connection.write_planned(Entity::Player, plan.planned, batch))
}

/// Sets every attribute of the player `uid` to `level` (1 to 20), and injury proneness and dirtiness, where lower is
/// better, to 21 - `level`; at 20 also his current and potential ability to 200, and at 1 to 1: what Max attributes and
/// Min attributes do for a team. The changes are logged as one batch, which
/// `undo_batch` undoes.
#[tauri::command]
fn set_attributes(state: State<'_, AppState>, uid: u32, level: i64) -> Result<MassReport, Failure> {
    if !(1..=20).contains(&level) {
        return Err(Failure::new("attributes.level", "Choose a value from 1 to 20."));
    }
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let player = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?;
    let targets = [(player.target(), player.name.clone())];
    let plan = connection.session.plan_mass_edit(&targets, &connection.attributes_at(level))?;
    let batch = connection.fresh_id();
    let mut report = connection.write_planned(Entity::Player, plan.planned, batch);
    // An attribute that could not be read is said, not passed over: it is one player, not a team.
    report.failed.extend(plan.skipped.into_iter().map(|skipped| MassFailure {
        uid: skipped.uid,
        name: skipped.name,
        field: skipped.field,
        error: Failure { code: skipped.code, params: skipped.params, message: skipped.reason },
    }));
    Ok(report)
}

/// The refusal of a mass edit of `count`, more than one takes.
fn too_many(count: usize) -> Failure {
    let message = format!("{count} match. Narrow the search or the filters to {MASS_LIMIT} or fewer for a mass edit.");
    Failure::new("mass.tooMany", message).with("count", count).with("limit", MASS_LIMIT)
}

/// Keeps of `targets` only those with one of the `selected` UIDs, e.g. the rows ticked in a list. Every one of them
/// has to be there: a mass edit never quietly covers fewer than were chosen.
fn keep_selected(targets: &mut Vec<(Target, String)>, selected: Vec<u32>) -> Result<(), Failure> {
    let selected: BTreeSet<u32> = selected.into_iter().collect();
    targets.retain(|(target, _)| selected.contains(&target.uid));
    if targets.len() != selected.len() {
        return Err(Failure::new(
            "mass.selectionChanged",
            "Some of what you selected could not be found. Clear the selection and choose again.",
        ));
    }
    Ok(())
}

/// Works out a mass edit: `operations` applied to every player, member of staff or club
/// that `query` and the entity's filter select, or only to the `selected` UIDs of them, from
/// the values the game holds now, and with `freeze` their attributes or money frozen (true) or
/// unfrozen, as `freeze_attributes`, `freeze_staff_attributes` and `freeze_money` do for one. A
/// freeze needs no operations.
/// Nothing is written; the plan waits for `apply_mass_edit` with the preview's id.
#[tauri::command]
fn plan_mass_edit(
    state: State<'_, AppState>,
    entity: Entity,
    query: String,
    filters: Filters,
    operations: Vec<MassOperation>,
    freeze: Option<bool>,
    selected: Option<Vec<u32>>,
) -> Result<MassPreview, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    if operations.is_empty() && freeze.is_none() {
        return Err(Failure::new("mass.noOperations", "Choose at least one field to change."));
    }
    let mut targets = connection.select(entity, &query, filters);
    if let Some(selected) = selected {
        keep_selected(&mut targets, selected)?;
    }
    if targets.len() > MASS_LIMIT {
        return Err(too_many(targets.len()));
    }
    let operations = operations
        .into_iter()
        .map(|op| Ok((connection.session.field(entity, &op.field)?, op.operation)))
        .collect::<Result<Vec<_>, EditError>>()?;
    // Without operations nobody "already has these values": the plan is the freeze alone.
    let (planned, unchanged, skipped) = if operations.is_empty() {
        (Vec::new(), 0, Vec::new())
    } else {
        let plan = connection.session.plan_mass_edit(&targets, &operations)?;
        (plan.planned, plan.unchanged, plan.skipped)
    };
    let freeze = freeze.map(|frozen| {
        let uids = targets.iter().map(|(target, _)| target.uid);
        BatchFreeze { entity, frozen, uids: uids.filter(|&uid| connection.is_frozen(entity, uid) != frozen).collect() }
    });
    let id = connection.fresh_id();
    let preview = MassPreview {
        id,
        targets: targets.len(),
        unchanged,
        changes: planned.len(),
        rows: planned.iter().take(PREVIEW_ROWS).cloned().collect(),
        skipped_count: skipped.len(),
        skipped: skipped.into_iter().take(PREVIEW_ROWS).collect(),
        freeze: freeze.as_ref().map(|freeze| FreezeCount { frozen: freeze.frozen, count: freeze.uids.len() }),
    };
    connection.mass = Some(PendingMass { id, entity, planned, freeze });
    Ok(preview)
}

#[tauri::command]
fn capture_player_template(
    state: State<'_, AppState>,
    uid: u32,
    name: String,
    groups: Vec<TemplateGroup>,
) -> Result<PlayerTemplate, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    let target = connection.players.get(uid).ok_or_else(|| not_found(Entity::Player, uid))?.target();
    connection
        .session
        .capture_player_template(&target, name, &groups)
        .map_err(|err| Failure::new("template.invalid", err.to_string()))
}

#[tauri::command]
fn validate_player_template(state: State<'_, AppState>, template: PlayerTemplate) -> Result<usize, Failure> {
    let guard = state.0.lock()?;
    let connection = guard.as_ref().ok_or_else(not_connected)?;
    template
        .operations(&connection.session.fields(Entity::Player))
        .map(|operations| operations.len())
        .map_err(|err| Failure::new("template.invalid", err.to_string()))
}

/// Resolve a portable template against this build and stable player identities, then
/// use the same conditional writes and undo history as an ordinary bulk edit.
#[tauri::command]
fn plan_player_template(
    state: State<'_, AppState>,
    template: PlayerTemplate,
    query: String,
    filters: Filters,
    selected: Option<Vec<u32>>,
) -> Result<MassPreview, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    // An invalid request must not leave an older template preview applyable.
    connection.mass = None;
    let fields = connection.session.fields(Entity::Player);
    let operations = template.operations(&fields).map_err(|err| Failure::new("template.invalid", err.to_string()))?;
    let mut targets = connection.select(Entity::Player, &query, filters);
    if let Some(selected) = selected {
        keep_selected(&mut targets, selected)?;
    }
    if targets.is_empty() || targets.len() > MASS_LIMIT {
        return Err(Failure::new(
            "template.targetCount",
            format!("Select 1–{MASS_LIMIT} players; {} match.", targets.len()),
        ));
    }
    let plan = connection.session.plan_mass_edit(&targets, &operations)?;
    let id = connection.fresh_id();
    let preview = MassPreview {
        id,
        targets: targets.len(),
        unchanged: plan.unchanged,
        changes: plan.planned.len(),
        rows: plan.planned.iter().take(PREVIEW_ROWS).cloned().collect(),
        skipped_count: plan.skipped.len(),
        skipped: plan.skipped.into_iter().take(PREVIEW_ROWS).collect(),
        freeze: None,
    };
    connection.mass = Some(PendingMass { id, entity: Entity::Player, planned: plan.planned, freeze: None });
    Ok(preview)
}

/// Writes the mass edit previewed as `id`, exactly as it was shown: each change only while
/// the game still holds the value it was planned from. The changes are logged as one batch.
/// Its freeze comes after them, so that what is frozen is held at the values just written; one
/// that cannot be frozen does not stop the rest. The app remembers what is frozen for this save.
#[tauri::command]
fn apply_mass_edit(state: State<'_, AppState>, file: State<'_, FrozenFile>, id: u32) -> Result<MassReport, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let pending = match connection.mass.take() {
        Some(pending) if pending.id == id => pending,
        other => {
            connection.mass = other;
            return Err(Failure::new("mass.outOfDate", "This preview is out of date. Preview the mass edit again."));
        }
    };
    let batch = connection.fresh_id();
    let mut report = connection.write_planned(pending.entity, pending.planned, batch);
    if let Some(wanted) = pending.freeze {
        let froze = connection.freeze_all(file.0.as_deref(), wanted.entity, &wanted.uids, wanted.frozen);
        report.freeze = Some(FreezeReport {
            frozen: wanted.frozen,
            count: froze.done.len(),
            failed: froze.failed,
            error: froze.error,
        });
        if !froze.done.is_empty() {
            connection.frozen.batches.insert(batch, BatchFreeze { uids: froze.done, ..wanted });
        }
    }
    Ok(report)
}

/// Undoes every change of the mass edit `batch` that is not undone yet, newest first: what held a happiness edit
/// before the edit, each on its own, as all of them are in the batch.
/// Changes the game has changed since are left as they are and reported. What the mass
/// edit froze is unfrozen, and what it unfroze is frozen again at what it is now.
#[tauri::command]
fn undo_batch(state: State<'_, AppState>, file: State<'_, FrozenFile>, batch: u32) -> Result<BatchUndo, Failure> {
    let mut guard = state.0.lock()?;
    let connection = guard.as_mut().ok_or_else(not_connected)?;
    let ids: Vec<usize> = connection
        .log
        .iter()
        .rev()
        .filter(|logged| logged.batch == Some(batch) && logged.undone_at.is_none() && !logged.earlier_game)
        .map(|logged| logged.id)
        .collect();
    let mut report = BatchUndo { undone: 0, failed: Vec::new(), freeze: None };
    for id in ids {
        match connection.undo_one(id) {
            Ok(_) => report.undone += 1,
            Err(error) => report.failed.push(BatchUndoFailure { id, error }),
        }
    }
    if let Some(made) = connection.frozen.batches.remove(&batch) {
        let back = connection.freeze_all(file.0.as_deref(), made.entity, &made.uids, !made.frozen);
        report.freeze = Some(FreezeCount { frozen: !made.frozen, count: back.done.len() });
    }
    Ok(report)
}

/// Shows the main window in front of every other, restored if it was minimized.
fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// The app's config. A debug build takes its own identifier, and with it its own data folder: what it freezes is
/// never put back by the installed app, nor the other way round.
fn context() -> tauri::Context {
    let mut context = tauri::generate_context!();
    if cfg!(debug_assertions) {
        context.config_mut().identifier = DEBUG_IDENTIFIER.into();
    }
    context
}

/// The commands the scout card's window calls: it reads the one player, member of staff or club it shows.
const CARD_COMMANDS: [&str; 7] = [
    "scout_card_shown",
    "scout_card_ready",
    "scout_card_open",
    "player_details",
    "player_scout",
    "staff_details",
    "club_details",
];

/// Whether the window `label` may call `command`. Only the main window edits the game, sets up the bridge or
/// writes files: any other window, the scout card's or one added later, gets the card's reads and nothing else.
fn window_may_call(label: &str, command: &str) -> bool {
    label == "main" || CARD_COMMANDS.contains(&command)
}

/// `handler`, refusing a command its window may not call.
fn per_window<R: tauri::Runtime>(
    handler: impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static,
) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
    move |invoke| {
        if !window_may_call(invoke.message.webview_ref().label(), invoke.message.command()) {
            invoke.resolver.reject("This window cannot do that.");
            return true;
        }
        handler(invoke)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // One FM Lens at a time, as two would edit the same career: opening another copy, from anywhere, brings this one's
    // window to the front instead. A development build may still run beside it.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| show_main_window(app)));
    builder
        // Opens the page of a new release in the browser (see app/src/update.ts).
        .plugin(tauri_plugin_opener::init())
        // Finds and installs a newer FM Lens (see app/src/update.ts).
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::default())
        .manage(Graphics::default())
        .manage(GamePictures::default())
        .manage(scout_card::ScoutCard::default())
        .manage(update::WaitingUpdate::default())
        .setup(|app| {
            // Reading the packs' config files takes a moment: do it beside the window. FM keeps its user data
            // in the documents folder on Windows and in Application Support on macOS, or somewhere else, which
            // GRAPHICS_FOLDER can name.
            #[cfg(target_os = "macos")]
            let user_data = app.path().data_dir();
            #[cfg(not(target_os = "macos"))]
            let user_data = app.path().document_dir();
            let root = match std::env::var_os(GRAPHICS_FOLDER) {
                Some(folder) => Some(PathBuf::from(folder)),
                None => user_data.ok().map(|folder| GraphicsIndex::default_root(&folder, 27)),
            };
            let data = std::env::var_os(DATA_FOLDER).map(PathBuf::from).or_else(|| app.path().app_data_dir().ok());
            app.manage(Histories::new(data.as_ref().map(|folder| folder.join(scouting::HISTORY_FOLDER))));
            if let Some(folder) = data.as_ref() {
                audit::start(folder.join(audit::EDIT_LOG_FOLDER).join(audit::EDIT_LOG_FILE));
            }
            app.manage(FrozenFile(data.map(|folder| folder.join(FROZEN_FILE))));
            let exports = std::env::var_os(EXPORTS_FOLDER)
                .map(PathBuf::from)
                .or_else(|| app.path().document_dir().ok().map(|folder| folder.join("FM Lens").join("Exports")));
            app.manage(ExportsFolder(exports));
            // Stage the bundled helper for FM's next normal launch. A running game keeps
            // serving through its existing helper; compatibility is discovered on connection.
            bridge::refresh(app.handle());
            scout_card::start(app.handle());
            // Frozen money and attributes: every little while, what the game took from them is put back. Once FM has
            // moved its lists, which stops every write, the game is read again, frozen or not. So it is once FM has
            // added players to them, a youth intake say: until then no list or squad of the app's has them.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let (mut next_read, mut rested) = (Instant::now(), Instant::now());
                let mut settling = Settling::default();
                loop {
                    std::thread::sleep(FREEZE_EVERY);
                    let state = handle.state::<AppState>();
                    let behind = match state.0.lock().as_deref_mut() {
                        Ok(Some(connection)) => {
                            let moved = connection.stale();
                            if !moved && !connection.frozen.is_empty() {
                                connection.hold_frozen();
                            }
                            let settled = settling.settled(connection.session.changed_lists());
                            (moved || settled).then(|| (connection.session.process.pid(), moved))
                        }
                        _ => None,
                    };
                    let now = Instant::now();
                    if let Some((pid, moved)) = behind
                        && now >= next_read
                        && (moved || now >= rested)
                    {
                        match read_again_once_changed(&handle, pid) {
                            // Longer where reading the game is slow, in a large database.
                            Ok(()) => rested = Instant::now() + READ_AGAIN_REST.max(now.elapsed() * 10),
                            Err(err) => {
                                eprintln!(
                                    "FM Lens could not read the game again after FM changed its lists: {}",
                                    err.message
                                );
                                next_read = Instant::now() + READ_AGAIN_RETRY;
                            }
                        }
                    }
                }
            });
            let graphics = app.state::<Graphics>().0.clone();
            std::thread::spawn(move || {
                let index = root.map_or_else(GraphicsIndex::default, |root| GraphicsIndex::scan(&root));
                if let Ok(mut slot) = graphics.lock() {
                    *slot = Some(Arc::new(index));
                }
            });
            Ok(())
        })
        // Beside the window: a picture of the game is unpacked and made smaller before it is sent.
        .register_asynchronous_uri_scheme_protocol("fmgfx", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let response =
                    picture_response(&app.state::<Graphics>(), &app.state::<GamePictures>(), request.uri().path());
                responder.respond(response);
            });
        })
        .invoke_handler(per_window(tauri::generate_handler![
            detect_game,
            connect,
            current_connection,
            career,
            allow_editing,
            reload,
            search_players,
            scouting::player_scout,
            scouting::top_players_list,
            scouting::top_places_list,
            club_kits,
            search_staff,
            search_clubs,
            search_nations,
            search_stadiums,
            stadium_clubs,
            search_officials,
            search_competitions,
            competition_rules,
            search_awards,
            export_players,
            open_export,
            show_export,
            edit_log_status,
            export_edit_log,
            save_card,
            player_details,
            staff_details,
            club_details,
            nation_details,
            nations_detailed,
            list_nations,
            freeze_money,
            frozen_clubs,
            protect_squad,
            change_rival,
            add_rival,
            set_kit_colour,
            set_club_debt,
            set_club_sponsorship,
            add_sponsorship,
            remove_sponsorship,
            add_club_link,
            remove_club_link,
            set_club_link,
            protected_clubs,
            freeze_attributes,
            frozen_players,
            freeze_staff_attributes,
            frozen_staff,
            frozen_selection,
            edit_fields,
            read_values,
            apply_edits,
            change_log,
            refresh_game_ui,
            undo_change,
            plan_mass_edit,
            capture_player_template,
            validate_player_template,
            plan_player_template,
            apply_mass_edit,
            undo_batch,
            plan_club_move,
            move_player,
            plan_release,
            release_player,
            plan_club_swap,
            swap_players,
            plan_staff_move,
            move_staff,
            board_members,
            plan_board_swap,
            swap_board,
            plan_manager_move,
            move_manager,
            search_national_teams,
            plan_national_move,
            move_to_nation,
            change_staff_job,
            plan_staff_job,
            staff_jobs,
            heal_player,
            lift_bans,
            remove_unhappiness,
            close_promise,
            injury_kinds,
            add_injury,
            set_work_permit,
            rename_club,
            remove_objective,
            add_objective,
            settle_objective,
            rename_stadium,
            share_ground,
            game_club_names,
            work_permit_needed,
            start_loan,
            plan_end_loan,
            end_loan,
            sign_free_agent,
            sign_free_agent_later,
            plan_cancel_future_transfers,
            cancel_future_transfers,
            plan_withdraw_offers,
            withdraw_offers,
            end_offer,
            set_interest,
            keep_playing,
            keep_working,
            change_tie,
            remove_tie,
            add_tie,
            change_preference,
            point_preference,
            add_preference,
            remove_preference,
            change_language,
            add_language,
            language_choices,
            remove_language,
            change_injury,
            remove_injury,
            change_clause,
            change_bonus,
            change_bonus_condition,
            bonus_targets,
            remove_clause,
            add_clause,
            homegrown_rules,
            club_squads,
            club_staff,
            set_captain,
            team_action,
            set_attributes,
            graphics_info,
            can_self_update,
            debug_build,
            update::download_update,
            update::restart_app,
            system_version,
            bridge::bridge_status,
            bridge::set_up_bridge,
            bridge::remove_bridge,
            scout_card::set_scout_card,
            scout_card::scout_card_shown,
            scout_card::scout_card_ready,
            scout_card::scout_card_open
        ]))
        // The scout card's window would keep the app running once the main window has closed.
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                scout_card::close(window.app_handle());
            }
        })
        .build(context())
        .expect("error while running tauri application")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                update::install_on_exit(app);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_edit_refreshes_each_once_and_a_large_one_only_the_open_views() {
        let twice = vec![(Entity::Player, 7), (Entity::Club, 7), (Entity::Player, 7), (Entity::Player, 3)];
        assert_eq!(refreshed_singly(twice), [(Entity::Player, 7), (Entity::Club, 7), (Entity::Player, 3)]);

        // Every field changed adds its player again: only different ones count towards the limit.
        let edits = |players: usize| (0..players as u32 * 5).map(|n| (Entity::Player, n / 5)).collect::<Vec<_>>();
        assert_eq!(refreshed_singly(edits(REFRESH_SINGLY_LIMIT)).len(), REFRESH_SINGLY_LIMIT);
        assert!(refreshed_singly(edits(REFRESH_SINGLY_LIMIT + 1)).is_empty());
        assert!(refreshed_singly(edits(MASS_LIMIT)).is_empty());
        assert!(refreshed_singly(Vec::new()).is_empty());
    }

    #[test]
    fn only_a_file_an_export_writes_is_opened() {
        let folder = std::env::temp_dir().join(format!("fmlens-exported-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("inner")).unwrap();
        let written = ["players-2027-01-02.csv", "players.json", "card-post.png", "edit-log-0123456789ab.log"];
        for name in written.into_iter().chain(["run.command", "run.csv.app", "plain"]) {
            std::fs::write(folder.join(name), b"x").unwrap();
        }
        std::fs::write(folder.join("inner").join("players.csv"), b"x").unwrap();
        let exports = ExportsFolder(Some(folder.clone()));
        for name in written {
            assert!(exported_file(&exports, &folder.join(name)).is_ok(), "{name}");
        }
        for name in ["run.command", "run.csv.app", "plain", "inner", "missing.csv", "inner/players.csv"] {
            assert!(exported_file(&exports, &folder.join(name)).is_err(), "{name}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(folder.join("run.command"), folder.join("link.csv")).unwrap();
            assert!(exported_file(&exports, &folder.join("link.csv")).is_err(), "a link to a program");
        }
        assert!(exported_file(&ExportsFolder(None), &folder.join("players.json")).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn only_the_main_window_calls_every_command() {
        assert!(window_may_call("main", "set_attributes"));
        assert!(window_may_call(scout_card::LABEL, "player_details"));
        assert!(window_may_call(scout_card::LABEL, "scout_card_ready"));
        for command in ["set_attributes", "set_up_bridge", "connect", "save_card", "allow_editing", "restart_app"] {
            assert!(!window_may_call(scout_card::LABEL, command), "{command}");
            assert!(!window_may_call("another", command), "{command}");
        }
    }

    /// A player of 25, CA 150, rating `st` as a striker.
    fn summary(uid: u32, st: u8) -> PlayerSummary {
        let mut position_ratings = [1u8; 15];
        position_ratings[12] = st;
        PlayerSummary {
            uid,
            name: format!("Player {uid}"),
            full_name: None,
            date_of_birth: None,
            age: Some(25),
            nation: None,
            nation_uid: None,
            nation_address: 0,
            club: None,
            club_uid: None,
            positions: Vec::new(),
            contract_expires: None,
            current_ability: 150,
            potential_ability: 160,
            position_ratings,
            attributes: Vec::new(),
            base: fmlens_core::Base::default(),
            transfer_listed: false,
            loan_listed: false,
            height_cm: 180,
            wage: None,
            transfer_value: None,
            current_reputation: 5000,
            personality: [10; 8],
            traits: 0,
            address: 0,
            shift: 0,
            index: 0,
        }
    }

    #[test]
    fn a_mass_edit_changes_the_players_the_list_shows() {
        let player = summary;
        // As the player list sends them while it is compared with player 1 and ranked for strikers.
        let filters: Filters = serde_json::from_str(
            r#"{"playerFilter":{},"best":{"weights":[{"key":"finishing","weight":1}],"positions":["st"]},"leftOut":1}"#,
        )
        .unwrap();
        let filter = filters.player_filter.unwrap_or_default();
        let best = filters.best.unwrap_or_default();
        let listed = |p: &PlayerSummary| player_listed(p, &filter, &best, filters.left_out);
        assert!(!listed(&player(1, 20)), "the compared player");
        assert!(listed(&player(2, 20)));
        assert!(!listed(&player(3, 10)), "no striker");
        // Without them, as before.
        let plain: Filters = serde_json::from_str(r#"{"playerFilter":{}}"#).unwrap();
        let anyone = |p: &PlayerSummary| {
            player_listed(p, &plain.player_filter.clone().unwrap_or_default(), &BestFor::default(), plain.left_out)
        };
        assert!(anyone(&player(1, 20)) && anyone(&player(3, 10)));
    }

    #[test]
    fn an_export_keeps_the_order_the_list_shows() {
        let player = |uid: u32, finishing: u8, ability: u16| PlayerSummary {
            attributes: vec![finishing; 64],
            current_ability: ability,
            ..summary(uid, 20)
        };
        let players = [player(1, 10, 170), player(2, 18, 120), player(3, 14, 150)];
        let order = |order: Option<PlayerOrder>, best: &BestFor| {
            let mut hits: Vec<&PlayerSummary> = players.iter().collect();
            sort_listed(&mut hits, order, None, best);
            hits.iter().map(|p| p.uid).collect::<Vec<_>>()
        };
        let finishers: BestFor =
            serde_json::from_str(r#"{"weights":[{"key":"finishing","weight":1}],"positions":[]}"#).unwrap();
        assert_eq!(order(None, &finishers), [2, 3, 1], "best for finishing first");
        let by_ability = PlayerOrder { by: PlayerSort::CurrentAbility, ascending: false };
        assert_eq!(order(Some(by_ability), &finishers), [1, 3, 2], "a column wins over Best for");
        assert_eq!(order(None, &BestFor::default()), [1, 2, 3], "as the search found them");
    }

    #[test]
    fn a_card_keeps_only_the_names_the_app_gives_it() {
        assert!(card_stem_ok("lamine-yamal-post-2026-07-18"));
        assert!(card_stem_ok("player-story"));
        for stem in ["", "con", "../secret-post", "Lamine-post", "a/b-post", "a\\b-post", "name-post.png"] {
            assert!(!card_stem_ok(stem), "{stem}");
        }
        assert!(!card_stem_ok(&"a-".repeat(49)));
    }

    #[test]
    fn a_selection_keeps_exactly_the_chosen_targets() {
        let target = |uid: u32| (Target { entity: Entity::Player, uid, address: 0, shift: 0 }, format!("Player {uid}"));
        let listed = || vec![target(1), target(2), target(3)];
        let uids = |targets: &[(Target, String)]| targets.iter().map(|(target, _)| target.uid).collect::<Vec<_>>();

        // Whatever order they were ticked in, and however often one is named.
        let mut targets = listed();
        keep_selected(&mut targets, vec![3, 1, 3]).unwrap();
        assert_eq!(uids(&targets), [1, 3]);

        // One that is not there is refused, rather than leaving a mass edit on fewer than were chosen.
        let mut targets = listed();
        assert_eq!(keep_selected(&mut targets, vec![1, 4]).unwrap_err().code, "mass.selectionChanged");
        // No selection at all is not "everyone".
        let mut targets = listed();
        keep_selected(&mut targets, Vec::new()).unwrap();
        assert!(targets.is_empty());
    }

    #[test]
    fn a_new_file_never_replaces_one() {
        let folder = std::env::temp_dir().join(format!("fmlens-new-file-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (first, _) = new_file(&folder, "card-post", "png").unwrap();
        let (second, _) = new_file(&folder, "card-post", "png").unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(first.file_name().unwrap(), "card-post.png");
        assert_eq!(second.file_name().unwrap(), "card-post-2.png");
    }

    #[test]
    fn a_picker_lists_the_person_s_side_of_the_game_first() {
        let club = |uid: u32, women: bool, reputation: u16| fmlens_core::ClubSummary {
            uid,
            name: format!("Club {uid}"),
            short_name: None,
            women,
            reputation: Some(reputation),
            founded: None,
            nation: None,
            nation_uid: None,
            address: 0,
            index: 0,
        };
        // As the search finds them: highest reputation first, the women's clubs on a scale of their own.
        let found = [club(1, true, 9000), club(2, false, 8000), club(3, true, 7000), club(4, false, 6000)];
        let order = |women: bool| {
            let mut hits: Vec<&fmlens_core::ClubSummary> = found.iter().collect();
            own_side_first(&mut hits, women);
            hits.iter().map(|club| club.uid).collect::<Vec<_>>()
        };
        assert_eq!(order(false), [2, 4, 1, 3]);
        assert_eq!(order(true), [1, 3, 2, 4]);
        // The club you manage before them all, unless the person is at it.
        let yours = |at: Option<u32>| {
            let mut hits: Vec<&fmlens_core::ClubSummary> = found.iter().collect();
            own_side_first(&mut hits, false);
            your_clubs_first(&mut hits, &[4], at);
            hits.iter().map(|club| club.uid).collect::<Vec<_>>()
        };
        assert_eq!(yours(None), [4, 2, 1, 3]);
        assert_eq!(yours(Some(2)), [4, 2, 1, 3]);
        assert_eq!(yours(Some(4)), [2, 4, 1, 3]);
    }

    #[test]
    fn cancelling_an_offer_retires_only_its_active_signing_undo() {
        let signing = |player, offer| LoggedChange {
            id: 1,
            at: 0,
            name: "Test signing".to_owned(),
            change: Change {
                entity: Entity::Player,
                uid: player,
                field: "club".to_owned(),
                old: 0,
                new: 617,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds: None,
            undo: Some(Undo::SignedLater(AgreedSigning {
                player,
                club: 617,
                joins: FmDate { year: 2028, month: 1, day: 1 },
                offer,
            })),
        };
        let mut earlier = signing(7, 42);
        earlier.earlier_game = true;
        let mut undone = signing(7, 42);
        undone.undone_at = Some(1);
        let mut field = signing(7, 42);
        field.undo = None;
        let mut log = vec![signing(7, 42), signing(7, 43), signing(8, 42), earlier, undone, field];
        let transfer = FutureTransfer {
            offer: 42,
            club: None,
            club_uid: Some(617),
            joins: Some(FmDate { year: 2028, month: 1, day: 1 }),
        };
        let preview = CancelPreview {
            uid: 7,
            id: 5,
            transfers: vec![PlannedCancel { transfer: transfer.clone(), undoable: true }],
        };
        assert!(preview.clone().confirmed(4, 7, &log).is_err());
        assert!(preview.clone().confirmed(5, 8, &log).is_err());
        assert!(preview.clone().confirmed(5, 7, &log).is_ok());
        assert!(!live_signing(&log[0], 7, &FutureTransfer { club_uid: Some(618), ..transfer.clone() }));
        assert!(!live_signing(&log[0], 7, &FutureTransfer { joins: None, ..transfer.clone() }));
        let retired = retire_cancelled_signing(&mut log, 7, &transfer);
        assert!(preview.confirmed(5, 7, &log).is_err());
        assert!(matches!(retired, Some((1, AgreedSigning { player: 7, offer: 42, .. }))));
        assert!(!is_undoable(&log[0].undo));
        assert!(log[0].undone_at.is_none(), "cancellation is not an Undo of the historical signing");
        assert_eq!(serde_json::to_value(&log[0]).unwrap()["permanent"], true);
        assert!(log[1..].iter().all(|entry| is_undoable(&entry.undo)));
        assert!(retire_cancelled_signing(&mut log, 7, &transfer).is_none(), "nothing live is left to retire");
        assert!(!is_undoable(&log[0].undo), "retiring an undo is idempotent");
    }

    #[test]
    fn a_happiness_edit_is_undone_with_what_holds_it() {
        let change = |id, field: &str, holds| LoggedChange {
            id,
            at: 0,
            name: "Test player".to_owned(),
            change: Change {
                entity: Entity::Player,
                uid: 7,
                field: field.to_owned(),
                old: 0,
                new: 1,
                record: Vec::new(),
            },
            undone_at: None,
            earlier_game: false,
            team: None,
            batch: None,
            moved: None,
            captaincy: None,
            tie: None,
            clause: None,
            renamed: None,
            holds,
            undo: None,
        };
        // Two happiness edits, each with what it ended or moved to be held, and a change of something else.
        let log = || {
            vec![
                change(1, "contract.happiness", None),
                change(2, "contract.unhappiness", Some(1)),
                change(3, "morale", Some(1)),
                change(4, "attribute.finishing", None),
                change(5, "contract.happiness", None),
                change(6, "morale", Some(5)),
            ]
        };
        // The edit takes what holds it, newest first; either of those takes the edit, then the other.
        assert_eq!(undone_with(&log(), 1), [3, 2]);
        assert_eq!(undone_with(&log(), 3), [1, 2]);
        assert_eq!(undone_with(&log(), 2), [1, 3]);
        assert_eq!(undone_with(&log(), 6), [5]);
        // Any other change goes back alone, and one that is not listed takes nothing.
        assert!(undone_with(&log(), 4).is_empty());
        assert!(undone_with(&log(), 9).is_empty());
        // What is undone already, or was made in an earlier game, is left out.
        let mut log = log();
        log[0].undone_at = Some(1);
        log[1].earlier_game = true;
        assert!(undone_with(&log, 3).is_empty());
        assert_eq!(undone_with(&log, 5), [6]);
        // Each is found where it is listed, and one that is not listed nowhere.
        assert!(log.iter().enumerate().all(|(at, logged)| place_of(&log, logged.id) == Some(at)));
        assert_eq!((place_of(&log, 0), place_of(&log, 7), place_of(&[], 1)), (None, None, None));
    }

    #[test]
    fn a_debug_build_keeps_its_own_identifier() {
        assert_eq!(context().config().identifier, DEBUG_IDENTIFIER);
    }

    fn at(uid: u32, address: u64) -> Target {
        Target { entity: Entity::Player, uid, address, shift: 0 }
    }

    #[test]
    fn a_game_that_played_on_holds_the_same_objects() {
        // One player removed since, the others where they were: the game moved on.
        assert!(same_objects([(at(1, 0x1000), Some(at(1, 0x1000))), (at(2, 0x2000), None)]));
        // A save loaded since made him afresh.
        assert!(!same_objects([(at(1, 0x1000), Some(at(1, 0x1000))), (at(2, 0x2000), Some(at(2, 0x9000)))]));
        // Nobody is left to tell.
        assert!(!same_objects([(at(1, 0x1000), None)]));
        assert!(!same_objects([]));
    }

    #[test]
    fn a_game_that_played_on_may_give_a_few_players_a_new_place() {
        // One of fifty became a player-coach, which gives him a new block: still the same game.
        let kept = (1..50).map(|uid| (at(uid, u64::from(uid) << 12), Some(at(uid, u64::from(uid) << 12))));
        let coach = Target { shift: 0xf8, ..at(50, 50 << 12) };
        assert!(same_objects(kept.clone().chain([(at(50, 50 << 12), Some(coach))])));
        // Every one of them somewhere else: a save was loaded.
        let afresh = (1..50).map(|uid| (at(uid, u64::from(uid) << 12), Some(at(uid, u64::from(uid) << 20))));
        assert!(!same_objects(afresh));
        // One in ten moved is too many to be only the game playing on.
        let tenth = (1..10).map(|uid| (at(uid, u64::from(uid)), Some(at(uid, u64::from(uid)))));
        assert!(!same_objects(tenth.chain([(at(10, 10), Some(at(10, 0x9000)))])));
    }

    #[test]
    fn reading_the_same_game_again_keeps_the_floors() {
        let held = || {
            let mut frozen = Frozen::default();
            // Frozen at -£5,446,930, then the club earned more: that is the floor now.
            frozen.money.insert(617, BTreeMap::from([(BALANCE.to_owned(), -5_051_283)]));
            frozen.attributes.insert(7, BTreeMap::from([("attributes.free_kicks".to_owned(), 13)]));
            frozen.staff_attributes.insert(9, BTreeMap::from([("attributes.coaching".to_owned(), 15)]));
            frozen.refused.insert("club 617".to_owned());
            frozen
        };
        let mut old = held();
        let carried = Frozen::carry_over(&mut old, true).expect("the same game keeps what is frozen");
        assert_eq!(carried.money, held().money);
        assert_eq!(carried.attributes, held().attributes);
        assert_eq!(carried.staff_attributes, held().staff_attributes);
        assert_eq!(carried.refused, held().refused, "a refusal already logged is not logged again");
        assert!(old.is_empty());
        // Another save: nothing carries over, and the file freezes that save's afresh.
        assert!(Frozen::carry_over(&mut held(), false).is_none());
    }

    #[test]
    fn a_written_balance_or_transfer_budget_is_what_a_frozen_club_is_held_at() {
        let mut frozen = Frozen::default();
        frozen.money.insert(617, BTreeMap::from([(BALANCE.to_owned(), 1_000), (TRANSFER_BUDGET.to_owned(), 641)]));
        // Frozen without its transfer budget: an overspent one is left to the game.
        frozen.money.insert(602, BTreeMap::from([(BALANCE.to_owned(), 5_000)]));
        let wrote = |uid, field: &str, new| Change {
            entity: Entity::Club,
            uid,
            field: field.to_owned(),
            old: 0,
            new,
            record: Vec::new(),
        };
        // Lowered by the editor: not put back as if the game had taken it.
        frozen.note(&wrote(617, TRANSFER_BUDGET, 0), 0);
        frozen.note(&wrote(617, BALANCE, 400), 400);
        frozen.note(&wrote(602, TRANSFER_BUDGET, 9_000), 9_000);
        frozen.note(&wrote(617, "finance.total_wage_budget", 7), 7);
        assert_eq!(frozen.money[&617], BTreeMap::from([(BALANCE.to_owned(), 400), (TRANSFER_BUDGET.to_owned(), 0)]));
        assert_eq!(frozen.money[&602], BTreeMap::from([(BALANCE.to_owned(), 5_000)]));
    }

    #[test]
    fn a_frozen_player_keeps_his_current_ability_with_his_attributes() {
        let layout = fmlens_core::layout_for(27).expect("a layout for FM27");
        let held = held_fields(fmlens_core::fields(&layout, Entity::Player));
        let keys: Vec<&str> = held.iter().map(|field| field.key.as_str()).collect();
        // The attributes first, for the check they share, then the ability the game lowers with them.
        assert!(keys.first().is_some_and(|key| key.starts_with("attribute.")));
        assert_eq!(keys.last(), Some(&CURRENT_ABILITY));
        assert_eq!(keys.iter().filter(|key| !key.starts_with("attribute.")).count(), 1);
        assert!(keys.contains(&"attribute.pace") && keys.contains(&"attribute.injury_proneness"));
        // Higher is better for it, as for most attributes.
        assert!(!LOWER_IS_BETTER.contains(&CURRENT_ABILITY));
    }

    #[test]
    fn staff_freezes_are_remembered_and_older_files_still_read() {
        // A file from before staff freezes were remembered.
        let older: Remembered = serde_json::from_str(r#"{"saves":{"Steam:7":{"players":[1],"clubs":[2]}}}"#).unwrap();
        let save = &older.saves["Steam:7"];
        assert!(save.staff.is_empty() && !save.is_empty());
        // A save with only a member of staff frozen is kept, and written with him.
        let mut remembered = Remembered::default();
        remembered.saves.entry("Steam:7".to_owned()).or_default().staff.insert(3);
        remembered.saves.retain(|_, save| !save.is_empty());
        let json = serde_json::to_string(&remembered).unwrap();
        let read: Remembered = serde_json::from_str(&json).unwrap();
        assert_eq!(read.saves["Steam:7"].staff, BTreeSet::from([3]));
    }

    #[test]
    fn a_swap_sends_each_player_to_the_club_the_other_leaves() {
        // Player 1 leaves club 10 for 20, player 2 leaves 20 for 10.
        assert_eq!(stale_swap_row((1, 10, 20), (2, 20, 10)), None);
        // Player 2's row named club 20, but the game has him at 30.
        assert_eq!(stale_swap_row((1, 10, 20), (2, 30, 10)), Some(2));
        // Player 1's row named club 10, but the game has him at 40.
        assert_eq!(stale_swap_row((1, 40, 20), (2, 20, 10)), Some(1));
    }

    #[test]
    fn a_release_preview_names_the_club_and_says_when_nothing_undoes_it() {
        let preview = |permanent| ReleasePreview { from: ClubName { uid: 7, name: "Fulham".to_owned() }, permanent };
        let json = |permanent| serde_json::to_value(preview(permanent)).expect("a preview serializes");
        assert_eq!(json(true), serde_json::json!({ "uid": 7, "name": "Fulham", "permanent": true }));
        assert_eq!(json(false), serde_json::json!({ "uid": 7, "name": "Fulham" }));
    }

    #[test]
    fn changed_lists_are_read_once_they_settle() {
        let listed = |players: u64, sum: u64| -> Lists { [Some((0x1000, players, sum)), Some((0x2000, 5, 9)), None] };
        let lists = |players: u64| listed(players, 7);
        let mut settling = Settling::default();
        // As the connection read them.
        assert!(!settling.settled(None));
        // FM is still adding players.
        assert!(!settling.settled(Some(lists(10))));
        assert!(!settling.settled(Some(lists(12))));
        // As at the look before, and still so while the read waits its turn.
        assert!(settling.settled(Some(lists(12))));
        assert!(settling.settled(Some(lists(12))));
        // Read again: a later change starts over.
        assert!(!settling.settled(None));
        assert!(!settling.settled(Some(lists(12))));
        // FM put a player elsewhere: the list is where it was and as long, and is read again all the same.
        assert!(!settling.settled(Some(listed(12, 8))));
        assert!(settling.settled(Some(listed(12, 8))));
    }
}

#[cfg(test)]
mod paging_tests {
    use super::*;
    #[derive(Clone)]
    struct Item(u32);
    impl Listed for Item {
        fn uid(&self) -> u32 {
            self.0
        }
        fn names(&self) -> String {
            "same".into()
        }
        fn display_name(&self) -> &str {
            "same"
        }
        fn rank(&self) -> i32 {
            1
        }
    }
    #[test]
    fn pages_cover_tied_results_without_duplicates_and_keep_total() {
        let index = SearchIndex::new((1..=451).rev().map(Item).collect());
        let mut ids = Vec::new();
        for offset in [0, 200, 400] {
            let result = page(&index, "", 200, offset, |_| true, |_| {});
            assert_eq!(result.total, 451);
            assert!(result.rows.len() <= 200);
            ids.extend(result.rows.iter().map(Listed::uid));
        }
        assert_eq!(ids, (1..=451).collect::<Vec<_>>());
        assert!(page(&index, "", 200, usize::MAX, |_| true, |_| {}).rows.is_empty());
        let filtered = page(&index, "", 200, 200, |i| i.0 % 2 == 0, |hits| hits.reverse());
        assert_eq!(filtered.total, 225);
        assert_eq!(filtered.rows.first().unwrap().0, 50);
        assert_eq!(filtered.rows.last().unwrap().0, 2);
        assert_eq!(page(&index, "", usize::MAX, 0, |_| true, |_| {}).rows.len(), 200);
    }
}
