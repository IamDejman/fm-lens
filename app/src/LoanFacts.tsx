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

/** Each rule of a loan and the field that edits it, where one does. */
const rules = [
  ["recall", "loan.recall"],
  ["cups", "loan.cups"],
  ["againstParent", "loan.against_parent"],
  ["againstReserves", "loan.against_reserves"],
  ["barredAgainstParentInCups", null],
  ["cannotTerminate", "loan.cannot_terminate"],
] as const;

/** Whether a loan's future fee is one the editor changes: mandatory or an option, not one due on a condition. */
export function plainFee(agreement: LoanAgreement | null): boolean {
  return agreement?.condition?.kind === "mandatory" || agreement?.condition?.kind === "optional";
}

export function LoanFacts({ agreement }: { agreement: LoanAgreement }) {
  const condition = feeCondition(agreement.condition);
  const role = agreement.role === null ? null : roles[agreement.role];
  return (
    <>
      {condition && (
        <Fact label={text.condition}>
          {plainFee(agreement) ? <EditableValue field="loan.fee_condition">{condition}</EditableValue> : condition}
        </Fact>
      )}
      <Fact label={text.playing}>
        <EditableValue field="loan.monthly_playing">{formatMoney(agreement.monthlyPlaying)}</EditableValue>
      </Fact>
      <Fact label={text.unused}>
        <EditableValue field="loan.monthly_unused">{formatMoney(agreement.monthlyUnused)}</EditableValue>
      </Fact>
      {agreement.position && <Fact label={text.position}>{positionLabel(agreement.position)}</Fact>}
      {role && <Fact label={text.role}>{role}</Fact>}
      {rules.map(([key, field]) => {
        if (agreement[key] === null) return null;
        const value = agreement[key] ? editText.yes : editText.no;
        return (
          <Fact key={key} label={text[key]}>
            {field ? <EditableValue field={field}>{value}</EditableValue> : value}
          </Fact>
        );
      })}
    </>
  );
}
