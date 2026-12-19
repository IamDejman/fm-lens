import { useContext, useEffect, useId, useRef, useState } from "react";
import { BestFits } from "./BestFor";
import { ClauseList } from "./ClauseList";
import { CompareToggle } from "./Comparison";
import { EditableValue, EditInput } from "./EditControls";
import { call } from "./api";
import { applyEdits, endOffer, keepPlaying, keepWorking, removeUnhappiness, setInterest, setWorkPermit, wholePercent, workPermitNeeded } from "./editing";
import { describeError, formatDate, formatNumber, formatMoney } from "./format";
import { ATTRIBUTE_LABELS, ATTRIBUTE_NOTES, editText, fieldLabel, listText, positionLabel, profileText, type AttributeKey } from "./labels";
import { LoanFacts, plainFee } from "./LoanFacts";
import { MedicalGroups, percentText } from "./MedicalGroup";
import { ClubLine } from "./MoveDialog";
import { PlayerActions } from "./PlayerActions";
import { PromisesGroup } from "./PromisesGroup";
import { bestFits, PLAYER_RECIPES } from "./recipes";
import { ClubLogo, NationFlag, PersonFace, PICTURE_SIZE, WithPicture } from "./Picture";
import { FEET, GOALKEEPING, HIDDEN, isGoalkeeper, MENTAL, PHYSICAL, TECHNICAL } from "./playerAttributes";
import { PositionPitch, PositionRatings } from "./PositionPitch";
import { LanguagesGroup, PreferencesGroup } from "./RelationGroups";
import { ShareButton } from "./ShareDialog";
import { SuggestedAbility } from "./SuggestedAbility";
import { ScoutTab } from "./ScoutParts";
import { TiesGroup } from "./TiesGroup";
import {
  attributeRow,
  ContractDates,
  Fact,
  focusLost,
  GroupHead,
  LOWER_IS_BETTER,
  PersonalGroup,
  personalityRows,
  ProfileFrame,
  ProfileTabs,
  RatingGroup,
  RatingList,
  ReputationBars,
  useProfileDetails,
  WageFact,
  type RatingRow,
} from "./ProfileParts";
import type {
  CareerPlan,
  Concern,
  Contract,
  BuyBack,
  FmDate,
  FutureTransfer,
  Instalment,
  ClubPage,
  Offer,
  LoanTerms,
  PlayerDetails,
  PlayerSummary,
  YouthTrial,
} from "./types";
import type { Comparison } from "./useComparison";
import { EditorContext, useEditableField, useEditSession, useProfileEditing } from "./useProfileEditing";
import { ReplaceSearch } from "./ValueListDialog";

/** The tabs of a player's profile, in their order. */
const TABS = ["attributes", "mood", "contract", "medical", "career", "scout"] as const;

export type PlayerTab = (typeof TABS)[number];

/** The tab kept from the last session, or Attributes. */
export const readPlayerTab = (value: unknown): PlayerTab => TABS.find((tab) => tab === value) ?? "attributes";

interface PlayerProfileProps {
  /** The row that was picked; its fields fill the header while the full profile loads. */
  player: PlayerSummary;
  /** Changes when the game data is read again, so the profile is too. */
  version: number;
  /** The tab on show; kept by the list, so the next player picked opens on it too. */
  tab: PlayerTab;
  onTab: (tab: PlayerTab) => void;
  onClose: () => void;
  /** The players picked for a comparison: the header has the button that adds this player to it, or takes them out. */
  comparison: Comparison;
}

/** The profile of one player. Mount it with `key={uid}` so a new player starts at the top. */
export function PlayerProfile({ player, version, tab, onTab, onClose, comparison }: PlayerProfileProps) {
  const loaded = useProfileDetails<PlayerDetails>("player_details", player.uid, version);
  const editing = useProfileEditing("player", player.uid);
  const base = useId();
  const panel = useRef<HTMLDivElement>(null);
  const details = loaded?.details;
  const info = details ?? player;
  // While he is edited, the ability that fits what is typed shows under the abilities.
  const suggestion = editing.stage === "edit" && details && <SuggestedAbility details={details} />;

  // Another tab starts at its top, wherever the last one was scrolled to.
  const select = (next: PlayerTab) => {
    onTab(next);
    panel.current?.closest(".profile-body")?.scrollTo({ top: 0 });
  };

  return (
    <ProfileFrame
      picture={<PersonFace uid={info.uid} name={info.name} size={PICTURE_SIZE.face} />}
      name={info.name}
      // The full name, the birth date, the height and the ID are under Personal details on the Career tab.
      fullName={null}
      meta={
        <>
          {info.club === null ? (
            <span className="muted">{profileText.freeAgent}</span>
          ) : (
            <WithPicture inline picture={<ClubLogo uid={info.clubUid} name={info.club} size={PICTURE_SIZE.textLogo} />}>
              {info.club}
            </WithPicture>
          )}
          {info.nation && (
            <>
              {", "}
              <EditableValue field="nation">
                <WithPicture inline picture={<NationFlag uid={info.nationUid} />}>
                  {info.nation}
                </WithPicture>
              </EditableValue>
            </>
          )}
          {info.age !== null && `, ${profileText.age(info.age)}`}
          {info.positions.length > 0 && `, ${positionLabel(info.positions[0])}`}
        </>
      }
      status={details && <StatusChips details={details} onTab={select} />}
      currentAbility={info.currentAbility}
      potentialAbility={info.potentialAbility}
      loaded={loaded}
      onClose={onClose}
      editing={editing}
      headActions={
        <>
          <CompareToggle comparison={comparison} player={{ uid: info.uid, name: info.name }} />
          {details && editing.stage === "view" && <PlayerActions details={details} />}
        </>
      }
      headIcons={<ShareButton details={details} />}
      actions={suggestion}
      tabs={
        details && (
          <ProfileTabs
            tabs={TABS}
            tab={tab}
            base={base}
            label={profileText.tabsLabel}
            names={profileText.tabs}
            onSelect={select}
          />
        )
      }
    >
      {details && (
        <div
          ref={panel}
          className="profile-panel"
          role="tabpanel"
          id={`${base}-panel`}
          aria-labelledby={`${base}-${tab}`}
        >
          {tab === "attributes" && <AttributesTab details={details} />}
          {tab === "mood" && <MoodTab details={details} />}
          {tab === "contract" && <ContractTab details={details} />}
          {tab === "medical" && <MedicalGroups details={details} />}
          {tab === "career" && <CareerTab details={details} />}
          {tab === "scout" && <ScoutTab details={details} version={version} />}
        </div>
      )}
    </ProfileFrame>
  );
}

