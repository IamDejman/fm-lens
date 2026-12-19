import { Fragment, useContext, useEffect, useId, useRef, useState, type ReactNode } from "react";
import { BestFits } from "./BestFor";
import { EditableValue } from "./EditControls";
import { call } from "./api";
import { changeStaffJob, planStaffJob, staffJobs, watchMassFreeze } from "./editing";
import { describeError } from "./format";
import {
  choiceLabel,
  editText,
  fieldLabel,
  jobLabel,
  profileText,
  STAFF_ATTRIBUTE_LABELS,
  STAFF_ATTRIBUTE_NOTES,
  type StaffAttributeKey,
} from "./labels";
import { MoreMenu } from "./MoreMenu";
import { MoveButton } from "./MoveDialog";
import { RetirementPlan } from "./PlayerProfile";
import { bestFits, BOARD_JOBS, STAFF_RECIPES } from "./recipes";
import { LanguagesGroup, PreferencesGroup } from "./RelationGroups";
import { ClubLogo, NationFlag, PersonFace, PICTURE_SIZE, WithPicture } from "./Picture";
import {
  attributeRow,
  ContractDates,
  Fact,
  PersonalGroup,
  personalityRows,
  ProfileFrame,
  ProfileTabs,
  RatingGroup,
  ReputationBars,
  useProfileDetails,
  WageFact,
  type RatingRow,
} from "./ProfileParts";
import type { NationKnowledge, StaffContract, StaffDetails, StaffSummary, Tendency } from "./types";
import { EditorContext, useProfileEditing } from "./useProfileEditing";

// Attributes in the order FM lists them, by group.
const COACHING: StaffAttributeKey[] = [
  "attacking", "defending", "fitness", "goalkeeping", "possession", "set_pieces", "tactical", "technical",
  "working_with_youngsters",
];
const MENTAL: StaffAttributeKey[] = ["authority", "determination", "motivating", "people_management"];
const KNOWLEDGE: StaffAttributeKey[] = [
  "data_analysis", "judging_ability", "judging_potential", "judging_staff", "negotiating", "tactical_knowledge",
];
const MEDICAL: StaffAttributeKey[] = ["physiotherapy", "sports_science"];

/** His preferred formations in possession and out of possession, as the editor keys them. */
const FORMATION_FIELDS = ["formation.in_possession", "formation.out_of_possession"] as const;

/** A formation id as the profile shows it: "-" for none. */
const formationText = (field: string, id: number) => (id === 0 ? "-" : choiceLabel(field, id));

/** The tabs of the profile, in their order. */
const TABS = ["attributes", "contract", "career"] as const;

export type StaffTab = (typeof TABS)[number];

/** The tab kept from before the language was switched, or Attributes. */
export const readStaffTab = (value: unknown): StaffTab => TABS.find((tab) => tab === value) ?? "attributes";

/** The game stores these two as shown (1–20); every other attribute is stored as 0–100. */
const STORED_AS_SHOWN = new Set<string>(["working_with_youngsters", "authority"]);

/** The "You" badge of the manager the user controls. */
export function HumanBadge() {
  return (
    <span className="tag you" title={profileText.youTitle}>
      {profileText.you}
    </span>
  );
}

/** FM's job code for a manager: the job of a national team's manager too, whose contract is not a club's. */
const MANAGER_JOB = 16;

/** The job of a member of staff: the one in the club contract, or Manager for the manager of a national team. */
export function jobOf(member: StaffSummary): number | null {
  return member.job ?? (member.national !== null ? MANAGER_JOB : null);
}

/** The name of the national team a member of staff manages, when they have no club. */
const nationalTeamOf = (member: StaffSummary): string | null =>
  member.club === null ? nationalJobOf(member) : null;

/** The name of the national team a member of staff manages, with a club or without. */
const nationalJobOf = (member: StaffSummary): string | null =>
  member.national !== null
    ? profileText.nationalTeam(member.national.nation, member.national.ageLimit, member.national.women)
    : null;

/**
 * Where a member of staff works: the club, the national team they manage, "Unemployed" when they have no job at all,
 * and nothing when they have a job at a team whose club is unknown.
 */
