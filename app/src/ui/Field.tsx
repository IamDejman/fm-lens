// The app's form controls. Each is the native element with its props passed through, so that every input, select and
// text area goes through one place: a change to how they look or behave is made here once.

import type { ComponentPropsWithRef } from "react";

export type InputProps = ComponentPropsWithRef<"input">;

/** A text, number, date, checkbox or radio input. */
export function Input(props: InputProps) {
  return <input {...props} />;
}

export type SelectProps = ComponentPropsWithRef<"select">;

/** A drop-down list of `<option>` children. */
export function Select(props: SelectProps) {
  return <select {...props} />;
}

export type TextAreaProps = ComponentPropsWithRef<"textarea">;

/** A text box of several lines. */
export function TextArea(props: TextAreaProps) {
  return <textarea {...props} />;
}