/** A tone for a chip: how good the news is. */
type Tone = "good" | "warn" | "bad" | undefined;

/** Morale out of 20: very low or low are bad news, very high good. */
const moraleTone = (morale: number): Tone =>
  morale <= 5 ? "bad" : morale <= 9 ? "warn" : morale >= 15 ? "good" : undefined;

/**
 * Under the header: whether he is injured (or else his energy), banned, his morale, what makes him unhappy and when
 * his contract ends. Each opens the tab that has it.
 */
function StatusChips({ details, onTab }: { details: PlayerDetails; onTab: (tab: PlayerTab) => void }) {
  const concerns = details.contract?.concerns.filter((concern) => concern.ended === null).length ?? 0;
  const expires = details.contract?.expires;
  const chips: { key: string; text: string; tone: Tone; tab: PlayerTab }[] = [
    details.injuries.length > 0
      ? { key: "injured", text: profileText.injured, tone: "bad", tab: "medical" }
      : {
          key: "energy",
          text: `${fieldLabel("player", "condition")} ${percentText(details.condition)}`,
          tone: wholePercent(details.condition) >= 90 ? "good" : "warn",
          tab: "medical",
        },
  ];
  if (details.bans.length > 0) {
    chips.push({ key: "banned", text: profileText.banned, tone: "bad", tab: "medical" });
  }
  chips.push({
    key: "morale",
    text: `${fieldLabel("player", "morale")} ${profileText.morale(details.morale)}`,
    tone: moraleTone(details.morale),
    tab: "mood",
  });
  if (concerns > 0) {
    chips.push({ key: "concerns", text: profileText.concerns(concerns), tone: "bad", tab: "mood" });
  }
  if (expires) {
    chips.push({
      key: "contract",
      text: profileText.contractTo(formatDate(expires)),
      tone: undefined,
      tab: "contract",
    });
  }
  return (
    <ul className="status-chips" aria-label={profileText.statusLabel}>
      {chips.map((chip) => (
        <li key={chip.key}>
          <button type="button" className="status-chip" data-tone={chip.tone} onClick={() => onTab(chip.tab)}>
            {chip.text}
          </button>
        </li>
      ))}
    </ul>
  );
}

/** The attributes the main group of a player's kind leaves out: a keeper's outfield ones, the others' goalkeeping. */
const OUTFIELD_ONLY = TECHNICAL.filter((key) => !GOALKEEPING.includes(key));
const GOALKEEPING_ONLY = GOALKEEPING.filter((key) => !TECHNICAL.includes(key));

/**
 * His attributes, the positions he plays with their ratings on
 * the pitch (inputs under it while he is edited) and his traits. Every attribute is there: the group of his own kind
 * first, as FM has it, and the other kind's under Physical.
 */
function AttributesTab({ details }: { details: PlayerDetails }) {
  const goalkeeper = isGoalkeeper(details);
  const editingPositions = useEditableField("position.gk");
  const editingTraits = useEditableField("trait.0");
  return (
    <>
      <div className="profile-pair">
        <div className="profile-columns">
          {goalkeeper ? (
            <RatingGroup title={profileText.goalkeeping} rows={attributeRows(details, GOALKEEPING)} />
          ) : (
            <RatingGroup title={profileText.technical} rows={attributeRows(details, TECHNICAL)} />
          )}
          <RatingGroup title={profileText.mental} rows={attributeRows(details, MENTAL)} />
          <div className="profile-stack">
            <RatingGroup title={profileText.physical} rows={attributeRows(details, PHYSICAL)} />
            {goalkeeper ? (
              <RatingGroup title={profileText.technical} rows={attributeRows(details, OUTFIELD_ONLY)} />
            ) : (
              <RatingGroup title={profileText.goalkeeping} rows={attributeRows(details, GOALKEEPING_ONLY)} />
            )}
          </div>
        </div>

        <div className="profile-columns">
          <RatingGroup title={profileText.hidden} rows={attributeRows(details, HIDDEN)} />
          <section className="profile-group">
            <h3>{profileText.personality}</h3>
            <RatingList rows={personalityRows(details.personality)} />
            {!editingTraits && <TraitTags traits={details.traits} />}
          </section>
          <div className="profile-stack">
            <section className="profile-group">
              <h3>{profileText.positions}</h3>
              <PositionPitch ratings={details.positionRatings} />
              <RatingList rows={attributeRows(details, FEET)} />
            </section>
            <BestFits
              fits={bestFits(
                PLAYER_RECIPES,
                (key) => details.attributes[key]?.value ?? 0,
                (position) => details.positions.includes(position),
              )}
            />
          </div>
        </div>
      </div>

      {editingPositions && <PositionRatings ratings={details.positionRatings} />}

      {editingTraits && <TraitsEditor />}
    </>
  );
}