export function employerOf(member: StaffSummary): ReactNode {
  if (member.club !== null) {
    return member.club;
  }
  const national = nationalTeamOf(member);
  if (national !== null) {
    return national;
  }
  return member.job === null ? <span className="muted">{profileText.unemployed}</span> : null;
}

/** The picture beside `employerOf` in a list: the club's logo, or the flag of the national team. */
export function EmployerPicture({ member }: { member: StaffSummary }) {
  return member.club === null && member.national !== null ? (
    <NationFlag uid={member.national.nationUid} />
  ) : (
    <ClubLogo uid={member.clubUid} name={member.club} size={PICTURE_SIZE.rowLogo} />
  );
}

/** `employerOf` for a line of text: the club comes with its logo, the national team with its flag. */
function employerLine(member: StaffSummary): ReactNode {
  if (member.club === null) {
    const national = nationalTeamOf(member);
    return national === null ? (
      employerOf(member)
    ) : (
      <WithPicture inline picture={<NationFlag uid={member.national?.nationUid ?? null} />}>
        {national}
      </WithPicture>
    );
  }
  return (
    <WithPicture inline picture={<ClubLogo uid={member.clubUid} name={member.club} size={PICTURE_SIZE.textLogo} />}>
      {member.club}
    </WithPicture>
  );
}

/** The parts that are there, with a comma between them. */
function dotted(parts: ReactNode[]): ReactNode {
  return parts
    .filter((part) => part !== null && part !== undefined && part !== false && part !== "")
    .map((part, index) => (
      <Fragment key={index}>
        {index > 0 && ", "}
        {part}
      </Fragment>
    ));
}

interface StaffProfileProps {
  /** The row that was picked; its fields fill the header while the full profile loads. */
  member: StaffSummary;
  /** Changes when the game data is read again, so the profile is too. */
  version: number;
  /** The tab on show; kept by the list, so the next person picked opens on it too. */
  tab: StaffTab;
  onTab: (tab: StaffTab) => void;
  onClose: () => void;
}

/** The profile of one member of staff. Mount it with `key={uid}` so a new person starts at the top. */
export function StaffProfile({ member, version, tab, onTab, onClose }: StaffProfileProps) {
  const loaded = useProfileDetails<StaffDetails>("staff_details", member.uid, version);
  const editing = useProfileEditing("staff", member.uid);
  const { gameActions } = useContext(EditorContext);
  const base = useId();
  const panel = useRef<HTMLDivElement>(null);
  const details = loaded?.details;
  const info: StaffSummary = details ?? member;

  // Another tab starts at its top, wherever the last one was scrolled to.
  const select = (next: StaffTab) => {
    onTab(next);
    panel.current?.closest(".profile-body")?.scrollTo({ top: 0 });
  };

  return (
    <ProfileFrame
      picture={<PersonFace uid={info.uid} name={info.name} size={PICTURE_SIZE.face} />}
      name={info.name}
      // The full name, the birth date and the ID are under Personal details on the Career tab.
      fullName={null}
      badge={info.isHuman ? <HumanBadge /> : undefined}
      meta={dotted([
        jobOf(info) !== null && jobLabel(jobOf(info)),
        employerLine(info),
        // The national team your manager has as well as the club.
        info.club !== null && info.national !== null && (
          <WithPicture inline picture={<NationFlag uid={info.national.nationUid} />}>
            {nationalJobOf(info)}
          </WithPicture>
        ),
        // An input where it is shown while the member of staff is edited, like the abilities.
        info.nation && (
          <EditableValue field="nation">
            <WithPicture inline picture={<NationFlag uid={info.nationUid} />}>
              {info.nation}
            </WithPicture>
          </EditableValue>
        ),
        info.age !== null && profileText.age(info.age),
      ])}
      currentAbility={info.currentAbility}
      potentialAbility={info.potentialAbility}
      loaded={loaded}
      onClose={onClose}
      editing={editing}
      tabs={
        details && (
          <ProfileTabs
            tabs={TABS}
            tab={tab}
            base={base}
            label={profileText.staffTabsLabel}
            names={profileText.staffTabs}
            onSelect={select}
          />
        )
      }
      headActions={
        // Only while the profile is read, not edited: moving someone with a club to leave who is not you, or you where
        // the game can make you another club's manager, with a club or without; and freezing the attributes.
        details &&
        editing.editable &&
        editing.stage === "view" && (
          <MoreMenu label={profileText.actions}>
            {(info.isHuman
              ? gameActions.moveManager || gameActions.moveToNation
              : info.club !== null || gameActions.signStaff) && (
              <>
                {(!info.isHuman || gameActions.moveManager) && (
                  <MoveButton
                    kind={info.isHuman ? "manager" : details.boardSeat ? "board" : "staff"}
                    player={{ uid: info.uid, name: info.name, club: info.club, clubUid: info.clubUid, job: info.job }}
                    contract={null}
                    ready
                  />
                )}
                {info.isHuman && gameActions.moveToNation && (
                  <MoveButton
                    kind="national"
                    player={{
                      uid: info.uid,
                      name: info.name,
                      club: info.club,
                      clubUid: info.clubUid,
                      national: nationalJobOf(info) ?? undefined,
                    }}
                    contract={null}
                    ready
                  />
                )}
                <div className="menu-separator" />
              </>
            )}
            <StaffFreeze uid={info.uid} />
          </MoreMenu>
        )
      }
    >
      {details && (
        <div
          ref={panel}
          className="profile-panel"
          role="tabpanel"
          id={`${base}-panel`}
          aria-labelledby={`${base}-${tab}`}
        >
          {tab === "attributes" && <AttributesTab details={details} />}
          {tab === "contract" && (
            <ContractTab details={details} canChangeJob={editing.stage === "view" && !info.isHuman} />
          )}
          {tab === "career" && <CareerTab details={details} />}
        </div>
      )}
    </ProfileFrame>
  );
}

