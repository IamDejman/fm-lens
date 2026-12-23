// Text that tells the reader something about the screen: a banner for a failure, a note under a section, a hint over
// a form, and a tag beside a value.

import type { ComponentPropsWithRef } from "react";
import { cx } from "./cx";

/** A failure across the width of its panel, in red: what went wrong and, at most, a button that sets it right. */
export function Banner({ className, ...rest }: ComponentPropsWithRef<"div">) {
  return <div {...rest} className={cx("banner", className)} />;
}

export type NoticeTone = "default" | "error";

type TextElement = "p" | "div" | "span";

export interface NoteProps extends ComponentPropsWithRef<"p"> {
  /** `error` shows it in red. */
  tone?: NoticeTone;
  /** The element it is drawn as. Defaults to a paragraph. */
  as?: TextElement;
}

/** Small, quiet text under a section or a control. */
export function Note({ tone = "default", as: Element = "p", className, ...rest }: NoteProps) {
  return <Element {...(rest as ComponentPropsWithRef<"div">)} className={cx("note", tone === "error" && "error", className)} />;
}

/** A line at the head of a form or a card that says what it is for. */
export function Hint({ tone = "default", as: Element = "p", className, ...rest }: NoteProps) {
  return <Element {...(rest as ComponentPropsWithRef<"div">)} className={cx("hint", tone === "error" && "error", className)} />;
}

export type TagTone = "default" | "listed" | "you" | "women" | "injured" | "loan";

export interface TagProps extends ComponentPropsWithRef<"span"> {
  /** What the tag marks: each has its own colour. */
  tone?: TagTone;
  /** The element it is drawn as: `li` for a list of tags. Defaults to a span. */
  as?: "span" | "li";
}

/** A label beside a value: small, in a hairline frame. */
export function Tag({ tone = "default", as: Element = "span", className, ...rest }: TagProps) {
  return <Element {...(rest as ComponentPropsWithRef<"li">)} className={cx("tag", tone !== "default" && tone, className)} />;
}
