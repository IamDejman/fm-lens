# FM27 club vision: removing, adding and settling objectives

Build 27154886 (27.2.0), macOS ARM64 slice (UUID ACF6B30F-5992-3577-A193-257A78A01735). All addresses are RVAs
(game_plugin+0xRVA) and hold for this slice only. The Intel slice's own addresses are under "The Intel slice"
below; Windows has its own too ([fm27-windows-club-vision.md](fm27-windows-club-vision.md)). Static
analysis and read-only inspection of a running copy came first. All three routines were then run on disposable
copies on 15 December 2026; the results are in docs/EDITING-VALIDATION.md, "Removing, adding and settling objectives".

## Summary

| Item | Status | Where |
| --- | --- | --- |
| The plan of a managed senior team | found | team +0xA0 management, +0xC8 manager details, +0x78 plan; rows vector at plan +0x00 / +0x08 |
| One objective | found | 0x40 bytes, class `db::CLUB_VISION_OBJECTIVE` or `db::CLUB_COMPETITION_VISION_OBJECTIVE` |
| Remove an objective | found | 0x23D89EC, the routine behind the in-game editor's remove action |
| Copy an objective | found | 0xF1F630, copy constructor of the plain class |
| Add an objective to a plan | found | 0xF09608, the routine every objective enters a plan through |
| Mark achieved or failed | found | 0x2054EC0, slot +0x168 of the service at [game_plugin+0x580EDC0] |
| Reopen a settled objective | not found | the status routine only moves away from open |
| Stored judgement | not found | the board's judgement is worked out from the confidence report when shown |

## The objective record

| Offset | Size | Meaning |
| --- | --- | --- |
| +0x08 | u32 | packed subject reference; 0xFF7FFFFF when the objective is about nothing in particular |
| +0x10 | ptr | typed reference (competition objectives) |
| +0x20 | u32 | start date |
| +0x24 | u32 | end date; 0x076C0001 when unset |
| +0x28 | u32 | value (an age, a number of years) |
| +0x2C | u8 | kind |
| +0x2D | u8 | importance, 1 to 10 |
| +0x2E | u16 | date stamp of the review that settled it |
| +0x38 | u8 | whose it is: 1 the board's, 2 the supporters' |
| +0x39 | u8 | status: 0 open, 1 achieved, 2 failed |
| +0x3B | u8 | state; 1 on live rows. Not the judgement: rules shown as Not Judging and Reserving Judgement both hold 1 |
| +0x3C | u8 | flags; bit 2 is set by the add routine |

The five numeric policies FM Lens edits and can add:

| Kind | Policy | Values seen |
| --- | --- | --- |
| 0x69 | sign players under an age for the future | 18 to 23 |
| 0x68 | sign players under an age for the first team | 21 to 23 |
| 0x51 | no more than one-year contracts over an age | 30 to 34 |
| 0x52 | no more than two-year contracts over an age | 30 to 32 |
| 0x54 | first-team contracts of at least this many years | 2 to 4 |

## Remove: 0x23D89EC

The in-game editor's `CLUB_REMOVE_BOARD_OBJECTIVE_ACTION` (and its supporters' twin) ends here. It takes a map holding
the team reference ('dref'), the kind ('eoid'), whose it is ('eost') and, when the objective has one, its subject
('eolr'). It finds the first objective of the plan that matches, adds a record of the removal to a tracking list
(club, subject, kind, owner) for every kind outside 1 to 16 and 27 to 38, and destroys the objective.

Two consequences:

- The routine picks by kind, owner and subject, not by row. FM Lens only offers removal for an objective that is the
  first match, so the game cannot remove a twin of the one chosen.
- The add path checks the same four values against that tracking list (+0x48 of the object at
  [game_plugin+0x57E28C0]). An objective removed this way is refused when added again: confirmed live, the add call
  was declined and the plan stayed as it was. A policy the board dropped at its own annual meeting could be added.

## Add: 0xF1F630 then 0xF09608

The game has no editor action that adds an objective. Its own path (seen at 0xF06BC0) allocates 0x40 bytes, builds the
objective and hands it to 0xF09608, which sets bit 2 at +0x3C when 0xF07364 says so, then calls slot +0x70 of the
service. That slot checks the importance, the tracking list, duplicate pointers and clashes with unresolved rows
(0xF11F50). It takes ownership on acceptance and destroys the object otherwise.

FM Lens writes a template into the call's scratch memory (one of the plan's own age or contract policies with the kind,
value and importance changed, open and with no review stamp), has the game copy it with 0xF1F630 into memory the game
allocates, and gives the copy to 0xF09608. The plan is read again afterwards: the objective counts as added only when a
new row with that kind is there. Only the five numeric policies above are offered, and only when the plan has none of
that kind.

## Achieved or failed: 0x2054EC0

The review marks an objective through slot +0x168 of the service at [game_plugin+0x580EDC0]. It sets the status at
+0x39, stamps +0x2E with today and tells the board's confidence. It does nothing for an objective that is no longer
open, and no routine was found that returns one to open. Live, FM's Club Vision screen showed the new result only
after the next day was processed (Passed or Failed). The contract policies stay Not Judging whatever their status.

## What FM Lens does with them

- All three run through the bridge as the game's own routines, on a known build, for the club you manage, after
  comparing the plan with what the request named. None has an Undo.
- The board's judgement (Pleased, Disappointed, Not Judging and so on) is not stored on the objective. It is not
  editable.
- The Intel slice has its own addresses from 15 December 2026, matched in the file and not run. Windows has its
  own from 16 December 2026, run on build 27314995 ([fm27-windows-club-vision.md](fm27-windows-club-vision.md)).

## The Intel slice

Matched in the game file on 15 December 2026, builds 27154886 and 27314995; none of it was run against a game on
Intel. The values are the same in both builds.

| Item | arm64 | Intel | How it was matched |
| --- | --- | --- | --- |
| `remove_objective` | 0x23D89EC | 0x25B6070 | The only function that loads the map keys `eoid`, `eost` and `eolr`; 34 calls, as on arm64 |
| `clone_objective` | 0xF1F630 | 0xFF0200 | Same place among its neighbours; allocates 0x40 and copies +0x8 to +0x3D |
| `add_objective` | 0xF09608 | 0xFD8640 | Same place among its neighbours; tests plan +0x3C and club +0x163, calls the service's slot +0x70 |
| `set_objective_status` | 0x2054EC0 | 0x21F58B0 | Same place among its neighbours; writes the status at objective +0x39 |
| `objective_service` | 0x580EDC0 | 0x5DBD190 | Loaded in `add_objective` before the call through slot +0x70 |
| `board_diagnostics` flag and mode | 0x5810CA4, 0x5810C40 | 0x5DBF094, 0x5DBF030 | Read in `remove_objective`; the offsets 0x2E0 and 0x78 are the same |

The arguments arrive as the code passes them: `clone_objective` takes the place for its result in rdi and the
template in rsi, `add_objective` the plan and the slot, `set_objective_status` the service, the plan, the status
and the objective. The plan, objective and club offsets are the Mac layout both halves share. `clone_objective`,
`add_objective` and `set_objective_status` are byte for byte the same in the two Intel builds, `remove_objective`
the same once calls and rip-relative operands are masked.
