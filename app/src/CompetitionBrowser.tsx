import { useContext, useState } from "react";
import { EditableValue } from "./EditControls";
import {
  chipLabel,
  FilterBar,
  type FilterChip,
  KindField,
  kindChip,
  RangeField,
  rangeText,
  readKind,
  readText,
  whole,
  womenOnly,
} from "./FilterBar";
import { formatNumber } from "./format";
import { competitionListText, editText, profileText } from "./labels";
import { ListBrowser } from "./ListBrowser";
import { CompetitionLogo, NationFlag, PICTURE_SIZE, WithPicture } from "./Picture";
import { Fact, ProfileFrame, useProfileDetails } from "./ProfileParts";
import { restored, useSnapshot } from "./restore";
import { SavedFilterControls } from "./SavedFilterControls";
import { readPlain, savedKind } from "./savedFilters";
import { SortHeader, useListSort, type SortStart } from "./SortHeader";
import type { CompetitionFilter, CompetitionRule, CompetitionSort, CompetitionSummary, ListOrder } from "./types";
import { Input, Tag } from "./ui";
import { EditActivationContext, useEditableField, useProfileEditing } from "./useProfileEditing";

const text = competitionListText;
const columns = text.columns;
const filters = text.filters;
const REPUTATION_RANGE = { min: 0, max: 200 };

/** The columns the list sorts by. Until one is clicked the search answers with the highest reputation first. */
const SORT: SortStart<CompetitionSort> = {
  sorts: ["name", "nation", "continent", "reputation"],
  start: { by: "reputation", ascending: false },
  firstAscending: ["name", "nation", "continent"],
};

/** The inputs of the filter bar, empty: what a saved filter holds. */
const NO_FIELDS = { kind: "all", nation: "", continent: "", minReputation: "", maxReputation: "" };
type CompetitionFields = typeof NO_FIELDS;

const SAVED = savedKind<CompetitionFields, CompetitionSort>("competitions", (value) => readPlain(value, NO_FIELDS), SORT.sorts);

/** The competitions, highest reputation first. A row opens the competition's profile, with its rules. */
export function CompetitionBrowser({ version, active }: { version: number; active: boolean }) {
  // The filters start as they were before the language was switched, if it was (see `restore.ts`).
  const [kind, setKind] = useState(() => restored("competitionKind", readKind));
  const [nation, setNation] = useState(() => restored("competitionNation", readText));
  const [continent, setContinent] = useState(() => restored("competitionContinent", readText));
  const [minReputation, setMinReputation] = useState(() => restored("competitionMinRep", readText));
  const [maxReputation, setMaxReputation] = useState(() => restored("competitionMaxRep", readText));
  useSnapshot("competitionKind", () => kind);
  useSnapshot("competitionNation", () => nation);
  useSnapshot("competitionContinent", () => continent);
  useSnapshot("competitionMinRep", () => minReputation);
  useSnapshot("competitionMaxRep", () => maxReputation);
  const sort = useListSort("competitionOrder", SORT);
  // What a saved filter keeps of the bar, and how one is brought back.
  const fields: CompetitionFields = { kind, nation, continent, minReputation, maxReputation };
  const applySaved = (saved: CompetitionFields, order: ListOrder<CompetitionSort> | null) => {
    setKind(readKind(saved.kind));
    setNation(saved.nation);
    setContinent(saved.continent);
    setMinReputation(saved.minReputation);
    setMaxReputation(saved.maxReputation);
    sort.set(order);
  };
  const nationValue = nation.trim() || undefined;
  const continentValue = continent.trim() || undefined;
  const minRep = whole(minReputation, REPUTATION_RANGE);
  const maxRep = whole(maxReputation, REPUTATION_RANGE);
  const filter: CompetitionFilter | undefined =
    kind === "all" &&
    nationValue === undefined &&
    continentValue === undefined &&
    minRep === undefined &&
    maxRep === undefined
      ? undefined
      : {
          women: womenOnly(kind),
          nation: nationValue,
          continent: continentValue,
          minReputation: minRep,
          maxReputation: maxRep,
        };

  // A chip for each filter in effect; the two ends of the reputation range are one.
  const chips: FilterChip[] = kindChip(kind, filters, () => setKind("all"));
  const reputation = rangeText(minRep, maxRep);
  if (nationValue !== undefined) {
    chips.push({ key: "nation", label: chipLabel(filters.nation, nationValue), remove: () => setNation("") });
  }
  if (continentValue !== undefined) {
    chips.push({
      key: "continent",
      label: chipLabel(filters.continent, continentValue),
      remove: () => setContinent(""),
    });
  }
  if (reputation !== null) {
    chips.push({
      key: "reputation",
      label: chipLabel(filters.reputation, reputation),
      remove: () => {
        setMinReputation("");
        setMaxReputation("");
      },
    });
  }
  const clearAll = () => {
    setKind("all");
    setNation("");
    setContinent("");
    setMinReputation("");
    setMaxReputation("");
  };

  return (
    <ListBrowser<CompetitionSummary>
      name="competitions"
      command="search_competitions"
      requestArgs={{ filter, order: sort.order ?? undefined }}
      version={version}
      active={active}
      placeholder={text.search}
      summary={text.summary}
      empty={(query) => text.empty(query, filter !== undefined)}
      filterBar={
        <FilterBar
          chips={chips}
          onClear={clearAll}
          actions={
            <SavedFilterControls
              kind={SAVED}
              fields={fields}
              order={sort.order}
              filtered={chips.length > 0}
              onApply={applySaved}
            />
          }
        >
          <KindField labels={filters} value={kind} onChange={setKind} />
          <label className="filter-field">
            <span>{filters.nation}</span>
            <Input
              value={nation}
              onChange={(e) => setNation(e.currentTarget.value)}
              autoComplete="off"
              spellCheck={false}
            />
          </label>
          <label className="filter-field">
            <span>{filters.continent}</span>
            <Input
              value={continent}
              onChange={(e) => setContinent(e.currentTarget.value)}
              autoComplete="off"
              spellCheck={false}
            />
          </label>
          <RangeField
            label={filters.reputation}
            minLabel={filters.minReputation}
            maxLabel={filters.maxReputation}
            range={REPUTATION_RANGE}
            min={minReputation}
            max={maxReputation}
            onMin={setMinReputation}
            onMax={setMaxReputation}
          />
        </FilterBar>
      }
      tableClass="competition-grid"
      header={
        <>
          <SortHeader by="name" sort={sort} label={columns.name} className="col-name" />
          <SortHeader by="nation" sort={sort} label={columns.nation} className="col-nation" />
          <SortHeader by="continent" sort={sort} label={columns.continent} className="col-continent" />
          <SortHeader by="reputation" sort={sort} label={columns.reputation} className="num col-rep" />
          <th className="num col-uid">{columns.uid}</th>
        </>
      }
      cells={competitionCells}
      profile={(competition, panel) => (
        <CompetitionProfile
          key={competition.uid}
          competition={competition}
          version={panel.version}
          onClose={panel.onClose}
        />
      )}
    />
  );
}

