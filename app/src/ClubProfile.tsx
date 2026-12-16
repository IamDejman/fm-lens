import { useContext, useEffect, useId, useState } from "react";
import { call } from "./api";
import { ClubLink } from "./ClubLink";
import { EditableValue } from "./EditControls";
import {
  addObjective,
  freezeMoney,
  frozenClubs,
  protectedClubs,
  protectSquad,
  removeObjective,
  numberFromDate,
  renameStadium,
  shareGround,
  setClubDebt,
  setClubSponsorship,
  addSponsorship,
  removeSponsorship,
  addClubLink,
  removeClubLink,
  setClubLink,
  setKitColour,
  settleObjective,
  watchMassFreeze,
} from "./editing";
import { converts, inCurrency, toPounds, toShown } from "./currency";
import { currencySymbol, describeError, formatDate, formatMoney, formatNumber } from "./format";
import {
  CLUB_FACILITY_LABELS,
  clubListText,
  clubProfileText,
  choiceLabel,
  importanceLevel,
  fieldLabel,
  listText,
  profileText,
  SUPPORTER_MIX_LABELS,
  SUPPORTER_TRAIT_LABELS,
  type SupporterMixKey,
} from "./labels";
import { ClubLogo, Picture, PICTURE_SIZE } from "./Picture";
import { clubKits, type KitKind } from "./pictures";
import {
  Fact,
  ProfileFrame,
  ProfileTabs,
  RatingGroup,
  RatingList,
  ReputationMeter,
  useProfileDetails,
  type PanelIds,
  type RatingRow,
} from "./ProfileParts";
import { ClubStaffTab } from "./ClubStaffTab";
import { ClubLine } from "./MoveDialog";
import { ClubTiesGroups } from "./RelationGroups";
import { RenameButton } from "./RenameClub";
import { SquadTab } from "./SquadTab";
import { ReplaceSearch } from "./ValueListDialog";
import type {
  Affiliation,
  ClubDetails,
  ClubPage,
  ClubSummary,
  Debt,
  Finances,
  FmDate,
  Income,
  KitPart,
  Stadium,
  StadiumClub,
  StaffSummary,
} from "./types";
import { EditorContext, useEditSession, useProfileEditing } from "./useProfileEditing";

const text = clubProfileText;

/** The tabs of the profile: what the club has, its squad and its staff. */
export type ClubTab = "overview" | "squad" | "staff";

const TABS: readonly ClubTab[] = ["overview", "squad", "staff"];

/** Why a tab cannot be opened while the club is edited: its values are on the Overview. */
const LOCKED: Record<Exclude<ClubTab, "overview">, string> = { squad: text.squadLocked, staff: text.staffLocked };

/** The tab saved before the language was switched; the overview when there is none. */
export const readTab = (value: unknown): ClubTab => TABS.find((tab) => tab === value) ?? "overview";

interface ClubProfileProps {
  /** The row that was picked; its fields fill the header while the full profile loads. */
  club: ClubSummary;
  /** Changes when the game data is read again, so the profile is too. */
  version: number;
  /** The open tab. The list keeps it, so that the next club picked opens on it too. */
  tab: ClubTab;
  onTab: (tab: ClubTab) => void;
  onClose: () => void;
}

/** The profile of one club. Mount it with `key={uid}` so a new club starts at the top. */
export function ClubProfile({ club, version, tab, onTab, onClose }: ClubProfileProps) {
  const loaded = useProfileDetails<ClubDetails>("club_details", club.uid, version);
  const editing = useProfileEditing("club", club.uid);
  const { gameActions } = useContext(EditorContext);
  const base = useId();
  const details = loaded?.details;
  const info: ClubSummary = details ?? club;
  const vitals = [info.founded !== null && text.founded(info.founded), `${profileText.uid} ${info.uid}`];

  // The club is edited on the Overview, which has its inputs: editing starts there, and the Squad and Staff tabs are not
  // offered until it is done.
  const locked = editing.stage !== "view";
  useEffect(() => {
    if (locked) {
      onTab("overview");
    }
  }, [locked, onTab]);
  const shown = locked ? "overview" : tab;
  const panel: PanelIds = { id: `${base}-panel`, labelledBy: `${base}-${shown}` };

  return (
    <ProfileFrame
      picture={<ClubLogo uid={info.uid} name={info.name} size={PICTURE_SIZE.clubLogo} />}
      name={info.name}
      fullName={info.shortName}
      badge={info.women ? <span className="tag women">{text.womensClub}</span> : undefined}
      vitals={vitals}
      side={
        // Laid out like the abilities of a person: a label and a bar with the number on it. While the club is
        // edited the number is an input, where it is shown.
        <div className="profile-abilities">
          <abbr title={text.reputationTitle}>{text.reputationShort}</abbr>
          <EditableValue field="reputation">
            <ReputationMeter value={info.reputation} />
          </EditableValue>
        </div>
      }
      tabs={
        details && (
          <ProfileTabs
            tabs={TABS}
            tab={shown}
            base={base}
            label={text.tabsLabel}
            names={text.tabs}
            // The Squad and Staff tabs are out of reach while the club is edited.
            locked={(id) => (locked && id !== "overview" ? LOCKED[id] : undefined)}
            onSelect={onTab}
          />
        )
      }
      wide={details !== undefined && shown === "squad"}
      loaded={loaded}
      onClose={onClose}
      editing={editing}
      actions={
        // Only while the profile is read, not edited, and where clubs are renamed on this version.
        editing.editable &&
        editing.stage === "view" &&
        gameActions.renameClub &&
        details && <RenameButton club={{ uid: info.uid, name: info.name, shortName: info.shortName }} />
      }
    >
      {details &&
        (shown === "squad" ? (
          <SquadTab clubUid={club.uid} version={version} panel={panel} />
        ) : shown === "staff" ? (
          <ClubStaffTab clubUid={club.uid} clubName={info.name} version={version} panel={panel} />
        ) : (
          <ClubBody details={details} panel={panel} version={version} />
        ))}
    </ProfileFrame>
  );
}

