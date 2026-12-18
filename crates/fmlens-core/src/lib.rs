//! Football Manager specific logic shared by the probe and the app: recognising a
//! running game, locating its entity arrays, decoding what they hold and changing it.

#![cfg(any(windows, target_os = "macos"))]

pub mod best;
mod bids;
mod board;
mod board_objectives;
#[cfg(target_os = "macos")]
pub mod bridge_setup;
mod calibrate;
mod clauses;
mod club_names;
pub use board_objectives::BoardItem;
mod club_vision;
mod objective_actions;
pub use objective_actions::{ACHIEVED, FAILED, PlanObjective};
pub use sponsorship_actions::{SPONSORSHIP_KINDS, SponsorshipDeal};
mod club_link_actions;
mod ground_actions;
mod sponsorship_actions;
pub use club_link_actions::{AFFILIATION_KINDS, ClubLinkDeal, ClubLinkPlan};
pub use ground_actions::GroundMove;
mod staff_places;
pub use staff_places::StaffPlace;
mod clubs;
mod coded;
mod cohesion;
mod competitions;
mod date;
mod details;
mod edit;
mod export;
mod fee_terms;
mod filter;
mod game;
mod game_calls;
mod graphics;
mod health;
mod index;
mod knowledge;
mod languages;
mod loans;
mod mass;
mod medical;
mod mood;
mod name_file;
mod national;
mod officials;
mod plans;
mod players;
mod position_records;
mod profile;
mod promises;
mod refresh;
mod relations;
mod retirement;
pub mod rtti;
mod save_system;
mod scan;
mod scouting;
mod session;
mod signing_report;
pub use signing_report::SigningReport;
mod squad;
mod staff;
mod staff_move;
mod tactics;
mod template;
mod text;
mod transfer;
mod work_permits;

