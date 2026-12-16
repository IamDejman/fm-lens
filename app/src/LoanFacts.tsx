import { EditableValue } from "./EditControls";
import { formatMoney } from "./format";
import { editText, positionLabel, profileText } from "./labels";
import { Fact } from "./ProfileParts";
import type { LoanAgreement, LoanCondition } from "./types";

const text = profileText.agreement;
const roles: Readonly<Partial<Record<number, string>>> = text.roles;

function feeCondition(condition: LoanCondition | null) {
  if (!condition) return null;
  switch (condition.kind) {
    case "mandatory":
    case "optional":
      return text[condition.kind];
    case "matches":
      return text.matches(condition.required, condition.played);
    default:
      return condition.competition.name && text[condition.kind](condition.competition.name);
  }
}

const rules = [
  "recall",
  "cups",
  "againstParent",
  "againstReserves",
  "barredAgainstParentInCups",
  "cannotTerminate",
] as const;

export function LoanFacts({ agreement }: { agreement: LoanAgreement }) {
  const condition = feeCondition(agreement.condition);
  const role = agreement.role === null ? null : roles[agreement.role];
  return (
    <>
      {condition && <Fact label={text.condition}>{condition}</Fact>}
      <Fact label={text.playing}>
        <EditableValue field="loan.monthly_playing">{formatMoney(agreement.monthlyPlaying)}</EditableValue>
      </Fact>
      <Fact label={text.unused}>
        <EditableValue field="loan.monthly_unused">{formatMoney(agreement.monthlyUnused)}</EditableValue>
      </Fact>
      {agreement.position && <Fact label={text.position}>{positionLabel(agreement.position)}</Fact>}
      {role && <Fact label={text.role}>{role}</Fact>}
      {rules.map((key) => agreement[key] !== null && (
        <Fact key={key} label={text[key]}>{agreement[key] ? editText.yes : editText.no}</Fact>
      ))}
    </>
  );
}
