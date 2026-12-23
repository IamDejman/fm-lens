// A segmented switch: a few buttons in one frame, the pressed one the choice in effect. It is for a choice that is
// always on show; a longer list of choices is a Select, and the views of one screen are Tabs.

import type { ComponentPropsWithRef, ReactNode } from "react";
import { Button } from "./Button";
import { cx } from "./cx";

export interface Segment<T> {
  value: T;
  label: ReactNode;
  /** The language of the label, where it is not the app's. */
  lang?: string;
}

export interface SegmentedProps<T> extends Omit<ComponentPropsWithRef<"div">, "role" | "children"> {
  segments: readonly Segment<T>[];
  /** The choice in effect. */
  value: T;
  disabled?: boolean;
  /** Called with the segment pressed, also when it is the one in effect. */
  onPick: (value: T) => void;
}

/** Name it with `aria-label` or `aria-labelledby`. */
export function Segmented<T extends string | number | boolean>({
  segments,
  value,
  disabled,
  onPick,
  className,
  ...rest
}: SegmentedProps<T>) {
  return (
    <div {...rest} role="group" className={cx("segmented", className)}>
      {segments.map((segment) => (
        <Button
          key={String(segment.value)}
          lang={segment.lang}
          aria-pressed={segment.value === value}
          disabled={disabled}
          onClick={() => onPick(segment.value)}
        >
          {segment.label}
        </Button>
      ))}
    </div>
  );
}