/** His morale and happiness, what makes him unhappy, the promises made to him, and whom and what he likes. */
function MoodTab({ details }: { details: PlayerDetails }) {
  const { contract } = details;
  return (
    <>
      <MoraleGroup details={details} />
      {contract && <ConcernList uid={details.uid} concerns={contract.concerns} />}
      <PromisesGroup uid={details.uid} promises={details.promises} />
      <PreferencesGroup
        preferences={details.preferences}
        person={{ uid: details.uid, staff: false, name: details.name }}
      />
    </>
  );
}

/** His contract and its clauses, his asking price, any loan or agreed move, and his work permits. */
function ContractTab({ details }: { details: PlayerDetails }) {
  const { contract } = details;
  return (
    <>
      {contract ? (
        <ContractGroup details={details} contract={contract} />
      ) : (
        <section className="profile-group">
          <h3>{profileText.contract}</h3>
          <p className="note">{profileText.noContract}</p>
          <dl className="stats">
            <TransferValue value={details.transferValue} />
            <AskingPrice price={details.askingPrice} />
          </dl>
        </section>
      )}
      {contract && (
        <ClauseList
          uid={details.uid}
          name={details.name}
          clauses={contract.clauses}
          room={details.clauseRoom}
          start={contract.signed}
          end={contract.expires}
          bonuses={contract.competitionBonuses}
        />
      )}
      {details.loan && <LoanGroup loan={details.loan} />}
      {details.youthTrial && <YouthTrialGroup trial={details.youthTrial} />}
      {details.futureTransfers.length > 0 && <FutureTransferGroup transfers={details.futureTransfers} />}
      {details.offers.length > 0 && <OfferGroup uid={details.uid} offers={details.offers} />}
      <InterestGroup details={details} />
      {details.instalments.length > 0 && <InstalmentGroup instalments={details.instalments} />}
      {details.buyBack && <BuyBackGroup buyBack={details.buyBack} />}
      <WorkPermitGroup details={details} />
    </>
  );
}

/** His international record, reputation and retirement; his nationality and homegrown status, and his languages. */
function CareerTab({ details }: { details: PlayerDetails }) {
  return (
    <>
      <PersonalGroup
        entity="player"
        name={details.name}
        fullName={details.fullName}
        dateOfBirth={details.dateOfBirth}
        height={details.heightCm > 0 && <Height cm={details.heightCm} />}
        uid={details.uid}
      />
      <CareerGroups details={details} />
      <PlansGroup plans={details.plans} />
      <TiesGroup details={details} />
      <LanguagesGroup languages={details.languages} person={{ uid: details.uid, staff: false, name: details.name }} />
    </>
  );
}

/** Stored targets in game order. FM may omit these from its current short-term and long-term plans. */
function PlansGroup({ plans }: { plans: CareerPlan[] }) {
  if (plans.length === 0) {
    return null;
  }
  return (
    <section className="profile-group">
      <h3>{profileText.plans}</h3>
      <dl className="stats">
        {plans.map((plan, index) => (
          <Fact key={`${plan.target}-${plan.uid}-${index}`} label={profileText.planTargets[plan.target]}>
            {plan.name ?? profileText.none}
          </Fact>
        ))}
      </dl>
    </section>
  );
}

/** "178 cm" under Personal details; the number is an input while the player is edited. */
function Height({ cm }: { cm: number }) {
  if (!useEditableField("height")) {
    return profileText.height(cm);
  }
  return (
    <span className="edit-with-unit">
      <EditInput field="height" />
      {profileText.heightUnit}
    </span>
  );
}

function attributeRows(details: PlayerDetails, keys: readonly AttributeKey[]): RatingRow[] {
  return keys.map((key) =>
    attributeRow(key, ATTRIBUTE_LABELS[key], details.attributes[key], {
      lowerIsBetter: LOWER_IS_BETTER.has(key),
      note: ATTRIBUTE_NOTES[key],
    }),
  );
}

/**
 * The wage, squad status and number, whether he is on the transfer and the loan list, his asking price, and the dates.
 * While he is edited each value is an input where it is shown, a list a checkbox.
 */
function ContractGroup({ details, contract }: { details: PlayerDetails; contract: Contract }) {
  const yesNo = (on: boolean) => (on ? editText.yes : editText.no);
  return (
    <section className="profile-group">
      <h3>{profileText.contract}</h3>
      <div className="profile-split">
        <div>
          <WageFact wage={contract.wage} />
          <dl className="stats">
            <Fact label={profileText.squadStatus}>
              <EditableValue field="contract.squad_status">
                {profileText.squadStatusName(contract.squadStatus)}
              </EditableValue>
            </Fact>
            <Fact label={profileText.squadNumber}>
              <EditableValue field="contract.squad_number">{contract.squadNumber ?? profileText.none}</EditableValue>
            </Fact>
            <Fact label={profileText.transferListed}>
              <EditableValue field="contract.transfer_listed" inFact>
                {yesNo(contract.transferListed)}
              </EditableValue>
            </Fact>
            <Fact label={profileText.loanListed}>
              <EditableValue field="contract.loan_listed" inFact>
                {yesNo(contract.loanListed)}
              </EditableValue>
            </Fact>
            {details.registered !== null && (
              <Fact label={profileText.registration}>
                {details.registered ? profileText.registered : profileText.notRegistered}
              </Fact>
            )}
            <Fact label={profileText.loyaltyBonus}>
              <EditableValue field="contract.loyalty_bonus">{formatMoney(contract.loyaltyBonus)}</EditableValue>
            </Fact>
            <TransferValue value={details.transferValue} />
            <AskingPrice price={details.askingPrice} />
          </dl>
        </div>
        <ContractDates contract={contract} />
      </div>
    </section>
  );
}

