import { useState } from "react";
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
import { awardListText, editText, profileText } from "./labels";
import { ListBrowser } from "./ListBrowser";
import { NationFlag, WithPicture } from "./Picture";
import { Fact, ProfileFrame } from "./ProfileParts";
import { restored, useSnapshot } from "./restore";
import { SavedFilterControls } from "./SavedFilterControls";
import { readPlain, savedKind } from "./savedFilters";
import { SortHeader, useListSort, type SortStart } from "./SortHeader";
import type { AwardFilter, AwardSort, AwardSummary, ListOrder } from "./types";
import { Input, Select, Tag } from "./ui";
import { useProfileEditing } from "./useProfileEditing";

const text = awardListText;
const columns = text.columns;
const filters = text.filters;
const PRESTIGE_RANGE = { min: 0, max: 20 };
/** FM's codes for who gets an award that the given-to select offers: a player, a manager, a team of players. */
const RECIPIENTS = [1, 2, 7];

/** The columns the list sorts by. Until one is clicked the search answers with the most prestigious first. */
const SORT: SortStart<AwardSort> = {
  sorts: ["name", "competition", "nation", "prestige"],
  start: { by: "prestige", ascending: false },
  firstAscending: ["name", "competition", "nation"],
};

/** The inputs of the filter bar, empty: what a saved filter holds. */
const NO_FIELDS = { kind: "all", nation: "", recipients: "", minPrestige: "", maxPrestige: "" };
type AwardFields = typeof NO_FIELDS;

const SAVED = savedKind<AwardFields, AwardSort>("awards", (value) => readPlain(value, NO_FIELDS), SORT.sorts);

/** The given-to filter saved before the language was switched: a code the select offers, or "" for anyone. */
const readRecipients = (value: unknown) =>
  typeof value === "string" && RECIPIENTS.some((code) => String(code) === value) ? value : "";

/** The awards, most prestigious first, with the selected one beside the table. */
export function AwardBrowser({ version, active }: { version: number; active: boolean }) {
  // The filters start as they were before the language was switched, if it was (see `restore.ts`).
  const [kind, setKind] = useState(() => restored("awardKind", readKind));
  const [nation, setNation] = useState(() => restored("awardNation", readText));
  // Who gets it as the select holds it: FM's code, or "" for anyone.
  const [recipients, setRecipients] = useState(() => restored("awardRecipients", readRecipients));
  const [minPrestige, setMinPrestige] = useState(() => restored("awardMinPrestige", readText));
  const [maxPrestige, setMaxPrestige] = useState(() => restored("awardMaxPrestige", readText));
  useSnapshot("awardKind", () => kind);
  useSnapshot("awardNation", () => nation);
  useSnapshot("awardRecipients", () => recipients);
  useSnapshot("awardMinPrestige", () => minPrestige);
  useSnapshot("awardMaxPrestige", () => maxPrestige);
  const sort = useListSort("awardOrder", SORT);
  // What a saved filter keeps of the bar, and how one is brought back.
  const fields: AwardFields = { kind, nation, recipients, minPrestige, maxPrestige };
  const applySaved = (saved: AwardFields, order: ListOrder<AwardSort> | null) => {
    setKind(readKind(saved.kind));
    setNation(saved.nation);
    setRecipients(readRecipients(saved.recipients));
    setMinPrestige(saved.minPrestige);
    setMaxPrestige(saved.maxPrestige);
    sort.set(order);
  };
  const nationValue = nation.trim() || undefined;
  const minValue = whole(minPrestige, PRESTIGE_RANGE);
  const maxValue = whole(maxPrestige, PRESTIGE_RANGE);
  const filter: AwardFilter | undefined =
    kind === "all" && nationValue === undefined && recipients === "" && minValue === undefined && maxValue === undefined
      ? undefined
      : {
          women: womenOnly(kind),
          nation: nationValue,
          recipients: recipients === "" ? undefined : Number(recipients),
          minPrestige: minValue,
          maxPrestige: maxValue,
        };

  // A chip for each filter in effect; the two ends of the prestige range are one.
  const chips: FilterChip[] = kindChip(kind, filters, () => setKind("all"));
  const prestige = rangeText(minValue, maxValue);
  if (nationValue !== undefined) {
    chips.push({ key: "nation", label: chipLabel(filters.nation, nationValue), remove: () => setNation("") });
  }
  if (recipients !== "") {
    chips.push({
      key: "recipients",
      label: chipLabel(filters.recipients, text.recipientName(Number(recipients)) ?? recipients),
      remove: () => setRecipients(""),
    });
  }
  if (prestige !== null) {
    chips.push({
      key: "prestige",
      label: chipLabel(filters.prestige, prestige),
      remove: () => {
        setMinPrestige("");
        setMaxPrestige("");
      },
    });
  }
  const clearAll = () => {
    setKind("all");
    setNation("");
    setRecipients("");
    setMinPrestige("");
    setMaxPrestige("");
  };

  return (
    <ListBrowser<AwardSummary>
      name="awards"
      command="search_awards"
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
            <span>{filters.recipients}</span>
            <Select value={recipients} onChange={(e) => setRecipients(e.currentTarget.value)}>
              <option value="">{filters.anyone}</option>
              {RECIPIENTS.map((code) => (
                <option key={code} value={code}>
                  {text.recipientName(code)}
                </option>
              ))}
            </Select>
          </label>
          <RangeField
            label={filters.prestige}
            minLabel={filters.minPrestige}
            maxLabel={filters.maxPrestige}
            range={PRESTIGE_RANGE}
            min={minPrestige}
            max={maxPrestige}
            onMin={setMinPrestige}
            onMax={setMaxPrestige}
          />
        </FilterBar>
      }
      tableClass="award-grid"
      header={
        <>
          <SortHeader by="name" sort={sort} label={columns.name} className="col-name" />
          <SortHeader by="competition" sort={sort} label={columns.competition} className="col-competition" />
          <SortHeader by="nation" sort={sort} label={columns.nation} className="col-nation" />
          <SortHeader by="prestige" sort={sort} label={columns.prestige} className="num col-prestige" />
          <th className="num col-uid">{columns.uid}</th>
        </>
      }
      cells={awardCells}
      profile={(award, panel) => <AwardProfile award={award} onClose={panel.onClose} />}
    />
  );
}

