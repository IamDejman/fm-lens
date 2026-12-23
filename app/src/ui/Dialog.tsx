// A dialog over the whole app: the dimmed backdrop, and a box with a head, a scrolling body and a foot. While it is up
// Tab and focus stay inside it and Escape closes it (see useModal); the app's shortcuts wait.

import { useRef, type ComponentPropsWithRef, type ReactNode, type RefObject } from "react";
import { createPortal } from "react-dom";
import { cx } from "./cx";
import { useModal } from "./useModal";

export interface DialogProps extends Pick<ComponentPropsWithRef<"div">, "onDragOver" | "onDrop"> {
  /** The id of the element that names the dialog, usually its DialogHead's heading. */
  labelledBy: string;
  /** The id of the element that says what the dialog acts on, if any. */
  describedBy?: string;
  /** Called by Escape and, with `closeOnBackdrop`, by a press beside the box. */
  onClose: () => void;
  /** Whether Escape (or the backdrop) may close it now: false while a call it started is running. Defaults to true. */
  canClose?: boolean;
  /** Whether a press beside the box closes it. Otherwise such a press does nothing and focus stays where it is. */
  closeOnBackdrop?: boolean;
  /** `alertdialog` for a question that must be answered before going on. */
  role?: "dialog" | "alertdialog";
  /** Whether a call it started is running. */
  busy?: boolean;
  /** The box's own classes, after `modal`: its width and layout. */
  className?: string;
  /** The box, for a caller that moves focus into it or measures it. */
  boxRef?: RefObject<HTMLDivElement | null>;
  /** DialogHead, DialogBody and DialogFoot, or a form around them. */
  children: ReactNode;
}

export function Dialog(props: DialogProps) {
  const { labelledBy, describedBy, onClose, canClose = true, closeOnBackdrop = false, role = "dialog", busy, className } = props;
  const ownBox = useRef<HTMLDivElement>(null);
  const box = props.boxRef ?? ownBox;
  useModal(box, canClose, onClose);

  return createPortal(
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target !== event.currentTarget) {
          return;
        }
        if (closeOnBackdrop) {
          if (canClose) {
            onClose();
          }
        } else {
          event.preventDefault();
        }
      }}
    >
      <div
        ref={box}
        className={cx("modal", className)}
        role={role}
        aria-modal="true"
        aria-labelledby={labelledBy}
        aria-describedby={describedBy}
        aria-busy={busy || undefined}
        tabIndex={-1}
        onDragOver={props.onDragOver}
        onDrop={props.onDrop}
      >
        {props.children}
      </div>
    </div>,
    document.body,
  );
}

/** The head of a dialog: its title (an h2 with the id the Dialog is labelled by) and what follows it. */
export function DialogHead({ className, ...rest }: ComponentPropsWithRef<"header">) {
  return <header {...rest} className={cx("modal-head", className)} />;
}

/** The body of a dialog, which scrolls when it is taller than the window. */
export function DialogBody({ className, ...rest }: ComponentPropsWithRef<"div">) {
  return <div {...rest} className={cx("modal-body", className)} />;
}

/** The foot of a dialog: its buttons, the main one first. */
export function DialogFoot({ className, ...rest }: ComponentPropsWithRef<"footer">) {
  return <footer {...rest} className={cx("modal-foot", className)} />;
}