/** FM's stored base valuation, kept distinct from the club's editable asking price. */
function TransferValue({ value }: { value: PlayerDetails["transferValue"] }) {
  return (
    <Fact label={profileText.transferValue}>
      {value == null ? profileText.transferUnavailable : formatMoney(value)}
    </Fact>
  );
}

/** What his club asks for him; an input while he is edited. */
function AskingPrice({ price }: { price: number | null }) {
  return (
    <Fact label={profileText.askingPrice}>
      <EditableValue field="asking_price">{price === null ? profileText.notSet : formatMoney(price)}</EditableValue>
    </Fact>
  );
}

/** A youth candidate's trial: the club whose intake he came in, the intake day and the day he must be signed by. */
function YouthTrialGroup({ trial }: { trial: YouthTrial }) {
  const date = (value: FmDate | null) => formatDate(value) || profileText.none;
  return (
    <section className="profile-group">
      <h3>{profileText.youthTrial}</h3>
      <dl className="stats">
        <Fact label={profileText.youthTrialClub}>{trial.club ?? profileText.none}</Fact>
        <Fact label={profileText.youthTrialStarted}>{date(trial.started)}</Fact>
        <Fact label={profileText.youthTrialDecideBy}>{date(trial.decideBy)}</Fact>
      </dl>
    </section>
  );
}

/** The loan he is on: the club he is on loan from, what the borrower pays, when the loan ends and any future fee. */
function LoanGroup({ loan }: { loan: LoanTerms }) {
  const date = (value: FmDate | null) => formatDate(value) || profileText.none;
  return (
    <section className="profile-group">
      <h3>{profileText.loan}</h3>
      <dl className="stats">
        <Fact label={profileText.loanFrom}>{loan.parent ?? profileText.none}</Fact>
        <Fact label={profileText.loanWage}>
          <EditableValue field="loan.wage">{formatMoney(loan.wage)}</EditableValue>
        </Fact>
        <Fact label={profileText.loanStarts}>{date(loan.starts)}</Fact>
        <Fact label={profileText.loanEnds}>
          <EditableValue field="loan.ends">{date(loan.ends)}</EditableValue>
        </Fact>
        {loan.futureFee !== null && (
          <Fact label={profileText.loanFutureFee}>
            {plainFee(loan.agreement) ? (
              <EditableValue field="loan.future_fee">{formatMoney(loan.futureFee)}</EditableValue>
            ) : (
              formatMoney(loan.futureFee)
            )}
          </Fact>
        )}
        {loan.agreement && <LoanFacts agreement={loan.agreement} />}
      </dl>
    </section>
  );
}

/** A club in a fact: its badge and name, or the text for none. */
function ClubFact({ label, name, uid }: { label: string; name: string | null; uid: number | null }) {
  return (
    <Fact label={label}>
      {name === null ? (
        profileText.none
      ) : (
        <WithPicture inline picture={<ClubLogo uid={uid} name={name} size={PICTURE_SIZE.textLogo} />}>
          {name}
        </WithPicture>
      )}
    </Fact>
  );
}

/** The fees still being paid for him: who pays whom, how much for each month, and the months left. */
export function InstalmentGroup({ instalments }: { instalments: Instalment[] }) {
  return (
    <section className="profile-group">
      <h3>{profileText.instalments}</h3>
      {instalments.map((instalment, index) => (
        <dl key={index} className="stats">
          <ClubFact label={profileText.instalmentPayer} name={instalment.payer} uid={instalment.payerUid} />
          <ClubFact label={profileText.instalmentReceiver} name={instalment.receiver} uid={instalment.receiverUid} />
          <Fact label={profileText.instalmentAmount}>
            <EditableValue field={`instalment.${index}.amount`}>{formatMoney(instalment.amount)}</EditableValue>
          </Fact>
          <Fact label={profileText.instalmentMonths}>
            <EditableValue field={`instalment.${index}.months`}>{formatNumber(instalment.monthsLeft)}</EditableValue>
          </Fact>
          {instalment.period > 1 && (
            <Fact label={profileText.instalmentEvery}>{profileText.instalmentEveryMonths(instalment.period)}</Fact>
          )}
          <Fact label={profileText.instalmentAgreed}>{formatDate(instalment.agreed) || profileText.none}</Fact>
        </dl>
      ))}
    </section>
  );
}

/** The buy-back clause on him: the club that holds it, the fee, and the days it runs between. */
export function BuyBackGroup({ buyBack }: { buyBack: BuyBack }) {
  const date = (value: FmDate | null) => formatDate(value) || profileText.none;
  return (
    <section className="profile-group">
      <h3>{profileText.buyBack}</h3>
      <dl className="stats">
        <ClubFact label={profileText.buyBackClub} name={buyBack.club} uid={buyBack.clubUid} />
        <Fact label={profileText.buyBackFee}>
          <EditableValue field="buy_back.fee">{formatMoney(buyBack.fee)}</EditableValue>
        </Fact>
        <Fact label={profileText.buyBackStarts}>
          <EditableValue field="buy_back.starts">{date(buyBack.starts)}</EditableValue>
        </Fact>
        <Fact label={profileText.buyBackEnds}>
          <EditableValue field="buy_back.ends">{date(buyBack.ends)}</EditableValue>
        </Fact>
      </dl>
    </section>
  );
}

