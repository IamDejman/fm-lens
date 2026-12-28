# Editor backlog, 24 December 2026

Everything still open, from the [roadmap](../ROADMAP.md) rows and the
[validation log](../EDITING-VALIDATION.md), compared with the code and the build
profiles on this date. No game checks ran for it. A roadmap row holds the evidence;
this file says what is left. Take an item off when its row changes.

## Not built, or needs research

| Area | What is left | Where to start |
| --- | --- | --- |
| Club money | A season ticket price, a wage cap, adding or removing a debt, net and transfer debt, spending, and club membership income | Compare another club, an expiring deal and a loan repayment with the next financial statement ([club loans](../EDITING-VALIDATION.md#club-loans-13-december-2026)) |
| Affiliations | The kind of an affiliation. Adding, removing or changing one on Intel and Windows, where the bridge must pass the add routine's fourteen arguments | [Ground moves and affiliations](../EDITING-VALIDATION.md#ground-moves-and-affiliations-on-apple-silicon-16-december-2026), [link flags](../recon/fm27-club-extras.md) |
| Stadiums | A stadium's other records | |
| Club vision | Other kinds of objective, other stage goals and arbitrary positions. A policy removed in FM Lens cannot be added back in that career | Keep the failed Arsenal cases blocked. The board's [judgement](../EDITING-VALIDATION.md#board-lookup-and-judgement-checks-15-december-2026) has no stored value to edit, and the [signing score](../EDITING-VALIDATION.md#signing-score-and-contract-negotiation-15-december-2026) is diagnostic only |
| Staff places | Youth and reserve squads, and AI clubs | Check hiring above the original limit too ([extra places](../EDITING-VALIDATION.md#extra-first-team-staff-places-13-december-2026)) |
| Contracts | Growing a full clause list: FM's routine was found on macOS and never called, and not looked for on Windows. Clause kinds 54, 58, 59 and 63, unmapped conditions, a release clause's condition, and the league phase as a bonus condition | [Contract records](../recon/fm27-contracts.md), `scripts/scout clauses` |
| Offers and interest | Choosing Active interest, and telling active from rumoured | [Offers and interest](../recon/fm27-bids-interest.md) |
| Loans | A future fee due after matches or on a competition's outcome (read-only), a fee on a loan that has none, and the future and monthly fees after Undo of End loan. Position, role and cup bar on macOS and Game Pass | [Loan terms](../EDITING-VALIDATION.md#player-loan-terms-on-apple-silicon-13-december-2026) |
| Future transfers | Undo of a cancelled deal that FM Lens did not agree this session. An offer ID, destination and date cannot rebuild its contract, instalments or conditions | [Future transfers](../recon/fm27-future-transfers.md) |
| Your manager | Leaving a job. A national team's job on macOS: the appointment uses an editor object whose macOS layout is missing | [Manager moves](../recon/fm27-manager-moves.md) |
| Players | Making, editing and naming promises. Cup and continental registration, and editing registration or career plans. A single tactical familiarity value. A new reason to be unhappy | [Player extras](../recon/fm27-player-extras.md), [April's European squad](../EDITING-VALIDATION.md#squad-registration-comparison-13-december-2026) |
| Staff | A tendency he does not hold: all 12,821 lists inspected lacked spare room, so the game's own insertion is needed. Scouting knowledge by region, adding or removing a nation, and its decay | [Staff extras](../recon/fm27-staff-extras.md) |
| Nations | Other FA settings, kits, tactics and transfer preferences | [Nations](../recon/fm27-nations.md) |
| Competitions | Level and the rules other than substitutions, VAR and goal-line technology. The running season of cups and group stages | `scripts/scout competitions NAME --season` before and after a stage and a season rollover |
| Awards | Who may win beyond age and games, the period and the type | [Award rules](../recon/fm27-competitions-awards-2.md) |
| Youth intake | A preview before the intake, where FM holds only counts, and signed and released candidates | [Youth intake on Windows](../EDITING-VALIDATION.md#youth-intake-on-windows-15-november-2026). Do not infer a candidate from age or a missing contract |
| Scouting | Checking the development models against real outcomes. Sharing records needs an owner decision (below) | [Scouting](../SCOUTING.md) |
| Game Pass and Epic | Every action the game runs itself, the save's name, and the nation, stadium, competition and award tables | Nothing can be traced without a copy of either |

## Built, never run in a game

- Min morale, Min attributes, Min fitness, Min happiness, Min cohesion and Min
  tactics. What FM does with a familiarity of 0 is unknown.
- Making a player captain or vice-captain: no run is recorded.
- Five staff jobs: Head Performance Analyst, Chief Doctor, Doctor, Loan Manager and
  Technical Director. Giving another job while moving a member who has a club.
- The Youth candidate group for a player still on his trial.
- Every added clause kind but the release clause, and the day clause kinds 58 and 59
  run out.

## Platform checks owed

| Platform | Not run there |
| --- | --- |
| Intel and Windows | Award edits, bonus amounts, Withdraw offers, a release clause's expiry date, monthly loan fees, loan rules and a loan's future fee, ground moves, extra staff places, scouting knowledge levels, and editing the benefactor, a sponsorship deal or a debt |
| Intel | Club vision, objectives, and adding or removing a sponsorship. The scout card over a full screen FM |
| Windows | Club vision on build 27154886. A save and reload of the vision, objectives and sponsorships run on 27314995. The ticket price in FM |
| Apple Silicon and Intel | The 21 and 22 November club edits (kit colours, rivalries, ownership type, season tickets, stadium name, family ties) and Protect squad. The 26 November staff work (Director of Football, full lists, signing the unemployed, stopping a retirement). Position edits that stay, staff tendencies, referee attributes, the full nation and stadium lists, kit packs |
| Any | A swap and a release of your own player by the write route. A template on another build |
| All three | 1.3.4 or 1.3.5 with a career loaded ([release 1.3.5](../EDITING-VALIDATION.md#release-135-27-december-2026)) |
| Machines | Windows 10 and 11 themselves, an Intel Mac without Rosetta, and any Game Pass or Epic copy |

## Follow-through in the game

- Bonus payouts, and a month end with an edited loan fee.
- A recall and a purchase under edited loan rules.
- A match under a changed competition rule.
- Continue after an ended offer or an added interested club.
- A season end after a benefactor change.
- Rent and finances after a ground move.
- An unsackable manager against a real sacking.
- The staff freeze against a real decline.
- A stopped retirement of a member of staff who has a club, over more than two days.
- Registration, history, finances, training and contracts after a written move.

## Delivery and product claims

- Read checks: advancing, switching saves, recovering after a disconnect, and removing
  the bridge.
- Benchmarks: launch time, and reading 550,000 players from a running game.
- A save and reload after a large mass edit, and the largest mass edit of staff or
  clubs ([mass edits](../EDITING-VALIDATION.md#large-mass-edits-and-the-fm-lens-window-23-and-24-december-2026)).
- A start in Steam's own Offline Mode, and updating FM Lens while FM stays open.
- More native conflict cases, currency locales, and window sizes and platforms at each
  zoom.
- Pricing and trials: undecided.

## Shared development records

No sharing has been implemented. Three product choices remain open.

1. Keep records local to the person using FM Lens. This keeps offline comparisons across careers and requires no new data collection.
2. Allow manual export and import of selected records. Show exactly what leaves the device, omit manager and save names, and distinguish imported observations from personal ones. Recipients retain their copies.
3. Offer an opt-in aggregate service. Define consent, withdrawal, retention, minimum sample size, duplicate handling and compatibility across database versions first. Keep generated players separate across saves and preserve offline use.

Manual exchange is the smallest option that lets two people compare selected records. A shared population estimate requires a separate decision about operating a service and handling biased samples.
