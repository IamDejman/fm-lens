import type { CSSProperties } from "react";
import { profileText } from "./labels";

/** Current or potential ability (1–200) with a bar; negative potentials are ranges. */
export function Ability({ value }: { value: number }) {
  if (value < 0) {
    return (
      <span className="ability range" title={profileText.potentialRange}>
        {value}
      </span>
    );
  }
  const style = { "--fill": `${Math.min(100, value / 2)}%` } as CSSProperties;
  return (
    <span className="ability" style={style}>
      {value}
    </span>
  );
}

/** The share of 200 an ability is, as the length of an arc of the given radius. */
function arc(value: number, radius: number): string {
  const round = 2 * Math.PI * radius;
  const share = Math.max(0, Math.min(200, value)) / 200;
  return `${(share * round).toFixed(1)} ${round.toFixed(1)}`;
}

/** Beside a profile's two abilities: potential as the outer arc, current as the inner. A range has no arc. */
export function AbilityRing({ current, potential }: { current: number; potential: number }) {
  return (
    <svg className="ability-ring" viewBox="0 0 44 44" aria-hidden="true">
      <circle className="track" cx="22" cy="22" r="19.5" />
      <circle className="track" cx="22" cy="22" r="13" />
      {potential > 0 && <circle className="potential" cx="22" cy="22" r="19.5" strokeDasharray={arc(potential, 19.5)} />}
      {current > 0 && <circle className="current" cx="22" cy="22" r="13" strokeDasharray={arc(current, 13)} />}
    </svg>
  );
}
