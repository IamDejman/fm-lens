// The app's buttons. A plain button is an outline; `primary` is the one main action, filled with the mark's green;
// `danger` is what removes. An icon button shows only its icon and is named for assistive technology by `label`.

import type { ComponentPropsWithRef } from "react";
import { cx } from "./cx";

export type ButtonVariant = "default" | "primary" | "danger";

export interface ButtonProps extends ComponentPropsWithRef<"button"> {
  /** How much the button stands out. Defaults to a plain outline. */
  variant?: ButtonVariant;
}

/** A button. It does not submit a form unless `type="submit"` says so. */
export function Button({ variant = "default", className, type = "button", ...rest }: ButtonProps) {
  return <button {...rest} type={type} className={cx(variant !== "default" && variant, className)} />;
}

export interface IconButtonProps extends Omit<ComponentPropsWithRef<"button">, "aria-label"> {
  /** What the button does, read out in place of the icon. */
  label: string;
}

/** A square, borderless button that shows only an icon (an svg child). */
export function IconButton({ label, className, type = "button", title, ...rest }: IconButtonProps) {
  return <button {...rest} type={type} aria-label={label} title={title} className={cx("icon-button", className)} />;
}