/** His tendencies, the strongest first: FM's profile lists those of 15 and over, and those of 5 and under as "tends not to". */
function tendencyRows(tendencies: Tendency[]): RatingRow[] {
  return [...tendencies]
    .sort((a, b) => b.value - a.value || a.id - b.id)
    .map(({ id, value }) => ({
      key: `tendency.${id}`,
      // Only the ones FM names can be changed.
      field: profileText.tendencyNamed(id) ? `tendency.${id}` : undefined,
      label: profileText.tendencyName(id),
      value,
    }));
}

/** Attributes and personality, which all take 1 to 20, his formations and tendencies. */
function AttributesTab({ details }: { details: StaffDetails }) {
  return (
    <>
      <div className="profile-columns staff-attributes">
        <RatingGroup title={profileText.coaching} rows={attributeRows(details, COACHING)} />
        <div className="profile-stack">
          <RatingGroup title={profileText.mental} rows={attributeRows(details, MENTAL)} />
          <RatingGroup title={profileText.medical} rows={attributeRows(details, MEDICAL)} />
        </div>
        <RatingGroup title={profileText.knowledge} rows={attributeRows(details, KNOWLEDGE)} />
      </div>
      <div className="profile-split">
        <RatingGroup title={profileText.personality} rows={personalityRows(details.personality)} />
        <div className="profile-stack">
          {details.formations !== null && (
            <section className="profile-group">
              <h3>{profileText.formations}</h3>
              <dl className="stats">
                {FORMATION_FIELDS.map((field, n) => (
                  <Fact key={field} label={fieldLabel("staff", field)}>
                    <EditableValue field={field}>{formationText(field, details.formations?.[n] ?? 0)}</EditableValue>
                  </Fact>
                ))}
              </dl>
            </section>
          )}
          {details.tendencies !== null && details.tendencies.length > 0 && (
            <RatingGroup title={profileText.tendencies} rows={tendencyRows(details.tendencies)} />
          )}
          {/* The board's coaching attributes mean nothing (see `board_job` in `best.rs`). */}
          {!BOARD_JOBS.includes(details.job ?? -1) && (
            <BestFits fits={bestFits(STAFF_RECIPES, (key) => details.attributes[key]?.value ?? 0)} />
          )}
        </div>
      </div>
    </>
  );
}