/** The moves FM agreed for him on a later day: the club he joins, and the day. */
function FutureTransferGroup({ transfers }: { transfers: FutureTransfer[] }) {
  return (
    <section className="profile-group">
      <h3>{profileText.futureTransfer}</h3>
      {transfers.map((transfer) => (
        <dl key={transfer.offer} className="stats">
          <Fact label={profileText.futureClub}>
            {transfer.club === null ? (
              profileText.none
            ) : (
              <WithPicture
                inline
                picture={<ClubLogo uid={transfer.clubUid} name={transfer.club} size={PICTURE_SIZE.textLogo} />}
              >
                {transfer.club}
              </WithPicture>
            )}
          </Fact>
          <Fact label={profileText.futureJoins}>{formatDate(transfer.joins) || profileText.none}</Fact>
        </dl>
      ))}
    </section>
  );
}

/**
 * The live offers for him: the club, what it is for, the value as FM shows it, and the day it was made. While
 * editing, where the game ends one offer itself on this build, a transfer or loan offer has Withdraw and Reject;
 * either asks first, as nothing undoes it.
 */
function OfferGroup({ uid, offers }: { uid: number; offers: Offer[] }) {
  const { gameActions, editable, onEdited } = useContext(EditorContext);
  const acts = useEditSession() !== null && editable && gameActions.endOffer;
  const [asking, setAsking] = useState<{ offer: number; reject: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The question takes the place of the two buttons: focus goes to its safe answer, and back to Withdraw after.
  const back = useRef<number | null>(null);
  const end = (offer: number, reject: boolean) => {
    setError(null);
    setBusy(true);
    void endOffer(uid, offer, reject)
      .then(onEdited)
      .catch((e: unknown) => setError(describeError(e)))
      .finally(() => {
        setBusy(false);
        setAsking(null);
      });
  };
  return (
    <section className="profile-group">
      <h3>{profileText.offers}</h3>
      <ul className="club-ties">
        {offers.map((offer) => {
          const club = offer.club ?? profileText.none;
          const asked = asking?.offer === offer.offer ? asking : null;
          return (
            <li key={offer.offer}>
              <WithPicture
                inline
                picture={<ClubLogo uid={offer.clubUid} name={offer.club ?? ""} size={PICTURE_SIZE.textLogo} />}
              >
                {club}
              </WithPicture>
              <span>{profileText.offerKind[offer.kind]}</span>
              <span>
                {formatMoney(offer.fee + offer.instalments)}
                {offer.addOns && "+"}
              </span>
              {offer.made && <span>{formatDate(offer.made)}</span>}
              {acts &&
                (offer.kind === "transfer" || offer.kind === "loan") &&
                (asked ? (
                  <>
                    <span>{profileText.offerPermanent}</span>
                    <button
                      type="button"
                      autoFocus
                      disabled={busy}
                      onClick={() => {
                        back.current = offer.offer;
                        setAsking(null);
                      }}
                    >
                      {profileText.offerKeep}
                    </button>
                    <button
                      type="button"
                      className="danger"
                      disabled={busy}
                      onClick={() => end(offer.offer, asked.reject)}
                    >
                      {asked.reject ? profileText.offerReject : profileText.offerWithdraw}
                    </button>
                  </>
                ) : (
                  <>
                    <button
                      type="button"
                      ref={(button) => {
                        if (button && back.current === offer.offer) {
                          back.current = null;
                          button.focus();
                        }
                      }}
                      aria-label={`${profileText.offerWithdraw}, ${club}`}
                      disabled={busy}
                      onClick={() => setAsking({ offer: offer.offer, reject: false })}
                    >
                      {profileText.offerWithdraw}
                    </button>
                    <button
                      type="button"
                      aria-label={`${profileText.offerReject}, ${club}`}
                      disabled={busy}
                      onClick={() => setAsking({ offer: offer.offer, reject: true })}
                    >
                      {profileText.offerReject}
                    </button>
                  </>
                ))}
            </li>
          );
        })}
      </ul>
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/**
 * The clubs interested in him that have made no offer. While editing, where the game lists them itself on this
 * build, each has Remove and the group can add a club; then the group is there even with none.
 */
function InterestGroup({ details }: { details: Pick<PlayerDetails, "uid" | "clubUid" | "interest" | "offers"> }) {
  const { gameActions, editable, onEdited } = useContext(EditorContext);
  const acts = useEditSession() !== null && editable && gameActions.interest;
  const [busy, setBusy] = useState(false);
  const [adding, setAdding] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const clubs = details.interest;
  if (clubs.length === 0 && !acts) return null;
  const change = (done: Promise<unknown>) => {
    setError(null);
    setBusy(true);
    return done
      .then(onEdited)
      .catch((e: unknown) => setError(describeError(e)))
      .finally(() => setBusy(false));
  };
  const taken = new Set([details.clubUid, ...clubs.map((club) => club.clubUid), ...details.offers.map((offer) => offer.clubUid)]);
  const search = {
    label: listText.searchClubs,
    search: async (query: string) => {
      // The clubs of the player's own side of the game first.
      const page = await call<ClubPage>("search_clubs", {
        query,
        limit: 8 + taken.size,
        filter: {},
        pickedFor: { uid: details.uid, staff: false },
      });
      return page.rows
        .filter((found) => !taken.has(found.uid))
        .slice(0, 8)
        .map((found) => ({
          key: `club:${found.uid}`,
          label: <ClubLine uid={found.uid} name={found.name} women={found.women} />,
          choose: () => setInterest(details.uid, found.uid, true),
        }));
    },
  };
  return (
    <section className="profile-group">
      <h3>{profileText.interest}</h3>
      <ul className="club-ties">
        {clubs.map((club) => (
          <li key={club.clubUid}>
            <WithPicture inline picture={<ClubLogo uid={club.clubUid} name={club.club} size={PICTURE_SIZE.textLogo} />}>
              {club.club}
            </WithPicture>
            {acts && (
              <button
                type="button"
                aria-label={`${profileText.interestRemove}, ${club.club}`}
                disabled={busy}
                onClick={() => void change(setInterest(details.uid, club.clubUid, false))}
              >
                {profileText.interestRemove}
              </button>
            )}
          </li>
        ))}
      </ul>
      {acts &&
        (adding ? (
          <div className="link-add">
            <ReplaceSearch
              replacement={search}
              busy={busy}
              onPick={(option) => void change(option.choose()).then(() => setAdding(false))}
            />
          </div>
        ) : (
          <button type="button" className="objective-add" onClick={() => setAdding(true)}>
            {profileText.interestAdd}
          </button>
        ))}
      {error && (
        <p className="note error" role="alert">
          {error}
        </p>
      )}
    </section>
  );
}

/**
 * His work permits: for each nation, an active work permit or an ESC slot from a day. Where the game gives them itself
 * on this build, a player at a club has the button on the heading that has it give him one for his club's country
 * (Request permit), or take his away (Revoke); then the group is there even while he holds none. Request permit waits
 * for FM's rules, and gives way to "Not needed" where they say he needs none, as FM would then give none; where FM
 * Lens cannot ask, it is offered as before. Actual changes are logged and undone from Changes.
 */
export function WorkPermitGroup({ details }: { details: Pick<PlayerDetails, "uid" | "club" | "workPermits"> }) {
  const { gameActions, editable, readOnlyNote, onEdited } = useContext(EditorContext);
  const permits = details.workPermits;
  const granted = permits.length > 0;
  const changeable = gameActions.workPermit && details.club !== null;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notIssued, setNotIssued] = useState(false);
  const asking = changeable && !granted;
  // What FM's rules last said of a player: null where FM Lens cannot ask.
  const [answered, setAnswered] = useState<{ uid: number; needed: boolean | null } | null>(null);
  // Undefined until FM answers for this player.
  const needed = asking && answered?.uid === details.uid ? answered.needed : undefined;

  // Asked again each time the profile reads the game, which gives new permits; the last answer stands meanwhile.
  useEffect(() => {
    if (!asking) {
      return;
    }
    let current = true;
    const uid = details.uid;
    workPermitNeeded(uid).then(
      (answer) => {
        if (current) {
          setAnswered({ uid, needed: answer });
        }
      },
      () => {
        if (current) {
          setAnswered({ uid, needed: null });
        }
      },
    );
    return () => {
      current = false;
    };
  }, [details.uid, asking, permits]);

  // The button stays busy until the profile has read the game again, which gives new permits.
  useEffect(() => {
    setBusy(false);
  }, [permits]);

  useEffect(() => {
    setNotIssued(false);
    setError(null);
  }, [details.uid, granted]);

  if (!granted && !changeable) {
    return null;
  }

  const toggle = async () => {
    // While it is under way the button is only dimmed (aria-disabled), not disabled: a disabled button loses focus.
    if (busy) {
      return;
    }
    setBusy(true);
    setError(null);
    setNotIssued(false);
    try {
      await setWorkPermit(details.uid, !granted);
      onEdited();
    } catch (e) {
      // An unforced request can leave no record under FM's own rules. That is not a confirmed grant.
      if (!granted && typeof e === "object" && e !== null && "code" in e && e.code === "call.declined") {
        setNotIssued(true);
        onEdited();
      } else {
        setError(describeError(e));
      }
      setBusy(false);
    }
  };

  return (
    <section className="profile-group">
      <GroupHead title={profileText.workPermit}>
        {changeable && (granted || (needed !== undefined && needed !== false)) && (
          <button
            type="button"
            className="heal-toggle"
            disabled={!editable}
            aria-disabled={busy || undefined}
            aria-busy={busy || undefined}
            title={editable ? undefined : readOnlyNote}
            onClick={() => void toggle()}
          >
            {granted ? profileText.revokePermit : profileText.requestPermit}
          </button>
        )}
      </GroupHead>
      {notIssued && <p className="injuries-none" role="status">{profileText.permitNotIssued}</p>}
      {error !== null && (
        <p className="heal-error" role="alert">
          {error}
        </p>
      )}
      {granted ? (
        <dl className="stats">
          {permits.map((permit, index) => (
            <Fact key={permit.nationUid ?? index} label={permit.nation ?? profileText.none}>
              {permit.esc
                ? profileText.permitEsc(formatDate(permit.escSince) || profileText.none)
                : profileText.permitActive}
            </Fact>
          ))}
        </dl>
      ) : !notIssued && (
        <p className="injuries-none">{needed === false ? profileText.permitNotNeeded : profileText.permitNone}</p>
      )}
    </section>
  );
}

/** The best morale there is: what Inspire gives one player, and Max morale a team. */
const TOP_MORALE = 20;

/**
 * His morale and happiness, with Inspire on the heading: morale to the top and every reason to be unhappy that lasts
 * ended, which Max morale and Remove unhappiness do for a team. It asks no question; each of the two is logged like
 * any change, and undone from the Changes view.
 */
export function MoraleGroup({ details }: { details: Pick<PlayerDetails, "uid" | "morale" | "contract"> }) {
  const { editable, readOnlyNote, onEdited } = useContext(EditorContext);
  const { uid, morale, contract } = details;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const unhappy = contract?.concerns.some((concern) => concern.ended === null) ?? false;
  const inspired = morale >= TOP_MORALE && !unhappy;
  const heading = useRef<HTMLHeadingElement>(null);
  const wasInspired = useRef(inspired);

  // The button stays busy until the profile has read the game again, which gives new details.
  useEffect(() => {
    setBusy(false);
  }, [details]);

  useEffect(() => {
    setError(null);
  }, [uid]);

  // Inspiring him dims the button that had focus: it goes to the heading, so that someone using the keyboard stays
  // in the group.
  useEffect(() => {
    if (!wasInspired.current && inspired && focusLost()) {
      heading.current?.focus();
    }
    wasInspired.current = inspired;
  }, [inspired]);

  const inspire = async () => {
    // While it is under way the button is only dimmed (aria-disabled), not disabled: a disabled button loses focus.
    if (busy) {
      return;
    }
    setBusy(true);
    setError(null);
    // Each of the two is tried on its own: one the game refuses does not hold the other back.
    const refused: unknown[] = [];
    if (morale < TOP_MORALE) {
      try {
        const report = await applyEdits("player", uid, [{ field: "morale", expected: morale, value: TOP_MORALE }]);
        refused.push(...report.failed.map((failed) => failed.error));
      } catch (e) {
        refused.push(e);
      }
    }
    if (unhappy) {
      try {
        const report = await removeUnhappiness(uid);
        refused.push(...report.failed.map((failed) => failed.error));
      } catch (e) {
        refused.push(e);
      }
    }
    if (refused.length > 0) {
      setError(describeError(refused[0]));
      setBusy(false);
    }
    // The game may have changed, or moved on from what the profile shows: it is read again either way.
    onEdited();
  };

  return (
    <section className="profile-group">
      <GroupHead title={profileText.moraleAndHappiness} headingRef={heading}>
        <button
          type="button"
          className="heal-toggle"
          disabled={!editable || inspired}
          aria-disabled={busy || undefined}
          aria-busy={busy || undefined}
          title={editable ? profileText.inspireTitle : readOnlyNote}
          onClick={() => void inspire()}
        >
          {profileText.inspire}
        </button>
      </GroupHead>
      {error !== null && (
        <p className="heal-error" role="alert">
          {error}
        </p>
      )}
      <dl className="stats">
        <Fact label={fieldLabel("player", "morale")} title={profileText.moraleTitle}>
          <EditableValue field="morale">{profileText.morale(morale)}</EditableValue>
        </Fact>
        {contract && (
          <>
            <Fact label={profileText.happiness} title={profileText.moodTitle}>
              <EditableValue field="contract.happiness">{formatNumber(contract.happiness)}</EditableValue>
            </Fact>
            <Fact label={profileText.playingTimeHappiness} title={profileText.moodTitle}>
              <EditableValue field="contract.playing_time_happiness">
                {formatNumber(contract.playingTimeHappiness)}
              </EditableValue>
            </Fact>
          </>
        )}
      </dl>
    </section>
  );
}

/**
 * The reasons to be unhappy that last, by name, with the button that removes them all: each ends today, as the game's
 * own "Remove unhappiness" ends them, and an undo in Changes has them last again.
 */
function ConcernList({ uid, concerns }: { uid: number; concerns: Concern[] }) {
  const { editable, onEdited } = useContext(EditorContext);
  const [removing, setRemoving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const lasting = concerns.filter((concern) => concern.ended === null);

  useEffect(() => {
    setRemoving(false);
  }, [concerns]);

  const remove = async () => {
    if (removing) {
      return;
    }
    setRemoving(true);
    setError(null);
    try {
      const report = await removeUnhappiness(uid);
      onEdited();
      // His reasons ended; what could not be lifted with them is said.
      if (report.failed.length > 0) {
        setError(describeError(report.failed[0].error));
      }
    } catch (e) {
      setError(describeError(e));
      setRemoving(false);
    }
  };

  return (
    <section className="profile-group">
      <GroupHead title={profileText.unhappiness}>
        <button
          type="button"
          className="heal-toggle"
          disabled={!editable || lasting.length === 0}
          aria-disabled={removing || undefined}
          title={profileText.removeUnhappinessTitle}
          onClick={() => void remove()}
        >
          {removing ? profileText.removingUnhappiness : profileText.removeUnhappiness}
        </button>
      </GroupHead>
      {lasting.length === 0 ? (
        <p className="note">{profileText.noUnhappiness}</p>
      ) : (
        <dl className="stats">
          {lasting.map((concern, i) => (
            <Fact key={i} label={profileText.concernMotive(concern.motive)}>
              {[profileText.concernKind(concern.kind), concern.started && profileText.concernSince(formatDate(concern.started))]
                .filter(Boolean)
                .join(", ")}
            </Fact>
          ))}
        </dl>
      )}
      {error && <p className="banner" role="alert">{error}</p>}
    </section>
  );
}

/**
 * A player's traits in the groups FM27 trains them in (Development, Training, Start New Trait Training), each trait
 * by its bit of the mask (`trait.0` to `trait.63`; 61 and 62 are no trait in FM27) and in the game's order. The game
 * trains no keeper's trait and neither of the two about retiring: those stand under Technique and Career here.
 */
const TRAIT_GROUPS: readonly { id: keyof typeof profileText.traitGroups; bits: readonly number[] }[] = [
  { id: "movement", bits: [0, 1, 2, 3, 4, 5, 13, 18, 19, 20, 27, 31, 33, 39, 40, 51, 52, 54, 57, 58] },
  { id: "passing", bits: [6, 7, 22, 24, 25, 26, 30, 43, 47, 59] },
  { id: "finishing", bits: [8, 9, 10, 12, 21, 23, 36, 42, 45, 56] },
  { id: "discipline", bits: [16, 17, 41] },
  { id: "defending", bits: [15, 37, 38] },
  { id: "technique", bits: [11, 14, 28, 29, 32, 34, 35, 44, 46, 50, 53, 55, 60, 63] },
  { id: "career", bits: [48, 49] },
];

/** Where each trait stands in that order, by its bit: the traits a player has are listed in it too. */
const TRAIT_RANK = new Map(TRAIT_GROUPS.flatMap((group) => group.bits).map((bit, rank) => [bit, rank]));

/** Sorts traits into that order; one that is in no group comes after those that are. */
function byTraitRank(a: number, b: number): number {
  return (TRAIT_RANK.get(a) ?? a + 64) - (TRAIT_RANK.get(b) ?? b + 64);
}

/** His traits (preferred moves) by name, under his personality. */
function TraitTags({ traits }: { traits: number[] }) {
  // A bit the game shows nothing for is not listed here either.
  const named = traits.filter((bit) => TRAIT_RANK.has(bit)).sort(byTraitRank);
  return named.length === 0 ? (
    <p className="note">{profileText.noTraits}</p>
  ) : (
    <ul className="tags" aria-label={profileText.traits}>
      {named.map((bit) => (
        <li key={bit} className="tag">
          {profileText.traitName(bit)}
        </li>
      ))}
    </ul>
  );
}

/**
 * While he is edited, a checkbox for each trait, which writes its bit of the mask: the width of the profile, a group
 * under its name, its traits in columns.
 */
function TraitsEditor() {
  const id = useId();
  return (
    <section className="profile-group">
      <h3>{profileText.traits}</h3>
      {TRAIT_GROUPS.map((group) => (
        <div key={group.id} className="trait-group" role="group" aria-labelledby={`${id}-${group.id}`}>
          <h4 id={`${id}-${group.id}`}>{profileText.traitGroups[group.id]}</h4>
          <div className="trait-list">
            {group.bits.map((bit) => (
              <EditInput key={bit} field={`trait.${bit}`} />
            ))}
          </div>
        </div>
      ))}
    </section>
  );
}

/** His international record and reputation, and the retirement the game plans for him. */
function CareerGroups({ details }: { details: PlayerDetails }) {
  const { international, reputation } = details;
  return (
    <>
      <section className="profile-group">
        <h3>{profileText.international}</h3>
        <dl className="stats">
          <Fact label={profileText.internationalCaps}>
            <EditableValue field="international.caps">{international.caps}</EditableValue>
          </Fact>
          <Fact label={profileText.internationalGoals}>
            <EditableValue field="international.goals">{international.goals}</EditableValue>
          </Fact>
          <Fact label={profileText.u21Caps}>
            <EditableValue field="international.u21_caps">{international.u21Caps}</EditableValue>
          </Fact>
          <Fact label={profileText.u21Goals}>
            <EditableValue field="international.u21_goals">{international.u21Goals}</EditableValue>
          </Fact>
        </dl>
      </section>
      <section className="profile-group">
        <h3>{profileText.reputation}</h3>
        <ReputationBars reputation={reputation} />
      </section>
      {details.retirementKnown && (
        <RetirementPlan
          uid={details.uid}
          retires={details.retires}
          playsOn={details.traits.includes(PLAY_ON) && !details.traits.includes(RETIRE_AT_TOP)}
        />
      )}
    </>
  );
}

/** The traits (bits of a player's `traits`) "Will retire at top" and "Will play football as long as possible". */
const RETIRE_AT_TOP = 48;
const PLAY_ON = 49;

interface RetirementPlanProps {
  uid: number;
  retires: FmDate | null;
  /** A member of staff, whose plan is cancelled and no more. */
  staff?: boolean;
  /** A player who has the trait to play on and not the one to retire at the top. */
  playsOn?: boolean;
}

/**
 * The date the game plans the player to retire on, with the button that keeps him playing: his plan comes out of the
 * game's, and he gets the trait to play on as long as possible. Like healing, it asks no question; Changes undoes it.
 */
export function RetirementPlan({ uid, retires, staff = false, playsOn = false }: RetirementPlanProps) {
  const { editable, readOnlyNote, onEdited } = useContext(EditorContext);
  const [keeping, setKeeping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // With none planned, a player can still be given the trait to play on; staff have no such trait.
  const planned = retires !== null || (!staff && !playsOn);
  const none = useRef<HTMLParagraphElement>(null);
  const wasPlanned = useRef(planned);

  // The button stays busy until the profile has read the game again.
  useEffect(() => {
    setKeeping(false);
  }, [retires, playsOn]);

  // Keeping him playing dims the button, which had focus: it goes to the line that says so.
  useEffect(() => {
    if (wasPlanned.current && !planned && focusLost()) {
      none.current?.focus();
    }
    wasPlanned.current = planned;
  }, [planned]);

  const keep = async () => {
    if (keeping) {
      return;
    }
    setKeeping(true);
    setError(null);
    try {
      await (staff ? keepWorking(uid) : keepPlaying(uid));
      onEdited();
    } catch (e) {
      setError(describeError(e));
      setKeeping(false);
    }
  };

  return (
    <section className="profile-group">
      <GroupHead title={profileText.retirement}>
        <button
          type="button"
          className="heal-toggle"
          disabled={!editable || !planned}
          aria-disabled={keeping || undefined}
          aria-busy={keeping || undefined}
          title={editable ? (staff ? profileText.keepWorkingTitle : retires === null ? profileText.playOnTitle : profileText.keepPlayingTitle) : readOnlyNote}
          onClick={() => void keep()}
        >
          {keeping ? profileText.keepingPlaying : profileText.keepPlaying}
        </button>
      </GroupHead>
      {retires === null ? (
        <p ref={none} tabIndex={-1} className="injuries-none">
          {profileText.noRetirement}
        </p>
      ) : (
        <dl className="stats">
          <Fact label={profileText.retires}>{formatDate(retires)}</Fact>
        </dl>
      )}
      {error && <p className="banner" role="alert">{error}</p>}
    </section>
  );
}