/** Two columns: what the club has on the left, the people around it on the right. */
function ClubBody({ details, panel, version }: { details: ClubDetails; panel: PanelIds; version: number }) {
  return (
    <div className="profile-split" role="tabpanel" id={panel.id} aria-labelledby={panel.labelledBy}>
      <div className="profile-stack">
        <Facilities facilities={details.facilities} />
        <FinancesGroup club={details.uid} finances={details.finances} />
        {details.debts?.length ? <DebtsGroup club={details.uid} debts={details.debts} /> : <ClubLoans loans={details.loans} />}
        <Sponsorships club={details.uid} deals={details.sponsorships} />
        <IncomeGroup title={text.incomeThisSeason} income={details.income} season="thisSeason" />
        <IncomeGroup title={text.incomeLastSeason} income={details.income} season="lastSeason" />
        <StadiumGroup club={details.uid} stadium={details.stadium} version={version} />
      </div>
      <div className="profile-stack">
        {details.staffPlaces?.length ? (
          <StaffPlaces club={details.uid} places={details.staffPlaces} version={version} />
        ) : null}
        <ClubVision club={details.uid} targets={details.vision} board={details.board} addable={details.visionAddable} />
        <Supporters traits={details.supporterTraits} mix={details.supporterMix} />
        <ClubInfo details={details} />
        <ClubTiesGroups club={details} rivals={details.rivals} />
        <Affiliations club={details.uid} links={details.links} />
        <Kits club={details.uid} colours={details.kits} />
      </div>
    </div>
  );
}

const KIT_KINDS: KitKind[] = ["home", "away", "third"];

/**
 * The club's kits: their pictures, from the user's kit packs or else the game, and the colours the game keeps for
 * each part; nothing when it has neither.
 */