/** What only the user's own manager has, first; then his contract and his qualifications. */
function ContractTab({ details, canChangeJob }: { details: StaffDetails; canChangeJob: boolean }) {
  return (
    <>
      {details.isHuman && (details.unsackable !== null || details.registrationAnytime !== null) && (
        <ManagerGroup unsackable={details.unsackable} registrationAnytime={details.registrationAnytime} />
      )}
      {details.contract && <ContractGroup uid={details.uid} contract={details.contract} canChangeJob={canChangeJob} />}
      {details.coachingLicence !== null && (
        <section className="profile-group">
          <h3>{profileText.qualifications}</h3>
          <dl className="stats">
            <Fact label={profileText.coachingLicence}>
              <EditableValue field="coaching_licence">{profileText.licenceName(details.coachingLicence)}</EditableValue>
            </Fact>
          </dl>
        </section>
      )}
    </>
  );
}

/** What he knows of each nation, in the order FM lists them. Not there where the editor reads none. */
function KnowledgeGroup({ knowledge }: { knowledge: NationKnowledge[] }) {
  if (knowledge.length === 0) {
    return null;
  }
  return (
    <section className="profile-group">
      <h3>{profileText.scoutingKnowledge}</h3>
      <dl className="stats">
        {knowledge.map((known) => (
          <Fact key={known.nationUid} label={known.nation ?? profileText.none}>
            <EditableValue field={`knowledge.${known.nationUid}`}>{known.level}</EditableValue>
          </Fact>
        ))}
      </dl>
    </section>
  );
}

/** His reputation, the languages he speaks and the people and clubs he likes or dislikes. */
function CareerTab({ details }: { details: StaffDetails }) {
  const person = { uid: details.uid, staff: true, name: details.name };
  return (
    <>
      <PersonalGroup
        entity="staff"
        name={details.name}
        fullName={details.fullName}
        dateOfBirth={details.dateOfBirth}
        uid={details.uid}
      />
      <section className="profile-group">
        <h3>{profileText.reputation}</h3>
        <ReputationBars reputation={details.reputation} />
      </section>
      {details.retirementKnown && !details.isHuman && <RetirementPlan uid={details.uid} retires={details.retires} staff />}
      <LanguagesGroup languages={details.languages} person={person} />
      <KnowledgeGroup knowledge={details.knowledge} />
      <PreferencesGroup preferences={details.preferences} person={person} />
    </>
  );
}

function StaffFreeze({ uid }: { uid: number }) {
  const { editable } = useContext(EditorContext);
  const [frozen, setFrozen] = useState<boolean | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    const read = () => call<number[]>("frozen_staff").then((staff) => { if (active) setFrozen(staff.includes(uid)); })
      .catch((err) => { if (active) setError(describeError(err)); });
    void read();
    const stop = watchMassFreeze(() => void read());
    return () => { active = false; stop(); };
  }, [uid]);
  if (!editable) return null;
  return <div className="attribute-actions">
    <label className="freeze-toggle" title={profileText.freezeAttributesNote}><input type="checkbox" checked={frozen ?? false} disabled={busy || frozen === null}
      onChange={(e) => {
        const next = e.target.checked;
        setBusy(true); setError(null);
        void call<number[]>("freeze_staff_attributes", { uid, frozen: next })
          .then((staff) => setFrozen(staff.includes(uid)))
          .catch((err) => setError(describeError(err))).finally(() => setBusy(false));
      }} /> <span>{profileText.freezeAttributes}</span></label>
    {frozen && <p className="note">{profileText.freezeAttributesNote}</p>}
    {error && <p className="note error" role="alert">{error}</p>}
  </div>;
}

function attributeRows(details: StaffDetails, keys: StaffAttributeKey[]): RatingRow[] {
  return keys.map((key) =>
    attributeRow(key, STAFF_ATTRIBUTE_LABELS[key], details.attributes[key], {
      scale: STORED_AS_SHOWN.has(key) ? 20 : 100,
      note: STAFF_ATTRIBUTE_NOTES[key],
    }),
  );
}

interface ContractGroupProps {
  uid: number;
  contract: StaffContract;
  /** Whether the job may be changed now: the profile is read, not edited, and it is not yours. */
  canChangeJob: boolean;
}

interface ManagerGroupProps {
  unsackable: boolean | null;
  registrationAnytime: boolean | null;
}

