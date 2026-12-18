# FM27 on Windows: club vision, board objectives and sponsorship deals

How the Windows profiles of Steam builds 27154886 (27.2.0) and 27314995 (27.2.1) came to carry what the macOS
profiles carry for the club's vision, board objectives, staff places, debts and sponsorship deals. The macOS notes
say what each value is: docs/recon/fm27-club-vision.md, fm27-sponsorships.md, fm27-club-debts.md and
fm27-club-benefactor.md. This note covers only what differs on Windows and how each value was placed.

Everything here was read from `game_plugin.dll` on disk and from the running game on the Windows test machine
(build 27314995, the Arsenal test copy, 19 July 2028). What ran in the game is in docs/EDITING-VALIDATION.md.

## Class names

The class checks compare the name the compiler keeps, which differs by platform:

| macOS | Windows |
| --- | --- |
| `26CLUB_HUMAN_MANAGER_DETAILS` | `.?AVCLUB_HUMAN_MANAGER_DETAILS@@` |
| `N2db21CLUB_VISION_OBJECTIVEE` | `.?AVCLUB_VISION_OBJECTIVE@db@@` |
| `N2db33CLUB_COMPETITION_VISION_OBJECTIVEE` | `.?AVCLUB_COMPETITION_VISION_OBJECTIVE@db@@` |

## Routines (27314995, with 27154886 in brackets)

| Call | RVA | How it was found |
| --- | --- | --- |
| `remove_objective` | 0x19221C0 (0x1921D80) | The editor's remove action. It ends with the same call macOS makes on the diagnostics struct. |
| `add_objective` | 0x190D040 (0x190CC00) | The plan's own insert. |
| `clone_objective` | 0x1DF46C0 (0x1DF4280) | A 5-byte jump into the protected code, the objective class table's slot at 0x4CC57F8 (0x4CC47F8). |
| `set_objective_status` | 0x3AA4F10 (0x3AA4BA0) | A jump too, the GAME_CLUB_VISION class table's slot at 0x4E6B660 (0x4E6A660). |
| `add_sponsorship` | 0x1169470 (0x1169030) | A jump too, called from 0x13467C0 and 0x13A1C6A (0x1346380 and 0x13A182A). |
| `free_sponsorship` | 0x11C65A0 (0x11C6160) | Gives one 24-byte agreement back to its pool, whose count is at 0x58DDBB8 (0x58DCBB8). |

The 27154886 values were matched from 27314995: the three readable routines by their bytes (40 of 40 instructions
each, the pool's free told from its neighbour by the static it loads), the jumps by the slots and callers above,
each of which is the twin of the newer build's.

Two things differ from macOS:

- `clone_objective` returns its object through a hidden argument. macOS passes it in x8; Windows passes `this` in
  rcx and the place for the copy in rdx, so the call takes two plain arguments there.
- Windows has no routine that takes an agreement out of the club's list (`remove_sponsorship` on macOS): the compiler
  put that code in place everywhere the game does it. FM Lens does the same thing the game's code does: it moves the
  later pointers of the list down one place, shortens the list by one, then has the game give the agreement back
  with `free_sponsorship`. Both memory changes are conditional on the list being exactly as it was read.

## Statics (27314995; each is 0x1000 lower in 27154886)

- `objective_service = 0x58D7828`: the only slot of the module that holds the game's one GAME_CLUB_VISION object.
- `board_diagnostics = [0x58D6FE4, 0x2E0, 0x78, 0x58D6F80]`: `remove_objective` ends with a call on the struct at
  0x58D6F50, which reads its flag at +0x94 and its mode at +0x30, the fields macOS reads from its own struct. Both
  builds load the struct 0x4CF into the routine.

## Offsets inside the objects

The offsets are the ones macOS has. Read on the running game:

- `club_vision = [0xA0, 0xC8, 0x78]`: Arsenal's senior team +0xA0 leads to its management object, whose +0xC8 holds
  the CLUB_HUMAN_MANAGER_DETAILS object, whose +0x78 is the plan, whose +0x30 is the club.
- `sponsorships = 0x130`: the list of agreements in the club object.
- `club_loans = 0x50` and `[club_debts]`: Arsenal's one loan read as £177,411,740 borrowed, £811,947 a month, 8 June
  2027 to 1 June 2052, the figures the macOS notes hold for the same club.
- `benefactor = 0x34` in the finance record: Arsenal read 1 (foreground).

## The objective rows

A row of the plan is laid out as on macOS but for one field: the day an objective was settled. The game's dates sit
on a 2-byte boundary on macOS and a 4-byte one on Windows, so the day is at +0x2E on macOS and +0x30 on Windows
(`SETTLED_ON` in board_objectives.rs). An open row holds the empty date 0x076C0001 there. Everything else was
compared on the 33 rows of Arsenal's plan: subject +0x08, start +0x20, end +0x24, value +0x28, kind +0x2C,
importance +0x2D, 0xFFFFFFFF at +0x34, owner +0x38, outcome +0x39, the reviewed flag +0x3B, and for a competition
objective the requirement at +0x40, the link at +0x48 and the outcome record at +0x50.

With the day read at +0x2E every open row looked settled and FM Lens listed no objective. Read at +0x30 it lists
what FM's Club Vision screen shows for the same save: Reach the latter stages of the Champions League (Required),
Win the Premier League (Required), Win the FA Cup, Be competitive in the Carabao Cup and in the Community Shield
(Favored), and Sign players under the age of 18 for the future (Desired), with the three contract-age policies the
screen does not show.

## What ran

On 16 December the calls ran from the app against build 27314995: `add_sponsorship`, the list patch with
`free_sponsorship`, `remove_objective`, `clone_objective` with `add_objective`, and `set_objective_status`. The
steps and what was left out are in EDITING-VALIDATION.md, Club vision, objectives and sponsorships on Windows.
Build 27154886 carries the same routines at the addresses the byte match gave and was not run.