function Kits({ club, colours }: { club: number; colours: KitPart[] }) {
  const [kits, setKits] = useState<KitKind[]>([]);
  useEffect(() => {
    let cancelled = false;
    clubKits(club)
      .then((found) => !cancelled && setKits(found))
      .catch(() => !cancelled && setKits([]));
    return () => {
      cancelled = true;
    };
  }, [club]);
  const { editable, onEdited } = useContext(EditorContext);
  const [error, setError] = useState<string | null>(null);
  const kinds = KIT_KINDS.filter((kind) => kits.includes(kind) || colours.some((part) => part.kit === kind));
  const swatch = (part: KitPart, trim: boolean) => {
    const colour = trim ? part.trim : part.main;
    if (!editable) {
      return <span style={{ background: colour }} />;
    }
    const save = (chosen: string) => {
      if (chosen.toLowerCase() === colour.toLowerCase()) {
        return;
      }
      setError(null);
      setKitColour(club, part.kit, part.part, trim, chosen)
        .then(onEdited)
        .catch((e: unknown) => setError(describeError(e)));
    };
    return (
      <input
        key={colour}
        type="color"
        defaultValue={colour}
        aria-label={`${text.kitNames[part.kit]} · ${text.kitParts[part.part]}`}
        onBlur={(event) => save(event.currentTarget.value)}
      />
    );
  };
  if (kinds.length === 0) {
    return null;
  }
  return (
    <section className="profile-group">
      <h3>{text.kits}</h3>
      <ul className="club-kits">
        {kinds.map((kind) => (
          <li key={kind}>
            {kits.includes(kind) && (
              <Picture kind={`kit-${kind}`} id={club} size={PICTURE_SIZE.kit} label={text.kitNames[kind]} />
            )}
            <span>{text.kitNames[kind]}</span>
            <span className="kit-colours">
              {colours
                .filter((part) => part.kit === kind)
                .map((part) => (
                  <span
                    key={part.part}
                    className="kit-part"
                    role={editable ? undefined : "img"}
                    aria-label={editable ? undefined : `${text.kitParts[part.part]}: ${part.main}, ${part.trim}`}
                    title={text.kitParts[part.part]}
                  >
                    {swatch(part, false)}
                    {swatch(part, true)}
                  </span>
                ))}
            </span>
          </li>
        ))}
      </ul>
      {error !== null && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/** The keys of `labels` that `values` has, in the order of `labels`. */
function knownKeys<K extends string>(labels: Record<K, string>, values: Record<string, number>): K[] {
  return (Object.keys(labels) as K[]).filter((key) => values[key] !== undefined);
}

/**
 * Rating rows for the keys of `labels` that `values` has; a rating the game does not give is left out. The rows of
 * values the editor can change have `fieldGroup` (e.g. "facilities"): their field is `fieldGroup.key`.
 */
function ratingRows(
  labels: Record<string, string>,
  values: Record<string, number>,
  fieldGroup?: string,
): RatingRow[] {
  return knownKeys(labels, values).map((key) => ({
    key,
    field: fieldGroup === undefined ? undefined : `${fieldGroup}.${key}`,
    label: labels[key],
    value: values[key],
  }));
}

/** The club's facilities as ratings; inputs while the club is edited. */
function Facilities({ facilities }: { facilities: Record<string, number> }) {
  const rows = ratingRows(CLUB_FACILITY_LABELS, facilities, "facilities");
  return rows.length > 0 ? <RatingGroup title={text.facilities} rows={rows} /> : null;
}

function Supporters({ traits, mix }: { traits: Record<string, number>; mix: Record<string, number> }) {
  const traitRows = ratingRows(SUPPORTER_TRAIT_LABELS, traits);
  const segments = mixSegments(mix);
  if (traitRows.length === 0 && segments.length === 0) {
    return null;
  }
  return (
    <section className="profile-group">
      <h3>{text.supporters}</h3>
      {traitRows.length > 0 && <RatingList rows={traitRows} />}
      {segments.length > 0 && <SupporterMix segments={segments} />}
    </section>
  );
}

interface MixSegment {
  key: SupporterMixKey;
  label: string;
  /** Percent of the supporters. */
  value: number;
}

/** The kinds of supporters the game gives, in the order of the bar; nothing when it gives none. */
function mixSegments(mix: Record<string, number>): MixSegment[] {
  const segments = knownKeys(SUPPORTER_MIX_LABELS, mix).map((key) => ({
    key,
    label: SUPPORTER_MIX_LABELS[key],
    value: mix[key],
  }));
  // A mix of zeroes tells no more than none at all.
  return segments.some((segment) => segment.value > 0) ? segments : [];
}

/**
 * The supporter mix as one stacked bar, split by percent, with a legend that has every share as
 * text. Each kind keeps its colour (see `.mix-*` in App.css), whatever the others are.
 */
function SupporterMix({ segments }: { segments: MixSegment[] }) {
  return (
    <div className="mix">
      <h4>{text.supporterMix}</h4>
      {/* The legend has every share as text, so the bar is only for the eye. */}
      <div className="mix-bar" aria-hidden="true">
        {segments
          .filter((segment) => segment.value > 0)
          .map(({ key, label, value }) => (
            <span
              key={key}
              className={`mix-${key}`}
              style={{ flexGrow: value }}
              title={text.mixTooltip(label, text.percent(value))}
            />
          ))}
      </div>
      <ul className="legend mix-legend">
        {segments.map(({ key, label, value }) => (
          <li key={key} className={`mix-${key}`}>
            <span className="swatch" />
            {label}
            <span className="range">{text.percent(value)}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

/** What the confirmation line of the club vision is about to do: settle or remove one objective. */
interface ObjectiveStep {
  id: string;
  /** What the change is listed under: a policy's name or a competition's. */
  name: string;
  label: string;
  what: "achieved" | "failed" | "remove";
}

/** FM's job codes that fill each kind of first-team staff place. */
const PLACE_JOBS: Record<string, readonly number[]> = {
  coaches: [2, 22, 26, 34],
  performance: [60],
  scouts: [14],
  recruitment: [58],
  physios: [12],
  sports: [48],
};

/**
 * The first-team staff places the board has added, by role, after how many of the senior team's staff hold that job
 * now. The count is FM Lens's own, from the staff list; the game's limit is not read.
 */
function StaffPlaces({
  club,
  places,
  version,
}: {
  club: number;
  places: NonNullable<ClubDetails["staffPlaces"]>;
  version: number;
}) {
  const staff = useProfileDetails<StaffSummary[]>("club_staff", club, version)?.details;
  const labels = text.staffPlaces;
  return (
    <section className="profile-group">
      <h3>{labels.title}</h3>
      <dl className="stats staff-places">
        {places.map(({ key, extra }) => {
          const jobs = PLACE_JOBS[key.split(".")[1]];
          const held = staff?.filter((member) => (member.team?.index ?? 0) === 0 && jobs?.includes(member.job ?? 0)).length;
          return (
            <Fact key={key} label={fieldLabel("club", key)}>
              {held !== undefined && <span className="staff-held">{labels.held(held)}</span>}
              <span className="staff-extra">
                +<EditableValue field={key}>{extra}</EditableValue> {labels.extra}
              </span>
            </Fact>
          );
        })}
      </dl>
    </section>
  );
}

function ClubVision({ club, targets, board, addable }: { club: number; targets: ClubDetails["vision"]; board: ClubDetails["board"]; addable: ClubDetails["visionAddable"] }) {
  const { editable, onEdited, gameActions } = useContext(EditorContext);
  const editing = useEditSession() !== null;
  const [step, setStep] = useState<ObjectiveStep | null>(null);
  const [error, setError] = useState<string | null>(null);
  const competitions = board?.filter((item) => item.goal !== null);
  if (!targets?.length && !competitions?.length) return null;
  const priority = (item: NonNullable<ClubDetails["board"]>[number]) => (
    <span className="objective-weight">
      <EditableValue field={item.priorityKey}>{item.priority >= 1 && item.priority <= 10 ? importanceLevel(item.priority) : choiceLabel(item.priorityKey, item.priority)}</EditableValue>
    </span>
  );
  const labels = text.vision;
  // Each policy with the value a new one starts at: the loosest FM uses, which the two contract ages can share.
  const rows = [
    [0x69, "future", 23],
    [0x68, "firstTeam", 23],
    [0x51, "oneYear", 34],
    [0x52, "twoYears", 30],
    [0x54, "minimum", 2],
  ] as const;
  const acts = editing && editable && gameActions.objectives;
  const change = (done: Promise<unknown>) => {
    setError(null);
    setStep(null);
    done.then(onEdited).catch((e: unknown) => setError(describeError(e)));
  };
  // A settled objective keeps its row: FM still holds it, and it can only be removed.
  const outcome = (status?: number) =>
    !!status && <span className="objective-outcome">{status === 1 ? labels.achieved : labels.failed}</span>;
  const actions = (id: string | undefined, name: string, label: string, status?: number) =>
    acts && id && (
      <select
        className="edit-input objective-action"
        aria-label={`${labels.change}: ${label}`}
        title={labels.change}
        value=""
        onChange={(event) => setStep({ id, name, label, what: event.target.value as ObjectiveStep["what"] })}
      >
        <option value="">⋯</option>
        {!status && <option value="achieved">{labels.achieved}</option>}
        {!status && <option value="failed">{labels.failed}</option>}
        <option value="remove">{labels.remove}</option>
      </select>
    );
  const missing = acts ? rows.filter(([kind]) => addable?.includes(kind)) : [];
  return (
    <section className="profile-group">
      <h3>{labels.title}</h3>
      <dl className="stats objectives">
        {rows.map(([kind, name]) => {
          const target = targets?.find((t) => t.kind === kind);
          const item = board?.find((row) => row.priorityKey === target?.key?.replace("vision.", "importance."));
          if (!target) return null;
          return (
            <Fact key={kind} label={labels[name]}>
              <span>{target.key ? <EditableValue field={target.key}>{target.value}</EditableValue> : target.value}</span>
              {target.status ? outcome(target.status) : item && priority(item)}
              {actions(target.objective, name, labels[name], target.status)}
            </Fact>
          );
        })}
      </dl>
      {missing.length > 0 && (
        <select
          className="edit-input objective-add"
          aria-label={labels.add}
          value=""
          onChange={(event) => {
            const row = rows.find(([kind]) => kind === Number(event.target.value));
            if (row) change(addObjective(club, row[0], row[2], 5, row[1]));
          }}
        >
          <option value="">{labels.add}</option>
          {missing.map(([kind, name]) => (
            <option key={kind} value={kind}>{labels[name]}</option>
          ))}
        </select>
      )}
      {!!competitions?.length && (
        <>
          <h3>{labels.competitions}</h3>
          <dl className="stats objectives">
            {competitions.map((item) => {
              const goal = choiceLabel(item.goalKey ?? "goal.", item.goal!);
              return (
                <Fact key={item.priorityKey} label={item.name}>
                  <span>{item.goalKey ? <EditableValue field={item.goalKey}>{goal}</EditableValue> : goal}</span>
                  {item.status ? outcome(item.status) : priority(item)}
                  {actions(item.objective, item.name, item.name, item.status)}
                </Fact>
              );
            })}
          </dl>
        </>
      )}
      {step && (
        <p className="note objective-confirm" role="alert">
          {labels.confirm(step.what === "remove" ? labels.remove : labels[step.what], step.label)}{" "}
          <button
            type="button"
            onClick={() =>
              change(
                step.what === "remove"
                  ? removeObjective(club, step.id, step.name)
                  : settleObjective(club, step.id, step.what === "achieved" ? 1 : 2, step.name),
              )
            }
          >
            {labels.go}
          </button>{" "}
          <button type="button" onClick={() => setStep(null)}>{labels.cancel}</button>
        </p>
      )}
      {error !== null && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

function ClubLoans({ loans }: { loans: ClubDetails["loans"] }) {
  if (!loans?.length) return null;
  const labels = text.loans;
  return (
    <section className="profile-group">
      <h3>{labels.title}</h3>
      {loans.map(({ kind, principal, monthly, start, expires }, index) => (
        <details className="club-agreement" key={`${kind}-${principal}-${formatDate(expires)}-${index}`}>
          <summary>{kind === 1 ? labels.bank : labels.other}, {labels.principal} {formatMoney(principal)}</summary>
          <dl className="stats" title={converts ? profileText.converted : undefined}>
            {monthly !== null && <Fact label={labels.monthly}>{formatMoney(monthly)}</Fact>}
            <Fact label={labels.start}>{formatDate(start)}</Fact>
            <Fact label={text.sponsorships.expires}>{formatDate(expires)}</Fact>
          </dl>
        </details>
      ))}
    </section>
  );
}


/** The kinds FM Lens can have FM add: main kit, stadium, general, shirt sleeve and kit manufacturer. */
const ADDABLE_SPONSORSHIPS = [1, 3, 4, 19, 22];

/**
 * The club's sponsorships; the amounts and the expiry are inputs while the club is edited, the membership aside,
 * and where the build allows it one can be added or removed.
 */
function Sponsorships({ club, deals }: { club: number; deals: ClubDetails["sponsorships"] }) {
  const { editable, onEdited, gameActions } = useContext(EditorContext);
  const editing = useEditSession() !== null;
  const [error, setError] = useState<string | null>(null);
  const acts = editing && editable && gameActions.sponsorships && deals !== null;
  if (!deals?.length && !acts) return null;
  const labels = text.sponsorships;
  const [busy, setBusy] = useState(false);
  const change = (done: Promise<unknown>) => {
    setError(null);
    setBusy(true);
    done
      .then(onEdited)
      .catch((e: unknown) => setError(describeError(e)))
      .finally(() => setBusy(false));
  };
  const kinds: Record<number, string> = labels.kinds;
  const save = (index: number, field: "annual" | "total" | "expires", from: number): Save =>
    (input, value) =>
      writeAgreement(input, from, value, () => setClubSponsorship(club, index, field, from, value), onEdited, setError);
  return (
    <section className="profile-group">
      <h3>{labels.title}</h3>
      {deals?.map(({ index, kind, annual, total, expires }) => {
        const edited = editing && editable && expires !== null;
        const ends = expires && numberFromDate(expires);
        return (
          <details className="club-agreement" key={index} open={edited || undefined}>
            <summary>
              {kinds[kind] ?? labels.other}
              {expires && `, ${labels.expires} ${formatDate(expires)}`}
            </summary>
            <dl className="stats" title={converts ? profileText.converted : undefined}>
              {(["annual", "total"] as const).map((field) => {
                const pounds = field === "annual" ? annual : total;
                return (
                  <Fact key={field} label={labels[field]}>
                    {edited ? (
                      <MoneyInput pounds={pounds} min={1} label={labels[field]} onSave={save(index, field, pounds)} />
                    ) : (
                      formatMoney(pounds)
                    )}
                  </Fact>
                );
              })}
              {edited && expires && ends !== null && (
                <Fact label={labels.expires}>
                  <DateEdit date={expires} label={labels.expires} onSave={save(index, "expires", ends)} />
                </Fact>
              )}
            </dl>
            {acts && edited && (
              <button
                type="button"
                className="agreement-remove"
                disabled={busy}
                onClick={() => change(removeSponsorship(club, index, annual, total))}
              >
                {labels.remove}
              </button>
            )}
          </details>
        );
      })}
      {acts && (
        <select
          className="edit-input objective-add"
          aria-label={labels.add}
          value=""
          disabled={busy}
          onChange={(event) => event.target.value && change(addSponsorship(club, Number(event.target.value)))}
        >
          <option value="">{labels.add}</option>
          {ADDABLE_SPONSORSHIPS.map((kind) => (
            <option key={kind} value={kind}>{kinds[kind]}</option>
          ))}
        </select>
      )}
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/** An affiliation's end date: empty for none, and clearing it takes the end away. */
function EndDate({ date, label, onSave }: { date: FmDate | null; label: string; onSave: Save }) {
  return (
    <input
      key={date ? numberFromDate(date) : 0}
      type="date"
      className="edit-input agreement-input"
      defaultValue={date ? `${date.year}-${pad(date.month)}-${pad(date.day)}` : ""}
      aria-label={label}
      onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
      onBlur={(event) => onSave(event.currentTarget, Number(event.currentTarget.value.split("-").join("")))}
    />
  );
}

/**
 * The clubs the club is affiliated with; while the club is edited a plain affiliation's fee, terms and end are
 * inputs, and where the build allows it one can be removed or added with any club as the senior club or the feeder.
 */
function Affiliations({ club, links }: { club: number; links: Affiliation[] }) {
  const { editable, onEdited, gameActions } = useContext(EditorContext);
  const editing = useEditSession() !== null && editable;
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [adding, setAdding] = useState(false);
  const [senior, setSenior] = useState(true);
  const acts = editing && gameActions.clubLinks;
  if (links.length === 0 && !acts) return null;
  const labels = text.links;
  const change = (done: Promise<unknown>) => {
    setError(null);
    setBusy(true);
    return done
      .then(onEdited)
      .catch((e: unknown) => setError(describeError(e)))
      .finally(() => setBusy(false));
  };
  const taken = new Set([club, ...links.map((link) => link.uid)]);
  const search = {
    label: listText.searchClubs,
    search: async (query: string) => {
      const page = await call<ClubPage>("search_clubs", { query, limit: 8 + taken.size, filter: {} });
      return page.rows
        .filter((found) => !taken.has(found.uid))
        .slice(0, 8)
        .map((found) => ({
          key: `club:${found.uid}`,
          label: <ClubLine uid={found.uid} name={found.name} women={found.women} />,
          choose: () => addClubLink(club, found.uid, senior),
        }));
    },
  };
  return (
    <section className="profile-group">
      <h3>{profileText.linkedClubs}</h3>
      <ul className="club-ties">
        {links.map((link) => {
          const name = link.name ?? profileText.unknownClub;
          const fee = link.annualFee ?? 0;
          const ends = link.ends ? numberFromDate(link.ends) : 0;
          const save = (field: "fee" | "ends", from: number): Save =>
            (input, value) =>
              writeAgreement(input, from, value, () => setClubLink(club, link.uid, field, from, value), onEdited, setError);
          const flag = (field: "loans" | "firstOption") => (
            <label className="freeze-toggle">
              <input
                type="checkbox"
                checked={link[field]}
                disabled={busy}
                onChange={(event) =>
                  void change(setClubLink(club, link.uid, field, Number(link[field]), Number(event.currentTarget.checked)))
                }
              />
              <span>{labels[field]}</span>
            </label>
          );
          return (
            <li key={link.uid}>
              <ClubLink uid={link.uid}>
                <ClubLine uid={link.uid} name={name} women={link.women} />
              </ClubLink>
              {link.editable && <span>{link.senior ? labels.feeder : labels.senior}</span>}
              {editing && link.editable ? (
                <>
                  <label className="link-term">
                    {profileText.annualFee}
                    <MoneyInput pounds={fee} min={0} label={`${profileText.annualFee}, ${name}`} onSave={save("fee", fee)} />
                  </label>
                  <label className="link-term">
                    {labels.ends}
                    <EndDate date={link.ends} label={`${labels.ends}, ${name}`} onSave={save("ends", ends)} />
                  </label>
                  {flag("loans")}
                  {flag("firstOption")}
                  {acts && (
                    <button
                      type="button"
                      aria-label={`${labels.remove}, ${name}`}
                      disabled={busy}
                      onClick={() => void change(removeClubLink(club, link.uid))}
                    >
                      {labels.remove}
                    </button>
                  )}
                </>
              ) : (
                <>
                  {link.start && <span>{profileText.linkStart} {formatDate(link.start)}</span>}
                  {link.annualFee != null && <span>{profileText.annualFee} {formatMoney(link.annualFee)}</span>}
                  {link.ends && <span>{labels.ends} {formatDate(link.ends)}</span>}
                  {link.editable && link.loans && <span>{labels.loans}</span>}
                  {link.editable && link.firstOption && <span>{labels.firstOption}</span>}
                </>
              )}
            </li>
          );
        })}
      </ul>
      {acts &&
        (adding ? (
          <div className="link-add">
            <select
              className="edit-input"
              aria-label={labels.role}
              value={senior ? "senior" : "feeder"}
              disabled={busy}
              onChange={(event) => setSenior(event.target.value === "senior")}
            >
              <option value="senior">{labels.senior}</option>
              <option value="feeder">{labels.feeder}</option>
            </select>
            <ReplaceSearch
              replacement={search}
              busy={busy}
              onPick={(option) => void change(option.choose()).then(() => setAdding(false))}
            />
          </div>
        ) : (
          <button type="button" className="objective-add" onClick={() => setAdding(true)}>
            {labels.add}
          </button>
        ))}
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/** What the club earned in a season, by source; nothing when it earned nothing or this build does not read it. */
function IncomeGroup({ title, income, season }: { title: string; income: Income[]; season: "thisSeason" | "lastSeason" }) {
  const sources: Record<string, string> = text.incomeSources;
  const rows = income.filter((row) => row[season] !== 0 && sources[row.source]);
  if (rows.length === 0) {
    return null;
  }
  return (
    <section className="profile-group">
      <h3>{title}</h3>
      <dl className="stats" title={converts ? profileText.converted : undefined}>
        {rows.map((row) => (
          <Fact key={row.source} label={sources[row.source]}>
            <span className={row[season] < 0 ? "negative" : undefined}>{formatMoney(row[season])}</span>
          </Fact>
        ))}
      </dl>
    </section>
  );
}

/**
 * The club's money; the four amounts the editor can change are inputs while the club is edited, and the money can be
 * frozen.
 */
function FinancesGroup({ club, finances }: { club: number; finances: Finances | null }) {
  return (
    <section className="profile-group">
      <h3>{text.finances}</h3>
      {finances ? (
        <>
          <dl className="stats" title={converts ? profileText.converted : undefined}>
            <Fact label={text.balance}>
              <EditableValue field="finance.balance">
                <span className={finances.balance < 0 ? "negative" : undefined}>{formatMoney(finances.balance)}</span>
              </EditableValue>
            </Fact>
            <Fact label={text.transferBudget}>
              <EditableValue field="finance.transfer_budget">
                {/* FM stores -1 when the board has not set a transfer budget; below that the club has overspent. */}
                {finances.transferBudget === -1 ? (
                  profileText.notSet
                ) : (
                  <span className={finances.transferBudget < 0 ? "negative" : undefined}>
                    {formatMoney(finances.transferBudget)}
                  </span>
                )}
              </EditableValue>
            </Fact>
            <Fact label={text.wageBudget}>
              {formatMoney(finances.wageBudget)}
              <PerWeek />
            </Fact>
            <Fact label={text.totalWageBudget}>
              <EditableValue field="finance.total_wage_budget">{formatMoney(finances.totalWageBudget)}</EditableValue>
              <PerWeek />
            </Fact>
            <Fact label={text.ticketPrice}>
              <EditableValue field="finance.ticket_price">{formatTicketPrice(finances.ticketPrice)}</EditableValue>
            </Fact>
          </dl>
          <Hold club={club} read={frozenClubs} set={freezeMoney} label={text.freeze} note={text.freezeNote} />
          <Hold club={club} read={protectedClubs} set={protectSquad} label={text.protect} note={text.protectNote} />
        </>
      ) : (
        <p className="note">{text.noFinances}</p>
      )}
    </section>
  );
}

const pad = (part: number) => String(part).padStart(2, "0");

/** Takes what was typed in `input` as the new value of an agreement. */
type Save = (input: HTMLInputElement, value: number) => void;

/**
 * Writes `value` over `from` in a debt or a sponsorship. A value that is no change, or one the game refuses, leaves
 * the input showing what the agreement still holds.
 */
function writeAgreement(
  input: HTMLInputElement,
  from: number,
  value: number,
  write: () => Promise<unknown>,
  onEdited: () => void,
  setError: (error: string | null) => void,
) {
  const held = input.defaultValue;
  if (!Number.isFinite(value) || value === from) {
    input.value = held;
    return;
  }
  setError(null);
  write()
    .then(onEdited)
    .catch((e: unknown) => {
      input.value = held;
      setError(describeError(e));
    });
}

/**
 * An amount of a debt or a sponsorship, written when the input is left. It is typed as plain digits in the currency
 * shown and grouped in thousands the rest of the time.
 */
function MoneyInput({ pounds, min, label, onSave }: { pounds: number; min: number; label: string; onSave: Save }) {
  const shown = toShown(pounds);
  return (
    <span className="edit-money">
      <span className="edit-unit" aria-hidden="true">
        {currencySymbol}
      </span>
      <input
        key={pounds}
        type="text"
        inputMode="numeric"
        autoComplete="off"
        className="edit-input agreement-input"
        defaultValue={formatNumber(shown)}
        aria-label={label}
        onFocus={(event) => {
          event.currentTarget.value = String(shown);
          event.currentTarget.select();
        }}
        onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
        onBlur={(event) => {
          const input = event.currentTarget;
          const digits = input.value.replace(/\D/g, "");
          const typed = digits === "" ? Number.NaN : Number(digits);
          // What is shown again unchanged is no edit, though it may not be the pounds held to the last one.
          if (!(typed >= min) || typed === shown) {
            input.value = input.defaultValue;
          } else {
            input.value = formatNumber(typed);
            onSave(input, toPounds(typed));
          }
        }}
      />
    </span>
  );
}

/** The date a debt or a sponsorship ends, written when the input is left. */
function DateEdit({ date, label, onSave }: { date: FmDate; label: string; onSave: Save }) {
  return (
    <input
      key={numberFromDate(date)}
      type="date"
      className="edit-input agreement-input"
      defaultValue={`${date.year}-${pad(date.month)}-${pad(date.day)}`}
      aria-label={label}
      onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
      onBlur={(event) => {
        const chosen = event.currentTarget.value;
        if (chosen === "") {
          event.currentTarget.value = event.currentTarget.defaultValue;
        } else {
          onSave(event.currentTarget, Number(chosen.split("-").join("")));
        }
      }}
    />
  );
}

/**
 * The club's debts: what it borrowed, what it pays a month and how much of that is interest, and when it ends, each
 * an input while the club is edited; nothing when it has none or this build does not read them.
 */
function DebtsGroup({ club, debts }: { club: number; debts: Debt[] | null }) {
  const { editable, onEdited } = useContext(EditorContext);
  const edited = useEditSession() !== null && editable;
  const [error, setError] = useState<string | null>(null);
  if (!debts || debts.length === 0) {
    return null;
  }
  const save = (debt: Debt, field: "amount" | "monthly" | "interest" | "ends", from: number): Save =>
    (input, value) =>
      writeAgreement(input, from, value, () => setClubDebt(club, debt.index, field, from, value), onEdited, setError);
  return (
    <section className="profile-group">
      <h3>{text.debts}</h3>
      {debts.map((debt) => (
        <div key={debt.index} className="club-debt">
          <h4>
            {text.debtKinds[debt.kind] ?? text.debtOther}
            <span>
              {text.debtStarted} {formatDate(debt.starts)}
            </span>
          </h4>
          <dl className="stats" title={converts ? profileText.converted : undefined}>
            {(["amount", "monthly", "interest"] as const).map((field) => (
              <Fact key={field} label={text.debtFields[field]}>
                {edited ? (
                  <MoneyInput
                    pounds={debt[field]}
                    min={0}
                    label={text.debtFields[field]}
                    onSave={save(debt, field, debt[field])}
                  />
                ) : (
                  formatMoney(debt[field])
                )}
              </Fact>
            ))}
            <Fact label={text.debtFields.ends}>
              {edited ? (
                <DateEdit
                  date={debt.ends}
                  label={text.debtFields.ends}
                  onSave={save(debt, "ends", numberFromDate(debt.ends))}
                />
              ) : (
                formatDate(debt.ends)
              )}
            </Fact>
          </dl>
        </div>
      ))}
      {error !== null && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/**
 * The stadium the senior team plays at: its name, and its capacities, inputs while the club is edited; and its owner
 * where that is another club.
 */
function StadiumGroup({ club, stadium, version }: { club: number; stadium: Stadium | null; version: number }) {
  const { editable, onEdited, gameActions } = useContext(EditorContext);
  const session = useEditSession();
  const editing = session !== null;
  const [error, setError] = useState<string | null>(null);
  const change = (done: Promise<unknown>) => {
    setError(null);
    done.then(onEdited).catch((e: unknown) => setError(describeError(e)));
  };
  const [showClubs, setShowClubs] = useState(false);
  const [moving, setMoving] = useState(false);
  const [busy, setBusy] = useState(false);
  const renames = editing && editable && gameActions.renameClub && stadium?.name;
  const moves = editing && editable && gameActions.groundMoves && stadium !== null;
  const search = {
    label: listText.searchClubs,
    search: async (query: string) => {
      const page = await call<ClubPage>("search_clubs", { query, limit: 9, filter: {} });
      return page.rows
        .filter((found) => found.uid !== club)
        .slice(0, 8)
        .map((found) => ({
          key: `club:${found.uid}`,
          label: <ClubLine uid={found.uid} name={found.name} women={found.women} />,
          choose: () => shareGround(club, found.uid),
        }));
    },
  };
  return (
    <section className="profile-group">
      <h3>{stadium?.name ? `${text.stadium}: ${stadium.name}` : text.stadium}</h3>
      {stadium ? (
        <dl className="stats">
          {renames && (
            <Fact label={text.stadiumName}>
              <input
                key={stadium.name}
                type="text"
                className="edit-input stadium-name"
                defaultValue={stadium.name ?? ""}
                maxLength={50}
                aria-label={text.stadiumName}
                onKeyDown={(event) => event.key === "Enter" && event.currentTarget.blur()}
                onBlur={(event) => {
                  const name = event.currentTarget.value.trim();
                  if (name !== "" && name !== stadium.name) {
                    change(renameStadium(club, name));
                  }
                }}
              />
            </Fact>
          )}
          <Fact label={text.capacity}>
            <EditableValue field="stadium.capacity">{formatNumber(stadium.capacity)}</EditableValue>
          </Fact>
          <Fact label={text.seating}>
            <EditableValue field="stadium.seating">{formatNumber(stadium.seating)}</EditableValue>
          </Fact>
          <Fact label={text.used} title={text.usedTitle}>
            <EditableValue field="stadium.used">{stadium.used === 0 ? text.usedAll : formatNumber(stadium.used)}</EditableValue>
          </Fact>
          <Fact label={text.expansion}>
            <EditableValue field="stadium.expansion">{formatNumber(stadium.expansion)}</EditableValue>
          </Fact>
          {stadium.owner && stadium.owner.uid !== club && (
            <Fact label={text.owner}>
              <ClubLink uid={stadium.owner.uid}>{stadium.owner.name}</ClubLink>
            </Fact>
          )}
        </dl>
      ) : (
        <p className="note">{text.noStadium}</p>
      )}
      {stadium && (
        <details className="ground-clubs" onToggle={(event) => setShowClubs(event.currentTarget.open)}>
          <summary>{text.groundClubs}</summary>
          {showClubs && <GroundClubs key={version} club={club} />}
        </details>
      )}
      {moves &&
        (moving ? (
          <ReplaceSearch
            replacement={search}
            busy={busy}
            onPick={(option) => {
              setError(null);
              setBusy(true);
              void option
                .choose()
                .then(onEdited)
                // The capacity inputs are the new ground's from here on.
                .then(() => session?.reread())
                .then(() => setMoving(false))
                .catch((e: unknown) => setError(describeError(e)))
                .finally(() => setBusy(false));
            }}
          />
        ) : (
          <button type="button" className="objective-add" onClick={() => setMoving(true)}>
            {text.moveGround}
          </button>
        ))}
      {error !== null && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/**
 * A switch the app holds for the club while it is open and connected: its money frozen, or its players protected.
 * `read` gives the clubs it is on for and `set` turns it on or off. Offered while the game can be written to; once
 * on, a note says what it does.
 */
function Hold({
  club,
  read: held,
  set,
  label,
  note,
}: {
  club: number;
  read: () => Promise<number[]>;
  set: (club: number, on: boolean) => Promise<number[]>;
  label: string;
  note: string;
}) {
  const { editable } = useContext(EditorContext);
  // Whether it is on for the club; null until the app has said.
  const [frozen, setFrozen] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let alive = true;
    const read = () =>
      held()
        .then((clubs) => alive && setFrozen(clubs.includes(club)))
        .catch(() => alive && setFrozen(false));
    void read();
    const stop = watchMassFreeze(() => void read());
    return () => {
      alive = false;
      stop();
    };
  }, [club, held]);

  if (!editable || frozen === null) {
    return null;
  }
  const toggle = async (on: boolean) => {
    setError(null);
    try {
      setFrozen((await set(club, on)).includes(club));
    } catch (e) {
      setError(describeError(e));
    }
  };
  return (
    <>
      <label className="freeze-toggle" title={note}>
        <input type="checkbox" checked={frozen} onChange={(e) => void toggle(e.currentTarget.checked)} />
        <span>{label}</span>
      </label>
      {frozen && <p className="note">{note}</p>}
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </>
  );
}

/** After an amount per week: "p/w" in small print. */
function PerWeek() {
  return <span className="unit">{text.perWeek}</span>;
}

/** A ticket price: a whole amount as it is, anything else with two decimals ("£41.80"). */
function formatTicketPrice(price: number): string {
  return Number.isInteger(inCurrency(price))
    ? formatMoney(price)
    : formatMoney(price, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}

function ClubInfo({ details }: { details: ClubDetails }) {
  const count = (value: number | null) => (value === null ? profileText.none : formatNumber(value));
  // FM's codes start at 1; one it gives no name for shows no row.
  const kind = details.ownership ? text.ownershipKinds[details.ownership - 1] : undefined;
  return (
    <section className="profile-group">
      <h3>{text.info}</h3>
      <dl className="stats">
        <Fact label={text.seasonTickets}>
          <EditableValue field="info.season_tickets">{count(details.seasonTickets)}</EditableValue>
        </Fact>
        <Fact label={text.socialMedia}>{count(details.socialMedia)}</Fact>
        {kind && (
          <Fact label={text.ownership}>
            <EditableValue field="info.ownership">{kind}</EditableValue>
          </Fact>
        )}
        {details.benefactor !== null && (
          <Fact label={text.benefactor}>
            <EditableValue field="finance.benefactor">
              {text.benefactorKinds[details.benefactor] ?? formatNumber(details.benefactor)}
            </EditableValue>
          </Fact>
        )}
      </dl>
    </section>
  );
}

/** Build the stadium index only when asked. Opening an ordinary club profile stays cheap. */
function GroundClubs({ club }: { club: number }) {
  const loaded = useProfileDetails<StadiumClub[] | null>("stadium_clubs", club, 0);
  if (!loaded) return <p role="status">{profileText.loading}</p>;
  if (!loaded.details) return <p role="alert">{loaded.error ?? text.noStadium}</p>;
  return (
    <ul className="club-ties">
      {loaded.details.map((tenant) => {
        const name = <>{tenant.name} {tenant.women && <span className="tag women">{clubListText.women}</span>}</>;
        return (
          <li key={tenant.uid}>
            {tenant.uid === club ? name : <ClubLink uid={tenant.uid}>{name}</ClubLink>}
          </li>
        );
      })}
    </ul>
  );
}
