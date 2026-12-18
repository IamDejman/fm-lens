// Releasing a player from his club, which leaves him a free agent: the button beside Transfer in the header of his
// profile, and the dialog it opens. The dialog asks the game whether he can be released before it offers to, and
// releases him: he leaves the club's teams and his contract, and a captaincy he held there is left empty. The release
// is logged like any change, and one undo from the Changes view brings him back on his contract. Where FM releases
// players itself, as its editor does, it releases him instead, at your club too, and nothing undoes that.
//
// Ending a loan early is the same dialog: where the game ends loans itself on this version, a loaned player's profile
// has End loan, which sends him back to his own club, and one undo starts the loan again.
//
// So is cancelling a move FM agreed for a later day: a player with one has Cancel transfer, which has the game cancel
// it as its own editor does. Only a signing scheduled here in this session can be agreed again.
//
// And withdrawing the offers clubs have made for him: a player with live offers has Withdraw offers, which has the
// game withdraw them all. Nothing undoes it.

import { useContext, useEffect, useId, useRef, useState } from "react";
import { useDialogReturn } from "./MoreMenu";
import { createPortal } from "react-dom";
import {
  cancelFutureTransfers,
  endLoan,
  planCancelFutureTransfers,
  planWithdrawOffers,
  planEndLoan,
  planRelease,
  releasePlayer,
  withdrawOffers,
} from "./editing";
import { describeError, formatDate, formatMoney } from "./format";
import { cancelTransferText, endLoanText, moveText, profileText, releaseText, withdrawOffersText } from "./labels";
import { ClubLine } from "./MoveDialog";
import type { Offer, PlannedCancel } from "./types";
import { useModal } from "./useModal";
import { EditorContext } from "./useProfileEditing";

/** The player the dialog releases, and the club he is at (for Cancel transfer, the club he was to join). */
interface ReleasingPlayer {
  uid: number;
  name: string;
  club: string;
  /** The club's UID, for its logo. */
  clubUid: number | null;
}

/**
 * What each way of ending a contract says, how it asks the game whether it can be made (the line it shows when it
 * can), and what makes it.
 */
const ENDINGS = {
  release: {
    text: { ...releaseText, act: releaseText.release, busy: releaseText.releasing },
    plan: (uid: number) =>
      planRelease(uid).then((club) => ({
        message: club.permanent ? `${releaseText.ready(club.name)}\n${moveText.permanent}` : releaseText.ready(club.name),
        make: () => releasePlayer(uid),
      })),
  },
  endLoan: {
    text: { ...endLoanText, act: endLoanText.end, busy: endLoanText.ending },
    plan: (uid: number) =>
      planEndLoan(uid).then(({ from, to, futureFee }) => {
        const ready = endLoanText.ready(from.name, to.name);
        const message = futureFee === undefined ? ready : `${ready}\n${endLoanText.feeDropped(formatMoney(futureFee))}`;
        return { message, make: () => endLoan(uid) };
      }),
  },
  cancelTransfer: {
    text: { ...cancelTransferText, act: cancelTransferText.confirm, busy: cancelTransferText.cancelling },
    plan: (uid: number) =>
      planCancelFutureTransfers(uid).then(({ id, transfers }) => {
        return { message: "", transfers, make: () => cancelFutureTransfers(uid, id) };
      }),
  },
  withdrawOffers: {
    text: { ...withdrawOffersText, act: withdrawOffersText.confirm, busy: withdrawOffersText.withdrawing },
    plan: (uid: number) =>
      planWithdrawOffers(uid).then((offers) => ({
        message: withdrawOffersText.permanent,
        offers,
        make: () =>
          withdrawOffers(
            uid,
            offers.map((offer) => offer.offer),
          ),
      })),
  },
} satisfies Record<
  string,
  { text: object; plan: (uid: number) => Promise<Ready> }
>;

type Ending = keyof typeof ENDINGS;

/** The Release button of a player's profile, and the dialog it opens. The profile decides when the button is there. */
export function ReleaseButton({ player }: { player: ReleasingPlayer }) {
  return <EndingButton ending="release" player={player} />;
}

/** The End loan button of a loaned player's profile, and the dialog it opens. */
export function EndLoanButton({ player }: { player: ReleasingPlayer }) {
  return <EndingButton ending="endLoan" player={player} />;
}

/**
 * The Cancel transfer button of the profile of a player FM agreed a move for on a later day; `player.club` is the club
 * he was to join.
 */
export function CancelTransferButton({ player }: { player: ReleasingPlayer }) {
  return <EndingButton ending="cancelTransfer" player={player} />;
}

/** The Withdraw offers button of the profile of a player clubs have live offers in for. */
export function WithdrawOffersButton({ player }: { player: ReleasingPlayer }) {
  return <EndingButton ending="withdrawOffers" player={player} />;
}

function EndingButton({ ending, player }: { ending: Ending; player: ReleasingPlayer }) {
  const { text } = ENDINGS[ending];
  const { onEdited } = useContext(EditorContext);
  // The player the dialog was opened for: the profile behind it cannot change while it is up.
  const [opened, setOpened] = useState<ReleasingPlayer | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  // In the Actions menu, the menu goes as the dialog opens; once the dialog is gone, focus goes back to the menu's
  // button, or else to this one.
  useDialogReturn(opened !== null, button);

  return (
    <>
      <button
        ref={button}
        type="button"
        className="release-toggle"
        aria-haspopup="dialog"
        title={text.buttonTitle}
        onClick={() => setOpened(player)}
      >
        {text.button}
      </button>
      {opened && (
        <ReleaseDialog ending={ending} player={opened} onReleased={onEdited} onClose={() => setOpened(null)} />
      )}
    </>
  );
}

