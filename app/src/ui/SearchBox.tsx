// The box a list is searched from: a text field in a frame with a magnifying glass. Name it with `aria-label`.

import { cx } from "./cx";
import { Input, type InputProps } from "./Field";

export interface SearchBoxProps extends InputProps {
  /** The class of the frame; `className` is the field's own. */
  boxClassName?: string;
}

export function SearchBox({ boxClassName, ...rest }: SearchBoxProps) {
  return (
    <label className={cx("search", boxClassName)}>
      <svg viewBox="0 0 20 20" aria-hidden="true">
        <circle cx="8.5" cy="8.5" r="5.5" />
        <path d="m13 13 4.5 4.5" />
      </svg>
      <Input spellCheck={false} {...rest} />
    </label>
  );
}