pub use best::{BestFor, Fit, Weight, board_job};
pub use bids::{Bid, BidKind, InterestChange, InterestedClub};
pub use board::{BoardPlan, BoardSeat, BoardSwap, SEAT_JOBS};
pub use calibrate::{ArrayRef, EntityArrays, calibrate};
pub use clauses::{BonusSet, ClausePlan, ClauseSet, MOST_CLAUSE_AMOUNT, MOST_CLAUSE_CONDITION, RELEASE_CLAUSE};
pub use club_names::{ClubRenamed, GameNames, MOST_NAME_CHARS, StadiumRenamed, as_name};
pub use club_vision::{BoardAudit, BoardComparison, BoardLookup, VisionTarget};
pub use clubs::{
    BENEFACTORS, ClubDetails, ClubIndex, ClubLoan, ClubSummary, DEBT_FIELDS, Debt, DebtPlan, Finances, INCOME_SOURCES,
    Income, KITS, KitPart, KitPlan, OWNERSHIP, SPONSORSHIP_FIELDS, SUPPORTER_MIX, SUPPORTER_TRAITS, Sponsorship,
    SponsorshipPlan, StadiumClub, StadiumFilter, StadiumSummary, read_club_details, read_clubs, read_stadiums,
    stadium_owner,
};
pub use coded::Coded;
pub use cohesion::{Cohered, CohesionPlan, LEAST_FAMILIARITY, MOST_FAMILIARITY};
pub use competitions::{AwardSummary, CompetitionRule, CompetitionSummary, RuleValue, SeasonStage, SubsRules};
pub use date::FmDate;
pub use details::{
    ATTRIBUTE_GROUPS, Attribute, BonusCondition, Clause, CompetitionBonus, Contract, International, PERSONALITY,
    POSITIONS, PlayerDetails, Reputation, read_player_details,
};
pub use edit::{Change, EditError, Entity, Field, Kind, Scale, Target, fields};
pub use export::{ExportFormat, ExportHeader, Exported};
pub use fee_terms::{BuyBack, Instalment, MOST_INSTALMENTS};
pub use filter::{
    AttributeBound, AwardFilter, AwardSort, ClubFilter, ClubSort, CompetitionFilter, CompetitionSort, NationFilter,
    NationSort, Needle, OfficialFilter, OfficialSort, Order, PlayerFilter, PlayerOrder, PlayerSort, RoleBound,
    SortColumn, SortKey, StadiumSort, StaffFilter, StaffSort, player_attribute, sort_by_likeness, sort_players,
    sort_rows,
};
pub use game::{GAME_EXE, GAME_PLUGIN, GameInfo, Storefront};
pub use game_calls::{
    AddedInjury, AgreedSigning, EndedLoan, FutureTransfer, GameActions, GameRelease, InjuryKind, MANAGER_JOB,
    ManagerPlan, MovedManager, NationalPlan, PermitChange, SignedPlayer, StartedLoan, TransferredPlayer,
};
pub use graphics::{GraphicsCounts, GraphicsIndex, Picture};
pub use health::{Check, CheckResult, Health, Lock, STRUCTURE};
pub use index::{Listed, SearchIndex};
pub use knowledge::{MOST_KNOWLEDGE, NationKnowledge};
pub use languages::{LEAST_LEVEL, Language, LanguageChoice, LanguagePlan, LanguageSet, MOST_LEVEL};
pub use loans::{FeeCondition, LoanAgreement, LoanCompetition, LoanTerms};
pub use mass::{Operation, Plan, Planned, Skipped};
pub use medical::{Ban, HealPlan, Healed, Injury, InjuryPlan, InjurySet, LiftPlan, Lifted};
pub use mood::{ConcernsEnded, ConcernsPlan};
pub use national::{NationDetails, NationLanguage, NationalJob, NationalTeam, Person, WomenFootball};
pub use officials::{OFFICIAL_ATTRIBUTES, OfficialSummary};
pub use plans::{CareerPlan, PlanTarget};
pub use players::{
    Base, Division, Nation, NationSummary, PLAYABLE_RATING, PlayerIndex, PlayerSummary, nation_summaries, nations,
    read_players,
};
pub use profile::{
    ArrayRvas, BuildProfile, ContractLayout, Layout, PlayerLayout, PluginFingerprint, StaffLayout, layout_for,
    profile_for,
};
pub use promises::{Promise, PromiseClosed, PromisePlan};
pub use relations::{
    Affiliation, HOMEGROWN_RULES, MOST_STRENGTH, PersonRef, PersonTie, Preference, PreferenceKind, PreferencePlan,
    PreferenceSet, PreferenceTarget, Related, Relation, RelationPlan, RelationSet, RivalPlan, Tie, TieTarget,
};
pub use retirement::{PlannedRetirement, RetirementPlan, RetirementSet};
pub use scan::{ArrayCandidate, ScanOptions, VtableCount, scan_object_arrays};
pub use scouting::{
    Development, League, Likeness, PROMISING_AGE, Place, REPORT_ROLES, ROLES, RoleRating, Scores, ScoutReport,
    SimilarTo, TOP_COUNT, TopKind, TopPlaces, TopScope, WITHIN, history, scores, scout_report, top_places, top_players,
};
pub use session::{ArraySource, Lists, Session, SessionError, find_game};
pub use squad::{CaptainPlan, CaptainRole, CaptainSet, ClubTeam, Loan, SquadMember, TeamId};
pub use staff::{
    MOST_TENDENCY, NAMED_TENDENCIES, STAFF_ATTRIBUTE_GROUPS, StaffContract, StaffDetails, StaffIndex, StaffSummary,
    Tendency, job_name, read_staff, read_staff_details,
};
pub use staff_move::{
    DIRECTOR_JOB, Department, STAFF_JOBS, SignedStaff, StaffChange, StaffPlan, StaffSigning, department_of,
};
pub use tactics::{PlayerTactics, RaisedTactics, TeamTactics};
pub use template::{PlayerTemplate, TemplateError, TemplateGroup};
pub use text::{fold, is_name_like, read_fm_string, read_name_entry};
pub use transfer::{
    Amounts, ClubMoney, ClubMove, FeePlan, MAX_FEE, MoveError, MovePlan, MoveTerms, Paid, TransferPlan,
};
pub use work_permits::WorkPermit;
