// The Actions menu of a player's profile, beside Compare and Edit while the profile is read: what moves him (transfer,
// sign, release, end his loan, cancel a move FM agreed), what fixes him (heal, lift bans, remove unhappiness), and
// Set all attributes and Freeze attributes. The menu keeps them mounted while it is closed, so a dialog one of them
// opened stays up (see MoreMenu).

import { useContext, useEffect, useRef, useState } from "react";
import { AttributeActions } from "./AttributeActions";
import { healPlayer, liftBans, removeUnhappiness } from "./editing";
import { describeError } from "./format";
import { profileText, squadText } from "./labels";
import { MoreMenu } from "./MoreMenu";
import { MoveButton } from "./MoveDialog";
import { CancelTransferButton, EndLoanButton, ReleaseButton, WithdrawOffersButton } from "./ReleaseDialog";
import type { PlayerDetails } from "./types";
import { Button } from "./ui";
import { EditorContext } from "./useProfileEditing";

export function PlayerActions({ details }: { details: PlayerDetails }) {
  const { editable, gameActions } = useContext(EditorContext);
  const { uid, name, club, clubUid } = details;
  // A move FM agreed for him on a later day: the dialog refreshes the full list before confirmation.
  const agreed = details.futureTransfers[0];
  // An offer a club has in for him: the dialog reads the full list again before confirmation.
  const offer = details.offers[0];
  // A player-coach works as staff too, so he is not moved or released.
  const playerCoach = details.contract?.playerCoach === true;
  // For a player who has a club to leave, or a free agent where the game signs them.
  const moves = editable && (club !== null || gameActions.signFreeAgent);
  const player = { uid, name, club, clubUid };

  return (
    <MoreMenu label={profileText.actions}>
      {moves && (
        <>
          {!playerCoach && <MoveButton player={player} contract={details.contract ?? null} ready agreed={agreed} />}
          {/* A loaned player is not released: where the game ends loans, his loan is ended instead. */}
          {club !== null &&
            !playerCoach &&
            (details.loan ? (
              gameActions.endLoan && <EndLoanButton player={{ ...player, club }} />
            ) : (
              <ReleaseButton player={{ ...player, club }} />
            ))}
          {gameActions.futureTransfer && agreed !== undefined && (
            <CancelTransferButton player={{ ...player, club: agreed.club ?? profileText.none, clubUid: agreed.clubUid }} />
          )}
          {gameActions.withdrawOffers && agreed === undefined && offer !== undefined && (
            <WithdrawOffersButton player={{ ...player, club: offer.club ?? profileText.none, clubUid: offer.clubUid }} />
          )}
          <div className="menu-separator" />
        </>
      )}
      <FixActions details={details} />
      <div className="menu-separator" />
      <AttributeActions uid={uid} />
    </MoreMenu>
  );
}

/** Heal, Lift bans and Remove unhappiness: each waits until there is something for it to do. */
function FixActions({ details }: { details: PlayerDetails }) {
  const { editable, readOnlyNote, onEdited } = useContext(EditorContext);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const alive = useRef(true);
  const { uid } = details;
  const unhappy = details.contract?.concerns.some((concern) => concern.ended === null) === true;

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  // The profile reads the game again after a write: the button is free once that has come back.
  useEffect(() => {
    setBusy(false);
  }, [details]);

  /** While it is under way the button is only dimmed (aria-disabled), not disabled: a disabled button loses focus. */
  const run = async (task: () => Promise<string | null>) => {
    if (busy) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const failed = await task();
      if (alive.current && failed !== null) {
        setError(failed);
      }
      // The game has changed: the lists, the profile and the change log read it again.
      onEdited();
    } catch (e) {
      if (alive.current) {
        setError(describeError(e));
        setBusy(false);
      }
    }
  };

  const actions = [
    {
      key: "heal",
      label: profileText.heal,
      title: profileText.healTitle,
      ready: details.injuries.length > 0,
      task: () => healPlayer(uid).then(() => null),
    },
    {
      key: "lift",
      label: squadText.liftAll,
      title: profileText.liftBansTitle,
      ready: details.bans.length > 0,
      task: () => liftBans(uid).then(() => null),
    },
    {
      key: "unhappiness",
      label: squadText.removeUnhappiness,
      title: profileText.removeUnhappinessTitle,
      ready: unhappy,
      // His reasons ended; what could not be lifted with them is said.
      task: () =>
        removeUnhappiness(uid).then((report) => (report.failed.length > 0 ? describeError(report.failed[0].error) : null)),
    },
  ];

  return (
    <>
      {actions.map((action) => (
        <Button
          key={action.key}
          disabled={!editable || !action.ready}
          aria-disabled={busy || undefined}
          title={editable ? action.title : readOnlyNote}
          onClick={() => void run(action.task)}
        >
          {action.label}
        </Button>
      ))}
      {error !== null && (
        <p className="heal-error" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