/** One function for every draw, so a row whose data is as it was is not drawn again. */
const awardCells = (award: AwardSummary) => <AwardCells award={award} />;

function AwardCells({ award }: { award: AwardSummary }) {
  return (
    <>
      <td className="col-name" title={award.name}>
        <span className="name">
          <span className="name-text">{award.name}</span>
          {award.women && <Tag tone="women">{text.women}</Tag>}
        </span>
      </td>
      <td className="col-competition" title={award.competition ?? undefined}>
        {award.competition ?? profileText.none}
      </td>
      <td className="col-nation" title={award.nation ?? undefined}>
        {award.nation === null ? (
          profileText.none
        ) : (
          <WithPicture picture={<NationFlag uid={award.nationUid} />}>{award.nation}</WithPicture>
        )}
      </td>
      <td className="num col-prestige">{award.prestige}</td>
      <td className="num uid col-uid">{award.uid}</td>
    </>
  );
}

/**
 * An award's profile: where it is given, how often, to whom, and who may win it. Prestige, the ages and the games
 * played can be edited where the game gives the award in this save.
 */
function AwardProfile({ award, onClose }: { award: AwardSummary; onClose: () => void }) {
  const editing = useProfileEditing("award", award.uid, award.given);
  const period = text.periodName(award.period);
  const recipients = text.recipientName(award.recipients);
  return (
    <ProfileFrame
      name={award.name}
      fullName={null}
      badge={award.women ? <Tag tone="women">{text.women}</Tag> : undefined}
      meta={[award.nation, award.continent].filter(Boolean).join(", ") || undefined}
      vitals={[`${profileText.uid} ${award.uid}`]}
      loaded={{ details: award }}
      onClose={onClose}
      editing={editing}
    >
      <dl className="stats">
        <Fact label={text.prestige}>
          <EditableValue field="prestige">{award.prestige}</EditableValue>
        </Fact>
        <Fact label={text.competition}>{award.competition ?? profileText.none}</Fact>
        {period !== null && <Fact label={text.period}>{period}</Fact>}
        {recipients !== null && <Fact label={text.recipients}>{recipients}</Fact>}
        {award.goalkeepersOnly && <Fact label={text.goalkeepersOnly}>{editText.yes}</Fact>}
        <Fact label={text.minAge}>
          <EditableValue field="min_age">{award.minAge ?? profileText.none}</EditableValue>
        </Fact>
        <Fact label={text.maxAge}>
          <EditableValue field="max_age">{award.maxAge ?? profileText.none}</EditableValue>
        </Fact>
        {award.minGames !== null && (
          <Fact label={text.minGames}>
            <EditableValue field="min_games">{text.share(award.minGames)}</EditableValue>
          </Fact>
        )}
      </dl>
    </ProfileFrame>
  );
}