/** What the game said to the plan: the line that says what it comes to, or why it cannot be made. */
type Ready = { message: string; transfers?: PlannedCancel[]; offers?: Offer[]; make: () => Promise<unknown> };
type Planned = Ready | { error: string };

interface ReleaseDialogProps {
  ending: Ending;
  player: ReleasingPlayer;
  /** Called once the player is released: the game has changed, so the lists and the profile read it again. */
  onReleased: () => void;
  onClose: () => void;
}

function ReleaseDialog({ ending, player, onReleased, onClose }: ReleaseDialogProps) {
  const { text, plan: askPlan } = ENDINGS[ending];
  const base = useId();
  const id = (part: string) => `${base}-${part}`;
  const dialog = useRef<HTMLDivElement>(null);
  const cancelButton = useRef<HTMLButtonElement>(null);
  const alive = useRef(true);
  const running = useRef(false);
  // Set when a release failed: once the buttons are enabled again, Cancel takes focus (Release waits for a new plan).
  const pendingFocus = useRef(false);

  const [planned, setPlanned] = useState<Planned | null>(null);
  // How often the plan was asked again: after a release the game refused.
  const [replans, setReplans] = useState(0);
  const [releasing, setReleasing] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);

  useModal(dialog, !releasing, onClose);

  // Release is not offered until the game has said yes, so focus starts on Cancel.
  useEffect(() => {
    alive.current = true;
    cancelButton.current?.focus();
    return () => {
      alive.current = false;
    };
  }, []);

  useEffect(() => {
    if (pendingFocus.current && !releasing) {
      pendingFocus.current = false;
      cancelButton.current?.focus();
    }
  });

  // The plan, asked when the dialog opens and again after a failed release. An answer for an older ask is dropped.
  useEffect(() => {
    let cancelled = false;
    setPlanned(null);
    askPlan(player.uid).then(
      (ready) => !cancelled && setPlanned(ready),
      (e) => !cancelled && setPlanned({ error: describeError(e) }),
    );
    return () => {
      cancelled = true;
    };
  }, [askPlan, player.uid, replans]);

  const transfers = planned && "message" in planned ? planned.transfers : undefined;
  const offers = planned && "message" in planned ? planned.offers : undefined;
  const canRelease = planned !== null && "message" in planned && !releasing;

  const release = async () => {
    if (!canRelease || running.current) {
      return;
    }
    running.current = true;
    setReleasing(true);
    setFailure(null);
    try {
      await planned.make();
      // The game has changed: the lists, the profile and the change log read it again.
      onReleased();
      onClose();
    } catch (e) {
      if (alive.current) {
        setFailure(describeError(e));
        // The game may not be as the plan found it: the plan is worked out again before Release is offered again.
        setReplans((count) => count + 1);
        pendingFocus.current = true;
      }
    } finally {
      running.current = false;
      if (alive.current) {
        setReleasing(false);
      }
    }
  };

  // What the release comes to, or why it cannot be made. The plan line is a live region that is always there.
  const plan: { tone: "pending" | "ok" | "refused"; message: string } =
    planned === null
      ? { tone: "pending", message: text.checking }
      : "error" in planned
        ? { tone: "refused", message: planned.error }
        : { tone: "ok", message: planned.message };

  return createPortal(
    // A click beside the dialog does nothing, and keeps focus where it is.
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          event.preventDefault();
        }
      }}
    >
      <div
        ref={dialog}
        className="modal move-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={id("title")}
        aria-describedby={id("player")}
        aria-busy={releasing || undefined}
        tabIndex={-1}
      >
        <header className="modal-head">
          <h2 id={id("title")}>{text.title}</h2>
          <p id={id("player")} className="move-player">
            {player.name}
          </p>
        </header>

        <div className="modal-body">
          <section className="move-section" aria-labelledby={id("from")}>
            <h3 id={id("from")}>{text.from}</h3>
            {transfers ? transfers.map((transfer) => (
              <div key={transfer.offer}>
                <div className="move-club">
                  <ClubLine uid={transfer.clubUid} name={transfer.club ?? profileText.none} />
                </div>
                <p className="move-plan ok">
                  {cancelTransferText.ready(formatDate(transfer.joins) || profileText.none)}
                  {!transfer.undoable && `\n${cancelTransferText.permanent}`}
                </p>
              </div>
            )) : offers ? offers.map((offer) => (
              <div key={offer.offer} className="move-club">
                <ClubLine uid={offer.clubUid} name={offer.club ?? profileText.none} />
              </div>
            )) : (
              <div className="move-club">
                <ClubLine uid={player.clubUid} name={player.club} />
              </div>
            )}
          </section>

          <p className={`move-plan ${plan.tone}`} role="status" hidden={!!transfers}>
            {plan.message}
          </p>
        </div>

        {failure !== null && (
          <div className="banner move-error" role="alert">
            {failure}
          </div>
        )}

        <footer className="modal-foot">
          <button type="button" className="primary" disabled={!canRelease} onClick={() => void release()}>
            {releasing ? text.busy : text.act}
          </button>
          <button ref={cancelButton} type="button" disabled={releasing} onClick={onClose}>
            {text.cancel}
          </button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