/** One function for every draw, so a row whose data is as it was is not drawn again. */
const competitionCells = (competition: CompetitionSummary) => <CompetitionCells competition={competition} />;

function CompetitionCells({ competition }: { competition: CompetitionSummary }) {
  return (
    <>
      <td className="col-name" title={competition.name}>
        <WithPicture
          picture={<CompetitionLogo uid={competition.uid} name={competition.name} size={PICTURE_SIZE.rowLogo} />}
        >
          <span className="name">
            <span className="name-text">{competition.name}</span>
            {competition.women && <Tag tone="women">{text.women}</Tag>}
          </span>
        </WithPicture>
      </td>
      <td className="col-nation" title={competition.nation ?? undefined}>
        {competition.nation === null ? (
          profileText.none
        ) : (
          <WithPicture picture={<NationFlag uid={competition.nationUid} />}>{competition.nation}</WithPicture>
        )}
      </td>
      <td className="col-continent">{competition.continent ?? profileText.none}</td>
      <td className="num col-rep">{formatNumber(competition.reputation)}</td>
      <td className="num uid col-uid">{competition.uid}</td>
    </>
  );
}

const ruleNames: Record<string, string> = text.ruleNames;

/** The rules whose values can be edited, by the field that holds each. */
const RULE_FIELDS: Record<string, string> = {
  subs_allowed: "substitutions",
  uses_var: "var",
  uses_goal_line: "goal_line",
};

/** The substitutions of a competition whose season gives none to show, such as a cup's, where a rule can be set. */
function UnreadSubstitutions() {
  const field = RULE_FIELDS.subs_allowed;
  const activation = useContext(EditActivationContext);
  const editing = useEditableField(field);
  if (!editing && !activation?.canActivate(field)) {
    return null;
  }
  return (
    <Fact label={ruleNames.subs_allowed}>
      <EditableValue field={field}>{profileText.none}</EditableValue>
    </Fact>
  );
}

/**
 * A competition's profile: the rules FM keeps as plain numbers and yes-or-no values, or a hyphen where it has none
 * to show. The substitutions can be edited, and the video referee and goal-line technology where the database
 * decides them.
 */
function CompetitionProfile({
  competition,
  version,
  onClose,
}: {
  competition: CompetitionSummary;
  version: number;
  onClose: () => void;
}) {
  const loaded = useProfileDetails<CompetitionRule[] | null>("competition_rules", competition.uid, version);
  const editing = useProfileEditing("competition", competition.uid);
  const rules = loaded?.details ?? [];
  const shown = (rule: CompetitionRule) =>
    typeof rule.value === "boolean" ? (rule.value ? editText.yes : editText.no) : formatNumber(rule.value);
  return (
    <ProfileFrame
      picture={<CompetitionLogo uid={competition.uid} name={competition.name} size={PICTURE_SIZE.clubLogo} />}
      name={competition.name}
      fullName={competition.shortName !== competition.name ? competition.shortName : null}
      badge={competition.women ? <Tag tone="women">{text.women}</Tag> : undefined}
      meta={[competition.nation, competition.continent].filter(Boolean).join(", ") || undefined}
      vitals={[`${profileText.uid} ${competition.uid}`]}
      loaded={loaded}
      onClose={onClose}
      editing={editing}
    >
      <dl className="stats">
        <Fact label={columns.reputation}>{formatNumber(competition.reputation)}</Fact>
        {loaded?.details !== undefined && rules.length === 0 && <Fact label={text.rules}>{profileText.none}</Fact>}
        {rules.map((rule) => (
          <Fact key={rule.key} label={ruleNames[rule.key] ?? rule.key}>
            {rule.key in RULE_FIELDS ? (
              <EditableValue field={RULE_FIELDS[rule.key]}>{shown(rule)}</EditableValue>
            ) : (
              shown(rule)
            )}
          </Fact>
        ))}
        {loaded?.details !== undefined && !rules.some((rule) => rule.key === "subs_allowed") && <UnreadSubstitutions />}
      </dl>
    </ProfileFrame>
  );
}