/** What only the manager the user controls has, with or without a club: the game's own manager flags. */
function ManagerGroup({ unsackable, registrationAnytime }: ManagerGroupProps) {
  const flags: [string, boolean | null][] = [
    ["manager.unsackable", unsackable],
    ["manager.registration_anytime", registrationAnytime],
  ];
  return (
    <section className="profile-group">
      <h3>{jobLabel(MANAGER_JOB)}</h3>
      <dl className="stats">
        {flags.map(
          ([field, value]) =>
            value !== null && (
              <Fact key={field} label={fieldLabel("staff", field)}>
                <EditableValue field={field} inFact>
                  {value ? editText.yes : editText.no}
                </EditableValue>
              </Fact>
            ),
        )}
      </dl>
    </section>
  );
}

function ContractGroup({ uid, contract, canChangeJob }: ContractGroupProps) {
  return (
    <section className="profile-group">
      <h3>{profileText.contract}</h3>
      <dl className="stats">
        <Fact label={profileText.job}>{jobLabel(contract.job)}</Fact>
      </dl>
      {canChangeJob && <JobChange uid={uid} job={contract.job} />}
      <WageFact wage={contract.wage} />
      <ContractDates contract={contract} />
    </section>
  );
}

/** The jobs the editor gives, once the app has said which; they do not change during a connection. */
let offeredJobs: Promise<number[]> | null = null;

/**
 * Giving the member of staff another job at their club: a button, then a select of the jobs the editor gives and
 * Apply. Offered while the game can be written to, for a job the editor can take away; the game moves them between
 * the club's departments as the job needs, and the change log can undo it.
 */
function JobChange({ uid, job }: { uid: number; job: number }) {
  const { editable, onEdited } = useContext(EditorContext);
  const selectId = useId();
  const [jobs, setJobs] = useState<number[] | null>(null);
  const [open, setOpen] = useState(false);
  const [picked, setPicked] = useState(job);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Whether FM makes the picked job's change itself: its department has no room left for the editor to write in.
  const [permanent, setPermanent] = useState(false);

  useEffect(() => {
    setPermanent(false);
    if (!open || picked === job) {
      return;
    }
    let alive = true;
    planStaffJob(uid, picked).then(
      (made) => alive && setPermanent(made),
      // Apply says why the job cannot be given.
      () => undefined,
    );
    return () => {
      alive = false;
    };
  }, [open, picked, job, uid]);

  useEffect(() => {
    let alive = true;
    offeredJobs ??= staffJobs().catch((e: unknown) => {
      offeredJobs = null;
      throw e;
    });
    offeredJobs.then(
      (codes) => alive && setJobs(codes),
      () => alive && setJobs([]),
    );
    return () => {
      alive = false;
    };
  }, []);

  if (!editable || jobs === null || !jobs.includes(job)) {
    return null;
  }
  if (!open) {
    return (
      <button
        type="button"
        className="job-change"
        title={profileText.changeJobTitle}
        onClick={() => {
          setPicked(job);
          setError(null);
          setOpen(true);
        }}
      >
        {profileText.changeJob}
      </button>
    );
  }
  const byName = [...jobs].sort((a, b) => jobLabel(a).localeCompare(jobLabel(b)));
  const apply = async () => {
    setBusy(true);
    setError(null);
    try {
      await changeStaffJob(uid, picked);
      setOpen(false);
      // The game has changed: the lists, the profile and the change log read it again.
      onEdited();
    } catch (e) {
      setError(describeError(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="job-change-form">
      <label htmlFor={selectId}>{profileText.newJob}</label>
      <select
        id={selectId}
        value={picked}
        disabled={busy}
        onChange={(e) => {
          setPicked(Number(e.currentTarget.value));
          // Why the game refused the job before is not why it may refuse this one.
          setError(null);
        }}
      >
        {byName.map((code) => (
          <option key={code} value={code}>
            {jobLabel(code)}
          </option>
        ))}
      </select>
      <button type="button" className="primary" disabled={busy || picked === job} onClick={() => void apply()}>
        {profileText.applyJob}
      </button>
      <button type="button" disabled={busy} onClick={() => setOpen(false)}>
        {profileText.cancelJob}
      </button>
      {permanent && !error && <p className="note">{profileText.jobPermanent}</p>}
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
