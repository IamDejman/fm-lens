# FM Lens editing validation

Date: 4 November 2026. Target: FM27 Steam build 26340721, native ARM64,
module UUID `F4540355-2186-39CB-9119-C706A6A35346`.

This is a bounded test record, not certification of every mapped field or the
full requested editor. Source definitions are listed in [EDITOR-FIELDS.md](EDITOR-FIELDS.md).
Unimplemented and unverified features remain in [ROADMAP.md](ROADMAP.md).

## Copied-career edit and persistence

1. Copied the existing career to a separately named validation file. Kept the
   original file's SHA-256 locally under ignored `reports/`.
2. Loaded the validation copy in FM. Connected the native FM Lens desktop app;
   the browser indexed 30,314 players, 20,217 staff and 21,675 clubs.
3. Selected Bukayo Saka, UID 28122642. Baseline finishing was 15 in FM and 73 on
   FM's stored attribute scale. Other visible profile values matched FM.
4. Changed finishing to 16. The native input showed its pending red border;
   Apply reported one applied change. The separately compiled read-only probe
   read finishing 80, displayed as 16.
5. Used FM's Save Game As to create a new edited validation file with that value.
   Save completed successfully. The main career was not overwritten.
6. Opened Changes in FM Lens and undid the edit. History marked the change
   undone; the undo restored the original stored value. This undo was deliberately
   **not saved**, so the edited validation file retained finishing 16.
7. Quit FM completely and confirmed the process exited. Relaunched through
   Steam, opened Load Game and explicitly selected the edited validation file.
8. FM's reloaded Saka profile displayed **Finishing 16**. This establishes saved
   persistence of that one mapped attribute through a full process restart.
9. Advanced the copied career from 11:00 to 17:30 on 8 December 2027. Further
   multi-day, training, match and season-boundary checks remain open. The
   read-only probe still reported finishing 16 after advancement; a second
   post-advancement inspection in FM was not completed.

FM cached its profile display before the restart; simply navigating away and
back did not immediately reflect the live write. Do not infer a bad layout from
a cached display, or claim correctness from memory readback alone.

## Clone and portable templates

Exercised in the native app on the reloaded validation copy:

- Searched by UID, selected Saka and captured all five groups: 142 portable
  fields across CA/PA, attributes, personality, positions and traits.
- Saved the template in the local library.
- Imported a version-1 JSON template containing only finishing 73. Preview
  showed one player and one change, **16 -> 15**, with zero skipped fields.
- Applied the preview; the app reported one applied change. Undo batch reported
  one undone change, restoring 16. No main-career mutation was involved.
- Attempted to import `contract.wage`; the backend rejected it as an unsupported
  template field. Core tests also reject identity, nationality, unknown fields,
  invalid ranges, unsupported versions and empty templates.

This exercises a one-player batch. Multiple-target cloning, transfer between
different careers/builds, file-picker import and a full-squad persistence test
remain unverified. Templates are revalidated against each destination layout.

## Other checks and limits

- Staff attribute freeze could be enabled and disabled for Pep Guardiola in the
  native profile. It was left disabled. This verifies the control and command;
  natural attribute decline, long-term holding and restart behavior were not
  tested. Staff freezes were connection-local then; they are now remembered
  with the save (see "Freezes held over a long holiday" below).
- Light and dark appearance rendered in the native app. A 125% zoom check found
  viewport/anchor scaling errors; layout coordinates and viewport heights were
  corrected. The rebuilt app was checked again at 125%: the footer stayed
  visible and Settings was anchored correctly within the window. Restored
  System appearance and 100% afterward.
- Full read-only field scans covered all searchable player, staff and club
  records. Eighteen players had sharpness below the inherited 35% lower bound;
  the mapped percentage now allows 0–100%. Some clubs use 255 in youth facility
  fields; its meaning remains unverified and those values remain guarded.
- The retirement class lookup incorporates upstream fix `b7a7cc5` for large Mac
  saves. Retirement mutations themselves have not been tested in FM.
- Known-build and career-storage checks apply to ordinary writes and undo.
  Single edits, bulk edits and undo compare expected/current values. They are
  not atomic game transactions. A career reload creates a fresh Session and
  discards unsafe cached history/previews.
- Repeated a bounded edit on the final build after advancement: finishing
  16 -> 17, one change applied, green readback border visible, Changes undo
  marked it undone, and the read-only probe confirmed finishing 16 again.
- The main career SHA-256 matched its baseline after the tests.
- No claim was made here for complete transfers, full contract clauses,
  promises, youth intake, nations, competitions, awards, officials or special
  manager actions. Later sections record read-only nation profiles and
  officials, squad registration at any time and Max cohesion; the rest still
  need Mac layouts and linked simulation checks.

## Reproducing checks

Use the commands in [AGENTS.md](../AGENTS.md). The frontend build, Rust formatting,
workspace tests, strict workspace/app Clippy checks and separate writable-memory
tests were run during implementation. The native bundle was built through Tauri
and signed ad hoc. Local logs and private diagnostic outputs stay in ignored
`reports/`; game saves and memory reports are not repository artifacts.

For isolated editor state, launch the development bundle with `FMLENS_DATA`
and `FMLENS_EXPORTS` pointing to local directories under `reports/`. This keeps
test freezes and exports separate from ordinary app state.

Next validation priorities: stale-draft/undo conflict in the native app, career
switch while connected, multi-target templates, payroll after a player wage edit,
structural operations, and a fresh Steam Offline Mode launch.

## Integrated roadmap PR

Integrated the work from repository PR #1, preserving its commits. Kept the
validated appearance/zoom implementation, corrected the tour's obsolete
read-only claim, restored the missing Rust SearchIndex import, and deferred
hidden-list reads so stadium indexing does not delay the first player search.

Native checks on the same validation career demonstrated:

- First-run introduction displayed the editing boundary; Next and Skip worked.
- Nations: 227 represented nations; searching England returned UID 765 and its
  read-only profile. This is not nation-rule or national-team editing.
- Stadiums: 19,234 entries per club. Arsenal search returned 12 entries; a
  60,000 minimum-capacity filter reduced it to the two Emirates Stadium entries,
  each showing 60,704 capacity. Shared stadiums are repeated by club.
- Staff: employer Arsenal returned 90 staff; combining it with minimum CA 160
  reduced the result to 3. Club reputation/founded filters compiled and have
  core coverage, but were not separately exercised in the native UI.

The integrated code passed the frontend production build, formatting, strict
workspace/app Clippy checks, all workspace tests (61 core tests), separate
writable-memory tests, the diagnostic/bridge build and the Tauri app build.
Small copy issues remain in new list summaries (for example “1 nations”); broad
translation and zoom checks across all new screens remain open. The underlying
editing/save/reload evidence above remains narrower than complete field coverage.

## Favoured and disliked people and clubs (strength and removal)

`scripts/scout preferences [UID]` reads these from the same relation list as
secondary nationalities and homegrown ties: to a person, relation 1 is favoured
and 2 disliked; to a club, 3 is favoured and 4 disliked. Byte `0x0C` holds a
signed strength. Player and staff profiles list them (staff at `+0x140`, the same
format), and a Change dialog writes a new strength or removes an entry.

On the validation career (known Mac build) a scan of every loaded player found
20,805 favoured and 5,298 disliked people, 13,574 favoured and 1,454 disliked
clubs. Every target resolved to a loaded player, staff member or club. Strengths
ran 1 to 100 except one entry: Diego Valoyes (UID 76042820) favours Talleres at
-35 and dislikes it at 35; only that favoured entry has `0x02` in byte `0x08`.
Examples matched real-world ties (Jere Uronen favours Hrádecký and Pukki; Diego
Reyes favours Raúl Jiménez), but no player's lists were compared with FM's own
screens.

Editing is limited to what the read already establishes: a strength from 1 to
100 written over byte `0x0C` with its expected value, removal as for a tie (the
entries after it move up, the list end moves back and the freed entry is
cleared), and Replace, which writes only the 8-byte target pointer. A club
target is the club's address; a person target is the person's identity block,
which holds the UID at `+0x0C` as a club does. Replace keeps a club a club and a
person a person, and refuses a target already in the list and the person
himself. All three are logged in Changes and undone there. Strength and removal
were checked in FM on 6 November (see Round 1 below), Replace on 7 November (see
"Replace a like or dislike" below). FM's Reason column is stored with the entry,
not worked out from the target: a replaced entry keeps its old reason.

Add (Windows Steam build 26577676) has the game add the entry itself, through
its own routine for a person's relations (`add_relation` in the build profile):
the game makes the list, or a bigger block for it, as it needs. The entry is
the one the game's editor makes: byte `0x08` (the reason) 1 for a like and 0
for a dislike, byte `0x0D` `0x4F` (lasting), strength 1 to 100. FM Lens checks
afterwards that the list is the old entries with the new one last, at the
address the game returned. Refused: a club or person already in the list, the
person himself, you as a target, and a person whose relations list holds 20
entries or more, where the game would drop his weakest to make room. Undo takes
the entry off the end again, so adds are undone newest first; an older one is
refused until then. Checked on Windows on 15 November (see "Add a like or
dislike on Windows" below).

## Languages (level, removal and add)

A person's languages (player `+0x338`, staff `+0x1B8`, the human manager's
shifted `0x340`) are a list of pointers to 16-byte links, each a pointer to the
language and a `u64` level from 0 to 10 (see recon/fm27-person-extras.md; levels
1 to 10 were seen). Player and staff profiles have a Change dialog that writes a
level from 1 to 10 over the link's, with its expected value, or removes a
language as a tie is removed: the pointers after it move up, the list's end
moves back and the freed slot is cleared. The link is left where it is, so an
undo can point at it again. Both are logged in Changes and undone there.

Add (Windows Steam build 26577676) has the game add the language itself, through
its own routine for a person's languages (`add_language` in the build profile,
the one the save loader calls): the game takes the link from its own pool and
grows the list as it needs. FM Lens adds at level 10 and offers the languages
of the nations the game lists. It checks afterwards that the list is the old
links with the new one last, at the address the game returned, and that the
link reads as that language at a level; one that does not is taken out again.
Refused: a language already in the list (the game would raise its level
instead), the person's own language, which the game does not list, and a list
of 30. Undo takes the pointer off the end again, so adds are undone newest
first. Checked on Windows on 15 November (see "Add a language on Windows"
below).

FM's Personal page showed a removal after a day (Round 1 below). FM raises a
lowered level in a main language of the country the person's club is in back up
on its own, within days (Round 2 below); other languages keep the level set. The
profile marks each language as `local` where it is one of the languages the
largest share of that country speaks (all of them on a tie). The country is the
game's own lookup for most clubs (`0xe015c4` on Steam 26340721 arm64): the
nation a club based abroad plays in (club `+0xE8`), else its own (`+0xD8`); the
lookup names a few clubs by UID instead, which the editor does not follow. Not
yet checked: a save and reload.

## Future transfers (listing and cancel)

A player's profile lists the moves FM agreed for him on a later day: each dated
record of the transfer manager (`+0x50`) that names him, as his identity block or
as a stand-in FM has not looked up yet, whose offer still waits for its day
(status `0x13`). It shows the club he joins (the offer's `+0x40` team) and the
day (the record's `+0x08`). Cancel transfer, beside Transfer, has the game cancel
all of them as its own editor does: for each offer, `cancel_offer` for the team
he joins (kind 2), else the one he leaves (kind 0), then `drop_dated_transfer`.
The game drops the first dated record of his, not the offer's, so all go
together. The read-back checks that none of the offers waits any more and no
record of them is left. Each cancel is logged in Changes; nothing undoes it.
See recon/fm27-future-transfers.md.

Checked in FM for a free agent (Round 1 below), a club-to-club deal (Round 2
below), and the selling club's budget, FM's news, a second deal for the same
player and a save and reload (Live check below). A player has at most one
pending deal: signing him for a later day replaces the one he has. Not yet
checked: a loan agreed for a later day. None was pending in the copy, and FM
Lens loans start at once.

## Human manager: unsackable flag (persistence tested)

Implemented `manager.unsackable` from a static trace of the ARM64 plugin of FM27
Steam build 26340721 (see recon/fm27-human-manager.md): bit 1 of the `u32` at
`+0x3FC` in a `db::HUMAN_NON_PLAYER` whose person block is shifted `0x340`. The
record resolves only with that exact build profile, the attached career's
storage, that shift and the object's live RTTI class; the usual UID, health,
expected-value, readback and conditional-undo checks apply. It is a single-person
field, excluded from mass edits and templates. The human manager's profile shows
it as "Unsackable (experimental)" in its own Manager group, with or without a
club contract, and the staff list has a
"Human managers only" filter (also passed to mass edits).

Builder checks only: unit tests cover bit encode/decode preserving the other
seven bits, the unshifted record placement, single-only and health-check
mapping, eligibility against a missing capability, wrong class, wrong or zero
shift and a non-staff target, the profile capability on this fingerprint only,
and the human-only filter against an AI manager (job 16), an unemployed human and
other filters. The frontend build, Rust format/Clippy/tests, the writable-memory
tests, the probe/bridge build and the Tauri debug app build ran; see the change's
report for their output.

Judge native verification on 4 November 2026 used the explicitly selected
`FM Lens PBJ Manager 2026-11-04.fm` disposable career, human manager UID
2002071958. The main career SHA-256 was recorded before testing and remained
unchanged. The running module UUID was rechecked after restart against the known
ARM64 fingerprint.

- Baseline flag 0; pending flag change left memory at 0. Apply changed it to 1.
  A surrounding-byte comparison showed only bit 1 at +0x3FC changed; conditional
  undo restored the original bytes exactly.
- After a later flag change, undo of an older entry refused the stale value.
  Undo of the latest change succeeded. This was an intervening editor change,
  not an independently triggered game change.
- Manager Determination changed from displayed 5 (stored 25) to 20 (stored 100).
  After Continue, FM displayed Elite rather than Reasonable. The copy advanced
  from 8 December 2027 21:45 to 23:45, then was saved through FM's menu.
- FM fully exited (the original process was confirmed absent), restarted, and
  the named copy was explicitly selected in Load Game. A fresh probe read
  flag 1 and Determination stored 100/displayed 20; FM's My Profile again
  displayed Elite and personality Determined.

This establishes bounded apply/undo and save/reload persistence on this copy.
Protection from dismissal remains unverified: no dismissal scenario was run.
Unrestricted registration, manager relations editing and club/national-team
moves remain research work. No freeze was enabled in this test.

## FM-inspired interface and direct value editing

The desktop UI was refined toward FM27's familiar layout (see
FM-LENS-INTERFACE.md): dark plum masthead with underlined tabs, violet primary
actions, striped tables and stat rows, raised profile header and thin group
dividers, in both light and dark. Values, ranges and storage are unchanged.

A mapped, non-pointer scalar that the game has a value for can be clicked (or
focused and activated with Enter/Space) from its displayed value while a profile
is read. That runs the same Edit start as the Edit button, which always reads the
field table and values afresh; the values read beforehand to decide which values
are clickable are never the expected-value baseline. Once the inputs show, the
clicked field's input takes focus inside that profile, with number/text contents
selected. Nothing is written on click, Enter, blur or typing: the existing
review, Apply, readback and conditional undo path is unchanged. The human
manager's unsackable flag now shows in its own group without needing a contract.

Builder checks: frontend build (tsc and Vite), `cargo fmt --all --check`,
`cargo clippy --locked -p fmlens-app --all-targets -- -D warnings`, the Tauri
debug app build, the Impeccable detector over the changed UI files and
`git diff --check`. Pending native checks: direct activation by mouse and
keyboard, focus and selection, pending/apply/undo after activation, switching
profiles with unsaved edits, the human manager's group with and without a
contract, light/dark and 125/150% zoom.

Judge verification independently reran the frontend build, Rust format,
workspace Clippy and tests, writable-memory tests, app-only Clippy, probe/bridge
build, and separate Tauri debug app build. All passed. The UI detector reported
three pre-existing CSS border warnings outside the changed rules.

Native checks on the rebuilt desktop app passed mouse activation of Determination,
focus and text selection, replacing the selected text, pending navigation refusal,
Keep editing, Review, Apply (20 -> 19), and history Undo (back to 20). A separate
read-only probe confirmed the pending value had not reached game memory. Tab to
Current ability followed by Return opened its input with 48 selected. The Manager
group showed the experimental flag independently of Contract; an unemployed human
was covered by filtering unit tests, not by a native career test.

Light appearance at 125% and dark at 150% were inspected. The first 150% pass
found staff filters overflowing the footer; the judge added list-pane scrolling,
a minimum table viewport and masthead wrapping. After rebuilding, the native 150% dark check confirmed the masthead wrapped
within the window, filters stayed above the footer, and scrolling the left pane
reached Nation, Club, Add attribute and the staff table. Reports and diagnostics remain local under ignored
`reports/pbj-human-manager/`; no careers or raw dumps are tracked.

## Human manager: squad registration at any time

`manager.registration_anytime` is bit 8 of the human manager's flags word,
traced to FM's own `squad_registration_anytime` action (see
recon/fm27-human-manager.md). It uses the same guards as unsackable and appears
in the manager's Manager group. Unit tests cover the byte and bit, keeping the
other bits, single-person use and the staff field count. The frontend build,
Rust format, strict workspace and app Clippy, workspace tests (66 core),
writable-memory tests, probe/bridge build and Tauri debug app build passed.

A read-only probe of the loaded validation career read `registration no`
through the guarded field path; the raw flags word was `0x2`.

Native verification on 4 November 2026 used the disposable
`FM Lens PBJ Manager 2026-11-04.fm` career (named in FM's Save Game As dialog),
human manager UID 2002071958, module UUID F4540355-2186-39CB-9119-C706A6A35346.
The main career SHA-256 was recorded before testing and matched afterwards.

- Before: FM's Premier League Squad Registration screen showed "Registration
  Closed, Reopens in 24 days". Clicking Kepa Arrizabalaga's toggle did nothing
  and Undo stayed disabled.
- FM Lens showed the flag as No. Review listed one change, No -> Yes. Apply read
  back Yes. The raw flags word went from `0x2` to `0x102`: only bit 8 changed.
- After: on the same screen, still labelled closed, Kepa's toggle turned off,
  the squad count went 22/25 -> 21/25 and FM's Undo became active. FM's Confirm
  stayed disabled. Kepa was not among the matchday substitutes afterwards, but
  FM marks him unavailable, so that is not evidence of the registration change.
- Stale undo: a second Apply (Yes -> No) returned the word to exactly `0x2`.
  Undoing the older No -> Yes entry was refused ("is now 0, not 1"), leaving
  memory unchanged. Undoing the latest entry succeeded and restored `0x102`.
- Saved through FM's menu as `FM Lens PBJ Registration 2026-11-04.fm`, quit
  through Quit Game and Exit (process confirmed gone), relaunched through Steam
  (same module UUID) and explicitly loaded that copy. A fresh probe read
  registration yes and unsackable yes. Squad Registration still read closed.
  Its "Hide players: Unavailable" filter was on, which hid Kepa; with the filter
  off he was listed and registered, at 24/25. Illan Meslier's toggle turned off
  and back on, so the flag still applies after reload.

- Second save: on that reloaded copy, with the filter off, Kepa's toggle turned
  off (24/25 -> 23/25). FM's Confirm stayed disabled and FM's Undo was not used.
  Saved as `FM Lens PBJ Registration Kepa 2026-11-04.fm`, quit (process
  confirmed gone), relaunched through Steam and loaded that copy. The probe read
  registration yes and unsackable yes. With "Hide players: Unavailable" unticked
  again (FM restored it on reload), Kepa was listed unregistered at 23/25.

This establishes apply/readback, stale-undo refusal, FM accepting registration
changes while the window is closed, persistence of the flag across save/reload,
and FM keeping a registration change made outside the window through
save/quit/reload, on this copy. Kepa's first change (before the first save) did
not survive that reload; why is not established. Not established: the
registration window reopening or closing with the flag set, and FM's own "squad
numbers any time" bit.

## Max cohesion (5 November 2026)

On the disposable `FM Lens PBJ Registration Kepa 2026-11-04.fm` copy (FM showed
Kepa unregistered and the probe read the PBJ manager flags, so not the main
career), game date 8 Dec 2027, Arsenal (UID 602). The main career's hash was
checked before and after.

- Before: FM's Squad > Dynamics showed Team Cohesion "Very Good", ring about 85%
  full. `fmlens-probe cohesion 602`: 37 to raise, 11 at 100, 6 skipped.
- FM Lens, Squad tab, first team, Max cohesion: "18 changes made", one mass edit
  in Changes (for example Eze 38 -> 100, Meslier 1 -> 100, Merino 4 -> 100). The 18
  include three players out on loan, which the probe's list leaves out.
- Readback: the probe found 15 more of the club's players at 100 (26 in all).
- FM's screen did not change until Continue. After one Continue (to 9 Dec), Team
  Cohesion read "Excellent" with the ring full, and the probe still read 26 at
  100.

Not established: the values through save and reload, and the U18 team.

Since this check, raising and undoing no longer write to an address saved
earlier on its own say-so. Each finds the player's entry for the club again,
refuses under an unknown build or another career (`Lock::CareerChanged`), and
writes only over the byte it expects: a raise only where and what the plan
found, an undo wherever the list keeps the entry now, provided it still holds
100. Unit tests cover a moved list, a changed value and a missing entry.

Checked live with that build on the same copy (game date 9 Dec 2027): the probe
read 22 to raise, 26 at 100 and 6 skipped. FM Lens, Squad tab, U21, Max
cohesion: "22 changes made", with the same 6 players reported as having no
familiarity with the club. The probe then read all 22 at 100 (for example
Setford 1 -> 100, Hamill 42 -> 100, Ibrahim 78 -> 100). Undo reported "Undid 22
changes", and the probe's output matched the first reading line for line. The
main career's hash matched its baseline afterwards. Not established: FM's own
display of the U21 change, and stale-undo refusal in the app.

### U18, a day later and stale undo (5 November 2026)

Same copy and build, game date 9 Dec 2027.

- U18 (one player, Angelinou Pedro, 78): Max cohesion raised him, and the probe
  read 100. A second press reported "No changes made".
- U21 raised again: "22 changes made". The probe then read all 48 club entries
  at 100 (6 skipped, as before).
- One Continue, to 10 Dec. FM itself then lowered every entry: the first team's
  to 99 (Eze, Meslier and Kepa to 98), the U21's and U18's to 98. That included
  players FM had at 100 before any edit. Max cohesion's 100 is a starting point
  the game moves from, not a value it keeps.
- Undo of the U21 batch in Changes: "Nothing was undone", every entry refused
  because the game had changed the value. The probe's output was the same before
  and after the undo, so nothing was written.

That refusal showed a raw memory address and said to reload, which cannot help
when the game changed the value itself. An undo refused this way now says what
the familiarity is, in `cohesion.changed` (English, Spanish, Turkish).

### Save and reload (5 November 2026)

Same copy, the build with `cohesion.changed`, game date 10 Dec 2027. The first
team, U21 and U18 were raised again, and the probe read all 48 club entries at
100 (6 skipped).

- Saved as `FM Lens Cohesion 2026-11-05.fm`, the probe's output unchanged.
- Quit Game and Exit, FM's process gone, relaunched through Steam (same build
  fingerprint), and that copy loaded.
- The probe's output after the reload matched the reading at save time line for
  line: all 48 at 100. FM's Squad > Dynamics showed Team Cohesion "Excellent",
  ring full.
- FM Lens reported "FM closed or restarted. Load a save and connect again."
  After Connect, Changes listed no changes, so batches from before the restart
  cannot be undone into the reloaded game.

The main career's hash matched its baseline afterwards. Not established: the
`cohesion.changed` message on screen (the stale undo above ran on the build
before it).

## Staff, club and contract persistence (5 November 2026)

On a disposable copy (the cohesion copy above, game date 10 Dec 2027), edited in
FM Lens and saved as `FM Lens Staff Club Contract 2026-11-05.fm`. The main
career's hash was checked before and after.

| Edit | FM after Continue | After save, quit and reload |
|---|---|---|
| Nicolas Jover (staff 48030808) wage £15,000 -> £16,000 | Profile header and club staff list show £16K p/w | Probe 16000 |
| Jover Tactical 7 -> 8 | "Competent" band, which does not show the step | Probe 40 (8) |
| Arsenal (club 602) transfer budget £1,048,517 -> £11,048,517 | Portal "£11.04M", Club overview "£11M" | Probe 11048517 |
| Arsenal youth recruitment 15 -> 16 | "Good" band, which does not show the step | Probe 16 |
| Bukayo Saka (player 28122642) expiry 30/6/2031 -> 30/6/2032 | Header "30/6/2032", Contract page "4 years, 203 days" | Probe 2032-06-30 |
| Saka wage £300,000 -> £310,000 | Still "£300K p/w" on the header and Contract page | Probe 310000, FM still £300K |

The reload was a full Quit Game and Exit, FM's process gone, a Steam relaunch
(same build fingerprint) and that copy loaded. The probe's readings at save time
and after the reload matched line for line.

The initial conclusion that the player wage edit was not working was incorrect.
A read-only investigation on the same build traced the Contract page's weekly
wage property (`Pcww`) to the same contract +0x20 field used by FM Lens. FM then
rounds that value for display. With GBP weekly formatting, £310,000 rounds to
£300,000 in £25,000 steps. This explains the unchanged £300K label after reload
and advancement; searching memory for a second stored £300,000 was unnecessary.
The saved contract value is £310,000. Payroll deductions have not been tested.

### Wage display investigation (5 November 2026)

Rechecked the running process with the read-only probe: module UUID
`F4540355-2186-39CB-9119-C706A6A35346`, Saka UID 28122642, wage 310000,
expiry 2032-06-30. Inspected FM on 11 Dec 2027: header £300K p/w.
Preferences showed GBP and Weekly. No game-memory writes or career saves were
made during this investigation.

Reproduction from the matching ARM64 game_plugin slice (addresses are RVAs):

- Contract UI handler `0x188040` calls wage helper `0x1886e8`.
  At `0x188744`, it dispatches contract vtable +0x48. The loaded contract's
  getter is `0xd8c3c0`: `ldr w0, [x0, #0x20]; ret`.
- Wage wrapper `0xffba88` feeds the typed wage formatter. Formatter `0x18a9f54`
  uses cash-format flag 8 for ordinary weekly wages.
- Cash formatter `0x42c9e10` calls rounding-step selector `0x42ca868`.
  Its flag-8 branch at `0x42cab74` selects step 25000 for GBP amounts above
  250000 through 1000000 (`0x42caaac` / `0x42cad44`).
- Positive amounts round as `((amount + step / 2) / step) * step`, using integer
  division (`0x42c9f54`). Thus 300000 and 310000 both display as 300000;
  325000 displays as 325000. These are formatter calculations, not additional
  live wage-edit tests.

Bounded disassembly and read-only diagnostics are local under
`reports/wage-fix/`. No offset or memory-write change is justified by this
finding. A rounded FM label alone must not be used to reject an edit; check the
exact contract value as well. Payroll and all other contract fields retain their
existing validation limits.

Not established: other staff attributes, CA/PA, reputation, job and club moves,
other club balances, facilities and capacities, squad number, loyalty bonus,
listing flags and release-clause amounts.

## Nation editing (5 November 2026)

On the disposable `FM Lens Staff Club Contract 2026-11-05.fm` copy (FM's Save As
dialog named it, and the probe read Saka's edited £310,000 wage), game date 11
Dec 2027, with FM Lens built from `feat/nation-editing`. The main career's hash
was checked before and after.

- The probe's nations check read 141 of 144 sampled nations fit, and `fields
  nation --stats` read 216 of 216 nation objects, each with a senior team.
- FM Lens, Nations, England (UID 765): four changes in one Apply, "4 changes
  applied". The probe then read exactly these four changes, nothing else in
  England's reading differed.
- FM's screens did not change before the reload, and Continue was not pressed
  (the Spurs match was that day).
- Saved as `FM Lens Nation 2026-11-05.fm`, the probe's reading unchanged. Quit
  Game and Exit, FM's process gone, relaunched through Steam (health checks pass
  on the same build), and that copy loaded. The probe's reading after the reload
  matched the reading at save time line for line, England at a new address.

| Edit | FM after save, quit and reload | Probe after reload |
|---|---|---|
| Population 57,690,300 -> 63,000,000 | Nation overview "63M" (was "57M") | 63000000 |
| Senior team reputation 9,238 -> 6,000 | Men's national team "Continental" (was "Worldwide") | 6000 |
| Dual nationality allowed -> not allowed | Not on the nation screens checked | not allowed |
| Years to naturalise 5 -> 7 | Not on the nation screens checked | 7 |

After the reload, FM Lens reported that FM had restarted. After Connect, it
showed the reloaded values. Years to naturalise 7 -> 9 applied (probe 9), and
Undo in Changes reported "Undone" with the probe's reading back to the reload
reading line for line.

Not established: FM acting on the dual nationality and naturalisation rules
(eligibility, nationality gained) and stale-value refusal for a nation.

The two nations that missed the nations check were Madagascar (UID 29) and
Liberia (UID 27), which ask for 99 years (so does Palestine, UID 1662). The
check now takes up to 99 years and passes 143 of 143 on the same copy. FM's own
calculator (`0x13B7E94`) reads the byte as signed and takes any value below 1
as never, so the editor now takes 1 to 99 years, or never.

## Call bridge, loans, signings and officials (5 November 2026)

On the disposable `FM Lens Batch 2026-11-05.fm` copy (game date 11 Dec 2027),
FM Lens 0.x universal build from `main` at 4b194ba, the new bridge installed in
`FM27Scout` with Steam closed and FM relaunched from Steam. The main career's
hash was checked before the session. Every write went through FM Lens; the
probe only read.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Add injury, Declan Rice (28106491) | Logged, then Undone | Injury, then none | Medical shows the injury at once |
| Grant work permit, Holger Quintero (2000521121) | Not granted -> Granted | Permit granted 2027-12-11 | Revoked later; FM kept a permit (Rechecks below) |
| Sign free agent, no terms, Yannik Keitel (91179656) | -> 1. FSV Mainz 05, then Undone | Mainz, FM's contract; then no club, no contract | Mainz, #6, to 30/6/2030 |
| Sign with terms: Keitel, £5,000, end 30/06/2029 | -> 1. FSV Mainz 05 | £5,000, signed 2027-12-11, expires 2029-06-30 | Mainz; contract page still 30/6/2030 (page viewed before); 30/6/2029 after Continue (Rechecks below) |
| Loans (#19): White, Merino, Mosquera, Harriman-Annous | - | Clubs, starts, 2028-06-29, £55,000 / £98,000 / £30,000 / £2,304 | Squad > Loans: same clubs and dates, wage contribution £55K / £98K / £30K / £2.3K |
| Loan start, Ethan Nwaneri (2000283271) to Brentford until 30/06/2028 | Arsenal -> Brentford | Loan 2027-12-11 to 2028-06-30, borrower pays £0 | Profile "On loan at Brentford", parent Arsenal |
| Future transfer, Patrick Berg (53099570) to Rosenborg BK on 18/12/2027 | Joins 18 Dec 2027, then Undone | Still a free agent | "Transfer arranged, joining Rosenborg on 18/12/2027"; after Undo the badge still shows; gone after Continue (Rechecks below) |
| Future transfer, Hugo González (67295025) to Getafe on 13/12/2027 | Joins 13 Dec 2027 | Still a free agent | Getafe on 13 Dec, FM's contract to 30/6/2031 (Rechecks below) |
| Officials: Michael Oliver (103994) CA 180 -> 170, reputation 8,388 -> 8,600 | "2 changes applied" | CA/PA 170/180, rep 8600 | Still 170 / 180 after Continue; FM's search has no officials (Rechecks below) |
| End loan, Mikel Merino (67211760), Arsenal loan at Real Hispalis with a £22.5M mandatory future fee | "FM didn't make the change", nothing logged | Real Hispalis, own contract £77,000 to 2030-06-30, no loan | News: Real Hispalis sign Merino for £22,500,000. **Failed**: fixed in #30 |
| Undo of the loan FM Lens started, Nwaneri | Undone | Arsenal, his own contract, no loan, at once | Arsenal, no loan after Continue (Rechecks below) |

Findings so far:

- The Sign and Loan dialog buttons and the Officials Apply button did not
  respond to synthetic mouse clicks or to Return and Space on the focused
  button; Tab then Return worked for Sign and Loan, and Cmd+S worked for Apply.
  Not yet known whether a real click has the same problem.
- End loan on a loan with a mandatory future fee has the game complete the
  transfer: `end_contract` runs the loan's fee, as the daily loan expiry does.
  The loan contract keeps the fee at +0xC0 (0xFFFFFFFF for none): White
  58,000,000 (his option to buy), another Arsenal loan 50,747,118,
  Harriman-Annous none. Which bit marks a fee mandatory is not mapped, so
  FM Lens now refuses End loan on every loan with a future fee and shows the
  fee in the Loan group (#30). End loan on a loan without one is still to test.
- FM's Go on holiday button did not respond to single, double or slow clicks,
  so the session stopped at 11 Dec 2027 without pressing Continue. Nothing was
  saved after the edits.

Still to check in FM, after Continue past 13 Dec 2027: Rice has no injury;
Quintero's permit shows, then revoke it; Keitel's contract reads 30/06/2029
and £5,000; Berg's arranged-transfer badge is gone; González joined Getafe
with FM's contract; Oliver's official screen; Nwaneri back at Arsenal. Then
End loan on a loan without a future fee, work permits (#20), competitions and
awards (#21) and the earlier items of the November batch's screen checklist.

### Rechecks and the rest of section 4 (5 November 2026, evening)

Same copy, FM Lens built from each branch with `npm run release` (the
unbundled binary, which leaves the installed bridge alone; its hash was
unchanged throughout). The copy was saved once (22:11), FM restarted from
Steam and the copy reloaded, then FM went on holiday from 11 to 14 Dec 2027
(Arsenal 2-1 Tottenham was played on the way).

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Max tactics (#32), Tottenham (AI) | "44 changes made", then Undone | Every entry for Spurs' tactic 10000; after Undo byte-identical to before | - |
| Max tactics (#32), Arsenal (human) | "28 changes made", Undone, pressed again | Same; Undo byte-identical; after save, quit and reload still 10000 | Tactical Effectiveness: tactic 1's eight pies full only after reload; tactics 2 and 3 full at once |
| Rice's injury, after Continue | - | No injury | Fitness Excellent, no injury |
| Keitel's signing with terms | - | £5,000 to 2029-06-30 | Mainz 05, contract to 30/6/2029 (wage shown as a scouting range, £2.7K-£5K) |
| Berg's cancelled future transfer | - | Free agent | Free agent, no arranged-transfer badge |
| González's future transfer, 13 Dec | - | Getafe | Getafe, FM's contract to 30/6/2031 |
| Nwaneri's started loan, undone | - | Arsenal, no loan | Arsenal, no loan |
| Quintero's work permit, then Revoke | Granted -> Not granted | Not granted | After the revoke FM still showed an ESC slot until 10/12/2028; after a one-day holiday it shows "Active work permit, Until 30/6/2032". **Open**: FM keeps a permit the revoke does not clear |
| Work permits (#20), Sichenje and Rijks | Granted 3 Feb 2027 / 28 Jan 2027 | Same | FM shows permits only for your own club's players |
| End loan, no future fee, Harriman-Annous | Logged | Back at his parent club, no loan | Back at his parent club |
| Undo of End loan, Rafael Pinto Pedrosa (first build) | Undone | Loan back, but from today, borrower pays £0, and loan listed true | Fixed in #33 |
| Undo of End loan, #33 build: Yang Min-Hyeok and Pedrosa | Undone | Probe output identical to before End loan, including loan start, £17,280 / £17,242 and loan listed false | - |
| Competitions (#21), Premier League | Overview | - | Matches |
| Awards (#21), World Golden Ball | Two identical rows | Period 6, women flag +0x8A 1 on one | FM: "Next Award Period: 26/10/2027 - 25/10/2028"; women's awards in green. Fixed in #34 (Women tag, period names) |
| Officials, Michael Oliver | 170 / 180, rep 8,600 | Same | Not reachable: FM's search has no officials |
| Staff licence labels (#17) | Labels 1-8 | Byte +0x204 | FM's Coaching tab: 1 Continental Pro, 2 Continental A, 3 Continental B, 4 Continental C, 5 National A, 7 National C, 0 and 8 none; 6 (National B) by the ladder, no sample; a negative value is the level held while studying for the next. Fixed in #35 |
| Squad status labels | 1-5 named, 4 "Rotation player" | Codes from contract +0x54 | Contract page header for a holder of each code: 4 Squad Player, 7 Fringe Player, 9 and 21 Emergency Backup, 10 Breakthrough Prospect, 11 Future Prospect, 13 Youngster, 15 First-Choice Goalkeeper, 16 Cup Goalkeeper, 17 Domestic Cup Goalkeeper, 20 Backup, 22 Surplus to Requirements; 14 needs scouting for every holder. Fixed in #36 |
| Language levels (#15) | 10 "Native" | Gyokeres: Hungarian 5, English 10, Norwegian 8, Danish 8, Portuguese 1 | Personal > Overview: English, Norwegian, Danish Fluent, Hungarian Good, no Portuguese; 7-10 Fluent, 5 Good, 3-4 Basic, 1 left out (six players). Fixed in #37 |
| Clause names (#18) | FMRTE's names | `clauses UID` for 16 players | Contract page: most match; FM names 8 Sell On Fee Percentage, 13 Wage After Reaching Club League Games, 41 Seasonal Landmark Combined Goal and Assist Bonus, 55 Active Relegation Release Clause; FM does not list 63. Fixed in #38 |
| Wage budget, club finance +0x814 | Wage budget (spending) | Arsenal £5,376,891 p/w, total (+0x808) £6,503,366 | Finances > Wage Budget: "Spending Wage Budget £5,376,891 p/w", Total Wage Budget £6.5M; "Current wage total (incl. bonuses) / Budget" £5,376,891 / £6,503,366 |
| England (#16) | Association founded 1863, joined FIFA 1905, women joined FIFA 1972 | Same; reputation 6,000 men, 9,950 women | "FA Founded 1863" on both pages; "About England" says founded in 1905 (men) and 1972 (women), the FIFA years; reputation Continental and Worldwide |
| Tour (#12), Intel (#13) | - | - | Not run: the tour needs the desktop app's local storage cleared; Intel needs FM under Rosetta, not tried. Both run on 6 November (below) |

Findings:

- The Sign, Loan and Apply buttons and Go on holiday were never ignoring
  clicks: the click helper's mouse-up was sometimes lost, leaving the button
  held. A second release when the button still reads down fixed every case.
- FM caches its panels: an edited contract expiry, a tactic's pies or an
  arranged-transfer badge shows after a reload or the next day, not at once.
  FM Lens' own header date also stays at the connect date until Reload.
- Revoking a work permit clears FM Lens' and the probe's permit, but FM keeps
  showing a permit (the ESC slot, then an active permit to 30/6/2032 after a
  day). FM reads it from somewhere the revoke does not reach. Fixed in #39,
  checked on 6 November (below).
- FM's end of a loan can put the player on his parent club's loan list (it did
  for Pedrosa, not for Yang). #33 restores the flag with the loan.
- Award byte +0x8A is 1 for every women's award (3,902 awards read). Period
  codes: 4 at the end of the competition (884 awards), 5 each calendar year
  (216), 6 each year (23, World Golden Ball: 26 Oct to 25 Oct), 7 each round
  (31, "of the Round" awards), 9 (34: managers of the year, cup final players,
  club policy awards; not shown in FM's search, left unnamed).
- FM's transfer history keeps a line for each loan the game was asked to
  start, even after Undo: Nwaneri to Brentford (11 Dec), and the loans #33's
  Undo of End loan restarted (Pedrosa, Yang, 14 Dec).
- Harriman-Annous is on loan at Huddersfield again from 14 Dec 2027 with the
  borrower paying £0, the state the first build's Undo of End loan leaves
  (fixed in #33). The copy keeps it.
- FM shows a squad status, a contract's clauses and its bonuses only for
  players it has scouted; your own club's are always shown.

## Work permits, tour and Intel (6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy, reloaded at 11 Dec 2027. FM Lens built
from `main` at b8937bf (#30 to #39 merged) and installed in `~/Applications`.
Nothing was saved; FM was quit without saving after each part. The main
career's hash was checked before and after (OK both times).

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Tour (#12), local storage keys `fmlens.tour` and `fmlens.tour.exercise` cleared | Exercise starts at 1 of 5 on connect; open a row, Edit, change a value, Apply, Changes reach 5 of 5; Discard goes back to 3 of 5; the card sits bottom-left, clear of Apply; Done stores `fmlens.tour.exercise` | Quintero's crossing 5 -> 6 | - |
| Revoke (#39), Holger Quintero (2000521121), ESC slot since 11 Dec 2027 | ESC slot -> None | No permit record | Contract > Work Permit: "No Work Permit", re-apply immediately |
| The same, after Continue to 12 Dec (Arsenal 3-0 Tottenham, instant result) | - | Still no record: FM did not make a new one | Still "No Work Permit"; profile badge ESC -> Wp |
| Grant, Quintero | None -> Active | England: active | Same day: badge still Wp (cached). After Continue to 13 Dec: badge gone, Contract page "Work Permit: Active, until 30/6/2032" |
| Undo of a Grant, Quintero (earlier the same session) | Undone | No permit record | - |
| Revoke then Undo, Collins Sichenje (12092701), ESC slot since 3 Feb 2027 | Revoked, then "Undone" | No record, then ESC slot since 13 Dec 2027 | - |
| Intel (#13): FM under Rosetta with the bridge | Connects; Officials: Michael Oliver, 42, England, 8,600, 170 / 180, ID 103994 | Build profile "FM27 Steam build 26340721 (27.0.0, macOS, Intel)", game_plugin UUID `0981AB31-AC3B-3D93-944F-47FE4B59CD9E`; health 12 of 12 pass | Loads and plays the copy |
| Intel reads against arm64 | - | 1,166 officials, Oliver the same; `nation 765` identical apart from its address (4th, 1922.83 points, founded 1863, FIFA 1905); the human manager unsackable and registered at any time, person block shifted by 0x340, as on arm64; 445 planned retirements (arm64, two days later: 438) | - |
| Work permits on Intel | No Work permit tab | No permit line | - |

How FM ran under Rosetta, with Steam running and the arm64 FM quit:

```bash
arch -x86_64 -e DYLD_INSERT_LIBRARIES="$HOME/Library/Application Support/FM27Scout/libfmlens_bridge.dylib" -e SteamAppId=4530370 -e SteamGameId=4530370 "$HOME/Library/Application Support/Steam/steamapps/common/Football Manager 27/fm.app/Contents/MacOS/Football Manager 27"
```

`vmmap` showed the Rosetta runtime and the bridge's translated x86_64 slice.
Steam's own launch (`fmlens-launch`) still starts the arm64 half, and its
launch options were not changed.

Findings:

- Revoke now clears FM's permit (fixed in #39): FM's own page and badge follow
  after a day, and FM does not make the record again.
- Undo of a revoked ESC slot gives the slot back dated the day of the undo, not
  its first date (Sichenje: 3 Feb 2027 -> 13 Dec 2027). The game's call dates
  a new slot today.
- The Changes view writes a revoked ESC slot as "Active -> None": the change
  text knows only whether a permit exists.
- Reload, or connecting to a restarted FM, clears the session's Changes list,
  so its Undo buttons are gone. Fixed in #44, not yet checked in FM.
- The Intel profile has no `transfer_manager` and no permit calls, so FM Lens
  reads no work permits on Intel and hides the tab. Writes were not tried on
  Intel. Fixed in #41: grant, revoke and both undos checked under Rosetta.
- Ronaldo's and Benzema's planned retirements (30 June 2027) are not on this
  copy on either architecture: its date is past them.

## ESC slot wording and Undo (#42, 6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy at 11 Dec 2027, FM arm64 started
directly with the bridge from `main` at 3751ccb (#40 to #42 merged). FM Lens
from the same commit (`tauri build --no-bundle`). Nothing was saved; FM was
quit without saving. The main career's hash was checked before and after (OK
both times).

| Check | FM Lens | Probe |
|---|---|---|
| Revoke, Collins Sichenje (12092701), ESC slot since 3 Feb 2027 | Work permit: None. Changes: "ESC slot since 3 Feb 2027 -> None" | No permit record |
| Undo of that Revoke | "Undone" | ESC slot since 2027-02-03 |
| Revoke, Gabriel (19242094), a work permit | Changes: "Active -> None" | No permit record |
| Undo of that Revoke | "Undone" | England: active |

Both findings of the morning session about ESC slots are fixed: Changes names
the slot and its date, and Undo gives the slot back with its first date.

## Round 1: nations, likes, languages, future transfers (6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy, from 11 to 15 Dec 2027 (two holidays
of 3 and 1 days, the assistant playing Spurs and Liverpool). FM Lens built from
`feat/cancel-future-transfer` (#46 to #49 and #51 stacked). Nothing was saved;
FM was quit without saving. The main career's hash was checked before and after
(OK both times) and the copy's file time is unchanged.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| England FIFA points 1,922.83 -> 1,950.50 | Applied; Undo "Undone" | 1950.50 after the holidays; 1922.83 after Undo | Ranking 4th on both pages; FM does not show points |
| England game importance 1 -> 3, attendance 15 -> 12 | Applied; attendance 18 refused (most 16); Undo "Undone" | Not printed | Not shown by FM |
| Saka, Timber 10 -> 45 -> 70 | Saved; Undo of both "Undone" | 45, 70, then 10 | Favoured Personnel lists only the strongest: manager (98) and Konsa (60) at 45; at 70 Timber appears between them after a day |
| Saka, remove Gilberto Mora (18) | Removed; Undo "Undone" | 6 entries, then 7 with Mora 18 | Mora (18) was never in FM's short list |
| Human manager, Arsenal 100 -> 80 | Saved; Undo "Undone" | 1 entry | Favourite club Arsenal |
| Saliba, remove Arabic (6) | Removed; Undo "Undone" | English 10, then Arabic 6, English 10 | Personal: "French (Fluent), English (Fluent)" after a day, no Arabic |
| Human manager, English 10 -> 7 | Saved | 7, then 10 after the holiday | "English (Fluent)" (7 and 10 both read Fluent) |
| Berg (53099570), free agent, signed for Arsenal joining 28 Dec 2027 | Future transfer: Arsenal, 28 Dec 2027; Cancel transfer button | Still a free agent | "Transfer arranged, joining Arsenal on 28/12/2027" |
| Cancel transfer on Berg | Section and button gone; Changes row with "-" | Free agent, no contract | Same day: badge still shown (cached). News "Patrick Berg deal falls through", Move Cancelled. After the holiday: Trn badge gone |
| Undo of Berg's signing after the cancel | "The transfer is no longer waiting for its day: FM has made it or cancelled it" | - | - |
| Reload after the holidays (#44) | Date 14 Dec 2027; all 10 changes and their Undo buttons kept | - | - |

Findings:

- FM sets the human manager's English back to 10 within three days. It looks
  like a nation's own language is kept at 10 (Saliba's French is not in his
  list at all, yet FM shows it). Undo then refused with "The game has changed
  the memory at 0x... since; reload and try again", although the value already
  equals the undo target. Undo should accept that, and the message should not
  show an address.
- The 5 November badge question is settled: FM's profile keeps the badge until
  the next day, then drops it.

Not checked: a club-to-club or loan deal agreed for a later day, both clubs'
budgets, a save and reload, the women's nation fields, and FIFA points changing
FM's ranking at its next ranking date.

## Round 2: Undo of restored values, club deal cancel, languages (6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy, from 11 to 18 Dec 2027 (holidays of 3
and 4 days, offers rejected). FM Lens built from `main` at 875a101 (#46 to #53)
and installed as the universal release app. Nothing was saved; FM was quit
without saving. The main career's hash was checked before and after (OK both
times) and the copy's file time is unchanged.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| #52 Min/Max hints in the installed app | Saliba in edit mode: "Min: 1 Max: 20" over the attributes, "Min: 1 Max: 200" under CA and PA, "Min: 140 Max: 220" under height; "Min: 1 Max: 10" in the Languages dialog | - | - |
| Saliba (Arsenal, France), English 10 -> 7 | Saved | 7; 10 after 3 days | - |
| Akanji (Inter, Switzerland), French 5 -> 3, Italian 10 -> 7, English 10 -> 7 | Saved | 3, 7, 7 after 3 days; 3, 10, 7 after 7 days | - |
| Human manager (Arsenal, Nigeria), English 10 -> 7 | Saved | 7 after 7 days | - |
| #53 Undo of Saliba's English and Akanji's Italian, already 10 again | "Undone" for both | Unchanged at 10 | - |
| Undo of Akanji's French and English and the manager's English | "Undone" | 5, 10 and 10 | - |
| #51 Iñaki Peña (67221484), Panathinaikos -> Barcelona on 2 Jan 2028 | Future transfer: Barcelona, 2 Jan 2028; Cancel transfer | 54 deals listed (`future-transfers`), then 53 without his | After 3 days: contracted to Panathinaikos, no offers, transfer status not set |
| Barcelona's money around the cancel | - | Transfer budget 87,411,534 -> 92,222,112 at once; balance 98.0M -> 94.8M over 3 days (wages) | - |
| Local language marks (after the fix, a fresh load) | - | Saliba English, Akanji Italian (not French), Trossard and Ndidi Turkish, Doku English, the manager English; Toronto FC: English, not French; AS Monaco: French; Dinamo Zagreb: Serbian and Bosnian, not English (55%) | - |

Findings:

- FM raises a lowered main language of the country a person's club is in
  back to 10: Saliba's English within 3 days, Akanji's Italian within 7. The
  languages of his nation but not of his club's country (Akanji's French) and
  others (Akanji's English in Italy) keep the level set. The manager's English
  stayed at 7 for 7 days, though in Round 1 it went back within 3, so FM does
  this on its own schedule, not on a set day. FM Lens now marks such a language
  in the Languages dialog.
- Undo of a change FM has already put back reports "Undone" without writing.
- Cancelling a club-to-club deal through the game leaves the player at his club
  on his contract; the buying club's transfer budget rose by 4.8M at once.

## Six features: injuries, formations, style, rules, promises, manager move (6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy, from 11 to 12 Dec 2027 (a holiday of 1
day, the assistant beating Spurs 2-0). FM Lens built from a local branch merging
#70, #73, #74, #76, #77 and #78 on `main`, rebuilt once with the #77 fix. Nothing
was saved; FM's process was ended without saving. The main career's hash was
checked before and after (OK both times) and the copy's file time is unchanged.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| #70 Gyökeres, injury days -> 14 | Saved; Undo "Undone"; saved again | Back 21 Dec 2027 | 11 Dec: "Expected to return in 12 days" (cached). 12 Dec: "in 10 days" |
| #70 João Pedro, remove his injury | Removed | No injury | 11 Dec: still "Inj" (cached). 12 Dec: no badge, fitness "Fair" |
| #70 Calafiori, not edited | Longest 2 days | - | "1 - 2 days" |
| #73 Preferred formation of 3 managers | 29, 28, 63 | Same | 4-2-3-1 DM AM Wide, 4-2-4 DM Wide, 5-2-2-1 DM AM |
| #73 Second formation of the same | 4, 64, 35 | Same | 4 and 64 both 4-4-2 2DM; 64 also 5-3-2 DM WB; 35 5-2-2-1 DM AM |
| #73 Glasner 63 / 35 -> 29 / 28 | Saved | 29 / 28 | 12 Dec: "4-2-3-1 DM AM Wide" and "5-2-2-1 DM AM" |
| #74 England style ratings | Depth 7, directness 14, flamboyancy 5, flexibility 6, free roles 6, marking 6, offside 15, pressing 18, sitting back 10, tempo 17, playmaker 7, width 15 | Same | Not shown by FM |
| #74 England depth 7 -> 12 | Saved | 12 | Not shown by FM |
| #76 Premier League, yellow cards for a fine | 6 | - | "£25,000 fine if 6 or more yellow cards received in one match" |
| #76 Premier League, other rules | Extended stoppage Yes, medal games 5, stadium 5,000 / 5,000, grass Yes, undersoil heating Yes | - | Not on FM's rules page. FM's 5 subs, 9 named and squad of 25 are not in FM Lens |
| #77 Promises, as opened | Gyökeres: promise 7, due 31 Jan 2028. Nico Paz: none | Nico Paz's list: 3 records | Promises page: only Nico Paz, playing time, 44 days |
| #77 After the fix (9ec665e) | Nico Paz: promise 1, made 24 Nov 2027, due 23 Jan 2028. Gyökeres: none | - | Same promise |
| #77 Close Nico Paz's promise | "Ended 11 Dec 2027" | Closed, status 1, ends 11 Dec | 11 Dec: "44 days" (cached). 12 Dec: "Completed", "Succeeded" |
| #77 Undo of the close | "Undone" | Open, status 0, due 23 Jan 2028 | - |
| #78 Human manager, Arsenal -> Nottingham Forest | Dialog: "Oliver Glasner loses his job". Header and profile: Nottingham Forest | Manager of Nottingham Forest; Glasner no job | At once: FM's news of the move to Nott'm Forest, "Welcome to Nott'm Forest!", Forest's portal |

Findings:

- #77: a player's promise list also holds promises he made, which point at
  someone else (category 0, id 16, the manager as the person promised). One such
  record made the reader drop his whole list. The 17 promise 7 records of 4 Aug
  2027 (topic 1998, category 0) are a squad-wide set FM's Promises page does not
  list. The reader now keeps only records that point back at him and have a
  category, which matched FM's page for Arsenal. A close counts as kept in FM.
- #73: the preferred byte is right: FM took 29 after a day. The second byte is
  not FM's second formation: 28 did not show, and FM listed his old preferred
  (63) second. FM Lens also shows formation ids, not names.
- FM's "in N days" counts the day itself: 21 Dec from 12 Dec reads 10 days, and
  23 Jan from 11 Dec reads 44.
- `fmlens-probe injuries 602` stops at Gabriel with an invalid address;
  `heal UID` reads each player.

Not checked: a day after the manager move, a save and reload, moving the human
manager to a women's team (the club picker lists them), and FM's own view of a
nation's style ratings.

## Formations in and out of possession (#73 reworked, 6 November 2026)

Same `FM Lens Batch 2026-11-05.fm` copy, from 11 to 12 Dec 2027 (a holiday of 1
day). FM Lens built from `feat/staff-formations` (f44977e), which edits +0xDF and
+0xE3 instead of +0xDF and +0xE0. Nothing was saved; FM's process was ended
without saving. The hashes of the main career and the copy were checked before
and after (OK both times).

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Out of possession of 4 managers | - | Arteta 22, Simeone 22, Glasner 63, Gasperini 30 | Down-arrow line on 11 Dec (run above): 4-4-2 2DM, 4-4-2 2DM, 5-2-2-1 DM AM, 5-3-2 DM WB |
| Choices for Glasner's out of possession | 4, 7, 22, 27, 30, 32, 33, 35, 63, 64 | - | - |
| Glasner out of possession 63 -> 22 | Applied: "It shows in FM after you press Continue" | 63 / 22, same after the day | 12 Dec: up arrow "5-2-2-1 DM AM", down arrow "4-4-2 2DM" |

Findings:

- +0xE3 is the formation FM's profile shows without the ball, and an edit shows
  a day later with the in-possession line unchanged.
- 22 is 4-4-2 2DM and 30 is 5-3-2 DM WB.


## Automatic refresh without Continue (6 November 2026)

Implementation worktree: `Iamdejman/automatic-refresh`, based on main `97ca87a`
(version 0.5.5). The installed `/Applications/FM Lens.app` (0.5.4) was left
untouched. Earlier testing used an older development bundle; the observations
below are from the new 0.5.5 development bundle. Debug builds now refuse
self-update so an update cannot replace the binary under test.

Target: FM27 Steam 26340721, native ARM64, module UUID
`F4540355-2186-39CB-9119-C706A6A35346`. The game fingerprint and health checks
were reinspected. The disposable `FM Lens Refresh 2026-11-06.fm` was copied
from `FM Lens Batch 2026-11-05.fm` and explicitly loaded in FM. Initial game
time was 11 Dec 2027, 16:30. Saka UID 28122642, Finishing 16 (stored 80),
contract expiry 30 June 2032. Local diagnostics: `reports/automatic-refresh/`.

| Action | FM Lens / readback | FM, with Overview kept open |
|---|---|---|
| Apply Finishing 16 → 17 | Applied | Immediately 17 |
| Undo Finishing | Undone | Immediately 16 |
| Apply expiry 30 June → 2 July 2032 | Applied; probe confirmed 2 July | Header still 30/6/2032 |
| Undo expiry | Undone | Header 30/6/2032, baseline restored |

No Continue, day advancement, navigation, save or reload was used between
Apply/Undo and inspecting those results. The game stayed at 16:30 throughout.
This establishes an attribute-panel refresh, not persistence or universal
refresh coverage. The contract-header cache was unresolved in this first test;
the follow-up below resolves the tested expiry header. No new
save/reload persistence claim is made by this test. Both edits were undone.

Mechanism: successful mutations queue entity/UID pairs; the shared frontend
edit callback flushes them through a separate command, deduplicated per
entity. It resolves the current target and uses the existing known-build,
current-career and main-thread call guards. A refresh error is reported
separately from mutation success so the user is not invited to repeat an
already-applied action. The notifier is mapped only for the ARM64 profile;
unmapped profiles skip it. No simulation or Continue call is made.

Static trace: `GAME_UI` singleton at RVA `0x56D48B8`, vtable slot `+0xA0`,
function RVA `0x30B50`. The notifier consumes a DB IDENTITY, constructs
entity references via `0x6585E4`, then issues `rfui` through `0x2FB64` /
`0x2FC20` / `0x77DB60` to active views. Runtime RTTI and the notifier slot
are checked. Player/staff identity offsets use the mapped layout, including
shifts; club/nation use direct IDENTITY inheritance, officials their virtual
base. The contract object itself is not an IDENTITY and is never passed as one.

Checks passed: frontend production build; cargo fmt; workspace Clippy with
warnings denied; workspace tests; separate no-default-features memory tests;
separate app Clippy with warnings denied; native debug Tauri app build.
Native Apply/Undo interaction was exercised on the copied career as above.

Cleanup: FM exited through its Quit dialog without saving or advancing. The
development app was closed; the installed 0.5.4 app was left running. The main
career SHA-256 matched its recorded baseline afterward; the disposable career
was also byte-identical to its source copy. Installed bridge and
launcher files, including compatibility filenames, were restored atomically
from the installed app resources. Debug bundles now also skip automatic
replacement of installed helpers. Steam configuration was not changed.


## Contract-header refresh without Continue (6 November 2026)

Follow-up on `Iamdejman/automatic-refresh` (0.5.5 source baseline `97ca87a`).
The earlier entity-only notifier refreshed attributes but left the contract
header cached. This is resolved for the tested expiry header by additionally
requesting an unfiltered refresh of active views after contract field changes
and successful Undo. The normal entity notification remains in place.

Static trace: `GAME_UI` slot +0x1B8 / RVA `0x33788`, called after FM's
transfer editor action at `0x238C95C`, forwards to `0x77DCFC`. It sends
`rfui` with an empty entity-reference vector at `0x56D6318`. The existing
active-view dispatcher `0x2FC20` calls the same serializer `0x77DB60` with
the same default options at `0x56D6300`, obtaining and releasing the current
view references itself. FM Lens now calls this dispatcher with a synchronous
zeroed scratch vector (begin/end/capacity), null panel list and zero panel
count. Its vector representation was checked against constructor `0x43FE850`
and serializer `0x43FC8F4`. This avoids retaining an editor-dialog context or
simulating navigation. The new call is allowlisted only in the known ARM64
profile and passes the existing main-thread, writable-build and current-career
guards. A batch requests this full-view refresh only once when contract fields
changed. Refresh failure remains separate from mutation success.

Live target reinspected: PID 57696, FM27 Steam 26340721, ARM64, module UUID
`F4540355-2186-39CB-9119-C706A6A35346`. Health checks passed, including
contracts, teams, staff, clubs, nations and officials. The new bridge was
loaded using the local launcher while Steam was running; Steam configuration
and installed helpers were not changed. The native 0.5.5 test bundle was
selected by its full path.

Explicitly loaded `FM Lens Refresh 2026-11-06.fm` through FM's Load Game
dialog. Initial game time: 11 Dec 2027, 16:30. Opened Bukayo Saka's Overview
and left it there throughout the experiment. UID 28122642; probe baseline
expiry 2032-06-30, wage 310000/week, Finishing 16.

| Action in FM Lens | FM's already-open profile header | Game time |
|---|---|---|
| Baseline | 30/6/2032 | 11 Dec 2027, 16:30 |
| Apply expiry 30 June → 29 June 2032 | Immediately 29/6/2032 | Unchanged |
| Changes → Undo | Immediately 30/6/2032 | Unchanged |

Apply was reported at 23:19:38, Undo at 23:19:53 in FM Lens. No Continue,
FM navigation, save or reload occurred between these observations. The page
stayed on Saka, and no unrelated news or navigation was observed. His wage
header stayed £300K p/w (FM's rounded display of the unchanged 310000).
This verifies the expiry-header refresh on this build; it does not establish
all contract fields, staff headers, Intel behavior, or new persistence results.
The sole test change was undone, and FM exited through its Quit dialog without
saving. The test bundle was closed; the installed app remained running.

Local evidence and checks: `reports/automatic-refresh/contract-*`. The main
and disposable career hashes were recorded before the test and compared after
FM exited. Both were unchanged. Installed bridge resources also matched the
installed app after the test. Frontend build, native debug bundle, formatting,
workspace Clippy/tests and separate app Clippy are recorded in those logs.

## Refresh every successful update (follow-up to 0.5.7)

The common refresh command now asks FM to refresh active views once after any
queued successful edit or undo, in addition to notifying each changed entity.
This covers single edits, logged game actions, mass edits, template apply/undo
and Changes undo, which all feed the same queue. There is no Continue or
simulation call. The broad active-view call remains mapped only for the known
ARM64 build; on profiles without that mapping, the refresh API reports it as
unsupported and skips it.

The copied-career checks above establish immediate refresh for one player
attribute and one contract expiry header on ARM64. They were run before this
follow-up, and do not prove every view or game action refreshes correctly. This
follow-up passed the frontend production build, `cargo fmt --all --check`,
`cargo test --locked -p fmlens-core` (94 tests), the bridge build and a native
Tauri debug bundle build. A new copied-career interaction check could not be
run: Football Manager was closed and Steam's native UI was not exposed to the
computer-use session. No save or Steam setting was changed.

## Edits show without Continue (7 November 2026)

FM Lens 0.5.8 (installed app), FM27 Steam build 26340721, macOS ARM64. Two
copies: `Fm Lens Checks 2026-11-07` (Arsenal, 11 Dec 2027 16:30) and the
reloaded `FM Lens Validation 2026-11-04` (8 Dec 2027 11:00). Each check: apply
in FM Lens, switch to FM and look at the screen already open or one opened
after, with no Continue. The clock never moved. Nothing was saved after the
edits.

| Action | FM before | FM after Apply | After Undo |
|---|---|---|---|
| Lift bans (3) | Hincapié Sus | BPR, ban gone | Not undoable here (see below) |
| Heal all (3) | Gyökeres Inj | Injury flag gone | Same |
| Refresh all (61) | Hincapié Match fit, Kvaratskhelia Rst | Fully fit, Rst gone | Same |
| Inspire all (45) | Atmosphere Poor, support Average, 3 issues, Hincapié Content | Excellent, Very good, no issues, Delighted | Poor, Average, 3 issues, Slightly Happy |
| Max attributes (1,483) | Hincapié's attributes, personality Driven | All 20, Born Leader, CA stars up | Original values and Driven |
| Max cohesion (18) | Team Cohesion Very Good | Excellent | Very Good |
| Max tactics (29) | Effectiveness bars mixed, some amber | Bars further right, green | Back near the start; FM keeps some manager knowledge, as noted in the roadmap |
| Transfer budget, Arsenal | £1.04M (portal tile) | £5M | £1.04M |
| Work permit revoke, Gilberto Mora | Active work permit | No Work Permit, re-apply immediately | - |
| Work permit grant, Mora | No Work Permit | Active work permit, until 30/6/2032 | - |
| Clubs Mass edit, transfer budget (Arsenal of 12 clubs) | £1.04M | £7M | £1.04M (Undo this mass edit) |
| Close promise, Nico Paz (playing time, due 23 Jan 2028) | Squad > Dynamics > Promises: 47 days, Acceptable | Pending Outcome, Succeeded | 47 days, Acceptable |
| Staff formation in possession, Albert Stuivenberg | 4-2-3-1 DM AM Wide (29) | 4-4-2 Diamond Narrow (7) | 4-2-3-1 DM AM Wide |

Max cohesion and permit grant needed a Continue before 0.5.8; with the refresh
after every update both now show at once. Max tactics and Max cohesion gave
"No changes made" on the first copy, which earlier tests had already maxed.

Changes from before a save was loaded are listed as "Earlier game" with no
Undo, for the group and for each row. The refusal inside the editor after a
career change (#95) is covered by its unit test; there is no way to reach it
from the interface.

The formation check also names three of FM's ids: 4 is 4-3-3 DM Wide, 7 is
4-4-2 Diamond Narrow and 29 is 4-2-3-1 DM AM Wide. In the 11 other clubs of
that mass edit FM Lens left the transfer budget alone, saying FM's record for
it is missing or looks wrong.

## Refresh on Intel under Rosetta (#107, 7 November 2026)

FM27 Steam build 26340721 run as x86_64 under Rosetta, with the release bridge
and FM Lens built from #107. Copy: `FM Lens Batch 2026-11-05` (Arsenal, 11 Dec
2027 16:30). Declan Rice's profile stayed open in FM; each check was read from
it with no Continue, and the clock never moved.

| Action | FM before | FM after Apply | After Undo |
|---|---|---|---|
| Finishing, Declan Rice | 11 | 15, with the change arrow | 11 |
| Contract end, Rice | £350K p/w 30/6/2030 | 30/6/2031 | 30/6/2030 |

FM was quit without saving. The main career and the copy's hashes were checked
before and after (OK). `FM Lens Validation 2026-11-04` was loaded once by
mistake on the way, not edited or saved; its hash is unchanged.


## Replace a like or dislike (7 November 2026)

FM27 Steam build 26340721 ARM64, with the bridge and FM Lens built from
`feat/preference-target`. Copy: `FM Lens Pref 2026-11-07` (a copy of `FM Lens
Batch 2026-11-05`; Arsenal, 11 Dec 2027 16:30). Continue was never pressed.

| Action | FM Lens | FM |
|---|---|---|
| Your favourite club, Arsenal -> Chelsea | Saved, in Changes | My Profile: "Favourite Club Chelsea" at once |
| Saka, Ezri Konsa (60) -> Declan Rice | Saved | Favoured Personnel: Declan Rice, Reason "Team-mates" |
| Saka, the human manager (98) -> Albert Stuivenberg | Saved | Stuivenberg, Reason "Manager", the old entry's reason |
| Undo of the Stuivenberg change | "Undone" | The human manager back, Reason "Manager" |
| Save in FM, quit, relaunch, load the copy | Probe: Saka favours Declan Rice (60) and the human manager (98); no Konsa or Stuivenberg | Your profile: "Favourite Club Chelsea" |

FM keeps the Reason with the entry: Replace changes who a like points at, not
why. The copy was saved once on purpose for the reload; FM was then quit without
saving. The main career and `FM Lens Batch 2026-11-05` hashes were checked
before and after (OK).

## Helper compatibility across FM Lens updates (7 November 2026)

Local branch: `Iamdejman/helper-update-compatibility`, based on `9bda48c` (0.5.10).
This changes connection compatibility and optional refresh behavior, not field
layouts or the game-memory write guard. No game process was running during
validation. The installed FM Lens app, installed helper, Steam configuration
and careers were left alone.

The task-port request and game-call wire formats are unchanged. A new read-only
capability request reports the helper's loaded game-plugin UUID, allowed
functions, program limits and indirect-result support. The app caches successful
discovery for that opened process and intersects it with its own build profile;
it does not expand either allowlist. Game-action availability uses that
intersection, and the complete program is checked again before dispatch. Errors
during discovery are reported or leave game actions unavailable, and can be
retried; they are not treated as an earlier helper.

Earlier helpers drop the unknown request, producing the kernel's send-once
notice. FM Lens then retains their original call protocol and their own
allowlist checks. An explicitly unsupported call with zero executed steps gets
a separate error instead of a blanket restart instruction. Only automatic
screen refresh treats that error as an optional operation: it skips and remembers
the refused function for that Session, independently of the other refresh
function. Timeouts, wrong-build replies, partial execution, malformed replies,
missing helpers, read-only handles and career/value guards are not swallowed.
An old helper may leave FM's displayed value cached until FM refreshes it.
Actions requiring functions absent from an old helper remain unsupported; for
helpers predating discovery, that is established by their refusal when asked.
The staged helper loads on the next normal FM launch.

Native Mach IPC regression tests exercise an earlier helper dropping discovery,
then accepting a call, refusing another and accepting the next, without restart
or replay. Other tests cover discovery without any CALL message, function and
UUID mismatches, program limits, malformed replies, optional refresh caching,
preserved refresh errors, preflight before sending, and read-only refusal.
The new helper also refuses discovery by another user and advertises no calls
without a known game plugin.

Checks: frontend production build (the existing large-chunk warning remains),
formatting, workspace Clippy with warnings denied, workspace tests, separate
no-default-features memory tests, separate app Clippy with warnings denied,
probe/bridge build, Intel bridge compile check and native Tauri debug app bundle.
Logs are local under `reports/helper-update-*.log`; the bundle is
`target/debug/bundle/macos/FM Lens.app`, signed ad hoc, not installed or released.

Verified live on 8 November 2026 (see "Live check: update and relaunch with FM
open" below): an actual 0.6.1 to 0.6.2 update and relaunch with FM kept open,
then reads and one bounded Apply/Undo through the helper FM had already loaded,
which answers discovery, on ARM64. Still unverified live: a copied-career
Apply/Undo using an older helper, an unavailable optional refresh (the loaded
helper supports refresh, so that path could not be reached; the native tests
above cover it), and discovery on Intel. Do not restart the user's main career
to test compatibility.

Release integration for 0.6.0 incorporates main through `ac0441e`. It removes
0.5.11's file-timestamp-based restart lock from Session, connection responses,
compatibility notices, reports and sample data; helper discovery replaces that
blanket lock. Unknown-build, health and current-career guards remain in force.

## Live check: UI smoke pass and future transfers (7 November 2026)

FM27 Steam build 26340721 ARM64. FM Lens 0.6.0 built from
`fix/squad-unhappy-count` (#136), on `main` at 0ea16e7 (#127 to #134). Copy:
`FM Lens Live 2026-11-07` (Arsenal, 11 Dec 2027 16:30). Continue was never
pressed. The copy was saved once on purpose, for the save and reload; FM was
then quit without saving. The main career's hash was checked before and after
(OK).

UI smoke pass:

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| What's new, Connect, Reload | 0.6.0 notes once; Connect; Reload reconnects after FM loads a save | - | - |
| Players: list, Saka's tabs, Edit | All render; Edit shows the Min/Max hints | - | - |
| Staff: list, Arteta's profile | Render; four jobs show as "Job 8", "Job 10", "Job 38" and "Job 66" | - | - |
| Clubs: Arsenal's overview and squad | Render; a fourth squad tab is "Team 4"; Jaded. shows raw values, some negative (-14, -48) | - | - |
| Lists: competitions, nations, officials; Changes | Render | - | - |
| Saka's Mood | Unhappiness "Reason 570, Internal, since 7 Dec 2027": the reason has no name | - | - |
| Squad Remove unhappiness, before #136 | Off with no count, though Saka has a concern | - | - |
| The same with #136 | 12 players; pressing it made 17 changes and turned it off | - | - |

Future transfers:

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| A loan agreed for a later day | - | 54 dated deals, all `FULL_TRANSFER_OFFER`; no loan to test | - |
| Emiliano Martínez (14020367), Chelsea -> Galatasaray on 31 Dec 2027, offer 134: cancel | Cancel transfer, confirmed; the button goes | 53 deals, not his | Profile: the transfer-arranged badge gone, transfer listed left |
| Chelsea's money around the cancel | - | Transfer budget 68,095,855 -> 60,146,760 at once; balance 219,763,571 unchanged | - |
| FM's news of the cancel | - | - | No news item or message |
| Rodrigo Piñeiro (78085122), free agent, to ATG on 5 Jan 2028 (offer 246): Sign for Danubio, joins 20 Jan 2028 | Signed; one Cancel transfer | One deal: Danubio, 20 Jan 2028, offer 381; ATG's gone | - |
| Save in FM, load the copy again | Reload: connected, 11 Dec 2027; Piñeiro still has Cancel transfer | 53 deals; no Martínez; Piñeiro to Danubio only; Chelsea 60,146,760 | Martínez: transfer listed only |

Findings:

- Remove unhappiness on the squad screen never turned on: the squad rows left
  out the unhappy flag. Fixed in #136 and checked above.
- Still shown raw: staff jobs 8, 10, 38 and 66, unhappiness reason 570, the
  fourth squad tab and jadedness. Named in the next section.
- The selling club's transfer budget fell by 7,949,095 when the deal was
  cancelled; in Round 2 the buying club's rose. FM seems to move transfer
  budgets when it agrees a deal, and the cancel reverses that. The fee was not
  read, so this is not confirmed.
- FM gives no news of a cancelled club deal.
- Signing a player for a later day replaces his pending deal with no warning in
  the Sign dialog. Now warned; see "Sign dialog: a pending deal".
- The Sign dialog's empty Contract end shows today's real date, not the game's,
  as its placeholder. Now blank; same section.

## Windows reads (7 November 2026)

FM27 Steam build 26340721 on Windows Server 2022 (an AWS g4dn.xlarge), with
`fmlens-probe` built from `feat/windows-offsets`. Save: a new Arsenal career at
2 November 2026. Reads only; nothing was written to the game.

| Read | Result |
|---|---|
| Officials | 1,061; Hyun-Chul Moon first, CA/PA 200/200 |
| Competitions, awards, kinds of injury | 8,084 (721 women's), 3,902 and 136 |
| Competition rules | The Premier League's 52 rules, from both copies |
| Nation | England: ENG, London, FIFA ranking 4 (1,922.83 points), Thomas Tuchel |
| Club relations, links, league, nation | Arsenal: Tottenham 100, Man Utd 90; Boreham Wood; England |
| Staff likes, licence, formations | Arteta 12 and Guardiola 22 likes, both Continental Pro |
| Team manager | Arsenal's senior team points at your manager |
| Work permits, future transfers, loans | Gabriel's England permit active; 34 future transfers; 1,343 loans |
| Languages | Odegaard and Arteta as on macOS; Gabriel French and Croatian |
| Cohesion | Arsenal's players: Gabriel and Saka 100, Rice 62 |

Future transfers and work permits first read none: MSVC vtables keep no offset
to the player's identity block, so Windows now takes it from the layout. Still
off on Windows: promises (none in this save to read), tactics, the human
manager's flags, the game's own actions and the editor. These need the Windows
bridge and its call RVAs. See the next section for the game's own actions.

## Windows game actions (7 November 2026)

Same machine and build, with the Windows bridge from `feat/windows-bridge`. Save:
the Arsenal career at 13 July 2026, run by a test harness that calls the same
`Session` methods as the app. Every action was undone or reversed in the same run,
and the career was never saved: the save file's SHA-256 stayed
`AF20CBAC…2CB747E5` throughout. FM kept responding and showed no error after each.

| Action | Result |
|---|---|
| Refresh views and one player | Both ran |
| Injury | An injury added to Gabriel, then healed |
| Work permit | Gabriel's England permit revoked, then restored |
| Loan | Gabriel loaned to Brentford for 60 days, then the loan ended early |
| Free agent | A free agent signed for Brentford to 30 June 2030, then released |
| Future transfer | Agreed and listed; cancelled one, then all |
| Transfer | Dwayne Mason, Brentford to Fulham and back |
| Tactics | Arsenal's 25 players raised from 50 to 100, then undone |
| Manager move | Your manager to Brentford and back |

The first free-agent signing stopped the game with an access violation in the
signing function: on Windows its second argument is the player's
`ACTUAL_PERSON`, 0x28 into the person block, not the block's start as on macOS.
The layout now names that offset (`actual_person`) for players and staff.
Moving your manager back leaves the manager it displaced without a job, as in
the game.

## Raw values named (7 November 2026)

FM27 Steam build 26340721 ARM64. FM Lens 0.6.0 built from
`fix/raw-value-labels`, on `main` at 4bd8f95 (#137). Same copy as above
(Arsenal, 11 Dec 2027). Continue was never pressed and the copy was not saved.

Each name is FM's own, read from the staff or player screen of a holder:

| Value | Holder in the probe | FM shows | FM Lens now |
|---|---|---|---|
| Job 8 | David Hopkinson (Newcastle), Billy Hogan (Liverpool) | Managing Director | Managing Director |
| Job 10 | Ross Wilson (Newcastle), Julian Ward (Liverpool) | Director of Football | Director of Football |
| Job 20 | Albert Stuivenberg, Raúl Valbuena (Arsenal) | Assistant Manager, on the Club overview's staff list | Assistant Manager, was Assistant Coach |
| Job 24 | Maria Begoña Santiago Ramos (Estoril Praia), 3 holders | General Manager | General Manager |
| Job 38 | Adem Hallard (Newcastle) | Chief Doctor | Chief Doctor |
| Job 46 | Max Thompson (Liverpool) | Doctor | Doctor |
| Job 62 | Thomas Coffield (Newcastle) | Head Performance Analyst | Head Performance Analyst |
| Job 66 | John Henry (Liverpool) | Owner | Owner |
| Unhappiness reason 570 | Saka, his only concern | Worried about the poor dressing room atmosphere | The same, Internal, since 7 Dec 2027 |
| Team kind 22 | Arsenal's fourth team, no players | Youth Candidates | Youth Candidates tab |

Kind 22 is the only one of its kind among the teams of the top 400 clubs, at
the human club; FM has no other extra team view.

Jadedness (`+0x252`, -500 fully rested). FM's Fitness card:

| Player | Stored | Energy | FM shows |
|---|---|---|---|
| Piero Hincapié | 302 | - | Match fit |
| Kylian Mbappé | 397 | - | Tired after last match |
| Kalvin André | 400 | - | Match fit |
| Khvicha Kvaratskhelia | 401 | 8,994 | A little jaded and could do with a rest (Rst) |
| Bukayo Saka | 404 | 9,007 | Match fit but starting to get jaded |

So a player is jaded above 400. FM's wording past that line seems to depend on
energy too, so FM Lens shows only "Jaded" or "-", with the stored value on
hover.

| Check | FM Lens |
|---|---|
| Staff list | The seven jobs show their names; no "Job N" left |
| Arsenal's squad tabs | First team, U21, U18, Youth Candidates |
| Arsenal's Jaded. column | Saka, Rice and Kvaratskhelia "Jaded", the rest "-" |
| Saka's Mood | "Worried about the poor dressing room atmosphere, Internal, since 7 Dec 2027" |
| Saka's Medical | Jadedness "Jaded"; Edit shows 404 with Min -500, Max 1,000 |

Unknown jobs, reasons and team kinds still show their number.

## Sign dialog: a pending deal (7 November 2026)

FM27 Steam build 26340721 ARM64. FM Lens 0.6.0 built from
`feat/sign-replace-warning`, on `main` at a1364ef (#130). Same copy as the live
check (Arsenal, 11 Dec 2027). Continue was never pressed and the copy was not
saved.

| Check | FM Lens | Probe |
|---|---|---|
| Jonathan Silva (14026625), free agent, to Negeri Sembilan on 26 Dec 2027: Sign for Danubio, joining today | Signed; Danubio, contract to 31 Dec 2028 | 54 -> 53 deals; his is gone |
| Hugo González (67295025), free agent, to Getafe on 13 Dec 2027: open Sign, pick Danubio | "Replaces his move to Getafe on 13 Dec 2027" above the plan | - |
| The same dialog's empty Contract end | Blank (before: 07/11/2026, the real date). Focused, WebKit shows its date fields and picker | - |

Signing replaces a pending deal whether he joins today or on a later day, so
the line shows for any signing of a player who has one.

## Windows edits (7 November 2026)

FM27 Steam build 26340721 on Windows Server 2022 (the AWS g4dn.xlarge). FM Lens
0.6.0 built on the box from `fix/windows-icon` (#143, on `main` at 4a91fb7), the
app itself, not a test harness. Save: the main Arsenal test career, at 13 July
2026. Continue was never pressed and the career was never saved: the save
file's SHA-256 stayed `AF20CBAC…2CB747E5`, and FM kept responding after every
step.

| Edit | Result | Undo |
|---|---|---|
| Attributes and ability, Gabriel (19242094) | Finishing 8 -> 15, CA 174 -> 180, PA 176 -> 185; FM's profile showed Finishing 15 | Changes |
| Contract, Gabriel | Wage £190,000 -> £250,000 p/w, expiry 30 Jun 2029 -> 2031; FM's header showed both | Changes |
| Mass edit, two players named Timber | CA set to 150: 2 changes | "Undo this mass edit" |
| Clone & templates | Saka copied onto Quinten Timber (37060952): 65 changes. Saka saved as a template (142 fields) | Changes |
| Freeze money, Arsenal (602) | `frozen.json` held club 602; off cleared it. Holding the balance needs time to pass, so it was not watched | Turned off |
| Squad: Heal | 3 changes | Changes |
| Squad: Refresh fitness | 54 changes; energy and sharpness 100% | Changes |
| Squad: Max morale | 24 changes; 20/20 | Changes |
| Squad: Max cohesion (experimental) | 18 changes. Four new signings skipped: "FM hasn't set his familiarity with this club yet" | Changes |
| Your manager (2002071616) | Unsackable No -> Yes; wage £281,250 -> £300,000 | Changes |

Changes then read "173 changes · 173 undone", and Gabriel's list row showed CA
174, PA 176 again.

Not run: Remove unhappiness and Lift bans (no Arsenal player was unhappy or
banned, so both were off), and saving, quitting and reloading an edited copy.
Max tactics is a game action, checked in "Windows game actions" above. What
Windows still lacks next to macOS is in `docs/internal/WINDOWS-PARITY-HANDOFF.md`.

## Windows installer, one copy at a time and self-update (7 November 2026)

Windows Server 2022 on the AWS g4dn.xlarge, signed in over RDP. FM was not running: none of this touches the game.

The installer was the `fm-lens-windows-installer` artifact of #147's Validate run (42413779944), FM Lens 0.6.1 with
the Windows updater (#146) and the one-copy guard (#147). Its zip matched the digest GitHub publishes for the
artifact (`sha256:05226e32…2b607cd8`), and `FM Lens_0.6.1_x64-setup.exe` had the same SHA-256 on the Mac and on the
box (`F85704E3…F1728ED4`). The update came from the published FM Lens 0.6.2 release.

| Check | Result |
|---|---|
| Silent install, `/S`, over SSH as Administrator | Exit 0. `FM Lens.exe` and `uninstall.exe` in `%LOCALAPPDATA%\FM Lens`, a Start menu entry, and FM Lens 0.6.1 in the user's installed apps. No administrator prompt |
| First run | The window opened on the connect screen with What's new for 0.6.1. `latest.json` (0.6.1) had no Windows entry yet, and the app showed no update notice or error |
| One copy at a time | With the window minimized, a second `FM Lens.exe` exited in 0.05 s with code 0. One FM Lens process remained, and its window was restored and in front |
| Update to the published 0.6.2 | With 0.6.2 published (#150), Settings, About, Check for Updates in the open 0.6.1 window downloaded it, and the colophon showed Relaunch to update. Relaunch closed FM Lens and started the installer the updater runs (`/P /R /UPDATE`) |
| Installer language on that update | The installer first asked for a language: the silent 0.6.1 install had stored none. After OK, FM Lens 0.6.2 opened 2 s later with What's new for 0.6.2. `FM Lens.exe` was 0.6.2, FM Lens 0.6.2 was the one entry in installed apps, one FM Lens process ran, and the desktop and Start menu shortcuts still opened it |
| Install by hand | After uninstalling and clearing the stored language, the published `FM-Lens-0.6.2-windows-x64-setup.exe` (SHA-256 `C2ACAC91…84927495`, the release's digest) asked for a language, then showed the welcome page, the folder (`%LOCALAPPDATA%\FM Lens`) and Finish with Run FM Lens and a desktop shortcut ticked. It stored the language |
| Update after an install by hand | The same installer run as the updater runs it asked nothing, and FM Lens reopened 2 s later |
| Installer art (#153) | The installer from #153's CI build (SHA-256 `D58A6409…FE813073`) showed the FM Lens icon in its title bar, page header and taskbar, and the FM Lens wordmark on its welcome and finish pages. FM Lens opened from Finish, with one entry in installed apps and one process |


## Frontend interaction CI (8 November 2026)

Branch `Iamdejman/frontend-interaction-ci`, based on main at `86c64b3`. Main already has a Windows runner with workspace Clippy/tests, writable-graph checks and an installer build. This follow-up adds `npm test` before the frontend build in both platform jobs. The test command type-checks its sources then runs Vitest/jsdom with React Testing Library and the preview's fixture command adapter; it never connects to FM.

Four interaction tests cover: every section shortcut isolated behind a modal plus Tab wrapping and Escape; an earlier search resolving after the latest search without replacing its rows; Keep editing and explicit Discard when navigation encounters pending values; and Settings saving an open snapshot, then reopening from it in a fresh module load. The modal test first failed for keys 7–9 on main, so this branch includes the shared shortcut definition already implemented and natively verified in `Iamdejman/modal-shortcut-isolation` (#149). This is the same narrow fix, not a new modal implementation.

Checks: all four tests and the production frontend build passed locally on macOS; the existing Vite chunk warning remains. Windows execution of the new tests requires the CI run and has not been claimed as a local Windows pass. No FM data was read or edited and no native UI was changed beyond that already verified shortcut fix. jsdom geometry/media shims are explicit in tests/setup.ts; these tests do not establish native rendering, performance, Windows bridge behaviour or edited-save persistence.


## Modal navigation shortcuts (7 November 2026)

Branch `Iamdejman/modal-shortcut-isolation`, based on main at `06963d9`. Section navigation and modal shortcut interception now share the same nine section keys, so shortcuts 7, 8 and 9 are intercepted along with 1 through 6. Added frontend regression checks for all nine keys on Mac and Windows modifier conventions, including modified/composing input and preservation of ordinary editing shortcuts; CI runs them with `npm test`.

Checks: both frontend shortcut tests, production frontend build and `git diff --check` passed. The existing large-chunk warning remains. Native verification then passed in the ad-hoc-signed Tauri debug app: connect sample data, open Lukas Kowalski, open Settings with Cmd+comma, press Cmd+1 through Cmd+9, observing Settings and its focus after each key. Escape returned to the same player profile; Cmd+9 then opened Changes normally. For this check only, the API adapter used the existing sample-data backend inside the native WKWebView; that temporary change was restored before committing. No FM process, career, game-memory write or installed app was involved. This verifies native keyboard/modal handling, not live-game editing or pending-edit consequences.


## Search result pagination (7 November 2026)

Branch `Iamdejman/list-pagination`, based on main at `198d4e2`. All eight list search commands accept an optional offset (omitting it retains page one), filter and sort before slicing, and cap responses at 200 rows. SearchIndex resolves equal rank and name with UID; player column sorts retain this stable base order. The frontend uses Previous/Next and the existing translated range labels; it resets for search/filter/order changes, retains an open profile, keeps old rows on request failure, and permits retrying that page. A refresh beyond the shortened list clamps to the last page.

Checks: production frontend build; app backend regression covering 451 equal-ranked/equal-named entries across three pages without gaps/duplicates, filtered reverse order, a short last page, out-of-range offsets and the response cap; preview interaction from 1–200 to 201–400 of 400 (200 rows each, no overlap), narrowed search and sort reset. No console errors/warnings in the exercised preview flows. The existing Vite chunk warning remains. All core/app library tests passed (99 core, 2 app), along with strict app Clippy with warnings denied and formatting/diff checks. Native interaction passed in an ad-hoc-signed Tauri debug bundle with the existing sample-data backend temporarily selected: Next showed 201–400 of 400, Previous restored 1–200 of 400, and Lukas Kowalski’s profile remained open on both pages. The pager was visually inspected beside the profile. The API adapter was restored afterward; no sample-mode change is included in source. Live-career paging, request-failure recovery and pending-edit consequences were not exercised natively. No FM connection or career edit was made.


### Live-career paging follow-up (7 November 2026)

Normal live-data native debug bundle from `Iamdejman/list-pagination`, FM27 Steam build 26340721 ARM64, module UUID F4540355-2186-39CB-9119-C706A6A35346, PID 2559. Loaded career: the human manager's Arsenal, 11 December 2027, 16:30, matching FM's Portal. The read-only probe's 12 health checks passed. This was browsing only: no Apply, Undo, Continue, save or game restart. All 18 baseline career file hashes remained unchanged.

- Players: 30,300 results. Next showed 201–400; page-one leader Erling Haaland was replaced in the list by page-two leader Pau Navarro, while Haaland's open profile remained.
- Sorting by name from page two returned to 1–200 of 30,300.
- Search from page two: Silva returned 92 matches, with no pager. Alex returned 531; Next twice showed 401–531 of 531 with Next disabled, preserving Haaland's profile.
- Minimum age 20 applied from that last page returned to 1–200 of 426.
- Staff: 1–200 to 201–400 of 20,215. Clubs: 1–200 to 201–400 of 21,675; native club-page layout visually inspected.

The remaining five entity lists were not exercised live in this follow-up; they use the same paging helper and frontend. Request-failure recovery and pending edits were not exercised live.


## Search loading feedback (7 November 2026)

Branch `Iamdejman/search-loading-feedback`, stacked on pagination `2826943` (#151). A result is current only when its command, query, filters/order, offset, data version and retry generation match the active request. Pending requests hide cached rows, counts and ranges, show Searching in the table area, and disable page controls; the selected profile is retained. Empty states appear only after a matching successful response. Failures are scoped to their request, expose Retry and do not restore stale rows. English, Spanish and Turkish include the feedback strings. The count announces completion; the table has a direct accessible label so WebKit preserves its name.

Native verification used the real running Arsenal career (11 December 2027, 16:30), FM27 Steam 26340721 ARM64, module UUID F4540355-2186-39CB-9119-C706A6A35346, PID 2559. Temporary API instrumentation delayed Alex searches by 20 seconds and failed the first __retry_check__ query; these changes were removed before the final build/commit. Confirmed pending Alex has only table headers, Searching feedback and disabled page controls (where present), without old rows/count/range; feedback also remains visible without a pager. Haaland's open profile survives search changes. A newer Silva search returns 92 players and stays current after the delayed Alex request finishes. An injected failure has no stale rows, labels the grid Search failed and offers Retry; Retry completes with 0 players and the matching empty message. Visual inspection covered the loading screen. No game-data edit, Continue or save was used.

Checks: frontend production build, native Tauri debug bundle, source detector (no findings) and diff checks passed. All 18 baseline career hashes remained unchanged. The existing Vite chunk-size warning remains. No Rust/domain code changed in this follow-up; earlier pagination Rust test evidence is recorded above.


## Verified promise and formation names (8 November 2026)

Branch `Iamdejman/promise-formation-labels`. Display-only mappings: promise 1 is Playing time, from the corrected Nico Paz check in "Six features" above (promise 7 was a different, category-0 record and is not named). Formation IDs 4, 7 and 29 use the 7 November native edit/undo observations; 22, 28, 30 and 63 use the FM screen comparisons in docs/recon/fm27-staff-extras.md. The same formation mapper supplies profile display, editable choices and Changes through choiceLabel. Unmapped promises retain Promise N; unmapped formations now say Formation N, localized in all three dictionaries. Zero still means none. Formation notation keeps the observed English FM spelling; localized promise/fallback wording is a translation, not a separately verified foreign-language FM string. No new IDs were inferred from language-resource strings or tentative disassembly.

Checks: production frontend build, native ad-hoc-signed Tauri debug bundle, source detector and diff checks passed (the existing Vite chunk warning remains). Native live-career display check on the known ARM64 build, Arsenal, 11 December 2027: Nico Paz’s Mood shows Playing time, made 24 November and due 23 January; Arteta’s Attributes shows 4-2-3-1 DM AM Wide in possession and 4-4-2 2DM out of possession. No Edit/Apply, promise closure, Continue or save was used; all 18 baseline career hashes are unchanged. Other mapped formation labels and localized wording were not newly compared in FM during this pass. Additional IDs remain unmapped.

## Runtime assets and deferred browsers (8 November 2026)

Compared main `86c64b3` with the runtime-logo/deferred-browser change on this
Apple Silicon Mac. Both used production Vite output embedded in an ad-hoc signed
debug Tauri app. The original transparent logo master is unchanged; the runtime
mark is a 120×120 PNG displayed at the existing 40×40 CSS-pixel size.

| Build payload | Before | After |
|---|---:|---:|
| Runtime symbol PNG | 800.43 kB, 1254×1254 | 12.56 kB, 120×120 |
| Main JavaScript entry | 683.91 kB | 430.32 kB |
| Eager JavaScript, including module-preloaded shared code | 683.91 kB | 635.45 kB |
| Secondary browsers loaded on first visit | None | Seven chunks, about 53.9 kB combined |

The shared editing chunk is eagerly preloaded and included in the total above;
the smaller entry alone is not the startup payload reduction. Players remains
eager. Staff, clubs, nations, competitions, awards, stadiums and officials load
on first visit and remain mounted afterward. The loading fallback is a busy
status labelled for its section, translated in English, Spanish and Turkish.

Temporary instrumentation posted timing samples only to a loopback collector.
It measured webview navigation start to the connect panel's double-animation-frame
paint, Connect click to the first player count's double-frame paint, and Staff
click to the next double-frame paint. Samples used freshly launched companion
processes against an already-running game, with ordinary OS/WebKit caches;
these are not machine-reboot cold-cache or release-build benchmarks. Webview
readiness excludes native process bootstrap. Staff paint can include the loading
fallback, so it does not measure completion of every section's data retrieval
or establish INP. Two comparable instrumented runs per version gave:

| Native timing | Before, samples | After, samples |
|---|---|---|
| Webview ready | 631, 543 ms | 996, 357 ms |
| Connect to player results | 9438, 3480 ms | 3483, 2540 ms |
| First Staff click to paint | 221, 500 ms | 171, 94 ms |

The samples are too few and variable to establish a reliable launch, connection
or interaction speed improvement. The established improvement is payload size:
98.4% less runtime-logo data and 7.1% less eager JavaScript. No backend connection
or search behavior was changed. Local timing instrumentation, its temporary CSP
override and loopback collector are not part of the shipped source.

Native interaction used the running Steam ARM64 game, PID 2559, module UUID
F4540355-2186-39CB-9119-C706A6A35346, build 26340721. FM showed Arsenal,
11 December 2027, 16:30; FM Lens identified the human manager. Players (30,300),
staff (20,215), clubs (21,675), nations (227), competitions (8,084), awards
(3,902), stadiums (19,234) and officials (1,166) rendered. Searching staff for
Arteta, opening Mikel Arteta, switching to Clubs and returning retained both
the query and profile. Changes showed No changes yet. The masthead mark was
visually checked in the native app. No Apply, Undo, freeze or save was used;
all 18 pre-recorded career-file hashes stayed unchanged.

Checks: clean npm install (zero reported vulnerabilities), TypeScript/Vite
build, debug Tauri app packaging, Impeccable detector on App.tsx, and diff
whitespace checks passed. This is local macOS UI evidence; Windows native
execution and release-build performance were not measured.

## Live check: update and relaunch with FM open (8 November 2026)

FM27 Steam build 26340721 ARM64 (27.0.0, Apple silicon), game plugin UUID
`F4540355-2186-39CB-9119-C706A6A35346`. FM ran as PID 2559 (started 7 November
22:23:49) for the whole check and was never restarted. Copy: `FM Lens Live
2026-11-07` (Arsenal, 11 Dec 2027 16:30), SHA-256 `e313122f…`, unchanged
afterwards. The main career's hash (`3adeb4fd…`) matched before and after.
Continue was never pressed.

FM had loaded the helper installed at 21:50 on 7 November: SHA-256 `1f3cf31c…`,
the release build made at 14:37 from the 0.6.0 preparation merge (`94812b9`), so
it answers discovery.

Update path: a copy of the installed FM Lens 0.6.1 bundle, run with its own data
and exports folders (`FMLENS_DATA` and `FMLENS_EXPORTS` set with `launchctl
setenv`, because the relaunch goes through `open -n` and keeps only launchd's
environment). Its own updater found 0.6.2 on the release feed, installed it in
the background and showed Relaunch to update. Pressing it started 0.6.2 at
04:24:30 on the same data.

Each launch refreshed the installed helper by writing a new file and renaming
it: 0.6.1 replaced `1f3cf31c…` with its `977a6398…` at 04:17:45, and 0.6.2
replaced that with `1f9dec63…` (launcher `4d301473…`) at 04:24:32. FM kept
mapping its original file (inode 639157841) to the end.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| 0.6.1 connects to the running FM | Connected | - | - |
| Update, then Relaunch to update | 0.6.2 opens on the same data and shows its What's new | - | PID 2559 unchanged |
| Reads after the relaunch | Connected: the human manager, Arsenal, 11 Dec 2027, 30,300 players; Saka (28122642) Finishing 16 | 80 (16) | - |
| Apply Finishing 16 -> 17 | "1 change applied.", no refresh warning; Changes 1 | 85 (17) | 17 with the improvement arrow, without Continue |
| Save Game As `FM Lens Update 2026-11-08` | - | - | Saved (`f7c6040f…`) |
| Undo | Undone at 04:29:43, no warning | 80 (16) | 16 at once |
| Load `FM Lens Update 2026-11-08` in FM, without quitting | Reload: connected, 11 Dec 2027; Finishing 17 | Health passes; 85 (17) | Finishing 17 |

Findings:

- An update with FM open works: the relaunched companion connects to the helper
  FM already loaded, then reads, applies and undoes without restarting FM. The
  optional refresh after Apply and Undo ran (FM showed 17, then 16, without
  Continue).
- An unavailable optional refresh could not be reached live, because this
  helper supports refresh. In code, core skips a refresh an older helper refuses
  (`older_helpers_skip_only_the_refused_refresh_and_keep_other_calls_working`),
  and `refresh_game_ui` reports any other refresh failure apart from the write
  ("Changes applied, but FM's screen could not refresh"), so neither invites
  applying the change again.
- FM does not count FM Lens edits as unsaved: loading another save after the
  Undo gave no prompt to save, though the game had changed since the save.
- Debug and release builds share the bundle id `local.fm.lens`, so they share
  WebKit storage; `FMLENS_DATA` does not separate it (for example, the What's
  new seen version).

Hashes and timings are local under `reports/update-live-2026-11-08/`.

## Disposable-career persistence: moves, clauses, templates and freezes (8 November 2026)

FM27 Steam build 26340721, native ARM64, FM PID 2559 for the whole run (FM was
never quit). FM Lens 0.6.2 ran as an isolated copy with its own data folder
under ignored `reports/persistence-2026-11-08/`, where the probe readings for
every stage also stay. The copy `FM Lens Persistence 2026-11-08.fm` was saved
from the main career at 11 Dec 2027, Arsenal. The main career's hash
(`3adeb4fd…`) matched before and after.

Order: baseline probes; edits in FM Lens; freezes on; Save Game As; that save
loaded in FM and FM Lens Reload; a 23-day holiday to Mon 3 Jan 2028; save and a
second load; the human manager's Change club; one day; save and a third load.
Every load was FM's own Load Game in the running process, not a quit and Steam
relaunch. A successful game call or probe readback was not taken as
consistency: each subject's linked records (club lists, history, registration,
finances, staff lists, news) were checked on FM's screens as well.

### Structural moves

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Jaidon Anthony (player 28112512) Brentford -> Everton, £12M fee | Applied | Everton, contract re-signed 2027-12-11, wage and expiry kept. Brentford balance -£21,631,777 -> -£9,631,777; Everton balance and transfer budget each -£12M | In Everton's squad as "Unr" (unregistered); #19 and registered after the holiday. Not in Everton's Transfers In. No 2027/28 Brentford row in his history and no fee anywhere (FM shows AI finances only as a band, "Rich") |
| Rico Henry (29129073) and Kenny Tete (37039829), Brentford/Fulham swap | Applied | Each at the other club, contracts re-signed 2027-12-11, wages and expiries kept | Fulham lists 32 players, Henry in and Tete out. Henry's only 2027/28 row says Fulham, with his 15 Brentford apps; no transfer row or fee. After the holiday Henry #20, Tete #42 |
| Fábio Carvalho (28122195) released by Brentford | Applied | No club, no contract | Free agent. His 2027/28 Brentford row (15 apps) is gone from his career history |
| Mehmet Ali (staff 28111724) Brentford -> Bournemouth | Refused: Bournemouth's coaching list is full | Unchanged | - |
| Mehmet Ali Brentford -> Everton | Applied | Everton coach, signed and joined 2027-12-11 | Everton Senior Squad coach, gone from Brentford's staff |
| Kevin O'Connor (staff 5101541) Coach -> Scout | Refused: Brentford's scouting list is full (16) | Unchanged | - |
| O'Connor Coach -> Performance Analyst | Applied | Performance Analyst | Brentford's staff list shows Performance Analyst |

Every moved record read the same after the first load, the holiday and the
second load, apart from live values (energy, reputation drift) and the game's
own later changes: new squad numbers, and Tete made a player-coach during the
holiday (his person block moved 0xf8).

Findings:

- A move, swap or release changes the pointers and contract; it is not FM's
  transfer. FM keeps no transfer row, no Transfers In entry and no fee in any
  history, though the fee does move between the balances. This season's
  appearances follow the player to his new club's row (Henry) or vanish with a
  release (Carvalho). History and statistics consistency is not provided.
- Registration sorts itself out: Anthony stayed unregistered at Everton until the
  game gave him #19 during the holiday.
- Full staff lists are refused before anything is written.

### Clauses

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Cristhian Mosquera (2000030816) wage rise after 40 league games, £78,000 -> £80,000 (kind 13) | Applied | 80000, condition 40 | "£80K p/w after 40 league games" |
| Gilberto Mora (2000496104) wage rise after 25 games (£105,203, kind 13) removed | Applied | Gone, his other four unchanged | Gone |
| Mora £150M release clause added (kind 0) | Applied (Jack Porter's list had no free slot) | Kind 0, 150000000 | £150M release clause beside his other clauses |

All three read the same after the first load, the holiday and the second load.

### Template on three players

A template captured from Ethan Nwaneri (2000283271) was applied in one batch to
three Arsenal youth players: Theo Julienne (2000407522), Josh Ogunnaike
(2000407536) and Khari Ranson (2000407546, a goalkeeper).

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Apply to three players | One batch applied | All three read Nwaneri's CA/PA 140/160, every attribute, feet, personality and positions | Ranson matches Nwaneri on every attribute; his potential stars lag (3 against Nwaneri's 4.5 at the same PA) |
| First load | - | Same | - |
| 23-day holiday and second load | - | Copied attributes kept, plus normal growth. Each player's own positions came back beside the copied ones: Julienne DM 20, WBR 15; Ogunnaike DL 20, DC 14, WBL 16; Ranson GK 20 | Ranson is a goalkeeper again, with the copied keeper attributes of 1 to 4 |

Finding: positions written by a template do not stay as written. Within the
holiday the game put back most of each player's old positions (all of
Ogunnaike's and Ranson's; Julienne's DM, and WBR one lower, but not DR), so each
now has two sets. The game seems to keep natural positions somewhere FM Lens does
not write. Attributes, feet and personality held.

### Freezes over 23 days

Frozen: Lionel Messi's attributes (player 7458500), Steve Wigley's attributes
(staff 2005929) and Arsenal's money (club 602). Unfrozen controls: Junior
Messias, Ross Barkley, Huw Jennings, Brentford and Fulham.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Arsenal money, 23 days | Still ticked: "The balance can't go down while FM Lens is connected." | £212,329,659 -> £181,632,461 (-£30,697,198) | - |
| Messi's attributes, 23 days | Still on | No attribute changed | - |
| Wigley's attributes | Gone after the first FM Lens Reload, with no note | No attribute changed | - |

The money freeze failed. What was established:

- `hold_money` ignores every write error, so a refused hold leaves no trace.
  Which guard refused it during the holiday (the career lock, the target check,
  or a value conflict while FM was working out a day) is not established.
- FM Lens reloads only when its window gets focus, so it stayed on stale data
  for the whole holiday.
- On focus, Reload compares the players' targets (UID, address, layout shift)
  with the ones it had. Tete's person block had moved 0xf8 when he became a
  player-coach, so Reload decided it was another game: it showed "Freezes from
  last time are back on", froze Arsenal again at £181.6M and dropped undo for
  all 215 changes in the log.

The Messi result is inconclusive: no control lost an attribute in the 23 days
either (Barkley's CA fell 133 -> 132 with the same attributes). The staff
freeze is held in memory only, so any Reload drops it.

Clubs' finances over the holiday, for reference: Brentford -£9,631,777 ->
-£5,446,930, Fulham -£94,362,632 -> -£53,557,712, Everton £287,795,251 ->
£277,998,905, Bournemouth £56,924,424 -> £52,420,817.

### Human manager: Change club

On Mon 3 Jan 2028, after the holiday, FM Lens's Change club moved the human
manager (staff 2002071958) from Arsenal to Brentford. FM needed a tactic
(Brentford had "No Tactic Set"), introductions and captains before Continue,
as for any new job.

| Check | FM Lens | Probe | FM |
|---|---|---|---|
| Change club Arsenal -> Brentford | Preview "Arsenal -> Brentford / Keith Andrews loses his job / It can't be undone."; header then shows Brentford | Brentford, new contract £144,282 p/w, 2028-01-03 to 2030-06-30 (was £281,250 p/w at Arsenal). Reputation home 2881 -> 3000, current 7872 -> 7172, world 2486 -> 2687 | FM's news of the move to Brentford; the career now runs at Brentford. Wage budget £245K p/w over |
| Keith Andrews (staff 103353) | "loses his job" | No club, no contract | Free agent; news "Andrews eyes Arsenal job". His staff history row "25- BRE Manager" stays open, with no end year |
| Arsenal | - | No change from the move | Caretaker David Horseman. Kepa left the first-team list for the U21 list at once (28 -> 27 and 28 -> 29). Players' morale moved |
| Brentford | - | - | U21 captain Callum Wilson -> Beau Redknapp |
| One day later | - | Only Arsenal's balance moved. The U21 managers (James Marwood, Sam Saunders) unchanged | Job History lists only Arsenal 2027/28 and 2026/27; the biography says he moved on to Brentford |
| Save and third load | Reload shows Brentford | Staff and clubs identical to the day before; both teams have the same players and captains, only live energy, sharpness and morale differ | Job History still has no Brentford row |

Findings: the move holds and FM treats it as a real appointment (contract,
reputation, caretaker, news, onboarding). Two history records are not
consistent: the manager's Job History gains no Brentford row in a day or after
a load, and Andrews' Brentford row stays open although he is a free agent.
Whether FM adds the row later (at season end, say) was not checked.

### Nits

- After a refused job change (Scout, list full), the error stays under the field
  when another job is picked, until Apply.
- The staff freeze shows no note like the player and money freezes do, and is
  not remembered across a Reload.
- FM does not count FM Lens edits as unsaved: loading another save gives no
  prompt, so unsaved edits are lost without a warning.
- FM Lens shows stale values until its window gets focus.
- "Freezes from last time are back on" stays after both freezes are turned off.

After the run both freezes were turned off (the app's frozen list is empty) and
the main career's hash still matched.

## Freezes held over a long holiday (8 November 2026)

Branch `fix/freeze-hold`, debug bundle with its own data folder (`FMLENS_DATA`
under ignored `reports/`). FM27 Steam build 26340721, ARM64, PID 2559, copy
`FM Lens Persistence 2026-11-08` (Brentford, 4 January 2028). The main career's
hash was checked unchanged.

Frozen before the holiday: Brentford's money (balance -£5,446,930, wages about
£1.89M a week), Virgil van Dijk (36, CA 159) and N'Golo Kanté (36, CA 144), and
the staff member Florentino Pérez. FM's Go On Holiday ran to 4 February 2028
(31 days, all offers rejected). FM autosaved to the copy twice on the way.

| Check | Result |
|---|---|
| Brentford balance after 31 days | -£5,051,283 in FM Lens; FM's Finances: Overall Balance (£5.05M). Never below the floor |
| Transfer budget | £641 -> £0. Not held: a money freeze holds the balance only |
| van Dijk, Kanté, 47 attributes | No drops. van Dijk free kicks 12 -> 13 |
| Unfrozen players aged 35+ with CA 120+ (127) | 59 lost at least one point, 117 points in all (Schär 18, Alaba 9, Koke 5) |
| Pérez | Still frozen, listed in `frozen.json` with the players and the club |
| App log | No refused writes, no re-read of the game |
| Reload after the holiday | Freeze money still on, balance unchanged |

Exports before and after are in the ignored `reports/freeze-hold-2026-11-08/`.

### Same check on Intel FM with an older helper (8 November 2026)

FM restarted under Rosetta (`arch -x86_64`, PID 1201) with the v0.5.9 x86_64
helper, which predates helper discovery. Same debug bundle and data folder, same
copy, loaded at 4 February 2028.

| Check | Result |
|---|---|
| Connect | Intel build profile matched; banner listed van Dijk, Kanté, Pérez and Brentford's money as back on |
| Brentford balance over 7 days (Go On Holiday to 11 February) | -£5,051,283 -> -£5,040,452. Never below the floor |
| App log | Two `read the game again ... (same game: true)` lines during the holiday; freezes kept |
| Refused hold logged | One line when the ARM64 FM was quit earlier: club 617 balance record missing |
| Edit with the old helper | Training facilities 13 -> 14, Apply, then Undo: both applied, no error, FM and FM Lens stayed up |

## Transfers, swaps and releases through the game (8 November 2026)

FM27 Steam build 26340721, macOS arm64, with a helper built from this branch.
Save: a disposable copy of the Arsenal career at 8 December 2027, never saved
over another; the main career's SHA-256 stayed `3ADEB4FD…BD956000`. Each action
was made in a debug build of FM Lens, then checked in FM's own screens.

| Action in FM Lens | FM shows |
|---|---|
| Move: Alex Iwobi, Fulham to Everton, £10M | Everton's Transfers In: Iwobi from Fulham, £10M. Fulham's Transfers Out: Iwobi to Everton, £10M. His contract to 30 June 2029 kept |
| Swap: Iwobi (Everton) and Calvin Bassey (Fulham) | Everton: In Bassey £0, Out Iwobi £0. Fulham: In Iwobi £0, Out Bassey £0. Both contracts kept |
| Release: Bassey from Everton | Free Agent, value £0. No Transfers Out row at Everton |

The dialog said who pays whom and that it can't be undone; Changes listed all
four with no Undo. Career history keeps no row for a club the player left this
season: Iwobi's shows Fulham 2027/28 and no Everton row, and Bassey's ends at
2026/27. An earlier release through the probe (Ermedin Demirović, Fulham) showed
the same, as FM's editor does. In an earlier probe transfer the selling club's
balance rose by about 84% of the fee; that split was not traced.

## Windows: every feature on main (8 November 2026)

FM27 Steam build 26340721 on the Windows test box (Windows Server 2022, g4dn.xlarge),
FM Lens 0.6.2 built from `feat/windows-parity`, driven over RDP. Save: a copy of the
Arsenal career at 13 July 2026, written with FM's Save As as
`FM Lens Windows 2026-11-08`; the main test save kept its SHA-256
`AF20CBAC…B747E5` before and after. A second Save As, `FM Lens Persist Check`, was used for the relaunch test. Each action was made in the app, then checked in
the app's Changes list and, where FM shows it, in FM.

| Feature | Result | Undo |
|---|---|---|
| Release through the game's call (Mariona Caldentey, Arsenal) | Pass. The dialog said it can't be undone; she became a free agent and Changes shows Arsenal to Free agent with no Undo | None, by design |
| Max cohesion | Pass. 18 familiarity changes; FM's Squad > Dynamics > Team Cohesion went from Average to "an extremely strong" bond | Undo restored all 18 |
| Unsackable | Applied, read back Yes. No sacking situation was set up, so the effect in FM is not observed | Undone |
| Register squad any time | Applied, read back Yes. July is inside a registration window, so the effect in FM is not observed | Undone |
| Official edit, then refresh (Abdel Al-Rahman Salameh, reputation 985 to 1,000) | Pass. Applied and read back 1,000 through the new `identity = 0x138` refresh; no error | Undone |
| Players, Staff, Clubs and Officials lists, 200-row pages (#158) | Pass. 25,027 players, 19,308 clubs and 1,061 officials load in 200-row pages | None needed |
| Manager contract tab, freeze controls present (#161) | Pass. Tickboxes present, and the freeze holds across a day and a relaunch (see the freeze row) | None needed |
| Promises (Jurriën Timber, play him in his preferred position and role, made 1 Aug 2026, due 28 Jan 2027) | Pass. The promise was made in FM on a copy career, then the new `[promise]` layout traced from it. The Mood tab listed it as FM's Promises page did. Close: FM showed it Succeeded at once; memory read due 1 Aug 2026, closed 1, status 1 | Undo restored every field; FM showed it open again, 181 days left, Too Early To Judge |
| List filters (#157) | Pass. Players "Free agents only" went 25,027 to 2,990; Clubs reputation 9,000 or more went 19,308 to 6 | None needed |
| Contract edit (Declan Rice wage, squad number, transfer listed) | Pass. Wage read back £275,000 and survived the Save As and relaunch (typed 260,000, landed 275,000, cause not found). FM's Contract screen does not show squad number or listed status, so those are checked in the app only | Not undone: later replaced by the move |
| Contract clauses (appearance fee, release clause) | Pass. FM's Contract screen showed $88K appearance fee and a $67M release clause. The dialog only offered a release clause when a slot was free; no sell-on option appeared | Not undone |
| Move: Transfer (Rice, Arsenal to Man City, no fee) | Pass. FM shows Man City and squad number 14 | None, permanent |
| Move: Loan, then End loan (Rice, Man City to Barcelona) | Pass. FM showed Man City with a loan icon plus Barcelona, then the Barcelona line went after End loan | None, permanent |
| Move: Swap (Rice with Lamine Yamal) | Pass. FM shows Rice at Barcelona. The Yamal side was not opened in FM | None, permanent |
| Move: future-dated Sign, then Cancel transfer (Caldentey, Arsenal, joins 20 Jul 2027) | Pass. FM showed the "Trn" badge and the app a Future transfer block; Cancel transfer returned her to free agent in FM | None, permanent |
| Freeze attributes (Saka) and Freeze money (Arsenal) (#161) | Pass. Continue pressed once in the copy (13 to 14 Jul). Saka's Corners 5 and Finishing 20 and Arsenal's balance £329,887,681 held. Pre-season has no wage run on that day, so no natural drop was seen to block | Untick restores normal play |
| Squad actions: Add injury, then Heal (Saka); Heal (3 injured players) | Pass. FM showed "Inj" and an abdominal strain, then healthy; Con hearts green after Heal | None needed |
| Remove unhappiness | Pass. 4 changes made, then the button disabled. FM shows only "Average" in Dynamics, so not seen in FM | Undo restored all 4 |
| Lift bans | Not run. The button is disabled: nobody is banned in this save | None |
| Player attribute edit (Saka Corners 18 to 5, Finishing 14 to 20) | Pass. FM showed Corners 5 and Finishing 20; both survived the save and relaunch | Not undone |
| Max attributes (24 players, 1,271 changes) | Pass. FM showed Saka at 20 across the board | Undo restored Saka's edited values in FM |
| Max morale (23 changes) | Pass. Read back 20 of 20. FM shows morale as icons, so not checked in FM | Undo restored |
| Max tactics (24 changes) | Pass in the app only. The copy has no tactic set up, so FM shows nothing to compare | Undo restored |
| Staff attribute edit (your manager, Attacking 5 to 17) | Pass. FM shows "Very Good" | Not undone |
| Save As a new name, quit FM, relaunch through Steam, load the copy | Pass. Saved as `FM Lens Persist Check`. Steam started FM with no sign-in. After loading: Saka's Corners 5 and Finishing 20, Arsenal's balance £329,887,681 and Rice's £275,000 wage all held, and both freezes came back on | None needed |

Notes. The NVIDIA "Control Panel is not found" toast sits over FM Lens's Apply button
at the box's screen size; dragging the FM Lens window left clears it. The release
call shapes come from the editor's release branch at 0x29CE8BC (see
`docs/recon/fm27-call-shapes.md`).

## Four native audit fixes (8 November 2026)

Baseline `eb1d33b`; branch `Iamdejman/native-audit-fixes`. The window snapshot now
includes a validated page offset tied to the search/filter/sort arguments and
carries forward unopened sections' saved state. Invalid inputs count as dirty
drafts for navigation, Close and Done, while Apply stays disabled. The player
table measures its zoom-adjusted width, drops secondary columns and reserves
useful room for names instead of relying solely on WebKit container queries.

Native verification used the ad-hoc-signed debug Tauri app with production Vite
output, connected to the running Steam ARM64 career: PID 13579, build 26340721,
module UUID F4540355-2186-39CB-9119-C706A6A35346. FM showed 8 December 2027,
11:00; FM Lens named the human manager and Arsenal.

| Reproduction | Result |
|---|---|
| Players page two, Reijnders UID 37071126 open; English → Spanish → English | Range stayed 201–400 of 30,314 and the same profile stayed open |
| GBP → EUR → GBP from that page/profile | Page and profile stayed open; GBP restored |
| Staff search Arteta (3 results), return to Players, English → Spanish → English without reopening Staff | Returning to Staff retained Arteta and its 3 results |
| Haaland UID 29179241, baseline CA 195, draft 1000; section shortcut, Close and Done | Each asked Discard 1 change?; Keep editing preserved 1000; Apply stayed disabled. Draft explicitly discarded without applying |
| Player list at 150%, light; at 150%, dark with Haaland open; at 125%, dark; return to 100% System | Names remained readable; secondary columns yielded first; the open-profile list retained readable names and CA/PA. English, GBP, System and 100% restored |
| Changes after the checks | No changes yet |

All 23 baseline career hashes stayed unchanged. No Apply, Undo, freeze,
transfer/release action, Continue or game save was used.

Checks passed: clean npm install (zero reported vulnerabilities), TypeScript,
14 fixture interaction tests plus 2 shortcut tests, production frontend build,
debug Tauri packaging, targeted Impeccable detector (no findings), and diff
whitespace checks. Regression coverage includes later and partial final pages,
invalid/legacy offsets, query/filter resets, consecutive reloads with an unopened
section, invalid-only drafts for navigation/Close/Done, and zoom changes without
a window resize. Native evidence is macOS only; Windows interaction and an
exhaustive window-size matrix were not exercised locally. Rust/domain code was
unchanged by these fixes.


### Cancellation retires the original signing Undo (8 November 2026)

After a deferred free-agent signing was cancelled through Cancel transfer, the
original Sign history row still offered Undo; the backend safely refused it
because the offer no longer existed. Logging a confirmed cancellation now also
marks the matching live signing history entry permanent. Matching uses the
player UID and exact offer ID, excludes earlier careers and already-undone
entries, and leaves the history intact. Both the UI and backend use the existing
permanent-change guard, so stale clients also cannot execute its Undo. No domain
call, transfer cancellation behavior, or game-memory write was changed.

The preview command adapter mirrors this behavior using exact offer IDs. A Rust
regression verifies the serialized permanent flag and preserves different offers,
players, earlier careers, undone entries and normal field edits. An integration
test signs two fixture free agents, cancels one, refreshes Changes, verifies that
only the unrelated signing still offers Undo, and checks that the cancelled
Sign's Undo is refused by the permanent guard.

Local validation: frontend tests (17 checks), production frontend build, Rust
formatting, desktop library tests and writable desktop Clippy passed. No new
native FM signing/cancellation or save/reload test was performed for this
history-only change. Native Intel and Windows interaction remain unverified.

### Exact wage entry (8 November 2026)

Removed the frontend adjustment that replaced a typed wage with a formatter step,
including a direction-dependent adjustment based on the old wage. Typing £260,000
now previews and submits 260000 GBP whether the old wage is £250,000, £275,000 or
£300,000. Leaving the input does not rewrite it. Explicit arrow-key stepping remains.
A localized notice gives an estimated FM weekly display when it differs; the
formatter estimate comes from the ARM64 investigation above, not new Windows evidence.
Existing whole-pound currency conversion and edit guards are unchanged.

Frontend regression tests cover exact request values, unchanged/invalid entries,
and typing followed by blur with an accessible display notice. No game writes or
new native macOS/Windows persistence checks were performed for this change.

Frontend verification: all 23 checks passed (21 Vitest cases and two keyboard
tests). Two integration cases use the real profile editor hook, type 260000,
click Apply, assert the `apply_edits` payload retains 260000, and verify the reread
path. They run with MacIntel and Win32 navigator settings against a command stub;
they are not native Intel or Windows tests. Production frontend and native ARM64
Tauri compilation and bundle builds passed.

### Native exact-wage Apply check (8 November 2026)

Access became available and the updated debug macOS bundle was exercised through
its native UI. The running Steam ARM64 game was PID 43238, game_plugin UUID
F4540355-2186-39CB-9119-C706A6A35346, game date 8 Dec 2027. Before connecting,
FM's Save Game As created `FM Lens Exact Wage 2026-11-08.fm` from the loaded
`FM Lens Transfers 2026-11-08` career. No Continue was used.

Bukayo Saka (28122642): opened Contract > Wage per week, baseline 300000; typed
260000 and tabbed out. The input retained 260000 and the visible notice estimated
FM's display as £250,000 p/w. Review showed £300,000 → £260,000. Clicked Apply;
the app reported one change applied. Reopened the wage editor, which freshly
reads the game: value 260000, No changes. Exited edit mode without further edits.
Independent read-only probe `get player 28122642 contract.wage` returned 260000.

SHA-256 of both the main Arsenal career and source
`FM Lens Transfers 2026-11-08.fm` stayed
3adeb4fdef1c5928a5f396e719c9216842282665af21e9e8a3b8e803bd956000.
The disposable copy stayed
57aa585fcaf39cb89c1e896e07326d305fa351d7c73be2d90cbdc3fc8170d8fe:
the wage change remains in the running test career and was not saved to disk.
This confirms exact native macOS Apply/readback, not save/reload persistence or
native Windows behavior. FM's own displayed wage was not inspected in this check.

Windows (13 November 2026), build 7 of `Iamdejman/position-edits` on the career
copy, 30 June 2027: Saka's wage per week 320,000, typed 260000 and left the
field. The input kept 260,000 with the notice "FM shows £250,000"; Apply said
"1 change applied" and the probe read 260000. FM's contract page showed
$18.22M p/a, which is 260,000 a week at FM's rate of about 1.3476. After a save,
quit, relaunch and load, the probe still read 260000 and FM still showed
$18.22M p/a. FM was set to dollars a year, so the notice's pounds-a-week
estimate was not compared with FM's own weekly display.

### Permit request feedback (8 November 2026)

Reproduced the reported native UI behavior for Kai Havertz (91151081), at R. Madrid
in the running `FM Lens Exact Wage 2026-11-08` test career, game date 8 Dec 2027.
Same supported Steam ARM64 process 43238 and UUID
F4540355-2186-39CB-9119-C706A6A35346. The old UI offered Grant with no permit
record; clicking it returned “FM didn't make the change.”

The backend intentionally invokes FM's unforced permit function, which may make
no record under its rules. A club and an empty permit list do not prove a player
needs one. No traced per-player eligibility query is exposed, so the frontend now
labels the action Request permit rather than promising a grant. On the structured
`call.declined` result from a request, it refreshes the profile and reports that FM
did not issue a permit and the player may not need one. This is a no-change
status, not success or an assertion that the player is exempt. Other failures,
including failed revocation, remain errors. No backend force flag was changed.

Rebuilt, signed and relaunched the native debug app. Havertz's Request permit
showed the new status after the live call; no Revoke button or successful Changes
entry appeared. The screenshot was inspected at the native window size. No
Continue or save was used. Main and test save SHA-256 hashes stayed unchanged. Existing unsaved changes in
the running test copy were preserved. Native Intel and Windows were not exercised.

The isolated permit branch passed 19 frontend checks (17 Vitest and two keyboard
cases), including three new permit UI cases covering declined requests, successful request/reread, stale
feedback on player change, failed revoke, connection failure and read-only or
unavailable actions. Production frontend and native ARM64 bundle builds passed.

## More formation and concern names (8 November 2026)

Display names only; nothing was edited in FM.

Formations: FM27 on the Windows test machine, in the unsaved copy career
(Arsenal, 1 Aug 2026). Each name is read from the holder's Head Coach tab,
Coaching Info, Preferred Formations (up arrow in possession, down arrow out of
possession). The formation dropdowns offer only named IDs now.

| Value | Holder | FM shows |
|---|---|---|
| Formation 3 | Tim Waskett | 4-4-2 |
| Formation 32 | Tim Waskett | 4-1-4-1 DM |
| Formation 27 | Beverly Priestman | 4-3-2-1 DM AM Narrow |
| Formation 33 | Beverly Priestman | 4-4-1-1 2DM |
| Formation 35 | Antonio Conte | 5-2-3 DM Wide |
| Formation 30 | Antonio Conte | 5-3-2 DM WB, as already named |
| Formation 64 | Matty Moore | 5-2-1-2 DM AM |
| Formation 62 | Daniel Hodges | 4-2-2-2 DM AM Narrow |
| Formation 65 | Leah Grant | 3-2-5 DM 2AM Wide |

Formation 35 is 5-2-3 DM Wide, not 5-2-2-1 DM AM as the flawed second-formation
check in "Six features" read it.

Unhappiness reasons: native macOS FM, process 43238, the running test career
at 8 Dec 2027 (Arsenal). Not saved; Continue was not pressed.

| Value | Holder | FM shows | FM Lens now |
|---|---|---|---|
| Reason 652 | Willian Pacho, his only open record | Discuss Concerns lists only "Wants to start more games"; Mood shows "(Minor Issue) Wants to start more games" | Wants to start more games |
| Reason 811 | Declan Rice and William Saliba, their only open record | Negative on Mood: "Thinks Bukayo Saka is right in asserting that the poor dressing room atmosphere needs to be addressed". No Discuss Concerns entry for Rice | Thinks a teammate is right that the poor dressing room atmosphere needs to be addressed |

Saka holds 570 (the dressing room atmosphere); 811 is the teammates backing him.
FM names the teammate; FM Lens says "a teammate", as for 808 and 926. The
Spanish and Turkish names are translations, not FM's own strings. Promises 2 and
3 stay unnamed: no holder is at your club, and FM shows only your club's promises.

## Not needed work permits (9 November 2026)

FM Lens now asks FM's own rules whether a player needs a permit for his club's
country, the same check FM makes before it gives one. Where FM says no, the
Work permit section shows "Not needed" and offers no Request permit button.
Where FM Lens cannot ask (an unsupported build, a national team, player-coaches
and players with no club team), the section behaves as before.

Packaged release builds of `fix/permit-eligibility` (a28881f), driven through
the accessibility API. Test copies only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Kai Havertz, Germany | Pass. At R. Madrid: "Not needed", no button | Pass. Same | Pass. At Arsenal: "Not needed", no button |
| Riccardo Calafiori, Arsenal: Revoke | Pass. Request permit appears | Pass. Same | Pass, with Merino at Arsenal |
| Then Request permit | Pass. England, Active; both rows in Changes offer Undo | Pass. Same | Pass |
| Guillaume Trani, free agent: Sign for R. Madrid joining 20 Dec 2027, then Cancel transfer | Pass. Changes shows the Club row and the Future transfer row, both "-" with no Undo | Pass. Same | Pass, with Mariona Caldentey signing for Arsenal, joining 15 Aug 2026 |

Mac: FM process 5862 (native) and 7858 (`arch -x86_64`), each with the bridge
injected at launch, test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027).
Windows: FM27 on the test machine, unsaved Arsenal career at 1 Aug 2026, with the
Windows build of the same commit.

The last row is the live check for "Cancellation retires the original signing
Undo" above, which had only been tested against fixtures.

Scans (a throwaway example binary calling the same check, not committed):

| Where | Players | Needs | Not needed | Couldn't ask |
|---|---|---|---|---|
| Windows: Arsenal, Chelsea, Man City, Liverpool, Tottenham, Brentford, Fulham, Everton, plus Havertz | 701 | 169 | 530 | 2 |
| Apple Silicon: Arsenal | 55 | 17 | 38 | 0 |
| Apple Silicon: whole database | 30,314 | 868 | 25,318 | 4,128 player-coaches |

In the Windows and Arsenal scans, every player FM said needs a permit already
held one. Many foreign players at
English clubs come back not needed (Havertz and Frimpong at Arsenal on Windows,
Saliba on the Mac), which matches FM giving them none when asked.

Found on the way: in this Mac save Mikel Merino is on loan from Arsenal at
Real Hispalis and holds an England permit. Revoke was offered but failed safely
with "FM didn't make the change", because FM Lens looked for a permit for his
current club's country (Spain). Nothing was written or logged. Fixed in the
next section.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## Revoke for loaned-out players (9 November 2026)

FM keeps one permit per player per country. For a player on loan, the Work
permit section can show a permit for the country of the club he is on loan
from, but Revoke looked only for one for his current club's country, found
nothing and failed with "FM didn't make the change". Revoke now falls back to
the permit for his parent club's country when there is none for his current
club's, and Undo gives that permit back to the same country.

Packaged release builds of `fix/permit-revoke-loan` (0fbfa96), driven through
the accessibility API. Test copies only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Player | Mikel Merino, at Real Hispalis from Arsenal | Same | Pape Matar Sarr, at Juventus from Tottenham |
| Before | England, Active, Revoke offered | Same | Same |
| Revoke | Pass. Section shows "Not needed"; Changes: Work permit, Active → None, with Undo | Pass. Same | Pass. Same |
| Undo | Pass. "Undone"; England, Active, Revoke offered again | Pass. Same | Pass. Same; a memory scan also shows the England permit back |

"Not needed" after Revoke is FM's own answer for the loan club's country (a
Spanish player in Spain, a Senegalese player under Italy's rules), from the
check added in the section above.

Mac: FM process 18309 (native) and 22026 (`arch -x86_64`, X86-64 translated),
each with the bridge injected at launch, and FM Lens 21044 (native) and 22545
(`arch -x86_64`), test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027).
Windows: FM27 on the test machine, unsaved Arsenal career, with the Windows
build of the same commit.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## Team actions named in Changes (9 November 2026)

A squad action showed in Changes as a mass edit: Lift bans read "Bans",
"Player", "Mass edit" with "Undo mass edit". The log now keeps the action and
the team, so the row is named after the action, tagged with the club (and the
team when it is not the first team), and its button is "Undo all". Mass edits
from the Mass edit dialog are unchanged.

Packaged release builds of `fix/team-action-label` (849c20d), driven through
the accessibility API. Test copies only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Action | Lift bans, Arsenal first team (Hincapié, Saliba, Gabriel) | Same | Heal, Arsenal first team (Bruno Guimarães) |
| Changes row | Pass. "Lift bans", ARSENAL, "3 changes · 3 not undone", Undo all | Pass. Same | Pass. "Heal", ARSENAL, "1 change · 1 not undone", Undo all |
| Rows under it | Each player, Bans, "Lifted 1 ban", Undo | Pass. Same | Injuries, "Healed 1 injury", Undo |
| Undo all | Pass. All undone; squad shows "Lift bans 3 banned" again | Pass. Same | Pass. All undone |
| Other team | Pass. Refresh fitness on U21: "Refresh fitness", ARSENAL, U21 (69 changes), undone | - | - |

Nobody in the Windows test career is banned (1 Aug 2026, preseason), so Heal
took the place of Lift bans there; both go through the same team action and
the same Changes row.

Mac: FM process 27073 (native) and 28356 (`arch -x86_64`, X86-64 translated),
each with the bridge injected at launch, and FM Lens 27903 (native) and 28655
(`arch -x86_64`), test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027).
Windows: FM27 on the test machine, unsaved Arsenal career, with the Windows
build of the same commit.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## Failed connections counted (9 November 2026)

When Connect fails, FM Lens now sends `fm_connect_failed` to PostHog with the
failure's code only. Checked that the event arrives with the code and that a
normal connect still works.

Packaged release builds of `feat/connect-failed-event` (30388b8), driven
through the accessibility API. Test copies only, never saved; Continue was not
pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Connect at FM's main menu, no save loaded | Pass. "No save is loaded in FM. Load one, then connect."; `fm_connect_failed` with code `session.playersNotFound` (07:51 UTC) | Pass. Same message; the same event and code (10:17 UTC) | Pass. Same message; the same event and code (10:48 UTC) |
| Connect with a save loaded | Pass. Connected, 30,314 players; `fm_connected` (08:09 UTC) | Pass. Same; `fm_connected` (10:27 UTC) | Pass. Connected; `app_opened` and `fm_connected` (07:31-07:32 UTC) |

The event carries the code alone, never the message or its parameters. Connect
is disabled while FM is not running or was started without the
helper, so those states never reach the connect call and send no event.

Mac: FM process 52920 (native) and 3611 (`arch -x86_64`, X86-64 translated),
each with the bridge injected at launch, and FM Lens 50559 (native) and 2800
(`arch -x86_64`), test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027).
Launching FM through `nohup` drops `DYLD_INSERT_LIBRARIES` (SIP strips it for
system binaries), so FM started without the bridge; `arch -e` keeps it.
Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit. Connected first in an unsaved Arsenal career; then FM's Quit to
Start Screen, answering No to saving, and FM Lens restarted (6248) before
pressing Connect.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## Max attributes raises CA and PA (9 November 2026)

Max attributes set every attribute to 20 but left current and potential
ability where they were, so FM showed the old CA and PA and could fit the
attributes back down to them. Max attributes for a team, and the profile's
Set all attributes to 20, now also set CA and PA to 200 in the same batch, so
one undo puts them back. Set all attributes to any other value leaves CA and
PA alone.

Packaged release builds of `fix/max-attributes-ability` (b24e895), driven
through the accessibility API (UI Automation on Windows). Test copies only,
never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Max attributes, Arsenal first team | Pass. 1,594 changes; all 29 players CA 200, PA 200 (Saka was 186/188) | Pass. 1,594 changes; all 29 at 200/200 | Pass. 1,374 changes; all 25 at 200/200 (Rice was 182/184) |
| Changes row | Pass. "Max attributes", ARSENAL, Undo all; rows include Current ability 137 → 200 and Potential ability 160 → 200 (Gilberto Mora) | Pass. Same row | Pass. "1,374 changes made" with Undo |
| Undo | Pass. Undo all; every player's CA and PA back to the values before | Pass. Same | Pass. "Undid 1,374 changes"; every CA and PA back |
| Profile, Set all attributes to 20 | Pass. Saka: "55 changes made. Injury proneness and dirtiness set to 1, CA and PA to 200."; header 200/200; Undo back to 186/188 | - | - |

Mac: FM Lens and FM native, then both under `arch -x86_64` (translated), each
FM with the bridge injected at launch, test copy `FM Lens Permit 2026-11-09`
(Arsenal, 8 Dec 2027). Windows: FM27 on the test machine was at its main
menu, so the test loaded `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026) with the Windows build of the same commit.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows (`Lens Test` too). The released 0.7.0 bridge was restored on the
Mac afterwards.

## Free-agent player-coaches signed (9 November 2026)

Sign was offered for free agents who can also coach (their person block sits
0xF8 further into the object), then failed. FM Lens now reads and patches them
at the shifted offsets, and the signing's terms carry a player's job. Without
that job the game gave them a staff job: the first attempt made Pedro (a
free-agent player-coach) Arsenal's Assistant Manager, and FM Lens reported that
FM didn't make the change. Players who hold a coaching job at a club (job code
odd and above 1) no longer show Transfer or Release, since the game moves them
as staff. Players with the same object layout but a player's contract keep
Transfer and Release.

Packaged release builds of `fix/player-coach-sign` (2b0168d), driven through
the accessibility API (UI Automation on Windows). Test copies only, never
saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Sign a free-agent player-coach | Pass. Alan Browne (52064763) to Arsenal; contract to 30 Jun 2028, £44,934 a week, staff list job "Player" | Pass. Alan Browne (52064763) to Arsenal; contract to 30 Jun 2028, £44,934 a week, staff list job "Player" | Pass. Simon Mignolet (8167246) to Arsenal; club Arsenal, contract to 30 Jun 2027, staff list job "Player" |
| Undo | Pass. "Undone at 15:46:51"; free agent, no contract, no staff job | Pass. "Undone at 15:58:06"; free agent, no contract, no staff job | Pass. "Undone at 15:17:40"; free agent, no contract, no staff job |
| Sign later | Pass. Joins 28 Dec 2027; Contract tab shows Future transfer, Arsenal, 28 Dec 2027 | Pass. Joins 28 Dec 2027; Contract tab shows Future transfer, Arsenal, 28 Dec 2027; Changes row "Joins 28 Dec 2027" | Pass. Joins 20 Aug 2026; Contract tab shows Future transfer, Arsenal, 20 Aug 2026; Changes row "Joins 20 Aug 2026" |
| Cancel transfer | Pass. Future transfer gone, Sign back, still a free agent | Pass. Future transfer gone, Sign back, still a free agent | Pass. Future transfer gone, Sign back, still a free agent |
| Club player-coach | Pass. Nicky Clark (61005136, Queen Of The South manager): no Transfer, no Release | Pass. Nicky Clark (61005136, Queen Of The South manager): no Transfer, no Release | Pass. Jay Spearing (28000443, Liverpool coach): no Transfer, no Release |
| Same layout, player's contract: Transfer, Release | Pass. Paul Ifill (109160) Greytown AFC to Arsenal, contract to 30 Jun 2028; then Release, free agent, no contract | Pass. Paul Ifill (109160) Greytown AFC to Arsenal, contract to 30 Jun 2028; then Release, free agent, no contract | Pass. Paul Ifill (109160) Greytown AFC to Arsenal, contract to 30 Jun 2028; then Release, free agent, no contract |

Mac: FM27 native on Apple Silicon (FM process 21066) and under Rosetta (FM
process 27871, code type X86-64 translated), each with the branch bridge
injected and the test FM Lens build run the same way. Test copy `FM Lens
Permit 2026-11-09` (Arsenal, 8 Dec 2027), opened through Load Game and quit
without saving between runs.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026). The probe's `player` command reported "person block shifted by 0xf8
(player-coach)" for each player above.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## Young signings join the senior squad (9 November 2026)

A 20-year-old signed through Sign went to the U21s. The game's own signing
makes the contract with the senior team (contract team and senior team both
the first team) but lists the player in the U21 list and has him play for the
U21. Seen on Windows with Malick Diop (2000399932): Arsenal's U21 list went from
23 to 24 and the senior list stayed at 25. Passing the team id (`Ttea`) does
not change this: it only replaces the destination team, which is already the
senior team. After Sign and Transfer, FM Lens now moves the player to the
senior team: off every youth list of the club that holds him, onto the senior
list, and his team set to the senior team. The move is best effort: when the
lists are not as expected the signing stands and he stays where the game put
him. Sign later is unchanged: the game makes that signing on its day.

The first build of this fix still left Eloi Tost in the U21s under Rosetta.
After a load most squad lists are exactly full (capacity equal to length), and
there the bytes past Arsenal's senior list were not zero, so FM Lens found no
spare slot and stopped. The game itself had just doubled the U21 list's block
to take him (28 to 56 slots). Now, when the senior list is full, the two lists
exchange blocks: the senior list takes the U21 block with the new player added,
and the U21 list takes the old senior block, which still fits it. Both blocks
stay the game's own and keep their capacities. FM Lens first empties the U21
list, then writes both blocks and headers, so neither list ever holds a player
twice or a slot the other list owns. When the senior list is full and the youth
list has not grown enough to take it, the player stays in the U21s as before.

Packaged release builds of `fix/sign-senior-squad` (bbbd117), driven through
the accessibility API (UI Automation on Windows). Test copies only, never
saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Sign a young free agent | Pass. Eloi Tost (2000498391, 20) to Arsenal: plays for the first team, senior list 29 to 30, U21 list stays 28; contract to 30 Jun 2029 | Pass. Eloi Tost (2000498391, 20) to Arsenal: plays for the first team, senior list 29 to 30, U21 list stays 28; contract to 30 Jun 2029 | Pass. Malick Diop (2000399932, 20) to Arsenal: plays for the first team, senior list 26 to 27, U21 list stays 23 |
| Sign with the senior list full | Pass. Gellert and Bili filled the senior block (32 of 32). Abo El Nay then plays for the first team: the senior list took the block the game had grown for the U21s (33 of 56) and the U21 list took the old senior block (28 of 32); FM kept running | Pass. Fabian Gellert (2000419798, 19) and Bili (2000328858, 20) filled the senior block (32 of 32). Rayan Abo El Nay (2000386337, 20) then plays for the first team: the senior list took the block the game had grown for the U21s (33 of 56) and the U21 list took the old senior block (28 of 32); FM kept running | Not reached: Arsenal's senior list had room (26 of 37) |
| Undo | Pass. All four undone, newest first ("Undone at 20:02:27" to "20:02:39"); free agents again, no contract; lists back to 29 and 28 | Pass. All four undone, newest first ("Undone at 19:34:50" to "19:35:19"); free agents again, no contract; lists back to 29 and 28 | Pass. "Undone at 19:22:57"; free agent, no contract; lists back to 26, 23 and 8 |
| Transfer a young player | Pass. Jesse Middleton (2000378586, 19) Brighton to Arsenal: plays for the first team, senior list 29 to 30, U21 list stays 28; Brighton U21 list 36 to 35, no Brighton list holds him | Pass. Jesse Middleton (2000378586, 19) Brighton to Arsenal: plays for the first team, senior list 29 to 30, U21 list stays 28; no Brighton list holds him (35, 35 and 19) | Pass. Jesse Middleton (2000378586, 18) Brighton to Arsenal: plays for the first team, senior list 26 to 27, U21 list stays 23; Brighton U21 list 37 to 36, no Brighton list holds him |
| Sign an older free agent | Pass. Patrick Berg (53099570, 30) to the first team, senior list 30 to 31; Undo ("Undone at 20:04:03") returned him to free agent, list back to 30 | Pass. Patrick Berg (53099570, 30) to the first team, senior list 30 to 31; Undo ("Undone at 19:37:36") returned him to free agent, list back to 30 | Pass. Solly March (29090530, 31) to the first team, senior list 27 to 28; Undo ("Undone at 19:28:18") returned him to free agent, list back to 27 |

Mac: FM27 native on Apple Silicon (FM process 57334, code type ARM64) and under Rosetta (FM
process 52451, code type X86-64 translated), each with the branch bridge
injected and the test FM Lens build run the same way. Test copy `FM Lens
Permit 2026-11-09` (Arsenal, 8 Dec 2027), opened through Load Game and quit
without saving between runs. Arsenal's lists on load: senior 29 and U21 28, both exactly full.
Team lists read with the probe's `teams 602`, list headers at team + 0x38.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026).

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5 on Windows.
The released 0.7.0 bridge was restored on the Mac afterwards.

## Typed dates read right in the Mac app (9 November 2026)

Typing `20072028` into Joins in Sign gave 28/12/2027 on the Mac. The Mac app
runs in WebKit, whose date input never moves on from the day to the month
after two digits, so every digit landed in the day and the rest of the date
came from what was there before. The Windows app runs in Chromium, which moves
on by itself. The native control cannot be changed, so every date in FM Lens
(Sign, Transfer, Loan, the contract filter, the date fields in Edit and Mass
edit) is now a text field typed in the order of the app's language
(`dd/mm/yyyy`, `dd.mm.yyyy` in Turkish): digits fill day, month and year and
the separators write themselves. The click that enters the field selects the
whole date, so typing replaces it. The browser's calendar stays behind a button
in the field.

The first build left the calendar open on the Mac after a day was picked or
another field was clicked: WebKit closes its calendar only when the date input
loses focus, and the hidden input never had it. The hidden input now takes
focus before the calendar opens, and a digit typed while it has focus moves to
the text field.

Packaged release builds of `fix/sign-joins-date` (57feaa6), driven through the
accessibility API and clicks (UI Automation and clicks on Windows). Test copies
only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Click Joins and type `20072028` | Pass. Reads 20/07/2028 | Pass. Reads 20/07/2028 | Pass. Reads 20/07/2028 |
| Calendar button | Pass. Opens on July 2028 with 20 marked; picking 21 writes 21/07/2028 | Pass. Opens on July 2028 with 20 marked; picking 21 writes 21/07/2028 | Pass. Opens on July 2028 with 20 selected; picking 21 writes 21/07/2028 and closes it |
| Calendar closes on leaving | Pass. Clicking back into the field closes it | Pass. Clicking back into the field closes it | Pass. Clicking back into the field closes it |
| Type `20072028` with the calendar open | Pass. The field reads 20/07/2028 and the calendar closes | Pass. The field reads 20/07/2028 and the calendar closes | Not the same: Chromium's calendar holds the keyboard, so the digits change nothing; a click in the field closes it and typing works |
| Sign with Joins and Contract end typed | Pass. Patrick Berg (53099570, 30), Joins `08122027`, Contract end `30062029`: Arsenal, "Contract to 30 Jun 2029" | Pass. Patrick Berg (53099570, 30), Joins `08122027`, Contract end `30062029`: Arsenal, "Contract to 30 Jun 2029" | Pass. Solly March (29090530, 31), Joins `13072026`, Contract end `30062029`: Arsenal, "Contract to 30 Jun 2029" |
| Undo | Pass. "Undone at 22:02:03"; free agent again | Pass. "Undone at 22:09:30"; free agent again | Pass. "Undone at 22:20:45"; free agent again |

Mac: FM27 native on Apple Silicon (FM process 71253, code type ARM64) and under
Rosetta (FM process 75525, code type X86-64 translated), each with the branch
bridge injected and the test FM Lens build run the same way. Test copy `FM Lens
Permit 2026-11-09` (Arsenal, 8 Dec 2027), opened through Load Game and quit
without saving between runs.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026). The build of the first commit (0ec9f54) passed the same typing, calendar,
Sign and Undo checks there before the rebuild.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5 on Windows.
The released 0.7.0 bridge was restored on the Mac afterwards.

## Calendar follows the game date (10 November 2026)

The calendar of a date field was the browser's own, and it had three faults.
An empty field, such as "Contract ends by" in Filters, opened on the
real-world day instead of the game date. On Windows, Chromium's calendar kept
every key, so a date typed while it was open went nowhere. On the Mac it needed
a hidden input to hold focus while it was open, and screen readers could not
see that input.

FM Lens now draws the calendar itself. It opens on the field's date, or else
on the game date, with the game day ringed. Arrow keys and Page Up/Down move
through it, Escape closes it without closing the dialog behind it, and a digit
sends focus to the text field so the typed date lands there. Every day and
step is a labelled button. A press on the month, a weekday or a day out of
range first moved focus out of the calendar, so the keys stopped working and
Escape closed the dialog; any press inside now leaves focus on the day.

Packaged release builds, driven through the accessibility API and clicks (UI
Automation and clicks on Windows). Windows ran `fix/date-calendar` (1db332b).
The Mac ran 9acce12, the next branch on top of it, which leaves the calendar
files as they are. Test copies only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Empty "Contract ends by" opens on the game date | Pass. December 2027 (game date 8 Dec 2027) | Pass. December 2027 (game date 8 Dec 2027) | Pass. July 2026 with 13 ringed (game date 13 Jul 2026) |
| Type `30062029` with the calendar open | Pass. The field reads 30/06/2029 and the calendar closes; 18,500 players | Pass. The field reads 30/06/2029 and the calendar closes; 18,500 players | Pass, after a press on the month label. "Contract ends by: 30 Jun 2029"; 19,409 players |
| Reopen | Pass. Opens on June 2029 | Pass. Opens on June 2029 | Pass. Opens on June 2029 |
| Arrow keys | Pass. Right then Return writes 01/07/2029 | Pass. Right then Return writes 01/07/2029 | Pass, after a press on the month label (13 November, build 8 of `Iamdejman/position-edits`, game date 30 Jun 2027). Right then Return writes 01/07/2027; "Contract ends by: 1 Jul 2027" and the calendar closes |
| Escape | Pass. Closes only the calendar; filter cleared, 30,314 players | Pass. Closes only the calendar; filter cleared, 30,314 players | Pass, after a press on the month label, in Filters and in Sign: the calendar closes and the dialog stays |
| Sign dialog | Pass. Joins starts on 08/12/2027 | Pass. Joins starts on 08/12/2027 | Pass. Solly March (29090530, 31) to Arsenal: Joins opens on July 2026; 14 writes 14/07/2026, 13 writes it back; `30062029` typed into Contract end with its calendar open; "Contract to 30 Jun 2029"; Undo ("Undone at 23:19:54"), free agent again |
| Screen readers | Pass. A group named Calendar, each day a named control | Pass. A group named Calendar, each day a named control | Pass. A window named Calendar with labelled buttons |

Mac: FM27 native on Apple Silicon (FM process 38718, code type ARM64) and under
Rosetta (FM process 83781, code type X86-64 translated), each with the branch
bridge injected and the test FM Lens build run the same way. Test copy `FM Lens
Permit 2026-11-09` (Arsenal, 8 Dec 2027), opened through Load Game and quit
without saving between runs. The build of the first commit (e9c1653) also
passed on Apple Silicon a Sign with both dates typed (Patrick Berg, "Contract
to 30 Jun 2029", Undo at 22:48:47) and Date of birth in Edit opening on the
player's month.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
1db332b, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul 2026).

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5 on Windows.
The released 0.7.0 bridge was restored on the Mac afterwards.

## Ten list, profile and dialog fixes (10 November 2026)

1. Finances: a club's Finances section was hidden when its transfer budget was
   negative, because any negative budget read as "not set". FM makes the
   budget negative when a club overspends. Only FM's -1 now reads as not set,
   and a negative budget shows in red.
2. Staff: the manager of a national team with no club job read "Unemployed".
   He is now a Manager at that team in the list, the profile and the job
   filters.
3. Club pickers listed women's clubs first. They now list the clubs of the
   person's side of the game first.
4. More stayed open after Export, Mass edit and Clone & templates. It now
   closes once the dialog an action opened is gone, and focus goes back to
   More.
5. Templates: Save removed the Undo of a clone. Save now keeps the preview,
   the result and its Undo.
6. Templates: the picker reset after a template was loaded. It now shows the
   template in use.
7. Templates: the first Save gave no confirmation. Save and Delete now confirm
   under their buttons.
8. Squad: a click on a row did nothing. A click on a row, or on the name, now
   opens the player in the player list with the filters cleared.
9. Changes: the count included entries from an earlier game, which can no
   longer be undone. It now leaves them out.
10. Profile header: a long name or summary wrapped and pushed the tabs down.
    The name stays on one line, the summary is always two lines and the status
    chips scroll, so the tabs no longer move between people or when editing.

Packaged release builds of `fix/ui-ten` (9acce12), driven through the
accessibility API and clicks (UI Automation and clicks on Windows). Test copies
only, never saved; Continue was not pressed.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| 1. Finances with a negative transfer budget | Pass. Arsenal: Finances shown, transfer budget -£2,097,590 in red | Pass. Arsenal after a Release of Patrick Berg: -£92,646 in red; in the second copy -£2,097,590, where FM shows "(£2.09M)" | Pass. Brighton: budget set to £0, then Carlos Baleba released; after Reload the transfer budget reads -£527,069 in red and Finances is shown |
| 2. National-team managers | Pass. Thomas Tuchel, 54: Manager, England. Carlo Ancelotti, 68: Manager, Brazil | Pass. Thomas Tuchel, 54: Manager, England | Pass. Thomas Tuchel: Manager, England. Carlo Ancelotti: Manager, Brazil |
| 3. Club picker order | Pass. Men's clubs first (Blu-neri Milano, R. Madrid, Barcelona, Arsenal 9,019); no women's club in the first 8 | Pass. Men's clubs first (Blu-neri Milano, R. Madrid, Barcelona, Arsenal 9,019) | Pass. Arsenal 8,950 first, no women's club in the first 8; Brighton & Hove Albion 7,050 before its women's club 6,750 |
| 4. More closes | Pass. Closed after Export, Mass edit and Clone & templates | Pass. Closed after Export, Mass edit and Clone & templates | Pass. Closed after Export, Mass edit and Clone & templates |
| 5. Save keeps the clone's Undo | Pass. "67 changes applied." and Undo still there after Save; Undo: "Undid 67 changes." | Pass. "67 changes applied." and Undo still there after Save; Undo: "Undid 67 changes." | Pass. "61 changes applied." and Undo still there after Save; Undo: "Undid 61 changes." |
| 6. Picker keeps the template | Pass. Still on the saved template after reopening | Pass. Still on the saved template after reopening | Pass. Shows the saved template, and stays on it when chosen in a reopened dialog |
| 7. Save and Delete confirm | Pass. "Template saved."; "Template deleted." | Pass. "Template saved."; "Template deleted." | Pass. "Template saved."; "Template deleted." |
| 8. Squad row opens the player | Pass. Bukayo Saka by name, Nico Paz by row; each opened in Players | Pass. Declan Rice by name, Nico Paz by row; each opened in Players | Pass. Declan Rice by row, Bukayo Saka by name; each opened in Players |
| 9. Changes count without earlier games | Pass. "Changes 1" before; after FM loaded another game: "Changes" with no count, entries read "Earlier game" ("68 changes · 67 undone") | Pass. "Changes 4" before; after: "Changes" with no count, entries read "Earlier game" ("71 changes · 67 undone") | Pass. "Changes 3" before; after: "Changes" with no count, entries read "Earlier game" ("64 changes · 61 undone") |
| 10. Profile header | Pass. Alex Oxlade-Chamberlain: name on one line, tabs at the same height in view and edit | Pass. Alex Oxlade-Chamberlain: name on one line, tabs at the same height in view and edit | Pass. Alex Oxlade-Chamberlain: name on one line, tabs at the same height (Y 338) in view and edit |

How the two rare states were reached. Negative budget: FM Lens never writes a
budget below zero, FM does, so the budget was set to £0 and a contracted player
released through FM Lens; the Mac copy `FM Lens Exact Wage 2026-11-08` already
has Arsenal at -£2,097,590. Earlier game: FM Lens stayed open while FM loaded
another game without saving, then Reload.

Mac: FM27 native on Apple Silicon (FM processes 38718 then 39658, code type
ARM64) and under Rosetta (FM processes 83781 then 38386, code type X86-64
translated), each with the branch bridge injected and the test FM Lens build
run the same way. Test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027),
then `FM Lens Exact Wage 2026-11-08` for checks 1 and 9, both opened through
Load Game and quit without saving.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026), loaded again through Load Game without saving for check 9.

The bridge is the same as in 1db332b. Main career SHA-256 stayed
3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5 on Windows. The released
0.7.0 bridge was restored on the Mac afterwards.

## Edit reads Done while editing (10 November 2026)

In edit mode the toggle in a profile's header still read "Edit". It now reads
"Done" and ends the editing, like Done in the footer. Both labels are always
laid out, one of them unseen, so the button keeps its width and nothing beside
it moves.

Packaged release builds of `fix/edit-done` (74ef806), driven through the
accessibility API (UI Automation on Windows). Test copies only, never saved;
Continue was not pressed. Nothing was applied.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Edit reads Done while editing | Pass. Declan Rice: "Edit", then "Done" with Discard, Apply and Done in the footer | Pass. Declan Rice: "Edit", then "Done" with Discard, Apply and Done in the footer | Pass. Kylian Mbappé: "Edit", then "Done" with Discard, Apply and Done in the footer |
| Done ends the editing | Pass. Reads "Edit" again, footer gone | Pass. Reads "Edit" again, footer gone | Pass. Reads "Edit" again, footer gone |
| Nothing moves | Pass. Button, Compare and the tabs in the same place in both states | Pass. Button, Compare and the tabs in the same place in both states | Pass. Button at 1087, 218 in both states; Compare at 999, tabs at Y 338 |

Mac: FM27 native on Apple Silicon (FM process 58420, code type ARM64) and under
Rosetta (FM process 56808, code type X86-64 translated), each with the branch
bridge injected and the test FM Lens build run the same way. Test copy `FM Lens
Permit 2026-11-09` (Arsenal, 8 Dec 2027), opened through Load Game and quit
without saving.

Windows: FM27 on the test machine (FM process 7016) with the Windows build of
the same commit, in `Lens Test` (a copy of the main save, Arsenal, 13 Jul
2026).

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The released 0.7.0 bridge was restored on the Mac afterwards.

## FM27 27.0.1 (10 November 2026)

FM27 27.0.1 (Steam build 26385295) moved every address FM Lens uses. The three
new profiles are in `profiles/fm27/`; how they were made is in
[recon/fm27-steam-26385295.md](recon/fm27-steam-26385295.md). This is the run
of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

Packaged FM Lens 0.7.2 built from `feat/fm27-27.0.1-profiles` (0cfebf8), driven
through the accessibility API (UI Automation on Windows). Every edit was read
back with `fmlens-probe` of the same commit. Test copies only.

Read checks (`scripts/check-build.sh`): 15 of 15 on Apple Silicon
(`reports/build-check/2A2D0ED6-324E-3D0D-A27D-10AEDBD0E270-20261110-181122`) and
15 of 15 under Rosetta
(`reports/build-check/94CDDC80-8474-327A-85E0-E4FF95DC6893-20261110-184925`).
On Windows `fmlens-probe health` named the build "FM27 Steam build 26385295
(27.0.1)" and passed 12 of 12; `info` gave game_plugin.dll size `0x17cb9000`,
timestamp `0x6ae8b5a4`.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. UUID 2A2D0ED6, Arsenal, 8 Dec 2027 | Pass. UUID 94CDDC80, Arsenal, 8 Dec 2027 | Pass. 25,025 players, the human manager, Arsenal, 28 Jul 2026 |
| Player attribute | Pass. Bukayo Saka Heading 9 to 12 (stored 46 to 60) | Pass. Saka Heading 12 to 14 (stored 70) | Pass. Saka Heading 9 to 12 (stored 45 to 60) |
| Contract wage | Pass. Saka 300,000 to 310,000 | Pass. Saka 310,000 to 320,000 | Pass. Saka 300,000 to 310,000 |
| Add injury, then Heal | Pass. Abdominal strain from 8 Dec 2027, back 26 to 30 Dec; Heal: none | Pass. Injury added; Heal: none | Pass. Abdominal strain from 28 Jul 2026, back 16 to 21 Aug; Heal: none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then "England: active" | Pass. Gabriel: none, then "England: active" | Pass. Gabriel: none, then "England: active" |
| Loan, then End loan | Pass. Ethan Nwaneri to Barcelona, 8 Dec 2027 to 30 Jun 2028; back at Arsenal | Pass. Nwaneri to Barcelona; back at Arsenal | Pass. Saka to Barcelona, 28 Jul 2026 to 30 Jun 2027; back at Arsenal |
| Transfer club to club | Pass. Paul Ifill, Greytown AFC to Arsenal, 1,000 a week to 30 Jun 2028 | Pass. Ifill, Arsenal to Barcelona | Pass. Ifill, Greytown AFC to Arsenal, 1,000 a week to 30 Jun 2028 |
| Release | Pass. Ifill a free agent, no contract | Pass. Ifill a free agent | Pass. Ifill a free agent, no contract |
| Sign later, then Cancel transfer | Pass. Arsenal on 20 Dec 2027 (offer 366); cancelled | Pass. Arsenal on 20 Dec 2027 (offer 366); cancelled | Pass. Arsenal on 10 Aug 2026 (offer 1388, 44 to 45 future transfers); cancelled, 44 again |
| Sign now | Pass. Ifill at Arsenal | Pass. Ifill at Arsenal | Pass. Ifill at Arsenal, 1,000 a week to 30 Jun 2028 |
| Club balance | Pass. Arsenal 190,798,094 to 200,000,000 | Pass. Arsenal 199,934,557 to 210,000,000 | Pass. Arsenal 334,756,885 to 340,000,000 |
| Max tactics | Pass. First team, 30 changes | Pass. U21 (team 28112), 28 changes, values at 10000 | Pass. First team (team 459), 25 changes, values at 10000 |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Pass. Bans 3 to 0; 17 unhappy cleared | Pass. Neilor Oldoni's ban lifted; Heal 1 change | Pass. Heal 1 change, Refresh fitness 54, Remove unhappiness 4; no Arsenal ban to lift |
| Staff attribute | Pass. Nicolas Jover Fitness 3 to 6 (stored 15 to 30) | Pass. Jover Fitness 6 to 8 (stored 40) | Pass. Jover Fitness 3 to 6 (stored 15 to 30) |
| Nation field | Pass. England youth rating 135 to 140 | Pass. England youth rating 135 to 140 | Pass. England youth rating 135 to 140 |
| Undo in Changes | Pass. Youth rating back to 135, "135 changes · 1 undone" | Pass. Back to 135, "179 changes · 1 undone" | Pass. Back to 135, "42 changes · 1 undone" |
| FM shows it | Pass. Heading 12 on Saka's profile at once; news "Paul Ifill deal falls through"; 30-man squad with Nwaneri back | Pass. Heading 14 and £325K p/w on Saka's profile | Pass. Inbox: "Paul Ifill deal falls through", "Gabriel granted work permit" |
| FM kept running | Pass | Pass | Pass. `fm` responding after every action |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-27.0.1-2026-11-10` | Pass. That save loaded: Heading 12, wage 310,000, Jover Fitness 6, balance 200,000,000, youth rating 135, Ifill at Arsenal | Pass. Saved as `FM-Lens-27.0.1-Windows`, FM quit and started again (process 7140), that save loaded: Heading 12, wage 310,000, Jover Fitness 6, balance 340,000,000, youth rating 135, Ifill at Arsenal, Gabriel's permit active, tactics at 10000, 44 future transfers |

On Windows seven of the 26 functions FM Lens has the game run are protected, so
their place in the file could not be compared with 27.0.0 (see the recon note).
Each ran here in the game: `add_injury` (Add injury), `remove_work_permit`
(Revoke), `withdraw_offers` (Release, Transfer), `start_loan` (Loan),
`date_value` and `map_insert` (Sign later), `maximise_tactics` (Max tactics).

Notes:

- Max tactics reports only the players it changed. On the Rosetta run Arsenal's
  first team was already at the maximum in the loaded save and read "No changes
  made", so the check used the U21 team.
- FM rounds the wage in a profile's header: 310,000 shows as £300K p/w and
  320,000 as £325K p/w. The stored wage is the one set.
- `fmlens-probe injuries 602` stops at Gabriel on this build as it did on
  27.0.0. FM Lens itself lists and heals injuries.

Mac: FM27 27.0.1 native on Apple Silicon (FM process 98125, FM Lens 98521) in
the test copy `FM Lens Permit 2026-11-09` (Arsenal, 8 Dec 2027), saved only as
the new file `FM-Lens-27.0.1-2026-11-10`. Then under Rosetta (FM process 1006,
started with `arch -x86_64` and the packaged universal bridge) in that new
save, quit without saving.

Windows: FM27 27.0.1 on the test machine (FM process 5016, FM Lens 4168) with
the installer CI built from the same commit, in `FM Lens Persist Check` (a copy
of the main save, Arsenal, 28 Jul 2026), saved only as the new file
`FM-Lens-27.0.1-Windows`. No other save changed.

Main career SHA-256 stayed 3ADEB4FD...BD956000 on Mac and AF20CBAC...2CB747E5
on Windows. The installed bridge was restored on the Mac afterwards.

### The published 0.7.3

The same checks in short, with the files users download: FM Lens 0.7.3 from
`fm-lens-releases` (tag `v0.7.3`, 3b77b0b), which differs from the build above
only in its version, notes and translations.

| | Apple Silicon | Rosetta | Windows |
|---|---|---|---|
| Build | `FM-Lens-0.7.3-macos-universal.zip`, bridge SHA-256 D1CD89AD...72D3B2DB | The same app, started with `arch -x86_64` | `FM-Lens-0.7.3-windows-x64-setup.exe` |
| Processes | FM 15956, FM Lens 16283 | FM 16659 and FM Lens 17919, both translated | FM 7140, FM Lens 4576 |
| Connects | Pass. 30,314 players, 8 Dec 2027, no read-only notice | Pass. The same | Pass. 28 Jul 2026, no read-only notice |
| Attribute edit | Pass. Jover Fitness 6 to 9, probe read 45 (9) | Pass. Jover Fitness 6 to 9, probe read 45 (9) | Pass. Saka Heading to 13, shown after Reload |
| Game action | Pass. Saka: abdominal strain added (back 26 to 30 Dec 2027), then healed | Pass. The same | Pass. Saka: abdominal strain added (back 16 to 21 Aug 2026), then healed |
| FM afterwards | Running, quit without saving | Running, quit without saving | Running, not saved |

Mac: both runs loaded `FM-Lens-27.0.1-2026-11-10` and saved nothing. That file
kept its size and date, every career kept its SHA-256, and the installed bridge
was not changed. Windows: the session that loaded `FM-Lens-27.0.1-Windows`.

Game Pass on 27.0.1 has no profile yet, so FM Lens is read-only there.

## Base transfer valuation (10 November 2026)

FM Lens previously read only the asking price, not a player's transfer valuation.
The Contract tab now has a read-only Base transfer value alongside Asking price.
It reads the stored base value in pounds, not the manager-specific scouting range.
A missing mapping, negative value or FM's 300,000,000 marker returns unavailable;
a player without a team has a zero valuation, matching the game's getter.
The field is not added to the editor or template whitelist.

Static evidence on Steam 26385295 (27.0.1): ARM64's range getter at `0xD55D2C`
reads `player+0x22C` at `0xD55DBC`, after checking the team at `+0x128`.
Its caller at `0x2D3ED98` publishes the results as `min_player_value` and
`max_player_value`. The Intel counterpart reads `+0x22C` at `0xE04909`, also
after checking the team at `+0x128`. Windows' valuation consumer at `0xBA2150`
reads `+0x234` at `0xBA2197`, after checking `+0x130`, and handles 300,000,000
separately. The two platform layouts now map those fields. The optional offset
keeps external layouts without a mapping compatible and unavailable.

Read-only live checks: FM process 26049, ARM64 UUID
`2A2D0ED6-324E-3D0D-A27D-10AEDBD0E270`, started through Steam with the installed
bridge. Explicitly selected `FM-Lens-27.0.1-2026-11-10` in Load Game, Arsenal,
8 December 2027. Saka (28122642) reads 137,779,209, asking price unset; FM's
profile shows a £100M to £138M range. Messi (7458500) reads 2,585,359, asking
price unset. The base value is not presented as an exact reproduction of that
FM range. No edits, Continue or saves were performed.

The main career SHA-256 before the check was
`3ADEB4FDEF1C5928A5F396E719C9216842282665AF21E9E8A3B8E803BD956000`.
Local diagnostics and binary scratch are ignored under `reports/transfer-value/`.

Packaged-app check on Apple Silicon (debug bundle, same FM process and copy,
8 December 2027): Saka's Contract tab shows Base transfer value £137,779,209
beside Asking price Not set. His share card's Value reads £137.8m. In the same
app, Copy image put a 1080x1350 PNG on the clipboard and Copy caption copied
the caption. Read only: no edits, Continue or saves.

Windows (installer `FM Lens_0.7.3_x64-setup.exe` from PR 202's CI, FM27 27.0.1,
`FM-Lens-27.0.1-Windows`, 28 July 2026): Saka's Contract tab shows Base transfer
value £121,323,339 and his share card's Value reads £121.3m. Copy image put a
1080x1350 PNG on the clipboard, and Save PNG wrote
`bukayo-saka-post-2026-07-28.png` (148,168 bytes) to `Documents\FM Lens\Exports`.
Read only.

Intel (Rosetta: FM started with `arch -x86_64` and the bridge, the debug bundle
also under `arch -x86_64`, the same `FM-Lens-27.0.1-2026-11-10` copy): profile
"FM27 Steam build 26385295 (27.0.1, macOS, Intel)". Saka's Base transfer value
reads £137,779,209, as on Apple Silicon. Copy image put a 1080x1350 PNG on the
clipboard, byte for byte the Apple Silicon card; Save PNG wrote
`bukayo-saka-post-2027-12-08.png` to `~/Documents/FM Lens/Exports` (removed
afterwards); Copy caption copied the caption.

## Birth years in long careers (10 November 2026)

The players and staff checks took a birth year after 2020 as a misread, so a long
career, whose youth players are born later, would have turned players' details
and staff read-only. The limit is now the in-game year when the date is read,
and 2020 when it is not. Problem reports now list the checks that did not pass,
with their counts and notes, in a "Checks that did not pass" section.

Read-only check on Apple Silicon (FM process 26049, Steam 26385295, the
`FM-Lens-27.0.1-2026-11-10` copy, 8 December 2027): `fmlens-probe health` with
this change passes all 12 checks, players 2,000 of 2,000 and staff 2,000 of
2,000. No edits, Continue or saves. On Windows (the session above) the packaged
app connected with no read-only banner. Intel (the Rosetta session above):
`fmlens-probe health` passes all 12 checks, players and staff 2,000 of 2,000,
and the app connected with no read-only banner.

The editor wrote birth dates up to 2020-12-31 only. It now writes them up to the
game's date when that is later, for players and officials. `fmlens-probe fields`
on the same copy shows `date_of_birth` from 1940-01-01 to 2027-12-08, the
in-game date.

Packaged-app writes on Saka (born 2001-09-05), in each test copy:

- Apple Silicon (debug bundle, 8 December 2027): 15/06/2028 is marked invalid.
  15/06/2025 applies, the probe reads 2025-06-15 back, and health passes all 12
  checks with it. Undo in Changes restores 2001-09-05.
- Windows (installer above, 28 July 2026): 15/06/2028 is marked invalid.
  15/06/2025 applies ("1 change applied.", age 1), and a reload shows no warning
  banner. Undo in Changes restores age 24.
- Intel (Rosetta session above, 8 December 2027): 15/06/2028 is marked invalid.
  15/06/2025 applies ("1 change applied.", age 2), the probe reads 2025-06-15
  back, health passes all 12 checks with it, and a reload shows no warning
  banner. Undo in Changes restores 2001-09-05.

No test copy was saved, and the main careers' SHA-256 did not change.

## Email before first use (10 November 2026)

FM Lens asks for an email address once on each computer before it opens, and
sends it to the Kit form the website uses (`app/src/EmailGate.tsx`).

- Apple Silicon (debug bundle): the screen shows at first start. Kit refuses
  `fmlens-check@localhost`; the screen says "That did not work. Check the
  address and try again." and stays.
- Windows (installer above, on an AWS address): Kit quarantined the same address
  and answered with its reCAPTCHA page. The app opened that page in the browser
  and went on to Connect. Kit holds a quarantined address until the page is
  completed; it was not completed here. To show the screen again, the stored
  flag was removed from WebView2's storage.
- Intel (Rosetta session above): with the stored flag removed, the screen shows
  at start. Kit refuses `fmlens-check@localhost`, as on Apple Silicon, and the
  screen stays. The flag was left removed, as it was before the checks.

## Email through FM Lens's relay (11 November 2026)

The email screen now posts the address to the relay's `POST /subscribe`, which
adds it to Kit form 10172074 with Kit's API (`relay/index.js`). The app no
longer talks to Kit, so Kit's reCAPTCHA page never comes up.

- Windows (installer from this branch's CI run, on an AWS address, where Kit
  quarantined the old form post): with the stored flag removed from WebView2's
  storage, the screen shows at start. The user's own address went through and
  the app went straight to Connect, with no browser page. Kit lists the address
  as inactive, added to form 10172074 at 23:17 UTC, so Kit's confirmation email
  goes out as before.
- Apple Silicon (debug bundle from this branch): with the stored flag removed,
  the screen shows at start. `fmlens-check@localhost` is refused by the relay;
  the screen says "That did not work. Check the address and try again." and
  stays. The same address as on Windows then went straight to Connect.
- Intel (the same bundle under `arch -x86_64`, translated): with the flag
  removed again, the screen shows at start, and the same address went straight
  to Connect.

After all three, Kit still holds one record for the address, inactive and
created at 23:17 UTC: sending an address Kit already has adds no duplicate.

Confirmation: a second new address, sent from the Apple Silicon app at 23:32
UTC, got Kit's "Confirm your email for FM Lens" email within a minute. After its
link was clicked, Kit lists it as active. Sending it again from the Intel app
went straight to Connect and left it active, still one record on the form.

The Mac flag was removed afterwards, as it was before the checks.

## Signups confirmed without an email (11 November 2026)

The relay now adds each address to Kit as active, and the form's "Send
confirmation email" (Kit, Newsletter site, Sign Up Form) is off, so Kit
auto-confirms signups. Deployed to `fm-lens-report-relay` at 00:27 UTC.

- A new address sent to the deployed relay's `POST /subscribe` answered
  `{ "subscribed": true }`. Kit lists it as Confirmed, with no email sent.
- An address Kit already held as unconfirmed, sent again, turned Confirmed: the
  signups waiting on the old confirmation email were confirmed this way.

## The published 0.7.4 (11 November 2026)

FM Lens 0.7.4 from `fm-lens-releases` (tag `v0.7.4`, db0d43f), checked with the
files users get. `latest.json` names 0.7.4 for `darwin-aarch64`,
`darwin-x86_64` and `windows-x86_64`.

| | Apple Silicon | Rosetta | Windows |
|---|---|---|---|
| Build | The installed 0.7.3, updated through `latest.json` | The same app, started with `arch -x86_64`, X86-64 (translated) | The installed 0.7.3, updated through `latest.json` |
| Update | Pass. Updated itself to 0.7.4 | - | Pass. Found 0.7.4, Relaunch to update installed it |
| Email screen | Shown, as the stored flag was removed after the relay checks. The user's address went on to What's new | Not shown. Straight to Connect | Not shown. The address was already saved |
| What's new | Pass. 0.7.4 | - | Pass. All six lines, in English |
| Connects | Not run, FM was not open | Not run | Pass. 25,025 players, no read-only notice |

`FM-Lens-0.7.4-macos-universal.zip` from the release holds an app with x86_64
and arm64, reports 0.7.4, includes `libfmlens_bridge.dylib` and is signed ad hoc.

Windows: FM was running the test career from earlier checks. On connect FM Lens
put back a freeze left from an earlier session ("Freezes from last time are back
on: Money: Arsenal"). No edits were made and the career was not saved.

## Site signup through the relay (11 November 2026)

The download page's form now posts the address to the relay's `POST /subscribe`
(`site/signup.js`) instead of Kit's form, so visitors no longer reach Kit's
reCAPTCHA page.

Checked on a local copy of `site/` with analytics turned off, against the live
relay: an address the relay refuses shows the error and starts no download, and
a real address goes through. Kit still holds one active record for it. On
getfmlens.com after the deploy, `signup.js` no longer names `app.kit.com`, and
the relay answers the page's preflight with 204.

## Unhappiness that came back after Continue (11 November 2026)

Report: Remove unhappiness and Max morale on Arsenal, then Continue, and FM's
"Squad unhappy with club situation" came again the next day, with the same
players unhappy and their morale down. Two causes, both in how the game keeps
this state, read from `game_plugin` (macOS arm64, Steam build 26385295; the
record offsets are the same in the Windows `game_plugin.dll`).

**Reasons were deleted, not ended.** A contract's record of reasons to be
unhappy (`[contract+0x30]`) is a `u8` count, a ring of ten pointer slots from
+8, and at +0x58 the slot of the oldest. An entry is 28 bytes: the date it began
at +0, the date it ended at +4 (1 January 1900 while it lasts), the reason at
+0x16 and its kind at +0x18. Entries sit 28 bytes apart, so one may be aligned
to four bytes only. The game's own Remove unhappiness writes today's date, as
the game holds it with its flags, over the ended date of each entry that lasts,
and leaves the entry listed. An ended entry is what stops the game from raising
the same reason again: it waits 10 days after the last one of its kind ended,
or 30, 90 or 120 by reason. FM Lens set the count to 0, which left nothing to
wait on.

**The atmosphere score is reused for seven days.** A team's dynamics record
(`[[team+0xA0]+0xC8]`, with the team back at +0x40) keeps the dressing room
atmosphere at +0xCB with the date it was worked out at +0xA8, and the support
for the manager at +0xCE with its date at +0xAC. FM's Dynamics screen works the
score out afresh; the game's own logic reuses it until it is seven days old.
Under -40 the squad complains (reasons 570 and 571). Arsenal on 10 December
2027 held -62, worked out on 7 December, so the complaint kept coming whatever
the players' morale now was.

The fix:

- Remove unhappiness, on a player's Mood tab and as a team action, ends each
  lasting reason with today's date as the game does. Undo has them last again.
- A write to morale, happiness, playing time happiness or unhappiness resets
  the two dates of every team of the player's club, so the game works the
  scores out again from how the players feel now. A record that does not point
  back at its team, or whose date is not a day of this year or the last, is
  left alone.
- Reasons are read through the ring, so a list that has wrapped reads in order.

Checked without writing, on the running career (native macOS FM, 10 December
2027): `fmlens-probe concerns UID` reports what the plan would end and the
dates of the squad's scores.

| Player | Entries | Plan | Arsenal first team |
|---|---|---|---|
| Bukayo Saka | 1, since 10 Dec 2027, reason 570 | Ends 1 | Atmosphere and support both worked out 7 Dec 2027 |
| David Raya | 1, since 10 Dec 2027, reason 811 | Ends 1 | The same |
| Declan Rice | 1, since 10 Dec 2027, reason 811 | Ends 1 | The same |
| Martin Ødegaard | 1, since 10 Dec 2027, reason 811 | Ends 1 | The same |
| Tommy Setford | No record | Nothing to end | The same |

Saka's and Raya's entries are at addresses aligned to four bytes; the first
build of the plan skipped them and the check caught it.

In the browser preview's sample data: Remove unhappiness on Northbridge FC's
first team made 18 changes and Undo brought all 18 back; on Søren Yılmaz's Mood
tab it logged "Reasons to be unhappy 2 → 0" and the list read "Nothing makes
him unhappy".

### Happiness that went back after Continue

The game does not keep a contract's happiness as written. It puts it inside a
band, set by the worst reason to be unhappy that lasts, or by morale when no
reason counts (macOS arm64 build 26385295, the function at 0x2028BFC):

| What holds it | Happiness |
|---|---|
| Worst lasting reason of kind 1 | -40 to -20 |
| Kind 2 | -60 to -40 |
| Kind 3 or 4 | -80 to -60 |
| Kind 5 | -100 to -80 |
| Kind 6, 99 or 100 | -100 |
| Any other kind | Left where it is |
| No reason that counts, morale 18 to 20 | 80 to 100 |
| Morale 15 to 17 | 60 to 80 |
| Morale 13 or 14 | 40 to 60 |
| Morale 11 or 12 | 20 to 40 |
| Morale 10 or less | -20 to 20 |

A reason being talked over with the manager (status 19 or 20) does not count,
nor do the motives 0, 900 to 930, 1100, 1104 and 1106.

An edit of happiness now takes with it what the game would use to put it back.
Lasting reasons that hold it in another band end, as Remove unhappiness ends
them, and morale moves to the nearest value whose band takes the new happiness,
unless the same edit sets morale. Each shows as a change of its own in Changes
and can be undone. A mass edit of happiness does the same per player, inside its
batch. A happiness under -20 stays only while a reason holds it there.

Withdrawn on 15 November 2026: an edit of morale, happiness or playing time
happiness now writes that value alone, and the game may put a happiness outside
its band back. Remove unhappiness is what moves them together (see Remove
unhappiness lifts the mood on Windows).

Remove unhappiness now also ends the reasons on a loan contract, as the game's
own action does.

Checked without writing, on the running career (10 December 2027): of 49 Arsenal
players read, every one at the club with no reason that counts sits inside his
morale's band. Morale 20 reads 80 to 100, Merino at 15 reads 80, Gabriel at 14
reads 40, Rice at 11 reads 20 (his reason is at status 19), and morale 10 or less
reads 5 to 20. Ben White, out on loan, does not fit (morale 17, happiness 40).
Unit tests cover the bands, the reasons left out and the morale chosen.

### Other edits that can look reversed

- Manager support: the game reused its score for seven days, like the
  atmosphere. A mood edit now resets both dates.
- Cohesion: written values hold. On 5 November the 26 raised to 100 still read
  100 after Continue. On the running career 22 players read 99 and 4 read 98,
  none 100: the game takes a point off now and then, and nothing went back to
  what it was before.
- Tactics: written values hold. On the running career 551 entries read exactly
  9944, which fits 10000 from Max tactics lowered by 56 since. The low entries
  beside them (544, 600, 656) are new: the game starts one when a tactic's
  settings change. Max tactics raises those when pressed again.

### Write, Continue and a week on (Apple Silicon, 11 November 2026)

The packaged universal build of this branch (0.7.6), native arm64 FM, on a copy
of the career saved as `FMLensMoodTest` (10 December 2027). The main career's
hash matched its baseline before and after.

Edits, all through the app: Remove unhappiness on Arsenal's first team (10
changes), happiness 100 for Raya (morale 11 to 18 came with it) and 60 for Rice
(morale 11 to 13), Max cohesion (29) and Max tactics (29). As a control, Saliba
got happiness 100 with morale 12 set in the same edit, which the band does not
allow. Dael Fry at Birmingham got happiness 100: his reasons ended and his
morale went from 8 to 18.

Morale / happiness, read with the probe:

| Player | Before | Edited | First Continue | Next day | A week on |
|---|---|---|---|---|---|
| Raya | 11 / 20 | 18 / 100 | 18 / 100 | 15 / 100 | 13 / 60 |
| Rice | 11 / 20 | 13 / 60 | 13 / 45 | 10 / 45 | 15 / 70 |
| Saliba (control) | 11 / 20 | 12 / 100 | 12 / 40 | 9 / 40 | 13 / 60 |
| Saka | 20 / 80 | 20 / 80 | 20 / 83 | 17 / 83 | 16 / 100 |
| Gabriel | 14 / 40 | 14 / 40 | 14 / 50 | 11 / 50 | 13 / 80 |
| Timber | 11 / 20 | 11 / 20 | 11 / 24 | 9 / 24 | 13 / 60 |

- Remove unhappiness held. A week on (18 December) all ten reasons were still
  ended and no player had a new complaint about the atmosphere. FM's Dynamics
  read Managerial Support "Very good", Team Cohesion "Excellent" and Club
  Atmosphere "Good", with one issue: Pacho wanted to start more games (a new
  reason from 15 December).
- The scores were worked out again: both dates read unset after the edit,
  10 December by the end of that day and 15 December a week on.
- Happiness stayed where the band allows it and went back where it does not:
  Raya kept 100, Rice moved inside 40 to 60, and the control Saliba fell to 40.
- Happiness is not a value the game leaves alone after that. It applies the
  band when it next changes a player's happiness, not daily, and training,
  selection and matches change it for every player. After the Spurs match the
  unedited Pacho went from 65 to -40, Meslier from 80 to 35 and Merino from 80
  to 40. So an edited happiness is where the player starts, as with morale.
- Cohesion read 100 through the match day and 99 a week on (98 for a few).
  Tactics entries read 10000, then 9944 for all but the first of each group
  after the match, and 9916 and 9776 a week on: the game takes multiples of 28
  off.

The same save loaded again with nothing edited, as a baseline:

- After one Continue Saka's happiness fell from 80 to -40, held there by his
  reason, and a day on his morale was 8, down from 20. All ten reasons were
  still open and both scores still dated 7 December.
- Morale fell overnight without any edit, from 17.1 to 14.2 on average over the
  first team (17.3 to 14.7 in the edited run). The fall is the game's own.
- Remove unhappiness (10 changes) and Max morale (28) on that baseline, then
  one Continue: FM's Dynamics read Club Atmosphere "Excellent", "no unhappy
  players at the club" and no issues, and every morale still read 20.
- An edit pressed before Reload, with FM Lens still holding the other save, was
  refused for every player ("FM has moved its data since FM Lens read it. Press
  Reload, then try again.") and wrote nothing.

The band above is one of two. A byte the game keeps at 0x5770988 (this build)
picks the other when it reads 1 to 3: morale 15 to 17 then allows 60 to 100,
11 to 14 allows 40 to 100, 6 to 10 allows 20 to 80, 4 or 5 allows -20 to 60 and
less allows -20 to 40. This save uses the table above, which the control
confirms, and edits are worked out for it. What sets the byte is not known.

### Write, Continue and a day on (Windows, 11 November 2026)

The packaged Windows build of this branch, FM 27.0.1, on the same unedited
`FMLensMoodTest` save (10 December 2027).

Edits, all through the app: Remove unhappiness on Arsenal's first team (10
changes), happiness 90 for Rice (morale 11 to 18 came with it), Max tactics
(29) and Max cohesion (29).

| Player | Before | Edited | First Continue | Next day |
|---|---|---|---|---|
| Rice | 11 / 20 | 18 / 90 | 18 / 80 | 15 / 80 |
| Raya | 11 / 20 | 11 / 20 | 11 / 23 | 10 / 23 |
| Saka | 20 / 80 | 20 / 80 | 20 / 83 | 17 / 83 |
| Gabriel | 14 / 40 | 14 / 40 | 14 / 45 | 12 / 45 |
| Timber | 11 / 20 | 11 / 20 | 11 / 24 | 8 / 24 |

- Remove unhappiness held. All ten reasons read ended on 10 December and none
  was open or new a day on. FM's Dynamics on 11 December read Head Coach
  Support "Very good", Team Cohesion "Excellent" and Club Atmosphere "Good",
  with "no unhappy players at the club", no issues and 0 unhappy players.
- The scores were worked out again: both dates read unset after the edit, the
  atmosphere 10 December after the first Continue and the support score
  10 December a day on. The `[dynamics]` offsets in the Windows layout are
  right.
- Rice's happiness moved from 90 to 80, the top of what morale 18 allows, and
  stayed there. Morale fell overnight from 17.2 to 14.6 on average, the game's
  own fall seen on the Mac.
- Cohesion read 100 for all 48 pairs a day on. Tactics entries read 10000,
  then 9972 a day on.

Not yet run: Max morale past the first Continue, the packaged app under
Rosetta, and Windows past the first day.

## Freeze all in Mass edit (11 November 2026)

Mass edit's freeze box, applied with the edit (#235). Packaged builds: the
universal Mac app with native arm64 FM on a copy of the career (17 December
2027), and a Windows release build with FM 27.0.1 on the test career
(11 December 2027). The list was a search for "Saka": 18 players.

| Step | Apple Silicon | Windows |
|---|---|---|
| Tick the box, no field filled in | "18 to freeze", Apply on with no preview | The same |
| Apply | "18 frozen"; `frozen.json` held the 18 under the save; Bukayo Saka's profile box was ticked | "18 frozen"; `frozen.json` held the 18 |
| Undo this mass edit | Not run here | "18 unfrozen"; the list in `frozen.json` was empty |
| Open again, untick, Apply | The box opened ticked; "18 to unfreeze", then "18 unfrozen"; the list was empty | Run on 13 November (below): "20 unfrozen"; the list was empty |
| Undo of that unfreeze | "18 frozen"; `frozen.json` held the 18 again | Run on 13 November (below): "20 frozen"; `frozen.json` held the 20 again |
| Tick the box and set Current ability to 150, Preview | "18 changes for 18 of 18 players · 18 to freeze"; Apply stays off until the preview | The same |
| Apply | "18 changes applied", "18 frozen"; the list read 150 and Changes counted 18 | The same |
| Undo this mass edit | "Undid 18 changes", "18 unfrozen"; Saka read 186 again; `frozen.json` was empty | The same; the list read its old values |

After Apply or Undo the dialog shows what was done and takes no further edit
until it is opened again, as it did before the freeze box. Nothing was left
frozen and no edit was left standing; neither career was saved.

Not run: the packaged app under Rosetta; staff and clubs in the packaged app
(both were run in the browser preview); a Continue with a mass freeze on. The
hold itself is the profiles' freeze, followed over a holiday on 8 November.

The two Windows rows were run on 13 November with build 7 of
`Iamdejman/position-edits` on the position career copy (30 June 2027), on the
Find similar list for Saka searched for "Saka", with all 20 frozen: untick and
Apply gave "20 unfrozen"; Undo gave "20 frozen" and `frozen.json` held the 20;
opening it again, unticking and Apply gave "20 unfrozen" and the list in
`frozen.json` was empty. That list showed 19 players, so the 20 included the
compared player: see "Mass edit of a compared or ranked list" below.

## A freeze holds current ability too (12 November 2026)

Feedback on 0.7.7: "the freeze does not work for all". A frozen player kept
every attribute, but his current ability still fell, so FM showed him
declining. The freeze now holds current ability with the attributes
(`held_fields` in `app/src-tauri/src/lib.rs`).

Windows only, on a holiday from 28 July 2026, with a release build of this
branch as `FM Lens Ability.exe`. Players were frozen with Mass edit's freeze
box, the list exported before and after each holiday, and the 47 visible
attributes and CA compared by player.

| Run | Build | Holiday | Frozen | Not frozen |
|---|---|---|---|---|
| 1 | 0.7.7 | 28 Jul to 27 Aug 2026, aged 34+ | 1,004: no attribute point lost; CA down for 690 (mean -0.83, worst -3) | 731: 308 lost 695 points; CA down for 615 |
| 2 | This fix | 27 Aug to 26 Sep 2026, aged 34+ | 1,011: no point lost; CA down for none, up for 2 | 766: 498 lost 1,011 points; CA down for 644 (mean -0.87) |
| 3 | This fix | 26 Sep 2026 to 14 Apr 2027 (200 days), aged 32+ | 1,861: no point lost; CA down for none, up for 47 (+1 or +2) | 1,072: 1,055 lost 7,286 points; CA down for 1,022 (mean -4.91, worst -10) |

In run 3 the unfrozen players lost pace (831 of them), stamina (848), agility
(800), strength (786) and acceleration (750). A frozen player's attributes
still rise: a gain is kept as the new held value.

Not held, as before: position ratings (a few fell, `rating_dm` for 7 frozen
players), reputation and the hidden values.

After run 3, Mass edit unfroze the 1,872 frozen players still in the list
("1,872 unfrozen"). `frozen.json` kept 73 players who had left the players'
list by then (retired): the list cannot reach them, so they stay in the file.

Not run: the Mac, either architecture; a full season. The career was moved on
by the holiday's own autosaves and is a test career.

## Sorting, more filters and every attribute (12 November 2026)

Read-only work, from an audit of the search and viewing features. No game was
running: this was written and checked on a Linux machine, so nothing here is
live evidence. The native checks at the end are still owed.

What changed:

- Every list sorts by its column headers, not only the players'. Without a
  click a search still answers best first.
- Player filter: upper bounds on CA and PA, ranges on height, weekly wage and
  the stored base value, bounds on the eight personality ratings (in the
  attribute rows) and one trait. The list rows now keep these values. They are
  read from the same offsets, and in the same reads, as the profile's: no new
  mapping. A row follows an edit to wage, height, personality or a trait, and
  reads its contract and value again after a transfer, swap, signing, release
  or the undo of one. What FM changes itself shows after Reload, as before.
- Staff and officials: CA and PA ranges; officials also a reputation range.
- Clubs: a Nation column, filter and sort, from the club's own nation pointer.
  First written against `club.nation`, which is the nation whose league the
  club plays in; corrected for 0.7.8 to `club.plays_in` (see "0.7.8 on the
  Mac" below).
- Stadiums: the owner, shown when the stadium's owner field (`stadium.owner`,
  +0x90 in both layouts, never read before) points at a club FM Lens read. A
  club's profile shows it only when it is another club. Anything else, a
  council's ground included, shows no owner.
- A player's profile shows every attribute: the group of his own kind first and
  the other kind's under Physical, so an outfielder's goalkeeping attributes
  and a keeper's outfield ones can be seen and edited one at a time.

Checks that ran:

- `cargo fmt --all --check`.
- `cargo clippy --locked --target x86_64-pc-windows-gnu --workspace
  --all-targets -- -D warnings`, and the same for `-p fmlens-core -p
  fmlens-probe` with `--target aarch64-apple-darwin`. Type checks only: nothing
  was linked for macOS.
- `cargo test --locked --target x86_64-pc-windows-gnu -p fmlens-core -p
  fmlens-probe` under Wine: 112 core tests, with new ones for the ranges, the
  personality and trait filters, every list's sort, the club nation filter, the
  owner lookup and the row following edits. `-p fmlens-mem
  --no-default-features`: 6 tests.
- `npm test` in `app/`: 75 tests in 15 files, 7 of them new
  (`tests/list-filters.test.tsx`), and `npm run build`.
- The browser preview on sample data in Chromium, at 1440x900 light and
  820x700 dark: the player filters, a profile, all eight lists sorted by a
  header, a club's and a stadium's profile. No console errors. Sample data is
  not live proof.

Not run: the desktop app crate's own tests (they do not link with a Linux
cross toolchain; CI runs them), the macOS build, and anything against FM.

Still to check natively, on a career copy, on macOS and Windows:

- A club's Nation against FM for a few clubs, one based abroad among them
  (Monaco, Swansea), since the layout also has `plays_in`.
- A stadium's Owner against FM for a ground a club owns, one it rents and a
  shared one.
- The wage, value, height, personality and trait filters against the profiles
  of the players they list. Loading the player list makes no more reads of the
  game than before (the values come from the bytes each row already read), and
  the club list a few per nation; confirm neither is slower on a large career.
- A row's wage after a transfer and after its undo.

Gaps from the same audit that need mapping against a running game, so were
not attempted: a complete nation list and a complete stadium list (their
tables' addresses), club income, spending, debt, sponsorship and ownership,
bids, interest, instalments and buy-backs, FM's own value range, a release
clause's condition, clause kinds outside the named table, and a second
editor's check of hidden values.

## List columns, saved filters and search speed (13 November 2026)

Read-only work on the lists, on top of Sorting, more filters and every
attribute above. Nothing here was run against a game: it was written in a
Linux container with no FM, so every check is on code and on the browser
preview's sample data.

What changed:

- Players filter by several positions at once and by a current-reputation
  range.
- The player list shows Value and Wage. Columns, under More, chooses the
  columns and up to eight attribute columns; Value, Wage, Reputation and an
  attribute column sort the list. A value or wage that is not known sorts last
  either way.
- Staff, clubs, nations, stadiums, competitions, awards and officials keep
  saved filters, as the player list did. A player filter saved with one
  position still reads as that position.
- The search index works its best-first order out once, and again after an
  edit, in place of sorting every hit on every request. A filter's nation, club
  or continent text is folded once per request, and a column sort compares
  each text by its place among the others.

The row's value, wage and reputation are the bytes the list already read, at
the offsets the profile uses; the reputation is `player.current_reputation`.

Checks run:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo test -p fmlens-core -p fmlens-mem -p fmlens-probe`, built for `x86_64-pc-windows-gnu` and run under Wine | Pass. 121 core tests, 5 memory tests |
| `cargo clippy --all-targets -- -D warnings`, `x86_64-pc-windows-gnu`: core, mem, probe and app | Pass |
| `cargo clippy --all-targets -- -D warnings`, `aarch64-apple-darwin`: core, mem and probe | Pass |
| `npm test` | Pass. 95 tests, 5 of them new in `tests/list-columns.test.tsx` |
| `npm run build` | Pass |
| Browser preview, sample data, 1280 x 860: two positions with a reputation range, Columns with two attribute columns sorted by one, and a club filter saved and shown as the one in effect | Looked right in screenshots |

Not run: the app crate's own Rust tests, which do not link in that container;
any macOS build of the app crate; the Tauri bundle; and every native check.
Still to do on a career copy, on each platform: compare Value, Wage and a
reputation filter with FM's screens for a few players, sort the player list by
Value, Wage and an attribute column, and save, reload and apply a filter on
each list.

Speed, on made-up players, with the repository's `SearchIndex` built for
release in the same container. It leaves out reading the game on Connect.

| | 30,314 players, before | after | 550,000 players, before | after |
|---|---|---|---|---|
| Page with no search or filter | 6 ms | under 0.1 ms | 220 ms | 0.3 ms |
| Name search | 1 ms | 0.7 ms | 15 ms | 12 ms |
| Age, CA, position and two attribute filters | 6 ms | 0.2 ms | 237 ms | 6 ms |
| Nation filter | 16 ms | 1.3 ms | 476 ms | 53 ms |
| Sorted by name | 27 ms | 17 ms | 989 ms | 480 ms |
| First search after Connect or an edit | - | 7 ms | - | 186 ms |

## Full nation and stadium lists (13 November 2026)

Read-only work on the Nations and Stadiums lists. Nothing here was run against a
game: it was written in a Linux container with no FM.

The game keeps every database class in a table, and the static pointers to the
tables sit in one block (docs/recon/fm27-competitions-awards-2.md, read on the
arm64 Mac build 26340721). FM Lens already read two of them, competitions and
awards, and a third, the kinds of injury, was found on its own in every build.
In all nine Steam profiles the competitions sit 0x18 and the kinds of injury
0x40 after the awards, as in that block, so its order holds across builds and
platforms. The nations (0x28 after the awards) and stadiums (0x80) are now taken
from the same block in each profile: `nations` and `stadiums`.

What changed:

- The Nations list adds every nation of the nation table (251 on the test save
  of the recon) to those of the people and competitions read. They are the same
  objects players point at, so a nation is listed once, and its profile and
  edits work as for any other nation.
- The Stadiums list adds, after the clubs' senior stadiums, every other stadium
  of the stadium table (21,923 on the same save) that has a name and passes the
  capacity checks the clubs' stadiums pass. Such a stadium has no club, so a
  men's or women's filter leaves it out, and its row id is one of its own above
  every UID seen.

Guards: a table is used only when its first row's class is `db::NATION` or
`db::STADIUM` (`N2db6NATIONE` and `N2db7STADIUME` on macOS,
`.?AVNATION@db@@` and `.?AVSTADIUM@db@@` on Windows), every row has that class
and every row's place in the table is the index at `+0x08`. Anything else and
the lists stay as they were. The index at `+0x08` is checked for nations in the
recon; for stadiums it is not, so a build where it differs keeps the old list.

Checks run:

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo test -p fmlens-core`, built for `x86_64-pc-windows-gnu` and run under Wine | Pass. 123 tests, 2 of them new: every profile's table slots against the awards', and the row ids of stadiums no club plays at |
| `cargo clippy --all-targets -- -D warnings`: core, probe and app for Windows; core, mem and probe for `aarch64-apple-darwin` | Pass |
| `npm test` | Pass, a new test lists a stadium no club plays at, opens it and filters it out by men's clubs |
| `npm run build` | Pass |

Still to do on a running game, on each platform: open Nations and count 251
nations, with one not represented by anyone in the save opening its profile;
open Stadiums, find a national stadium such as Wembley with no club, and time
the first open of the list.

Later, on Windows (13 November): 251 nations and 18,765 stadiums read from the running game, Tuvalu, Sint
Maarten and Kiribati found, Wembley with no club and 90,000 seats. The time of
the first open was not recorded. macOS not run.

## Staff birth date (12 November 2026)

A member of staff's birth date is editable, the human manager's too. No game
was run for this change: it is enabled, unverified.

Why the layout is taken as mapped: the staff record's `date_of_birth` is the
date the staff list already reads ages from and the staff health check already
tests, and it sits at the same place in the person record as a player's, 0x58
into it on macOS and 0x88 on Windows (a unit test holds both layouts to that).
A player's birth date at that place is an edit already in use. The human
manager's is 0x340 further, like his other person fields.

The editor writes 1 January 1920 to 31 December 2020, or to the game's date
once that is later: as for players, but from 1920, since chairmen and owners
are staff. A member of staff with no birth date is left as he is.

| Check | Result |
|---|---|
| `cargo clippy --all-targets -- -D warnings` on `fmlens-core`, for a Windows and an Apple Silicon target, from Linux | Pass. This type-checks the new test; it does not run it |
| `cargo fmt --all --check` | Pass |
| `npm run build` and `npm test` | Pass (7 and 66 tests) |
| Browser preview on sample data (`?writable`), a scout born 20 October 1965 | Career tab: the date is an input in Edit. 01/01/1919 read "1 invalid" with Apply off. 08/03/1938 applied: the profile read 8 Mar 1938, the header's age went from 60 to 88, and Changes listed "Date of birth 20 Oct 1965 → 8 Mar 1938" with Undo |

The unit tests and the app crate's checks need macOS or Windows, so the
Validate workflow was run on the branch at 6f75d25 (run 43177012159): both
`macos-checks` and `windows-checks` passed, the workspace tests and the
Windows installer build among them.

Not run: anything in FM on any platform: the date on FM's staff profile, an
undo, a stale-value refusal, a Continue, and a save, quit and reload on a
career copy; the human manager's own date; a member of staff born before 1940.

Later, on Windows (13 November): Stuivenberg's birth date showed in FM, undid exactly and
held through holidays and a save, quit and reload. The human manager's own date
and a member of staff born before 1940 were not run.

## FM27 Steam build 26577676 (12 November 2026)

Steam updated FM27 on 12 November to build 26577676, still 27.0.1. game_plugin
was rebuilt on every platform, so FM Lens opened the build read-only. Every
function and static FM Lens uses stayed where build 26385295 has it; on macOS
the two constants it reads from the game's code moved by 0x30. The three new
profiles are in `profiles/fm27/`; how they were made is in
[recon/fm27-steam-26577676.md](recon/fm27-steam-26577676.md). This is the run
of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

Packaged FM Lens 0.7.7 built from `Iamdejman/steam-26577676` (3687c08), driven
through the accessibility API (UI Automation on Windows). Every edit was read
back with `fmlens-probe` of the same commit. Test copies only.

What the run found: the first build of the branch (1ad76c0) carried build
26385295's addresses for the two constants. Windows does not read them from
there and passed in full. On Apple Silicon a loan (Bukayo Saka to Barcelona)
read back with a future fee of 33,619,968 and End loan refused it; that game
was closed without saving. e449def moved the two addresses in both Mac
profiles, and 907a095 has FM Lens read both constants back before it uses
them, so a stale address refuses the action. The Mac columns below are the
build with the fix; on Windows the loan and the work permit ran again on it.

Read checks (`scripts/check-build.sh`): 15 of 15 on Apple Silicon
(`reports/build-check/A8550B47-FDE0-3D0D-A6CB-1B63DEE8DA19-20261112-123753`) and
15 of 15 under Rosetta
(`reports/build-check/DD0EE157-4C9C-31A7-81DD-0D1122E62FC7-20261112-152640`).
On Windows `fmlens-probe health` named the build "FM27 Steam build 26577676
(27.0.1)" and passed 12 of 12; `info` gave game_plugin.dll size `0x185fa000`,
timestamp `0x6af38e5c`; the script's 14 steps, run through PowerShell, passed,
and the arrays sit where the profile says (players `+0x5820810` 25,025, staff
`+0x5820858` 14,178, clubs `+0x58209c8` 19,311).

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. UUID A8550B47, Arsenal, 10 Dec 2027 | Pass. UUID DD0EE157, "FM27 Steam build 26577676 (27.0.1, macOS, Intel)", 30,308 players, Arsenal, 10 Dec 2027 | Pass. 25,025 players, the human manager, Arsenal, 28 Jul 2026 |
| Player attribute | Pass. Bukayo Saka Heading 9 to 12 (stored 60); after the reload 12 to 13 | Pass. Saka Heading 12 to 13 | Pass. Saka Heading 12 to 13 (stored 60 to 65) |
| Contract wage | Pass. Saka 300,000 to 310,000; after the reload 310,000 to 320,000 | Pass. Saka 310,000 to 320,000 | Pass. Saka 310,000 to 320,000 |
| Add injury, then Heal | Pass. Abdominal strain from 10 Dec 2027, back 27 to 31 Dec; Heal: none | Pass. Injury added; Heal: none | Pass. Abdominal strain from 28 Jul 2026, back 16 to 21 Aug; Heal: none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then "England: active"; Saka reads "Not needed" | Pass. Gabriel: none, then "England: active"; Saka reads "Not needed" | Pass. Gabriel: none, then "England: active"; the same again on 3687c08 |
| Loan, then End loan | Pass. Saka to Barcelona, 10 Dec 2027 to 30 Jun 2028, borrower pays 0, no future fee; back at Arsenal | Pass. Saka to Barcelona, 10 Dec 2027 to 30 Jun 2028, borrower pays 0, no future fee; back at Arsenal | Pass. Saka to Barcelona, 28 Jul 2026 to 30 Jun 2027; back at Arsenal; the same again on 3687c08, borrower pays 0, no future fee |
| Transfer club to club | Pass. Paul Ifill, Greytown AFC to Barcelona, 1,000 a week to 30 Jun 2029 | Pass. Ifill to Barcelona, 1,000 a week to 30 Jun 2029 | Pass. Paul Ifill, Arsenal to Barcelona, 1,000 a week to 30 Jun 2028 |
| Release | Pass. Ifill a free agent, no contract | Pass. Ifill a free agent, no contract | Pass. Ifill a free agent, no contract |
| Sign later, then Cancel transfer | Pass. Arsenal on 24 Dec 2027 (offer 381, 58 to 59 future transfers); cancelled, 58 again | Pass. Arsenal on 24 Dec 2027 (offer 381, 58 to 59); cancelled, 58 again | Pass. Arsenal on 10 Aug 2026 (offer 1388, 44 to 45 future transfers); cancelled, 44 again |
| Sign now | Pass. Ifill at Arsenal, 23,520 a week to 30 Jun 2029 | Pass. Ifill at Arsenal, 23,520 a week to 30 Jun 2029 | Pass. Ifill at Arsenal, 20,665 a week to 30 Jun 2027 |
| Club balance | Pass. Arsenal 190,873,135 to 200,000,000 | Pass. Arsenal 190,873,135 to 200,000,000 | Pass. Arsenal 340,000,000 to 350,000,000 |
| Max tactics | Pass. First team, 30 changes, values at 10000; Undo all put every value back | Pass. First team, 30 changes; Undo all put every value back | Pass. U21 (team 25631), 23 changes, values at 10000 |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Pass. First team (30 players): injured 5 to 0, banned 3 to 0, below full energy 22 to 0, below full sharpness 18 to 0, jaded 12 to 0; Remove unhappiness 10 changes | Pass. First team: injured 5 to 0, banned 3 to 0, energy, sharpness and jaded counts to 0; Remove unhappiness 10 changes | Pass. U21: Refresh fitness 63 changes, Remove unhappiness 1, Heal 1; no ban to lift |
| Staff attribute | Pass. Nicolas Jover Fitness 3 to 6 (stored 30); after the reload 6 to 7 | Pass. Jover Fitness 6 to 7 | Pass. Jover Fitness 6 to 7 (stored 30 to 35) |
| Nation field | Pass. England reputation 9,238 to 9,300; after the reload 9,300 to 9,310 | Pass. England reputation 9,300 to 9,310 | Pass. England youth rating 135 to 140 |
| Undo in Changes | Pass. Arsenal's balance back to 190,873,135 | Pass. Arsenal's balance back to 190,873,135 | Pass. Youth rating back to 135, "104 changes · 1 undone" |
| FM shows it | Pass. News on the Portal: "Paul Ifill deal falls through" | Pass. News on the Portal: "Paul Ifill deal falls through" | Pass. News on the Portal: "Paul Ifill deal falls through" |
| FM kept running | Pass | Pass. Still responding 22 minutes in, no error in its log | Pass. `fm` responding after the last edit and after the save |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-26577676-2026-11-12`, FM quit and started again, that save loaded: Heading 12, wage 310,000, Jover Fitness 6, reputation 9,300, balance 190,893,135 | Pass. That save loaded: Heading 12, wage 310,000, Jover Fitness 6, reputation 9,300 | Pass. Saved as `FM-Lens-26577676-Windows`, FM quit and started again (process 5008), that save loaded: Heading 13, wage 320,000, Jover Fitness 7, balance 350,000,000, youth rating 135, Ifill at Arsenal on 20,665 a week, Gabriel's permit active, U21 tactics at 10000, 44 future transfers |

Notes:

- Max tactics reports only the players it changed. On Windows Arsenal's first
  team was at the maximum already in the loaded save and read "No changes
  made", so the check used the U21 team.
- On Windows FM Lens loads its bridge into the running game, so FM did not need
  a restart to take edits. After the restart FM Lens connected to the new
  process and one more edit applied (Saka Heading 13 to 14, not saved).
- On the Mac FM loads the bridge when Steam starts it. The first values in the
  Apple Silicon column (Heading 9 to 12, wage, Jover, reputation) were set
  while FM still held the bridge of the released 0.7.7, which does not know the
  build: they applied with the notice that FM's screen could not refresh, and
  they are what the new save holds. Everything else ran after FM was started
  again with the new bridge.
- Under Rosetta FM was started with `arch -x86_64` and the packaged universal
  bridge while Steam was running, and FM Lens with `arch -x86_64`.

Mac: FM27 build 26577676 native on Apple Silicon (FM process 14092, FM Lens
14441). The test copy `FMLensTacticsTest-2026-11-11` (Arsenal, 10 Dec 2027) was
saved only as the new file `FM-Lens-26577676-2026-11-12`; the run on 3687c08
was in that file and quit without saving. Then under Rosetta (FM process 50412,
FM Lens 52027) in the same file, quit without saving.

Windows: FM27 build 26577676 on the test machine (FM process 5528, then 5008;
FM Lens 7696, then 6032) with the installer built there from the branch, in
`FM-Lens-27.0.1-Windows` (Arsenal, 28 Jul 2026), saved only as the new file
`FM-Lens-26577676-Windows`. The loan and the work permit on 3687c08 were not
saved. No other save changed.

Main career SHA-256 stayed 23472DA3...6192BEF4 on Mac and AF20CBAC...2CB747E5
on Windows.

## FM27 Steam build 26620374, 27.1.0 (17 November 2026)

Steam updated FM27 on 17 November to 27.1.0, build 26620374. Unlike build
26577676 the code grew on every platform and every function and static FM Lens
uses moved, so FM Lens opened the build read-only. The three new profiles are
in `profiles/fm27/`; how they were made is in
[recon/fm27-steam-26620374.md](recon/fm27-steam-26620374.md). This is the run
of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

Packaged FM Lens 1.1.2 built from the working tree of
`Iamdejman/fm27-1-0-steam-26620374`, driven through UI Automation on Windows.
Every edit was read back with `fmlens-probe` of the same tree. A copy of a
career only (`FM-Lens-National-2026-11-15`, Arsenal, 19 July 2028).

What the run found: on this build no club's finances read. The corporate
facilities byte of the finance record moved from `0x8A9` (taken as `0x8AA`
then; it is at `0x8AD`, corrected on 17 December 2026), so the
check that tells the full finance record from the short one failed for all
21,679 clubs. The profiles of this build now set `club_finance_corporate`, and
the session uses it in place of the layout's offset. The app was rebuilt with
that; the rows from Club balance down ran on the rebuilt app, the rows above it
on the build before, which differs in nothing else.

Read checks on Windows: `fmlens-probe health` named the build "FM27 Steam build
26620374 (27.1.0)" and passed 12 of 12; `info` gave game_plugin.dll size
`0x18878000`, timestamp `0x6af5c68f`; the arrays sit where the profile says
(players `+0x587b8b8` 30,998, staff `+0x587b900` 21,139, clubs `+0x587ba70`
21,679).

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. `scripts/check-build.sh` 15 of 15; Arsenal, 8 Apr 2028 | Pass. `scripts/check-build.sh` 15 of 15, FM and FM Lens both translated | Pass. 30,998 players, the human manager, Arsenal, 19 Jul 2028 |
| Player attribute | Pass. Declan Rice Corners 20 to 17 (stored 85) | Pass. Bukayo Saka Corners 17 to 18 (stored 90) | Pass. Declan Rice Corners 20 to 17 (stored 85) |
| Contract wage | Pass. Rice 344,990 to 350,000 | Pass. Saka 300,000 to 310,000 | Pass. Rice 344,990 to 350,000 |
| Add injury, then Heal | Pass. Rice, abdominal strain; Heal: none | Pass. Saka, abdominal strain from 8 Apr 2028, back 28 Apr to 3 May; Heal: none | Pass. Rice, abdominal strain from 19 Jul 2028, back 5 to 9 Aug; Heal: none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then England active | Pass. Gabriel: none, then England | Pass. Gabriel: none, then "England: active"; Saka reads "Not needed" |
| Loan, then End loan | Pass. Gabriel to Barcelona; back at Arsenal | Pass. Gabriel to Barcelona; back at Arsenal | Pass. Saka to Barcelona, 19 Jul 2028 to 30 Jun 2029, borrower pays 0; back at Arsenal |
| Transfer club to club | Pass. Gabriel, Arsenal to Manchester City for 50,000,000; Arsenal's balance 13.4M to 55.98M | Pass. Gabriel, Arsenal to Manchester City for 40,000,000 | Pass. Paul Ifill, Greytown AFC to Barcelona, 1,000 a week to 30 Jun 2030 |
| Release | Pass. Gabriel a free agent | Pass. Gabriel a free agent, no contract | Pass. Ifill a free agent, no contract |
| Sign later, then Cancel transfer | Pass. Arsenal on 1 Jul 2028, listed in future transfers; cancelled, gone | Pass. Arsenal on 1 Jul 2028 (offer 111); cancelled, gone | Pass. Arsenal on 2 Aug 2028 (offer 4745, 7 to 8 future transfers); cancelled, 7 again |
| Sign now | Pass. Gabriel at Arsenal, 200,000 a week to 30 Jun 2030 | Pass. Gabriel at Arsenal, 210,000 a week to 30 Jun 2031 | Pass. Ifill at Arsenal, 23,385 a week to 30 Jun 2029 |
| Club balance | Pass. Arsenal to 310,000,000 | Pass. Arsenal 310,000,000 to 320,000,000; corporate facilities read 20 | Pass. Arsenal 299,884,337 to 310,000,000 |
| Max tactics | Pass. First team, 29 changes, the tactics in use at 10000 | Pass. The U21s, 28 changes, from about 1000 to 2500 up to 10000. The first address for it was wrong and crashed FM; see the notes | Pass. First team (team 462), 25 changes, the tactics in use at 10000; the U21s, untouched, read about 1000 |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Pass. First team: Heal 2, Lift bans 3, Refresh fitness 68 changes, Remove unhappiness 1 player (4 changes) | Pass. The U21s: Heal 3, Lift bans 1, Refresh fitness 72 changes; Remove unhappiness made no change | Pass. First team: Refresh fitness 63 changes, Heal 4, Lift bans 1; Remove unhappiness made no change |
| Staff attribute | Pass. Nicolas Jover Fitness 3 to 9 (stored 45) | Pass. Jover Fitness 9 to 10 (stored 50) | Pass. Nicolas Jover Fitness 6 to 9 (stored 45) |
| Nation field | Pass. England youth rating 135 to 140 | Pass. England youth rating 135 to 140 | Pass. England youth rating 135 to 140 |
| Undo in Changes | Pass. England youth rating 140 back to 135 | Pass. Jover Attacking 14 to 12, undone, 14 again (stored 70) | Pass. The human manager's Fitness 9 back to 2 (stored 45 to 9), "95 changes · 1 undone" |
| FM shows it | Pass. News: "Gabriel deal falls through" | Pass. The Portal's transfer budget reads £381M after the sale, as the probe does | Pass. News on the Portal: "Paul Ifill deal falls through" |
| FM kept running | Pass. Responding after the last edit and the save | Pass. Running after Max tactics, the last edit and the save | Pass. `fm` responding after the last edit and after the save |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-26620374-Mac`, FM quit, the save loaded in FM under Rosetta: every value held. The Intel save was then loaded here: see the next column | Pass. Saved as `FM-Lens-26620374-Mac-Intel`, FM quit and started natively through Steam, that save loaded: Saka Corners 18, wage 310,000, not injured, Gabriel at Arsenal on 210,000 to 30 Jun 2031, no future transfer, Jover Fitness 10 and Attacking 14, balance 320,000,000, corporate 20, youth rating 140, U21 tactics at 10000; health 12 of 12 | Pass. Saved as `FM-Lens-26620374-Windows`, FM quit and started again (process 5056), that save loaded: Corners 17, wage 350,000, Jover Fitness 9, the manager's 2, balance 310,000,000, corporate 20, youth rating 140, Ifill at Arsenal on 23,385 a week, Gabriel's permit active, first team tactics at 10000, Rice not injured; health 12 of 12 |

Notes:

- The main career on the box was not opened; its file hashes the same as
  before the run (`AF20CBAC...2CB747E5`).
- The Undo row came from an edit made on the wrong profile (the human manager
  in place of Jover), undone at once; Jover's edit followed.
- Mac: the packaged universal app of the same tree, driven through the
  accessibility API, on a copy of a career (`FM-Lens-Copy-2026-11-17`, Arsenal,
  8 April 2028). Apple Silicon ran first and saved `FM-Lens-26620374-Mac`; the
  Intel run loaded that save with FM and FM Lens both under Rosetta
  (`arch -x86_64`), so its starting values are the Apple Silicon run's.
- On Intel `start_loan`, `maximise_tactics`, `officials`, `staff` and
  `save_system` were placed with the least evidence (see the recon note). All
  held in the game but `maximise_tactics`: its first address, `0x25967B0`, was
  the function after it, and Max tactics on the U21s crashed FM under Rosetta
  (nothing was saved). The profile now has `0x2595E20`; the app was rebuilt and
  the whole Intel column above is from the rebuilt app. The Windows and Apple
  Silicon profiles did not change.
- The main career on the Mac was not opened; its four files hash the same as
  before the run (`3dc9a2b7...`, `b12bbc02...`, `9bfa8ecf...`, `ea53c416...`).

## FM27 Steam build 27314995, 27.2.1 (15 December 2026)

Steam updated FM27 on 15 December to 27.2.1, build 27314995, and FM Lens
opened it read-only. A small update: on the Mac no static moved, some arm64
functions moved by 4 or 8 bytes and no Intel function moved. On Windows every
static is 0x1000 on and the functions moved by up to 0x440. The object
layouts hold. The three profiles are in `profiles/fm27/`; how they were made
is in [recon/fm27-steam-27314995.md](recon/fm27-steam-27314995.md). This is the
run of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

A debug build of FM Lens 1.2.2 for Apple silicon, driven through the screen,
with the bridge built for both architectures. Every edit was read back with
`fmlens-probe` (the Intel build of it under Rosetta). The app, probe and bridge
were built from the working tree of `Iamdejman/club-links`, which holds these
two profiles and unmerged club work on top; the packaged universal app was not
run, and under Rosetta only the game, the bridge and the probe were Intel.
Copies of a career only: `FM-Lens-Build2721-Dec15` (Arsenal, 2 June 2028),
saved under a new name at the end of each run.

On Windows, a release build of FM Lens 1.2.2 made on the test box (Windows
Server 2022) from this branch, not the installer, driven through UI
Automation, with FM driven by clicks. Every edit was read back with
`fmlens-probe`. A copy of a career only: `FM-Lens-27154886-Windows` (Arsenal,
19 July 2028), saved under a new name at the end.

What the run found: nothing to change. The profiles are as they were first
written.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. "FM27 Steam build 27314995 (27.2.1, macOS, Apple silicon)", health 12 of 12, `scripts/check-build.sh` 15 of 15; the save's name read | Pass. "FM27 Steam build 27314995 (27.2.1, macOS, Intel)", health 12 of 12, `scripts/check-build.sh` 15 of 15; the save's name read | Pass. "FM27 Steam build 27314995 (27.2.1)", health 12 of 12; 30,998 players, 21,139 staff and 21,679 clubs decoded; the save's name read |
| Player attribute | Pass. Bukayo Saka Finishing 19 to 18 | Pass. Saka Finishing 18 to 17 | Pass. Saka Finishing 15 to 16; Current ability went 188 to 189 with it |
| Contract wage | Pass. Saka 325,000 to 330,000 | Pass. Saka 325,000 to 330,000 | Pass. Saka 330,000 to 335,000 |
| Add injury, then Heal | Not run | Not run | Pass. Gabriel: abdominal strain from 19 Jul 2028, then none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England |
| Loan, then End loan | Pass. Gabriel to Barcelona to 30 Jun 2028; back at Arsenal | Pass. Gabriel to Barcelona to 30 Jun 2028; back at Arsenal | Pass. Gabriel to Barcelona to 30 Jun 2029; back at Arsenal |
| Transfer club to club | Not run | Not run | Not run |
| Release | Not run | Not run | Not run |
| Sign later, then Cancel transfer | Not run | Not run | Not run |
| Sign now | Not run | Not run | Not run |
| Club balance | Pass. Arsenal 217,293,685 to 218,000,000; Sunderland's changed and undone | Pass. Arsenal 217,293,685 to 218,000,000 | Pass. Arsenal 340,000,000 to 341,000,000 |
| Max tactics | Not run | Not run | Pass. First team (team 462), 1 change: Gabriel's entries, 9972 after the loan, up to 10000 |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Not run | Not run | Not run |
| Staff attribute | Pass. Nicolas Jover Fitness 7 to 8 | Pass. Jover Fitness 7 to 8 | Pass. Jover Fitness 12 to 13 |
| Nation field | Pass. England men's reputation 9,113 to 9,100 | Pass. England men's reputation 9,113 to 9,100 | Pass. England youth rating 142 to 143 |
| Undo in Changes | Pass. Jover Attacking 14 to 12, undone, 14 again | Pass. Jover Attacking 14 to 12, undone, 14 again | Pass. Jover Attacking 14 to 12, undone, 14 again |
| FM shows it | Pass. Saka's profile shows Finishing 18 and £325K p/w, FM's rounding of 330,000 | Pass. Saka's profile shows Finishing 17 | Pass. Saka's profile shows Finishing 16 |
| FM kept running | Pass. Running after the loan, Continue and the save | Pass. Running after Continue, the save and the loan | Pass. Running after the loan, the injury, Max tactics and the save |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-27314995-Mac-arm64`, FM quit and started natively, that save loaded: Finishing 18 (on FM's screen too), wage 330,000, Jover Fitness 8 and Attacking 14, balance 218,000,000, reputation 9,100, Gabriel at Arsenal with no loan; health passing | Pass. Saved as `FM-Lens-27314995-Mac-Intel`, FM quit and started under Rosetta, that save loaded: Finishing 17 (on FM's screen too), wage 330,000, Jover Fitness 8, balance 218,000,000, reputation 9,100 | Pass. Saved as `FM-Lens-27314995-Windows`, FM quit and started through Steam, that save loaded: Finishing 16 (on FM's screen too), wage 335,000, Jover Fitness 13 and Attacking 14, balance 341,000,000, youth rating 143, Gabriel at Arsenal with his permit and no loan or injury; health 12 of 12, and FM Lens connected to it |

Notes:

- The actions that go through the game's own calls were sampled, not run in
  full: the work permit and loan calls ran on both, and they are among the
  arm64 functions that moved. Injuries, transfers, release, signing, future
  transfers, Max tactics and the squad actions were not run on the Mac.
  Their functions matched whole, byte for byte with the operands masked.
- Adding and removing a sponsorship on Apple silicon: the two calls are at
  their build 27154886 addresses, compared word for word in the file with
  only operands differing. Neither was run on this build.
- The Intel profiles of builds 27154886 and 27314995 carry what the Apple
  silicon ones do from 15 December: staff places and knowledge, loan terms,
  bonus conditions, affiliation terms, sponsorships, club loans, the club
  vision and its four objective calls, and the two sponsorship calls. The
  offsets are the Mac layout both halves share. The six calls and three
  statics were matched in the game file (docs/recon/fm27-club-vision.md,
  docs/recon/fm27-sponsorships.md). None of it was read or run against a
  game under Rosetta or on an Intel Mac.
- Windows also ran Add injury, Heal and Max tactics. `add_injury` and
  `start_loan` are among the Windows functions matched in pieces, not whole,
  and both ran. Transfers, release, signing, future transfers and the squad
  actions were not run there, and Continue was not pressed.
- On Windows Max tactics on the U18s (team 28113) gave "No changes made":
  their tactics in use were already at 10000 in this copy. The first team had
  one player below, Gabriel, after his loan and its end.
- The main career on the Windows box was not opened; its file hashes the same
  before and after the run (`af20cbac...`).
- Continue was pressed 5 times on Apple silicon and about 15 under Rosetta.
  FM stepped through inbox items within 2 June 2028 and the date did not
  move, so no value was checked across a day.
- On Apple silicon the balance read 217,980,000 after the loan and its end,
  20,000 under the edit made before them. It was set to 218,000,000 again and
  read back before the save. Under Rosetta the loan ran after the reload and
  that game was not saved.
- An earlier save of the Apple silicon run, `FM-Lens-Build2721-Dec15`, was
  reloaded after FM was started from Steam; the later starts were direct, with
  the bridge library and Steam's app id, under `arch -arm64` or `arch -x86_64`.
- The Intel run started from the Apple silicon run's first save, so its
  starting Finishing is 18.
- The main careers were not opened. The main career file on the Mac hashes
  the same as before the run.

## FM27 Steam build 27154886, 27.2.0 (10 December 2026)

Steam updated FM27 on 9 December to 27.2.0, build 27154886. A larger update
than 27.1.1: the code grew on every platform, so every function and every
static moved and FM Lens opened the build read-only. The object layouts hold.
The three new profiles are in `profiles/fm27/`; how they were made is in
[recon/fm27-steam-27154886.md](recon/fm27-steam-27154886.md). This is the run
of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

Packaged FM Lens 1.1.11 built from the working tree of
`Iamdejman/fm27-2-0-profiles`, driven through UI Automation on Windows and
the screen on the Mac. Every edit was read back with `fmlens-probe` of the
same tree. Copies of a career only: `FM-Lens-26797085-Windows` on the box and
`FM-Lens-26797085-Mac` on the Mac (Arsenal, 8 April 2028 on the Mac), each
saved under a new name at the end.

What the run found: nothing to change. The profiles are as they were first
written, on all three platforms.

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. "FM27 Steam build 27154886 (27.2.0, macOS, Apple silicon)", health 12 of 12, `scripts/check-build.sh` 15 of 15; FM and FM Lens both native; the save's name read | Pass. "FM27 Steam build 27154886 (27.2.0, macOS, Intel)", health 12 of 12, `scripts/check-build.sh` 15 of 15; the save's name read | Pass. Health 12 of 12; the save's name read |
| Player attribute | Pass. Bukayo Saka Corners 15 to 16 | Pass. Saka Corners 15 to 16 | Pass. Saka Corners 17 to 18 |
| Contract wage | Pass. Saka 315,000 to 325,000 | Pass. Saka 315,000 to 325,000 | Pass. Saka 320,000 to 330,000 |
| Add injury, then Heal | Pass. Saka, abdominal strain, 1 current injury; Heal: none | Pass. Saka, abdominal strain; Heal: none | Pass. Saka injured; Heal: none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England |
| Loan, then End loan | Pass. Gabriel to Barcelona from 8 Apr to 30 Jun 2028; back at Arsenal | Pass. Gabriel to Barcelona; back at Arsenal | Pass. Gabriel to Barcelona; back at Arsenal |
| Transfer club to club | Pass. Gabriel, Arsenal to Manchester City for 40,000,000; Arsenal's balance 59,980,000 to 90,025,865, transfer budget 333,594,688 to 371,994,689 | Pass. Gabriel, Arsenal to Manchester City for 40,000,000; balance 60,000,000 to about 90,005,865, transfer budget 333,594,688 to 371,994,689 | Pass. Gabriel, Arsenal to Manchester City for 40,000,000; balance 329,980,000 to 360,955,523, transfer budget 551,438,269 to 589,838,270 |
| Release | Pass. Gabriel a free agent, no contract | Pass. Gabriel a free agent | Pass. Gabriel a free agent |
| Sign later, then Cancel transfer | Pass. Arsenal on 22 Apr 2028 (124 to 125 future transfers); cancelled, 124 again | Pass. Arsenal on 22 Apr 2028 (124 to 125); cancelled, 124 again | Pass. Arsenal on 2 Aug 2028 (7 to 8 future transfers); cancelled, 7 again |
| Sign now | Pass. Gabriel at Arsenal, 215,000 a week to 30 Jun 2031, permit active | Pass. Gabriel at Arsenal, 215,000 a week to 30 Jun 2031, permit active | Pass. Gabriel at Arsenal, 215,000 a week to 30 Jun 2031 |
| Club balance | Pass. Arsenal to 70,000,000 | Pass. Arsenal to 70,000,000 | Pass. Arsenal to 340,000,000 |
| Max tactics | Pass. The first team, 29 changes, up to 10000 | Pass. The first team, 29 changes, up to 10000 | Pass. The U18s, 16 changes |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Pass. Arsenal: Refresh fitness 60 changes. Newcastle United: Lift bans 1, Remove unhappiness 5 changes; nobody injured there, so Heal was off | Pass. Arsenal: Refresh fitness 60 changes. Newcastle United: Lift bans 1, Remove unhappiness 5 changes; nobody injured there, so Heal was off | Pass. The U18s: Refresh fitness 42 changes. Newcastle United: Heal 2, Lift bans 2, Remove unhappiness 1 |
| Staff attribute | Pass. Nicolas Jover Fitness 6 to 7 | Pass. Jover Fitness 6 to 7 | Pass. Jover Fitness 11 to 12 |
| Nation field | Pass. England youth rating 137 to 138 | Pass. England youth rating 137 to 138 | Pass. England youth rating 141 to 142 |
| Undo in Changes | Pass. Jover Attacking 14 to 12, undone, 14 again | Pass. Jover Attacking 14 to 12, undone, 14 again | Pass. Jover Attacking 14 to 12, undone, 14 again |
| FM shows it | Pass. News: "Gabriel deal falls through"; the transfer budget reads £371M, as the probe does | Pass. The same news item; the transfer budget reads £371M | Pass. Saka's profile shows Corners 18 |
| FM kept running | Pass. Running after Max tactics, the last edit and the save | Pass. Running after Max tactics, the last edit and the save | Pass. Running after Max tactics, the last edit and the save |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-27154886-Mac-arm64`, FM quit and started natively, that save loaded: Corners 16, wage 325,000, Saka not injured, Gabriel at Arsenal on 215,000 to 30 Jun 2031, 124 future transfers, balance 70,000,000, transfer budget 371,994,689, Jover Fitness 7 and Attacking 14, youth rating 138, tactics at 10000; health 12 of 12. Corners was read with the probe after the reload, not on FM's screen | Pass. Saved as `FM-Lens-27154886-Mac-Intel`, FM quit and started under Rosetta, that save loaded: every value held; health 12 of 12 | Pass. Saved as `FM-Lens-27154886-Windows`, FM quit and started again, that save loaded: every value held; health passing |

Notes:

- The Mac runs both started from `FM-Lens-26797085-Mac`, Intel first, so their
  starting values match. Each saved its own copy; the earlier save was not
  written over.
- On the Mac FM was started directly with the bridge library and Steam's app
  id rather than from the Steam client, under `arch -arm64` or `arch -x86_64`.
- The probe leaves the work permit line out while a permit is revoked; the
  app's Request permit button and the line's return were the evidence.
- Least certain before the run were the save system on every platform,
  `maximise_tactics` and `starting_loan.vtable` on Windows (see the recon
  note). All held in the game.
- This branch also adds profiles ported from the upstream editor for Game Pass
  0.9.2667.0 and Epic 27.1.0. Neither has been run against a game here.
- The main careers were not opened. The one on the box and the four files on
  the Mac hash the same as before the run.

## FM27 Steam build 26797085, 27.1.1 (24 November 2026)

Steam updated FM27 on 24 November to 27.1.1, build 26797085. A small update:
the code moved a little on every platform, so every function address changed
and FM Lens opened the build read-only. The statics moved by a fixed distance
on macOS and all but three stayed put on Windows; the object layouts hold. The
three new profiles are in `profiles/fm27/`; how they were made is in
[recon/fm27-steam-26797085.md](recon/fm27-steam-26797085.md). This is the run
of [PATCH-VALIDATION.md](PATCH-VALIDATION.md) on that build.

Packaged FM Lens 1.1.6 built from the working tree of
`Iamdejman/fm27-steam-26797085`, driven through UI Automation on Windows and
the accessibility API on the Mac. Every edit was read back with `fmlens-probe`
of the same tree. Copies of a career only (`FM-Lens-Copy-2026-11-24` on each
machine: Arsenal, 19 July 2028 on Windows and 8 April 2028 on the Mac).

What the run found: nothing to change. The profiles are as they were first
written, on all three platforms.

Read checks on Windows: `fmlens-probe health` named the build "FM27 Steam build
26797085 (27.1.1)" and passed 12 of 12; `info` gave game_plugin.dll size
`0x1849a000`, timestamp `0x6aff57a2`; the arrays sit where the profile says
(players `+0x587b8b8` 30,998, staff `+0x587b900` 21,139, clubs `+0x587ba70`
21,679).

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass. "FM27 Steam build 26797085 (27.1.1, macOS, Apple silicon)", health 12 of 12, `scripts/check-build.sh` 15 of 15; 31,216 players, Arsenal, 8 Apr 2028 | Pass. "FM27 Steam build 26797085 (27.1.1, macOS, Intel)", health 12 of 12, `scripts/check-build.sh` 15 of 15, FM and FM Lens both translated; the save's name read | Pass. 30,998 players, Arsenal, 19 Jul 2028 |
| Player attribute | Pass. Bukayo Saka Corners 17 to 15 (stored 75) | Pass. Saka Corners 15 to 13 (stored 65) | Pass. Bukayo Saka Corners 18 to 17 (stored 85) |
| Contract wage | Pass. Saka 300,000 to 315,000 | Pass. Saka 315,000 to 305,000 | Pass. Saka 310,000 to 320,000 |
| Add injury, then Heal | Pass. Saka, abdominal strain from 8 Apr 2028, back 28 Apr to 3 May; Heal: none | Pass. Saka, abdominal strain from 8 Apr 2028, back 28 Apr to 3 May; Heal: none | Pass. Saka, abdominal strain from 19 Jul 2028, back 7 to 12 Aug; Heal: none |
| Work permit Revoke, then Request | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England | Pass. Gabriel: none, then England |
| Loan, then End loan | Pass. Gabriel to Barcelona; back at Arsenal | Pass. Gabriel to Barcelona; back at Arsenal | Pass. Gabriel to Barcelona; back at Arsenal |
| Transfer club to club | Pass. Gabriel, Arsenal to Manchester City for 40,000,000; Arsenal's balance 13,401,296 to 46,430,592, transfer budget 295,394,688 to 333,594,688 | Pass. Gabriel, Arsenal to Manchester City for 30,000,000; balance 59,980,000 to 80,425,865, transfer budget 333,594,688 to 362,394,689 | Pass. Gabriel, Arsenal to Manchester City for 40,000,000; balance 310,000,000 to 343,470,966, transfer budget 513,238,269 to 551,438,269 |
| Release | Pass. Gabriel a free agent, no contract | Pass. Gabriel a free agent | Pass. Gabriel a free agent, no contract |
| Sign later, then Cancel transfer | Pass. Arsenal on 1 Jul 2028 (offer 111, 124 to 125 future transfers); cancelled, 124 again | Pass. Arsenal on 1 Jul 2028 (offer 111, 124 to 125); cancelled, 124 again | Pass. Arsenal on 2 Aug 2028 (offer 4747, 8 to 9 future transfers); cancelled, 8 again |
| Sign now | Pass. Gabriel at Arsenal, 210,000 a week to 30 Jun 2031 | Pass. Gabriel at Arsenal, 215,000 a week to 30 Jun 2032 | Pass. Gabriel at Arsenal, 215,000 a week to 30 Jun 2031 |
| Club balance | Pass. Arsenal to 60,000,000; corporate facilities read 20 | Pass. Arsenal to 65,000,000; corporate facilities read 20 | Pass. Arsenal 343,470,966 to 330,000,000; corporate facilities read 20 |
| Max tactics | Pass. The U21s (team 28112), 28 changes, from about 1000 to 2500 up to 10000 | Pass. The U18s (team 28113), 17 changes, up to 10000 | Pass. The U21s (team 28112), 17 changes, from about 1000 to 10000 |
| Lift bans, Heal, Refresh fitness, Remove unhappiness | Pass. The U21s: Heal 3, Lift bans 1, Refresh fitness 63 changes. First team: Heal 2, Lift bans 3, Remove unhappiness 1 player (4 changes) | Pass. Arsenal: Heal 1, Refresh fitness 60 changes. Liverpool: Lift bans 3, Remove unhappiness 12 players (45 changes) | Pass. The U21s: Refresh fitness 44 changes. First team: Heal 1. Borussia Dortmund: Lift bans 2, Remove unhappiness 2 players (8 changes) |
| Staff attribute | Pass. Nicolas Jover Fitness 3 to 6 (stored 30) | Pass. Jover Fitness 6 to 8 (stored 40) | Pass. Nicolas Jover Fitness 9 to 11 (stored 55) |
| Nation field | Pass. England youth rating 135 to 137 | Pass. England youth rating 137 to 138 | Pass. England youth rating 140 to 141 |
| Undo in Changes | Pass. Jover Attacking 14 to 12, undone, 14 again (stored 70), "140 changes · 1 undone" | Pass. Jover Attacking 14 to 12, undone, 14 again, "34 changes · 1 undone" | Pass. Jover Attacking 14 to 12, undone, 14 again (stored 70), "108 changes · 1 undone" |
| FM shows it | Pass. News on the Portal: "Gabriel deal falls through"; its transfer budget reads £333M, as the probe does | Pass. News on the Portal: "Gabriel deal falls through"; its transfer budget reads £362M, as the probe does | Pass. The squad screen lists 25 senior players, all fit; Gabriel is in the XI |
| FM kept running | Pass. Running after Max tactics, the last edit and the save | Pass. Running after Max tactics, the last edit and the save | Pass. `fm` responding after Max tactics, the last edit and the save |
| Saved under a new name, reloaded | Pass. Saved as `FM-Lens-26797085-Mac`, FM quit, the save loaded in FM under Rosetta: Corners 15, wage 315,000, Saka not injured, Gabriel at Arsenal on 210,000 to 30 Jun 2031, 124 future transfers, balance 60,000,000, Jover Fitness 6 and Attacking 14, youth rating 137, U21 tactics at 10000; health 12 of 12 | Pass. Saved as `FM-Lens-26797085-Mac-Intel`, FM quit and started natively through Steam, that save loaded: Corners 13, wage 305,000, Saka not injured, Gabriel at Arsenal on 215,000 to 30 Jun 2032, 124 future transfers, balance 65,000,000, Jover Fitness 8 and Attacking 14, youth rating 138, U18 tactics at 10000; health 12 of 12 | Pass. Saved as `FM-Lens-26797085-Windows`, FM quit and started again (process 3208), that save loaded: Corners 17, wage 320,000, Saka not injured, Gabriel at Arsenal on 215,000 to 30 Jun 2031, 8 future transfers, Jover Fitness 11 and Attacking 14, youth rating 141, balance 330,000,000, corporate 20, U21 tactics at 10000, no bans at Dortmund; health 12 of 12 |

Notes:

- The Windows test career came with Freeze money and Protect squad on for
  Arsenal from an earlier session. Protect squad removed the first added injury
  at once; both were turned off and the run started again from there.
- On the Mac the packaged app installs its bridge when it starts, and FM loads
  the bridge when FM starts. FM was already running an older bridge, so FM Lens
  hid Add injury and the other actions until FM was restarted. Every row above
  is from after that restart.
- Apple Silicon ran first and saved `FM-Lens-26797085-Mac`; the Intel run
  loaded that save with FM and FM Lens both under Rosetta (`arch -x86_64`), so
  its starting values are the Apple Silicon run's. Max tactics ran on the U18s
  there because the U21s were already at 10000.
- On Intel `transfer_manager`, `save_system`, `map_insert` and
  `maximise_tactics` were placed with the least evidence (see the recon note).
  All four held in the game.
- The main careers were not opened. The one on the box hashes the same as
  before the run (`AF20CBAC...`), as do all nine career files on the Mac.

## 0.7.8 on the Mac (12 November 2026)

The FM checks owed by PR 244 (sorting, filters, club Nation, stadium owner,
every attribute), PR 246 (staff birth date) and PR 239 (applied marks), run
before the 0.7.8 release. Packaged FM Lens 0.7.8 built from
`Iamdejman/release-v0.7.8`, first at 6d53fb0, then at e4cd6d4 once the Nation
column was fixed (below), driven through the accessibility API. Every edit was
read back with `fmlens-probe` of the same commit. FM27 Steam build 26577676,
test copy `FM-Lens-26577676-2026-11-12` (Arsenal, 10 Dec 2027), never saved.

What the run found: on 6d53fb0 the clubs' Nation column showed the nation
whose league a club plays in, not its own. Swansea City read England where FM
shows Wales; Cardiff City and Wrexham read England, FC Vaduz Switzerland and
Derry City Republic of Ireland. The column read `club.nation` (+0xD8). The
club's own nation is `club.plays_in` (+0xE8), set for every club sampled.
e4cd6d4 has the column, its filter and its sort read `plays_in`, falling back
to `nation` where it is not a pointer. The local-language mark on a person's
languages uses the same order. Work permits keep reading `nation`, since the
league's nation is the one that issues them.

| Pointer | Offset | Cardiff City | Read by |
|---|---|---|---|
| `club.plays_in` | +0xE8 | Wales | Nation column, filter and sort; local languages |
| `club.nation` | +0xD8 | England | Work permits; the fallback for the above |

| Check | Apple Silicon | Intel (Rosetta) | Windows |
|---|---|---|---|
| Profile matched, data loaded | Pass | Pass. "macOS, Intel", 12 of 12 health checks | Not run |
| Staff birth date (PR 246) | Pass. Nicolas Jover (staff 48030808) 5 Aug 1981 to 5 Aug 1979: FM Lens age 48, probe 1979-08-05. FM's staff profile read "48 years old (5/8/1979)" and his biography "born 5 August 1979". Undo: FM read "46 years old (5/8/1981)" | Pass. The same edit: FM Lens age 48, probe 1979-08-05; Undo: probe 1981-08-05 (age 46) | Not run |
| Sort by header (PR 244) | Pass. CA: the first click puts CA 1 players first, the second Haaland 195, Mbappé 192, Yamal 187 | Pass. The same | Not run |
| Player filters (PR 244) | Pass. Height 200 and over: 132 players. With wage 50,000 and over: 5, Courtois (200 cm, 56,455 a week by the probe), Milinković-Savić 202, Lucca 201, Burn 201, Jaouen | Pass. The same 132, then 5 | Not run |
| Club Nation (PR 244) | Fail on 6d53fb0 (above). Pass on e4cd6d4: Cardiff City, Swansea City and Wrexham Wales, FC Vaduz Liechtenstein, Derry City Northern Ireland, Monaco France, Arsenal England. FM's own screen: Swansea WAL, Monaco FRA | Pass on e4cd6d4. The same values; filter Wales: 229 clubs; sort: Afghanistan first, Zimbabwe first reversed | Not run |
| Stadium owner (PR 244) | Pass. Arsenal Women's profile: Emirates Stadium, owner Arsenal; the Stadiums list the same | Not run | Not run |
| Goalkeeping attribute on an outfielder (PR 244) | Pass. Bukayo Saka Handling 1 to 15, read back 15 | Pass. Saka Handling 15 and Reflexes 14, read back | Not run |
| Applied marks (PR 239) | Pass. Handling and Reflexes both marked after two Applies, and still after closing and reopening the profile. Undo of Handling cleared only its mark (Reflexes 14 stayed marked); Undo of Reflexes: probe Handling 1, Reflexes 2 | Pass. Both marked after reopening; Undo put Handling back to 1 (Reflexes 14), then Reflexes to 2 | Not run |

Notes:

- The first click on a numeric header such as CA sorts lowest first, so the
  list opens on CA 1 players; the second click puts the best first. Left as
  it is for 0.7.8.
- Berwick Rangers, in the Scottish league, reads England on e4cd6d4. FM
  reads the same: on 14 November its search showed "Berwick · ENG" and its
  club screen England (Windows). FM's own screen was looked at for Swansea,
  Monaco and Berwick only.
- Not run: a stadium a club rents or shares, the wage, value, personality and
  trait filters against profiles, a row's wage after a transfer, the human
  manager's birth date, and Windows. The 0.7.8 release went ahead on the Mac
  checks alone.

Mac: Apple Silicon FM process 76714, then 81062 (FM Lens 76638, then 81027);
Rosetta FM 82569 started with `arch -x86_64` and the packaged universal
bridge, FM Lens 82602 with `arch -x86_64`. Every game was quit without saving.
The test copy stayed 89,343,966 bytes from 14:31, and the main career SHA-256
stayed 23472DA3...6192BEF4.

## Suggested current ability (12 November 2026)

While a player is edited, the profile shows the current ability that fits the
attributes and positions as typed ("Suggested CA 170"), and a click fills it
in. It is worked out in the app (`app/src/abilityEstimate.ts`) and makes no
call to the game; the write is the ordinary current ability edit.

The weights were fitted to a read-only export of the 30,282 players of a
career on build 26577676 (`fmlens-probe players --export`, stored 0-100
attributes). Against that export the app's function is off by 2.15 points
RMS, by 4 or less for 19 players in 20 and by 29 at worst. A player whose
ability is within 6 of the estimate keeps that difference, so an unedited
player is suggested the ability he has and the button stays hidden.

Checks run, none of them against a running game:

- `npm test` (82 tests) and `npm run build` on the branch, rebased on c93585a.
- The app's function against all 30,282 exported players: 2.154 RMS.
- The browser preview on sample data (`?writable`): an edited attribute moved
  the suggestion (Decisions to 5 read 170, Marking to 1 read 197); a click
  filled Current ability and the button went; the header kept its height
  with and without the button; no console errors.

Not run: the packaged app on Apple Silicon, under Rosetta or on Windows; an
Apply of a suggested ability in FM; any other game build or database, where
the weights may fit worse; a goalkeeper or a player with no rated position
in the preview (both are in the tests).

Later, on Windows (13 November): Raya's Suggested CA (169 to 177) was applied and FM showed
the new ratings; Undo put 169 back. macOS not run.

## Traits: FM27's names and groups (12 November 2026)

The profile's trait list offered 62 traits by bit, named as FMRTE names them,
and showed "Unknown trait" for bits 62 and 63. Each of the last five bits was
set alone on Bukayo Saka and David Raya (Arsenal, 14 April 2027) on Windows,
and the player's trait list read in FM after each Apply.

| Bit | FM27 shows | FM Lens before | FM Lens now |
|---|---|---|---|
| 59 | Crosses Early | Crosses early | The same |
| 60 | Brings Ball Out of Defense | Brings ball out of defence | The same |
| 61 | Nothing, on either player | Plays ball with feet | Not offered |
| 62 | Nothing | Unknown trait | Not offered, not listed |
| 63 | Plays Ball With Feet | Unknown trait | Plays ball with feet |

Bits 8, 11, 51 and 58 read as FM names them on Saka's own traits. Both
players were set back to their own traits.

The edit list is now grouped as FM groups traits under Development, Training,
Start New Trait Training: Movement, Passing, Finishing, Discipline, Defending
and Technique, each in the game's order (by bit). The groups were read from
that menu for Saka, Gabriel, Bruno Guimarães and Raya; 42 of the 62 traits
were seen in a group. Placed by their kind, not seen: bits 1, 4, 18, 39, 54,
58 (Movement), 22, 30, 59 (Passing), 38 (Defending), 11, 32, 53, 55, 63
(Technique) and the three of Discipline, which FM offered to none of the four.
"Will retire at top" and "Will play football as long as possible" are in no
FM group and stand under Career. Three English names now follow FM27's
wording: "Hits free kick with power", "Likes to beat opponent repeatedly" and
"Likes to switch ball to wide areas".

Not run: the packaged app with these changes on any platform (the list and
the tags were checked in the browser preview); the Spanish and Turkish names
against FM in those languages.

## Women's FIFA points (12 November 2026)

Branch `Iamdejman/confident-darwin-ktyc9o`, from main at e47d8a8 (0.7.7).

A nation's profile shows the women's world ranking and points, and
`women.points` can be edited, 0.00 to 3,000.00, one nation at a time, behind
the nations health check. Both are read from the women's container at the
offsets the men's uses in its own (`ranking` and `points` in `[national]`).
`fmlens-probe nation UID` prints them on a `women ranking` line.
EDITOR-FIELDS.md lists the new field: 37 nation fields.

What the mapping rests on: the read-only probe work of 5 November on ARM64
build 26340721 (recon/fm27-nations.md), where the women's container read
England 3rd on 2,027.1 and Spain 2nd on 2,105.4. The women's container was not
read for these on Intel or Windows.

Checks, all in a Linux container with no game:

- `npm --prefix app run build` and `npm --prefix app test`: pass (7 node tests,
  66 vitest tests).
- `cargo fmt --all --check`: pass.
- `cargo test --locked -p fmlens-mem -p fmlens-core -p fmlens-probe`, built for
  `x86_64-pc-windows-gnu` and run under Wine: 108 core and 5 mem tests pass,
  `nations_take_their_own_rules_one_at_a_time` among them.
- `cargo clippy --locked --all-targets -- -D warnings` on those three crates,
  same target: clean.
- The fields the code defines on each layout, listed and compared with
  EDITOR-FIELDS.md key by key: 169 player, 42 staff, 14 club, 37 nation and
  4 official on both, none missing and none extra.
- Browser preview with sample data: Germany's women's ranking and points show;
  3000.5 is refused, 2,042.00 -> 2,100.25 applies, Changes names it "Women's
  FIFA points", Undo puts 2,042.00 back, and the men's points do not move.

Not run: a macOS build, the app crate, the Tauri bundle, and anything against
a running game. No read, edit, FM inspection or save and reload.

To check on a disposable copy: `fmlens-probe nation 765` against FM's women's
world ranking; edit `women.points` in the app, read it back and undo; hold the
edit to FM's next women's ranking date; then save, quit and reload. Repeat the
read under Rosetta and on Windows.

Later, on Windows (13 November): England's women's points 2,038 to 2,100 held through
holidays and a save, quit and reload, and FM's women's ranking followed (2nd).
Rosetta not run.

## Inspire on a player's profile (13 November 2026)

The Mood tab's Morale and happiness heading has an Inspire button: morale to 20
and the player's lasting reasons to be unhappy ended, in one press. It is the
old squad button Inspire all for one player. That button was split on 7
November into Max morale and Remove unhappiness, so the 7 November entry's
"Inspire all" row is evidence for both of those as they were then.

Inspire uses what is already there. Morale goes through `apply_edits` over the
value the profile read; the reasons end through `remove_unhappiness`, the call
Remove all uses (see "Unhappiness that came back after Continue" above). So the
build and career guards, stale-value refusal, the Changes rows and Undo are the
ones those two have. Only what is short is done: no morale edit at 20, no call
for a player with nothing lasting. One the game refuses does not hold the other
back. No Rust changed.

Not checked in FM. No game was available: this ran in a Linux container.

| Check | Result |
|---|---|
| `npm --prefix app run build` | Pass |
| `npm --prefix app test` | Pass, 97 tests; `tests/inspire.test.tsx` covers what is sent, when the button waits and a refused write |
| Browser preview, sample data (`?writable`), Kerem Yılmaz | Morale 8 to 20 and his one lasting reason gone, the button dimmed and focus on the heading. Changes: "Morale 8 → 20" and "Reasons to be unhappy 1 → 0", each with Undo |
| Undo of both rows, same preview | Morale back to 8, the reason listed again and Inspire on again |
| Rust checks | Not run. `fmlens-core` builds for macOS and Windows only, so its tests do not run on Linux |

Still to do on a career copy, on each platform: press Inspire on an unhappy
player, look at FM's Happiness panel and Dynamics, Continue a day, undo both
rows from Changes, then save, quit and reload.

Later, on Windows (13 November): on Saliba, morale was refused as the build's live values
did not check out; his one concern ended, came back on Undo, and the re-applied
edit held through a save, quit and reload. With build 9 his morale went to 20,
held and undid (see Build 9 on Windows below).

## Dragging numbers, scroll position and reopening (12 November 2026)

Three changes to the interface, none to what is written to the game or how:
a number's input can be dragged sideways (`app/src/dragValue.ts`,
`draggedText` in `app/src/editDraft.ts`), lists and profiles keep their scroll
position, and what the window held comes back when FM Lens is opened again
(`app/src/restore.ts`). A drag only fills the input; Apply, the guards and Undo
are untouched. No Rust changed.

Checked in the browser preview (`npm --prefix app run dev`, `?writable`, sample
data, headless Chromium, 1440 by 900). This is not the native app and not a
live game.

- Scroll: the player list at 900 px stayed at 900 after going to Staff and
  back, with and without a search, with a profile open, and after an Apply.
  Before the change each of these went back to 0. A new search starts at the
  top. An open profile at 250 px was at 250 after the same round trip.
- Dragging: 78 of a player's 141 inputs drag (numbers only). Eccentricity 18
  went to 14 over 40 px left, to 20 over 64 px right, and stopped at 20 and at 1
  however far the pointer went. A click without movement changed nothing and
  focused the input. Current ability 180 went to 173 over 30 px, showed as one
  pending change, read "Current ability 180 → 173" in Review and applied. A
  club's balance went 17,551,479 → 18,000,000 → 19,000,000 → 20,000,000. At
  150% zoom in the dark theme, 36 px moved an attribute three steps.
- Reopening: with a club open on its Squad tab, a player selected on the second
  page at 1,200 px on the Contract tab, and "nov" in the Staff search, the
  window was closed and a new one opened on the same storage. It came back on
  Clubs with that club and tab, Players had the same row, page, scroll position
  and tab, and Staff had its search. Settings did not open by itself.
- A language or currency reload still brings the window back as before, with
  Settings open.

`npm --prefix app run build` and `npm --prefix app test` passed: 8 node tests
and 104 in vitest, 14 of them new (`app/tests/drag-value.test.tsx`,
`app/tests/navigation-memory.test.tsx`), covering the steps of a drag, a finger
and a date left alone, rows kept while a list reads again, another career
starting afresh and a list that left the screen before the app closed.

The numbers above are from the run on top of 0.7.10. There, current ability
follows a changed attribute by itself, whether it was typed or dragged.

Not run: the native macOS and Windows apps (WebKit and WebView2), a real FM
restart or a second career, and the Rust checks.

Later, on Windows (13 November): in the WebView2 app, dragging Reflexes changed the value and
Suggested CA, scroll stayed after moving between sections, and closing and
opening FM Lens brought back the search, the open profile and its tab.

## Contract signed and joined dates (13 November 2026)

The day a contract was signed and the day its holder joined the club are
editable, for players and staff, one person at a time. No game was run for
this change: both are enabled, unverified.

Why the layout is taken as mapped: both dates sit in the contract record the
profile already reads them from (`signed` 0x44 and `joined` 0x4C, on macOS and
Windows alike), beside the contract end at 0x48, which is an edit already in
use and checked in FM. recon/fm27-contracts.md read all three on Saka, Rice
and White. Staff use the same contract record.

The editor writes 1 January 1950 to the game's date, since a contract is not
signed, nor a club joined, on a day to come; where the game's date is not
read, to 31 December 2100. A date the game holds as unset is left as it is,
as for the contract end. Neither date is offered in a mass edit.

| Check | Result |
|---|---|
| `cargo clippy --all-targets -- -D warnings` on `fmlens-core` and `fmlens-probe`, for a Windows and an Apple Silicon target, from Linux | Pass. This type-checks the new unit tests; it does not run them |
| `cargo fmt --all --check` | Pass |
| `npm run build` and `npm test` | Pass (8 and 91 tests, one of them new: both dates are inputs in Edit, a day after the game's date is refused, and an applied date is read back) |
| Browser preview on sample data (`?writable`), Lukas Kowalski, game date 18 July 2026 | Contract tab: Signed and Joined are inputs in Edit beside Expires. Joined 19/07/2026 read invalid ("Enter a date from 1 Jan 1950 to 18 Jul 2026") with Apply off. Signed 15/06/2023 and Joined 01/07/2020 applied: the profile read 15 Jun 2023 and 1 Jul 2020, Changes listed "Contract signed 1 Jul 2024 → 15 Jun 2023" and "Joined club 15 Aug 2022 → 1 Jul 2020", each with Undo, and one Undo read "Undone" |

The unit tests and the app crate's checks need macOS or Windows, so the
Validate workflow was run on the branch at b5b0c0b (run 43367636288): both
`macos-checks` and `windows-checks` passed, the workspace tests and the
Windows installer build among them.

Not run: anything in FM on any platform: either date on FM's contract or
history screens, an undo, a stale-value refusal, a Continue, and a save, quit
and reload on a career copy; a member of staff's dates; what FM does with a
joined date after the signed date, or with either date changed for a player on
loan. The preview's first test found that its sample data did not report
values for the two fields; the real app reads every field's value the same
way, so that fix is to the sample data only.

Later, on Windows (13 November): see Contract dates, bonuses, lists and pictures on
Windows below. FM showed the signed date for a player, a member of staff and a
loaned-out player; a joined date after the signed date was accepted; a stale
Undo was refused.

## Scouting and kits (13 November 2026)

Added FM Lens's own scouting estimates (docs/SCOUTING.md): Find similar, potential
attributes, role ratings, chance of development, progress rate, top players by
world, continent or country, and records of the user's other careers; and club
kits from kit packs. All of it only reads the lists FM Lens already holds, plus
two new list fields: each player's personality and the country his club is in
(`club.plays_in`/`club.nation`, the lookup the language marks already used). No
game memory is written, so the editing guards are unchanged.

Checks that ran, in a Linux container without FM:

- `cargo test -p fmlens-scout`: 17 tests, including one that the app's role list
  (app/src/scoutRoles.ts) matches the catalogue.
- `cargo test -p fmlens-core` built for `x86_64-pc-windows-gnu` and run under
  Wine: 105 tests, including the new scouting, filter, sort and kit tests.
- `cargo clippy -D warnings` for fmlens-core, fmlens-probe and fmlens-scout on
  `aarch64-apple-darwin` and `x86_64-pc-windows-msvc`, and for fmlens-app on
  `x86_64-pc-windows-gnu`. The app's own tests (the career record file) did not
  link with MinGW and are left to CI.
- `npm test` (66 tests, 4 new, before the rebase) and `npm run build`.
- The browser preview with sample data, at 1440 and 1000 pixels wide, light and
  dark: role columns, the filters, the Scout tab, a comparison and Top players.
  The preview uses stand-in numbers, not the models.
- CI (validate.yml run 455) passed on both jobs before the branch was rebased
  onto the 0.7.10 main (macOS: format, Clippy, workspace tests, bridge build;
  Windows: Clippy, workspace tests, installer build). After the rebase, which
  joined the role columns to main's column chooser and sort names and the
  comparison to its Best for ranking, the local checks above ran again: 125
  core tests under Wine, 17 scouting tests, 120 frontend tests, Clippy for both
  targets and the preview screens. The pull request's own checks follow.

Not checked: any of it against a live career, on macOS or Windows; how long the
scores take on a 30,000-player save; the record files' size over long careers;
a real kit pack. Next, on a copied career: connect, open Saka's Scout tab and
compare his potential attributes and roles with FM's screens, run Find similar
both ways, sort the list by a role and by progress with no filter (the slowest
case), open Top players for England and Europe, reload after a game month and
confirm one record file in the data folder's `history/`, then load a second
career and confirm Saka's other-career row.

Later, on Windows (13 November): see Scouting on Windows below.

## Competition bonuses, read-only (13 November 2026)

A player's Bonuses and clauses group now lists what his contract pays for
competitions, under his clauses: one row per bonus, named by the competition
("Premier League bonus") with its amount. They are read-only and are not in the
Change dialog. No game was run for this change, so none of it has been
compared with FM.

What is read: each contract has a second list beside its clauses, at contract
+0x80 on macOS and Windows alike, of 32-byte entries. FM Lens takes the UID at
+0x14 and the amount at +0x18 (0xFFFFFFFF: none). The Windows layout already
named those two from Kylian Mbappé on Game Pass, and the macOS research read
the same shape on Declan Rice (UID 637, 850,975). The app names the UID from
the competitions it reads once per connection, or from the awards where no
competition has it, and shows "Unknown competition" where neither does. A
table that cannot be read leaves the name out rather than failing the profile.

Not decoded: what a bonus is paid for (a title, a round reached, an
appearance). The rest of the entry likely says, but it is unmapped, so the row
names only the competition. A bonus with no amount shows a tick.

| Check | Result |
|---|---|
| `cargo clippy --all-targets -- -D warnings` on `fmlens-core`, for an Apple Silicon target, from Linux | Pass. This type-checks the new unit test (Rice's entry gives UID 637 and 850,975); it does not run it |
| Validate workflow on the branch at aaa4f42 (run 43384287924) | Failed on both `macos-checks` and `windows-checks`: the new unit test expected 851,999, a wrong conversion of 0x000CFC1F, which the code correctly reads as 850,975. The test and these notes were corrected; the rerun is below |
| Validate workflow on the branch at eed03fe (run 43385875282) | Pass: `macos-checks` and `windows-checks`, the workspace tests (the new one included), the app crate's Clippy and the Windows installer build among them |
| `cargo fmt --all --check` | Pass |
| `npm test` | Pass, with three new tests: bonuses listed by competition after the clauses, a bonus with no amount and one whose UID names nothing, no "No bonuses or clauses" when only bonuses exist, and none in the Change dialog |
| Browser preview on sample data | A player's group listed "Türkiye First Division bonus £913,000" and "Unknown competition bonus £250,000" after his clauses |

To check on a career copy: for Declan Rice, and two or three players with
more than one bonus (`fmlens-probe clauses <UID>` prints the raw entries),
compare each row's competition and amount with FM's contract screen, and note
what FM says each is paid for, so the rest of the entry can be mapped. FM shows
a contract's bonuses only for players it has scouted; your own club's are
always shown.

Later, on Windows (13 November): Nwaneri's, Rice's and Havertz's other bonuses and Havertz's
award bonuses matched FM. The two players found with a competition bonus are
behind FM's Scouting Required, so none has been compared.

Later still: +0x14 is the competition's place in the game's table, not its
UID, so every bonus showed as "Unknown competition". Fixed in build 11, below.

## Position edits that stay (13 November 2026)

Windows Server 2022, FM27 Steam build 26577676 (27.0.1), on a copy of the
Arsenal career ("FM Lens Positions 2026-11-13.fm"), 3 to 30 June 2027. The
copy's source file kept its SHA-256 (AEFFB521...6733) throughout. The cause and
the record list are in recon/fm27-position-records.md.

Before the fix, four Arsenal players were edited on 3 June 2027. Calafiori,
who has no position records, kept both edits; Julienne's DM, Ogunnaike's DL and
DC and Ranson's GK were back at their old ratings by 9 June, and again on 12
June after a second write. Each rating that came back was the rating in the
player's record for that position.

With the fix (app tree f085f530, then builds 4 to 6 from the branch):

| Check | Result |
|---|---|
| Single edits: Ogunnaike DL 20 to 5, DC 16 to 4, AMC 1 to 18, AMR 1 to 20; Ranson GK 20 to 3, ST 1 to 6 | Applied; each player's record for the edited position taken out, the rest kept; probe and FM read the new ratings |
| Template: Calafiori's positions onto King, Hashi and Porter; mass edit on the same three | Applied and undone; lists emptied where the template lowered a recorded position |
| Undo | Newest first restores the rating and the record byte for byte; undoing an older change first is refused while a later change touches the same list |
| Stale value | An edit whose expected rating or list FM had changed is refused at Apply |
| Control: Julienne DM 20 to 1 written the old way, record left in | Back at 20 by 27 June |
| Holidays 17 to 27 June and 27 to 30 June 2027 | Every fixed edit read as written in the probe and in FM |
| Save, quit FM, relaunch through Steam, load, twice | Ogunnaike DL 5, DC 4, AMC 18, AMR 20; Ranson GK 3, ST 6; the template players as Calafiori; FM showed Ogunnaike "AM (RC)", King "D (C), AM (R)", Ranson no position |
| Health after the second reload | `positions 2000 of 2000 fit; the records of 2000 of 2000 read, 1972 of 1972 at the player's rating` |
| After FM restarts | FM Lens says FM closed or restarted; after Connect the Changes list shows the earlier changes without Undo, as for any change from an earlier game run |
| Build 4 smoke test: Julienne DR 17 to 12 | DR record taken out (list end down 0x18, slot cleared); Undo put the rating and the record back byte for byte. A DR edit on Nwaneri, who has no DR record, left his list untouched |

Not run: macOS ARM64 and Intel in a running game (each half's offset comes from
its own setter); the Intel setter's first instruction; Game Pass, which shares
the Windows layout and is guarded by the health check. A full season on the
edited players was not played.

## Windows run of enabled edits without an FM check (13 November 2026)

Same machine, build and career copy. For each: apply, check FM shows it, undo,
re-apply, then save, quit FM, relaunch and load, and check FM and the probe
again. Two save, quit and reload rounds were made.

| Edit | Result |
|---|---|
| Saka: first nationality England to Italy, second Nigeria to Ghana | Held. FM showed ITA and GHA, and "No Work Permit" for him |
| Saka: international caps 62 to 70 | Held |
| Saka: world reputation 8,515 to 6,000 | Held; FM's reputation word changed to Continental |
| Saka: trait on (Tries killer balls often), trait off (Curls ball) | Held; FM's traits list followed both |
| Saka: playing-time happiness 71 to 20 | Held in memory and through reload; nothing on FM's screens shows it |
| Saka: happiness 40 to 90 | Not held: FM Lens wrote 90 and it survived a save and reload, but FM put it back to 40 as soon as it opened his profile. Undo after that reported Undone without a refusal |
| Keep playing: Joao Moutinho (retiring 29 June 2027); control De Silvestri | Held. FM's retirement badge went, came back on Undo, and stayed gone after reload; on 30 June Moutinho was still a Braga player and De Silvestri had retired |
| Saliba: squad number 2 to 44, transfer and loan listed, loyalty bonus 28,977 to 40,000, birth date 2001 to 2000, Arabic Good to Basic | Held; FM showed #44, 27 y/o, both listed, Arabic (Basic) |
| Saliba: set all attributes to 15 | "52 changes made. Injury proneness and dirtiness set to 6."; FM showed every attribute 15; Undo restored the saved bytes exactly; held after reload |
| Saliba: Inspire | Morale refused on this build ("Energy, match sharpness, jadedness and morale look wrong..."); his one concern ended and came back on Undo |
| Stuivenberg (staff): CA 146 to 160, PA 146 to 170, world reputation, birth date 1970 to 1975, Attacking 13 to 18, Ambition 14 to 19, contract end 2030 to 2032 | Held; FM showed 51 y/o, 30 June 2032, Global reputation, Attacking Outstanding |
| Arsenal: training, youth facilities, youth coaching, corporate, stadium capacity, seated, in use, expansion, total wage budget | Held; FM's Facilities page showed 62,000 all-seater, State of the art training, Superb youth |
| Arsenal: "Wage budget used" | Not held: FM recomputes it within seconds (it is the weekly wage bill, recon/fm27-contracts.md section 4) |
| England: men's and women's FIFA points, women's reputation, youth rating, game importance, attendance | Held in memory and through reload; FM's rankings followed the points at the next ranking date (men 3rd, women 2nd); FM has no screen for the other three |
| Raya: Suggested CA, Reflexes, Handling, One on Ones to 20 | Review showed CA 169 to 177, PA 170 to 177; FM showed the three at 20; Undo restored 169 and 170 |

Also checked in the app against the game: every list sorts by every column both
ways; advanced search (height, wage, base value, a trait, Professionalism)
matches the probe; the club nation filter (Wales, 233 clubs); a shared
stadium's owner (Victoria Road, 6,078, matches FM); a keeper's attribute groups
in FM's order; applied marks follow the Changes list; Premier League rules
match FM's rules screens; promise names (the save has none); dragging a number,
keeping scroll and reopening where you left off; the undo refusal message.

## Contract dates, bonuses, lists and pictures on Windows (13 November 2026)

| Check | Result |
|---|---|
| Saka: contract signed date to 1 Aug 2025 | FM's contract page showed Start Date 8/1/2025; joined edits read back; a joined date after the game date refused; a joined date after the signed date accepted; a stale Undo refused, the newest undone |
| Stuivenberg (staff): signed to 1 Jul 2025, joined to 1 Jan 2020 | FM's staff contract page showed Start Date 7/1/2025 |
| Nwaneri (on loan at Dortmund): signed and joined dates | Applied, FM's Parent Club tab showed the new start date, the loan record unchanged; both undone |
| Bonuses: Nwaneri, Rice, Havertz | Every row matches FM's contract page (FM in dollars at about 1.35): Havertz appearance 30,670 ($41.5K), goal 23,003 ($31K), unused sub 7,667 ($10.25K), landmark goals 552,074 ($750K) and 138,018 ($185K), sell-on 15% |
| Award bonuses (new, Windows only) | Havertz: World Footballer of the Year 439,614 ($600K), World Player of the Year 350,669 ($475K), World Golden Ball 439,614, as in FM. Probe census: 303 contracts, 548 entries, all naming a known award |
| Competition bonuses (+0x80) | Not compared: the two players found with one (De Bruyne, Linder) are behind FM's "Scouting Required". Linder's shows as "Unknown competition bonus" (6787, the UEFA Women's Champions League's place in the table: see build 11) |
| Nations list | 251 nations; Tuvalu, Sint Maarten and Kiribati found by search |
| Stadiums list | 18,765; Wembley with no club, capacity 90,000 |
| FM's own pictures with no graphics pack | Club logos in lists, profiles, rivals and affiliates; faces; flags; competition logos (white-only logos on a dark tile, also QPR's); three kits on Arsenal's Overview; initials where the game has no picture (staff have none). The reader's ignored live tests: 6 passed on the Windows install, pixels matching the Mac references |
| A kit from a graphics pack | A test pack in `Documents\Sports Interactive\Football Manager 27\graphics\fmlens-kit-test` whose `config.xml` maps `618_away` to its own picture: Brighton's Overview showed the pack's away shirt beside the game's home and third. The pack was removed afterwards |
| Top players by division | England men and women: each division lists its own clubs (relegated clubs in the Championship, The New Saints under England as the data has it); long names fit the select |
| Custom column and saved filter | A column (FIN) and a saved filter ("Big names") survived app restarts |

## Scouting on Windows (13 November 2026)

Builds 6 and 7 against the same career copy.

| Check | Result |
|---|---|
| Saka's Scout tab | Reaches potential 100%, Progress 0 of 5, PA 188, best roles (Inside Forward 83/85, Raumdeuter 83/85, Winger 81/83), potential attributes with +1 on Off the Ball and Balance |
| Find similar, today and at peak | Lists of similar players; the search box is cleared first so the whole list is searched |
| Best for "ST: Finishing" | 5,767 strikers, Haaland, Mbappe and Kane first |
| Minimum development 90, maximum age 21 | 4,275 players |
| Minimum progress one star | 3,653 players |
| Potential Pace 17 or more | 392 players |
| Role Inside Forward (Support) 70 or more | 1 player |
| Top players, Most promising | 100 per list |
| Your other careers | The career's record file was written under `history/` with one season; the tab reads "Not seen in your other careers yet" for a single career |

A second career, with build 8: a new Brighton career (its own save, 13
July 2026, its own manager) was started, saved and loaded. FM Lens wrote its own
record file (`history/0f7aaf79.json`, keyed by store, manager UID and manager name), and
Saka's Scout tab listed "Your other careers" with the Arsenal career's rows:
2026, age 24, CA 180, PA 188, and 2027, age 25, CA 183. A copy of the Arsenal
career saved under another name kept the same manager and counted as the same
career ("Not seen in your other careers yet"), as intended.

Re-run on 14 November 2026 with the latest build (0.7.10 with the scout card, PR 268), on the ClubNames copy at 7
January 2028:

| Check | Result |
|---|---|
| Saka's Scout tab | Reaches potential 100%, Progress 0 of 5, PA 188, best roles Raumdeuter 83/83, Advanced Playmaker (Attack) 82/83, Inside Forward (Attack) 82/83 |
| Find similar at his peak | 30,208 players, Güler, Fermín and Szoboszlai first |
| Best for "ST: Finishing" | 5,969 strikers, Haaland, Mbappé and Kane first |
| Minimum development 90 | 8,562 players |
| Minimum progress one star | 15,236 players; Saka (0 stars) drops out |
| Potential Pace 17 or more | 4,268 players; Cubarsí (at his peak, Pace 17 on his Attributes tab) is in it, Saka is not |
| Role Inside Forward (Support) 80 or more | Mbappé, Saka, Yamal and Olise first; Haaland drops out |
| Top players, Best and Most promising | 100 per list, with Dev and Progress; Romero (16, PA 199) first among the most promising |
| Pictures | Faces, club logos and flags from FM; initials where FM has no picture (Barcelona, Real Madrid, Cubarsí's face) |

Not run: macOS; scoring speed on a 550,000-player database.

## Mass edit of a compared or ranked list (13 November 2026)

On Windows with build 7, the player list compared with Bukayo Saka (Find
similar) and searched for "Saka": the list showed 19 players and Mass edit said
"All 19 players in the list", but its freeze box gave "20 to freeze" and "20
frozen", and `frozen.json` held Saka himself. Mass edit and Templates picked
their players from the search and filter only, while the list also leaves out
the player it is compared with and, with a "Best for" that names positions,
keeps only the players who play one of them.

The list now sends both with its filter, and the players are picked by the
same check as the list's rows (6810209, with a backend test).

| Check (build 8) | Result |
|---|---|
| Compared with Saka, search "Saka" (19 players), Mass edit freeze | "All 19 players in the list", "19 to freeze", "19 frozen"; `frozen.json` held 19 without Saka; Undo "19 unfrozen", the list empty |
| Best for "AML/AMR: Dribbling", search "Saka" (10 players), Mass edit | "All 10 players in the list", "10 to freeze" (not applied) |
| Clone & templates on those lists | "Apply to 19 players matching "Saka"", then "Apply to 10 players matching "Saka"" |

Export still writes what the search and filter select, without the compared
player left out or "Best for" applied. Fixed in build 9 (see Build 9 on
Windows below).

## Third reload and FM's screens (13 November 2026)

After a third save, quit, relaunch and load of the position career copy (game
unchanged since the save), with build 8:

| Check | Probe | FM |
|---|---|---|
| Health | `positions 2000 of 2000 fit; ... 1972 of 1972 at the player's rating` | - |
| Ogunnaike | DL 5, DC 4, AMC 18, AMR 20 | "AM (RC)": AMR natural, AMC green, DL and DC low |
| Ranson | GK 3, ST 6 | Only GK and ST lit, "No suitable roles" |
| Saka's wage | 260000 | $18.22M p/a, expires 30 June 2031 |
| Stuivenberg's contract | Signed 1 July 2025, joined 1 January 2020, expires 30 June 2032 | Start Date 7/1/2025, Expiry 6/30/2032; FM has no screen for a staff member's joined date, so it was checked in the probe, and the undo was exact |

The freeze banner of a career ("Freezes from last time are back on") stays on
screen after another career is loaded, until it is dismissed. Nothing was
frozen in the new career: the banner is left over, not a freeze carried across.
Fixed in build 9 (see Build 9 on Windows below).

## Build 9 on Windows (13 November 2026)

FM27 27.0.1 (Steam build 26577676) on Windows Server 2022, FM Lens 0.7.10 built
from the position branch at f4d2a2b (build 9), on the copy "FM Lens Positions
2026-11-13" at 30 June 2027. FM showed money in pounds a week for the wage
check and was put back to dollars a year after. Nothing was saved.

Fixed since build 8:

- Export writes the players the list shows, in its order (58b77ff).
- The freeze notice goes when FM has loaded another career (7a3ddd4).
- The wage budget used is read-only: FM works it out again from the
  contracts within seconds, so an edit never held (a3a64ac).
- The live values check asks most players, not 99%, to be at 35% match
  sharpness or more. After the summer break fewer are, so it failed and every
  morale write was refused, which is why Inspire's morale and happiness did
  not hold before (f4d2a2b).

| Check | FM Lens | FM |
|---|---|---|
| Health | Passes on 30 June 2027 (live values 1,878 of 2,000) and on 10 Dec 2027 on another copy (1,999 of 2,000) | - |
| Inspire, William Saliba (49039004) | Morale 11 to 20, one Changes row; still 20 after FM opened his profile and a Reload | Happiness "Delighted"; FM moved his happiness from 20 to 80 itself |
| Undo of that | Morale 11 | - |
| Happiness, Bukayo Saka (28122642), 40 to 90 | Morale 11 to 18 written with it (two rows); 90 and 18 after FM opened his profile and a Reload | Happiness "Delighted" |
| Undo of both | Happiness 40, morale 11 | - |
| Saka's wage, £260,000 to £262,500 a week | Notice "FM may display about £275,000 p/w"; probe 262500 | "£275K p/w" (at £260,000: "£250K p/w") |
| Undo of that | Probe 260000 | "£250K p/w" |
| Export, "Best for" GK: Kicking, search "son" | List 113 players; CSV 113 rows in the list's order (first 14 compared) | - |
| Export, Find similar to Saka (today) | List 26,663 players; CSV 26,663 rows, without Saka, in the list's order (first 11 compared) | - |
| Freeze notice | Shown on the copy ("Money: Arsenal"); gone after FM loaded "FM-Lens-ClubNames-2026-11-13" and Reload | - |

FM rounds a weekly wage in pounds to its step and rounds halves up, as the
notice assumes: £262,500 shows as £275K.

After FM loads another career, build 9 showed the new game date at once but
kept the lists it read until Reload, unless something was frozen (then it read
again by itself). A write from such a list was refused, as its values were
stale. Fixed in build 10, below.

Not run: macOS (Apple Silicon and Intel), Game Pass.

## Build 10 on Windows (13 November 2026)

Same machine and game, FM Lens built from d5f1c9f: FM Lens reads the game
again by itself whenever FM moves its lists, frozen or not.

| Check | Result |
|---|---|
| Nothing frozen, FM loads "FM Lens Positions 2026-11-13" | Without Reload: 30,308 players became 26,664, Saka age 26 became 25, date 30 Jun 2027, that save's freeze notice ("Money: Arsenal") back |
| Write from the re-read list | Saka CA 183 to 182 applied, probe read 182; Undo, probe read 183 |
| Reload afterwards | Same header, 26,664 players, same notice |
| FM loads "FM-Lens-ClubNames-2026-11-13" back (something frozen) | Without Reload: 30,308 players, Saka age 26, notice gone |
| After each load | FM Lens idle (CPU time unchanged over 10 seconds), no repeated reads |

Not run: macOS (Apple Silicon and Intel), Game Pass.

## Build 11 on Windows (13 November 2026)

Same machine and save ("FM-Lens-ClubNames-2026-11-13", 10 December 2027).
Every competition bonus showed as "Unknown competition", because +0x14 in the
entry is the competition's place in the game's table of competitions, not its
UID. FM Lens now finds the competition by that place; an award bonus is still
named by the award's UID.

| Check | Result |
|---|---|
| Probe `competitions Champions`, with each competition's place | UEFA Champions League: UID 1301394, place 637; the UEFA Women's Champions League is at 6787, Linder's value above |
| Probe `clauses` on Arsenal's players | Rice, Kvaratskhelia and Raya each have one competition bonus, all at 637 |
| Rice in FM Lens 11 and FM | "UEFA Champions League bonus £850,975"; FM: "Winning the UEFA Champions League $1.1M". His award bonuses still named (World Footballer of the Year, World Golden Ball) |
| Kvaratskhelia in FM Lens 11 and FM | "UEFA Champions League bonus £1,001,203"; FM: "Winning the UEFA Champions League $1.3M". GOAL50 award bonus still named |

Not run: macOS (Apple Silicon and Intel), Game Pass.

## Final builds on Windows (14 November 2026)

FM27 27.0.1 (Steam build 26577676) on Windows Server 2022, on the copy
"FM-Lens-Final-2026-11-14", saved from "FM-Lens-ClubNames-2026-11-13" at
7 January 2028.

### Position edits after save, quit and reload

FM Lens built from the scout card branch at a4deba4. Its position code is the
same as the position branch at 0658d32; later commits there change docs only.
Declan Rice (28106491).

| Check | Probe | FM |
|---|---|---|
| Edit DC 12 to 4, ST 1 to 14 | DC 4, ST 14 | - |
| 14 days on holiday, to 21 January 2028 | DC 4, ST 14 | DC red, ST yellow, DR yellow (12) |
| Save, quit, relaunch through Steam, load the copy | DC 4, ST 14 | DC red, ST yellow |
| Changes after the relaunch | Both edits "Earlier game", no Undo, as designed | - |
| Edit back to DC 12, ST 1 | DC 12, ST 1 | - |
| Undo of the ST edit ("Undone at 01:20:29") | DC 12, ST 14 | DC yellow, ST yellow |

### Nation choices after FM loads another save

In edit mode the nation picker kept the nations of the first save it read.
After FM loaded another save and FM Lens read the game again, Rice's nation
showed as "Nicaragua" (build a4deba4). Applying from that stale list could
write another nation, as the write only checks the kind of value. Main has
the same bug. The fix (a633bb1, on `Iamdejman/nation-choices-reload` off main)
drops the read nation lists whenever the game is read again.

Built from a4deba4 with the same change (main reads the game again the same
way, on Reload and when FM Lens notices the game changed): Rice showed England
on the first save and again after FM loaded another save and FM Lens read it
again. Nothing was written. Not run on a build from main.

### Main features without a Windows record

Same build (a4deba4 with the nation fix), same copy, 21 January 2028.
Nothing was written to the game.

| PR | Check | Result |
|---|---|---|
| #249 | Hover notes | Player attribute (Finishing) and a staff coaching attribute (defending) show their notes |
| #257 | Best for | Players, "DC: Tackling" ranks by Fit, and the Fit hover breaks it down by attribute. Staff, "Assistant Manager" ranks the list |
| #258 | Your best | "Your best: Gabriel 85" and "Your best: David Raya 84"; Kobel (87) marked as better. His profile lists GK: Reflexes 87, Leadership 76, GK: Kicking 57. Staff: "Your best: Raúl Valbuena 80" |
| #212 | Club staff tab | Lists the club's staff; a row opens that staff profile |
| #216 | Squad levels | First team, U21 and U18 switch; the U21 manager is David Horseman |
| #213 | Wishlist | Window opens with Attach; Send stays off while empty. Cancelled, not sent |
| #254 | Say thanks | Ko-fi panel with Open in browser and Done |
| #248 | Check for updates | "FM Lens is up to date." (0.7.10 is the latest release) |
| #157 | List filters | Competitions by nation England 8,084 to 160; Officials by England 1,166 to 197; Nations in Africa 251 to 57; Stadiums of 80,000 or more 38; Awards of prestige 18 or more 18 |
| #261 | Saved filters and columns | Filter "WinTest" saved, cleared, applied again (160) and deleted. Players at DC and DR with reputation 9,000 or more: Saliba and Hakimi. Value, Wage and Reputation columns show; More, Columns added PAS |
| #252 | Trait groups | Movement, Passing, Finishing, Discipline, Defending, Technique, Career; "Plays ball with feet" named |
| #165 | No experimental tags | Max cohesion in the squad's More menu; Unsackable and Register squad any time on your Contract tab |
| #163 | Kept across the app swap | Rice's profile and search, Brighton's club profile and its Staff tab came back. Corners 25 alone: "No changes · 1 invalid"; Done asks "Discard 1 change?", and Discard leaves the profile as it was |
| #173 | Wage note | Matches FM's screen. Rice: FM shows £350K p/w, FM Lens £344,990 with "FM shows £350,000". Your profile: FM shows £275K p/w, FM Lens £281,250 with "FM shows £275,000". FM's display was set to pounds per week for this, then put back to dollars per year |

Seen in passing, not fixed:

- The More menu stays on screen over the Columns window until Done.
- The Stadiums capacity Min field shows "8000" for 80,000, as the field is
  too narrow; the chip reads 80,000.

Not run: #190 (the bridge's C++ runtime needs a clean PC), the declined answer
of #168 (see below), Windows 10 and 11, macOS (Apple Silicon and Intel), Game
Pass.

### Star ask after 20 edits (#211)

Same build and copy. FM Lens's storage on the box was moved aside, so the app
started as a new install, then put back after the test. A new install shows
the email gate; instead of sending an address, the gate's answer and usage
off were written into the new storage before the first start, so no address
and no usage events were sent.

| Check | Result |
|---|---|
| New install | Edit count starts at 0 |
| 19 edits (freeze attributes on Rice, on and off) | Count 19, no ask |
| 20th edit | The ask shows with Star on GitHub and Not now |
| Not now | The ask closes; answer kept, count stays at 20 |
| Two more edits | Not counted; no ask |
| Settings, Star on GitHub | Opens the repository in the browser. Not starred |
| Restart and connect | No ask |

Rice ended unfrozen, and FM Lens's frozen list was as before the test.

### Work permit request (#168)

Same build and copy. Andria Bartishvili (2000474999), a foreign 18-year-old
in Arsenal's U21s, held an England permit.

| Check | Result |
|---|---|
| Revoke | The permit reads None and Request permit shows |
| Request permit | FM issued it: England, Active |
| Changes | Both listed: Active to None, then None to Active |

FM did not decline, so the message for a permit FM does not issue was not
seen on Windows. The copy was not saved.

## Fixes build on Windows (14 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from main with #271, #272 and #273 (18fa823). Edits were made on copies
of a career written with FM's Save As; the main career's SHA-256 was the same
before and after. Where a row says saved and loaded, the copy was saved and
loaded again in the running game, without a quit and relaunch.

### Row ticks (#270) and applied marks (#239)

| Check | Result |
|---|---|
| Players: tick two rows | "2 selected" with Clear; the header box reads part ticked |
| Search ("Rice", 83 players), clear it, page, sort | The ticks stay |
| Header box | Ticks the 200 on the page ("200 selected"); the next page's header box is off |
| Mass edit with two ticked | "Mass edit players", "Only the 2 players you selected". Current ability set to 195: preview "1 change for 1 of 2 players · 1 already has these values", then "1 change applied" and "Undo this mass edit" |
| Clone & templates with two ticked | "Apply to the 2 players you selected" |
| Clubs and Staff | "2 selected"; "Only the 2 clubs you selected", "Only the 2 staff you selected" |
| A profile open | The tick column hides |
| Applied marks | Saka's CA 188 to 195 (mass edit) and PA 188 to 196 (profile edit) each showed the mark, kept it when the profile was closed and reopened, and lost it on Undo |

Seen: with CA above PA, the PA field opened at 195.

### Lists (#271) and budget freeze (#272)

| Check | Result |
|---|---|
| Columns from the More menu | The dialog opens with the menu closed |
| Stadiums, Capacity Min 80000 | The field shows all five digits; chip "Capacity: ≥ 80,000"; 38 stadiums |
| Arsenal frozen, transfer budget set to £50,000,000 | FM showed $67,380,953 |
| FM's own Budget Adjustment | FM lowered the transfer budget to $47,301,471 and raised the wage budget from $455,731,118 to $475,810,539 a year |
| Reload in FM Lens | Transfer budget £50,000,000 again; total wage budget £6,503,366 to £6,789,903 a week, FM's change kept; balance £122,391,052 unchanged. FM's tile read "$67M" |

The budget was lowered with FM's Budget Adjustment, not by a holiday past a
signing. Arsenal was then unfrozen and the budget edit undone.

### Lift bans and work permit

Arsenal's squad button read "Lift bans 2 banned": William Saliba (49039004),
"1 match, From 14 Nov 2027", and Gabriel.

| Check | Result |
|---|---|
| Lift on Saliba's Medical tab | "No bans"; Changes: "William Saliba, Bans, Lifted 1 ban" |
| Lift bans on the squad | Gabriel's ban cleared; Changes: "Lift bans ARSENAL 1 change" |
| Undo of both | "2 banned" again |

FM's club screens did not show these bans, which look like international
bans, so FM's side was not confirmed.

A declined work permit (#168) could not be reached again: FM issues every
permit it lets you request on this build. The message is covered by
`app/tests/work-permit.test.tsx`.

### End loan with a future fee (#273)

The copy held 894 loans: 646 without a future fee, 147 optional, 59
mandatory, 24 on a competition and 18 after matches.

| Loan | Future fee |
|---|---|
| Benjamin White (29141472), Arsenal to West Ham | £58,000,000, mandatory |
| Yasin Ayari (93142470), Brighton to Bayer 04 Leverkusen | £85,788,328, optional |
| Carlos Espí (2000299722), R. Madrid to Newcastle | £40,061,222 after 20 matches |
| Ryan Sessegnon (29165656), Fulham to AS Monaco | £33,500,464 on a competition |

| Check | Result |
|---|---|
| Dialog | Borrower and parent club, then "The £N future fee is dropped." |
| End loan, each of the four | Back at his own club with no loan. The balances and transfer budgets of all eight clubs unchanged. FM showed White at Arsenal |
| Arsenal's wage budget used | £5,542,121 to £5,618,921 |
| Undo, each of the four | The loan starts again at the same club with the same borrower wage and dates, and no future fee. FM: White at West Ham, 8/10/2027 to 6/29/2028, "No Addons", monthly fee $0 |

Undo is not exact. A restarted loan has no future fee and no monthly fee
(White's was 75,000). Newcastle's balance fell £20,000 (£9,387,547 to
£9,367,547) when Espí's loan restarted, and Arsenal's wage budget used ended
at £5,597,121. The Macs were not run: there such a loan is still refused.

### Update offer (#266), session replay (#241), nation choices (#269)

| Check | Result |
|---|---|
| A build of the app without this game build's profile | "FM27 · Steam build 26577676 is not supported yet", "Values may be wrong, so editing is off." and Check for updates; no Edit buttons |
| Check for updates | "FM Lens is up to date." with Dismiss. Relaunch to update was not reached: 0.7.10 is the latest |
| Session replay in a packaged build | Records by default; Settings shows "Share usage and recordings of this window" on |
| Switched off | No events sent; the recording stopped |
| Switched on again | Events resumed and the same recording carried on. Left on |
| Nation choices | Saka's Nationality picker read England on the copy, on a second career (Brighton) after loading it and a Reload, and on the copy again. Nothing applied or saved |

Masking was not viewed in a recording on Windows; the tests cover it.

### Enabled edits checked in the game

Made on a copy, saved with Save As and loaded back in the running game.

| Edit | FM before the save | After save and load |
|---|---|---|
| Coaching licence: Aaron Briggs (28111283), Continental Pro to Continental B | "Continental B License" | Same |
| Staff language: Nicolas Jover, German 5 to 9 | "German (Fluent)", was Good | Same |
| Clone traits: Saka's onto Wrexham's 52 players, 257 changes, 0 skipped | Callum Doyle (2000036812) shows the four traits | Same |
| Release clause: Declan Rice, Unused substitute fee (£17,249) removed, Minimum fee release clause £150,000,000 added | "Minimum Fee Release Clause $202M" | Same; FM Lens read £150,000,000 |

Not run: Undo of the licence and language edits, and removing a staff
language.

Payroll. The same save (28 January 2028) went twice through the same 11-day
holiday to 8 February 2028 with all offers rejected: once as it was, once
with Rice's wage raised from £344,990 to £1,344,990 a week.

| February | Control | Wage raised |
|---|---|---|
| Player Salaries | $6,268,032 | $7,615,651 |
| Bonuses | $1,176,717 | $1,077,041 |
| Loyalty | $951,058 | $951,058 |
| Staff | $927,045 | $927,045 |
| Non-soccer | $428,535 | $428,535 |
| Balance | $119,693,486 | $128,390,353 |
| Payroll budget available, a year | $65.92M | ($2.47M) |

Player Salaries rose $1,347,619, which is £1,000,000 at FM's rate, for the
one payday in the holiday. The fixed lines match. Bonuses and the balance
differ because the matches went differently.

Templates across saves. A second career (Brighton, 13 July 2026) was loaded
without saving the copy, and the template "Saka traits" (traits only), saved
from the Arsenal copy, was applied to two of its players.

| Check | Result |
|---|---|
| Preview | "2 players · 9 changes · 0 skipped · 0 already set": Lewis Dunk (29036189) 5, Kaoru Mitoma (45111891) 4 |
| Apply | "9 changes applied."; FM showed Dunk with the template's four traits |
| Undo | "Undid 9 changes."; FM showed his own one trait again |

Nothing was saved. Another build could not be tried: the box has one.

### Other findings

- FM closed once with "Application Error" at 3% of loading a test copy,
  straight after the template check, on an FM process six hours old with many
  loads and two holidays behind it. No save changed, and there was no crash
  dump or log line. The same steps on a fresh FM (load the second career,
  apply 9, undo 9, load the copy) loaded fine. A trait edit is an 8-byte write
  of an inline mask, with no pointer or allocation.
- Happiness Undo depends on order. Happiness 100 to 60 also wrote Morale 20
  to 17. Undoing Morale first let FM move Happiness to 80, and the Happiness
  Undo was refused: "FM has since changed Happiness to 80, so it was left
  alone." Undoing Happiness first restored both.
- Loan position 12 is still unread: one record (Asier Berzal, 2000502987),
  FM's Loan Options "Scouting Required".
- FM's autosave writes rolling "(v02)" files next to the loaded test copy
  during a holiday.
- "Only these player IDs" in Clone & templates narrows the current list, so a
  search has to be cleared first.
- After a large wage edit, FM's payroll budget available goes negative.
- `fmlens_bridge.dll` and `FM Lens.exe` import only kernel32, advapi32,
  user32, ntdll and the Universal CRT (`api-ms-win-crt-*`), not VCRUNTIME140
  or MSVCP140. This stands in for the clean-PC run of #190, which this box
  cannot do.
- Not run: Windows 10 and 11 (the box is Windows Server 2022), Game Pass (the
  box has Steam), a quit and relaunch for the edits above, and the Macs for
  #273.

## Board seat swap on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The swaps were made on a copy of a career written
with FM's Save As, at 18 July 2028; the main career's SHA-256 was the same
before and after. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| A board member's profile | "Swap seat", and no Transfer or Change job. A coach's profile has Transfer and Change job, and no "Swap seat" |
| Dialog | From, the member's club. To, a club search. Swap with, that club's board from the owner down, without the member himself on his own board. Then "Each takes the other's job and wage." and a line for each member |
| Across clubs: Joel Glazer (5131431), Director at Inter Miami, with David Beckham (2003443), Owner at Manchester United | Plan "Joel Glazer → Manchester United (Owner)". After: Glazer first in Manchester United's list on the owner's contract (job 66, wage 10,000), Beckham first in Inter Miami's on the director's (job 6); wage and club copies with the seats; both lists in ID order. FM Lens: Owner, Manchester United, £10,000 |
| FM, no save and load | Manchester United's Staff page listed Joel Glazer as Owner and Inter Miami's David Beckham as Director once each page was opened again. A Staff page already open kept its old rows until then |
| Changes | "Joel Glazer, Club, Inter Miami CF → Manchester United, Swapped with David Beckham" |
| Undo | Both back in memory; FM's Staff page listed David Beckham as Owner again |
| Within one board: Kevin Glazer (28002954), Director, with Omar Berrada (2000336892), Chairperson, both Manchester United | Contracts, pointers and wage copies exchanged, the list unchanged. FM Lens: Chairperson, £19,178. FM's Staff page: Kevin Glazer Chairperson, Omar Berrada Director |
| Save and load with both swaps in place | The probe and FM's Staff page read the same holders after the load |
| Staff search with Best for on | "Glazer" lists the five board members of that name at both clubs, and an ID finds its one member. An earlier build of this change listed no one until the Job filter was set |
| Arsenal, your club in that career: its Chairperson (2002081523), whose club copy is unset, with its Director (2002081573) | Contracts, pointers and club copies exchanged. FM's All Staff tab listed the former director as Chairperson |
| Undo of that swap | Memory as before; FM listed the first chairperson again |

Not run: a quit and relaunch after the app's swaps (the recon trials in
`recon/fm27-board-members.md` cover one), a holiday after them, and the
Macs, where the layout has no board section and the button is not offered.

## Staff tendencies on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. Edits were made on a copy of a career written with
FM's Save As, at 18 July 2028; the main career's SHA-256 was the same before
and after. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| Probe, every member of staff | 13,076 of 21,149 have a list and each reads as one (ids 1 to 100, none twice, values 1 to 20); the longest has 54 entries. The other 8,073 have no record |
| Diego Simeone, Pep Guardiola, Arne Slot against FM's profile | 24, 23 and 12 entries. Every line FM lists under Tendencies and Tends Not To is an entry of 15 and over or 5 and under, under the same name |
| App profile | The list under Tendencies, the strongest first, each with its value |
| Arne Slot (601329), "Use player marking" 3 to 16 | The probe read 16. FM's profile, opened again, listed it under Tendencies and no longer under Tends Not To |
| The same member, "Use substitutes" 7 to 6, then 6 to 5 | At 6 FM's profile had no Tends Not To. At 5 it listed "Use substitutes" there |
| Save in FM, load another career, load this one again | The probe and the app read 16 and 5. Changes listed the three edits as "Earlier game", without Undo |
| "Use substitutes" 5 to 7, then Undo | Changes: "Undone". The probe read 5 |

Not run: the Macs, a quit and relaunch, a holiday, a match (whether a changed
tendency changes what a manager does), and a member who is not a manager.

## Referee attributes on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The edit was made on a copy of a career written with
FM's Save As, at 18 July 2028; the main career's SHA-256 was the same before
and after. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| Probe, every official | All 1,166 read seven values from 1 to 20 |
| Michael Oliver (103994) | 15, 10, 15, 14, 16, 9, 5: the seven the macOS recon read at +0x11A |
| Szymon Marciniak (96009031), app profile | Refereeing: Allowing Flow 16, Discipline 15, Important Matches 19, Pressure 18, Refereeing 18, Running Line 15, Time Keeping 15, as the probe read them |
| Edit | A number box for each, 1 to 20 |
| Time Keeping 15 to 12, Apply | The probe read 12 and the other six unchanged. Changes: "Szymon Marciniak, Official, Time Keeping, 15 → 12" |
| Save in FM, load another career, load this one again | The probe and the app read 12. Changes listed the edit as "Earlier game", without Undo |
| Time Keeping 12 to 15, then Undo | Changes: "Undone". The probe read 12 |

Not run: any comparison with FM, which has no screen for these values; a
match (whether a changed attribute changes how a referee handles one); a
quit and relaunch; a holiday; the Macs.

## Add a like or dislike on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The adds were made on a copy of a career written with
FM's Save As, at 18 July 2028; the main career's SHA-256 was the same before
and after. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| Ethan Nwaneri (2000283271), a player with four likes: add favoured club Barcelona | Saved, in Changes. The probe read a new last entry, favoured club Barcelona 100, and his four as before |
| The same player: disliked club Tottenham Hotspur, favoured person Mikel Arteta (a member of staff), disliked person Pep Guardiola | Each the new last entry at 100 |
| Albert Stuivenberg (859441), a member of staff: disliked club AFC Ajax | The probe counted 3 where it counted 2. The app listed AFC Ajax |
| Matthew Smith (28116314), a player with no likes: favoured person Bukayo Saka | The probe read one preference, Saka 100 |
| Undo of that add | Changes: "Undone". The probe read none |
| The people picker | Did not offer the person himself or you |
| Mikel Arteta, whose list holds 39 relations | Refused as full. The probe counted 39 before and after |
| Undo of an add that was not the newest | Refused: "FM has changed this since. Press Reload and try again." The list was unchanged |
| Save As a new copy in FM, load that copy again | The probe read Nwaneri's four adds and Stuivenberg's as made, and none for Smith. Changes listed the adds as "Earlier game", without Undo |

FM ran on through all of it.

Not run: FM's own Favoured Personnel and Favoured Club lists (at the test
machine's desktop size FM's Personal page shows those panels' headings only);
a day passing in FM; a quit and relaunch; a person whose list the game had
never made (Smith had three other relations); the Macs and Game Pass, where no
profile names the routine, so Add is not offered.

## Add a language on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The adds were made on a copy of a career written with
FM's Save As, at 18 July 2028; the main career's SHA-256 was the same before
and after. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| Ethan Nwaneri (2000283271), a player with French 4 and German 9: add Spanish | Saved, in Changes as "- → Spanish · 10". The probe read French 4, German 9, Spanish 10 |
| The same player: add English, his own language | Refused: "FM doesn't list a person's own language." The list was unchanged |
| Matthew Smith (28116314), a player with no languages: add Italian | The probe read Italian 10 |
| Undo of that add | Changes: "Undone". The probe read none |
| The same add again | The probe read Italian 10 |
| Albert Stuivenberg (859441), a member of staff with Arabic 1 and English 10: add Spanish | The probe read Arabic 1, English 10, Spanish 10 |
| The same member of staff: add Dutch, his own language | Refused with the same line. The list was unchanged |
| Nwaneri: a second add, Portuguese | The probe read French 4, German 9, Spanish 10, Portuguese 10 |
| Undo of the older Spanish add | Refused: "FM has changed this since. Press Reload and try again." The list was unchanged |
| The picker | Lists the game's languages by name and leaves out those the person holds |
| FM's own Personal page, at once, no day passed | Stuivenberg: Dutch (Fluent), English (Fluent), Spanish (Fluent). Nwaneri: English (Fluent), Spanish (Fluent), Portuguese (Fluent), German (Fluent), French (Basic) |
| Save As a new copy in FM, load that copy again | The probe read all three lists as made. Changes listed the adds as "Earlier game", without Undo |

FM ran on through all of it.

Not run: a language already in the list (the picker leaves those out; the
refusal is covered by a unit test); a list of 30; a day passing in FM; a quit
and relaunch; you; the Macs and Game Pass, where no profile names the routine,
so Add is not offered.

## Season substitutions on Windows (15 November 2026)

A competition's profile now takes "Substitutions allowed" and "Substitutes
named" from its running season: the number of FM's substitution rule in each
league stage's settings, turned into numbers by FM's own tables. They show only
where every stage the season has made so far is a league stage and they agree.
Nothing is written. Steam build 26577676, the packaged app, a copied career on
18 July 2028.

| Check | FM Lens | FM's Rules page |
|---|---|---|
| Premier League | 5 allowed, 9 named | 5 subs, 9 named (13 November) |
| Sky Bet Championship | 5 allowed, 9 named | "5 subs can be used in 3 stoppages, from a maximum of 9 named" |
| Spanish First Division | 5 allowed, 12 named | "5 subs can be used in 3 stoppages, from a maximum of 12 named" |
| European Championship Qualifying, a group stage and a table of second-placed teams | No substitution rows | Group A: "5 subs can be used in 3 stoppages, from a maximum of 12 named". Second Placed Teams: "3 subs can be used from a maximum of 7 named" |
| The same table of second-placed teams, read by the probe | 3 allowed, 7 named | Same |

The probe read every competition: of 8,084, 6,861 hold no rule data in this
save, 1,101 have no stages yet, and 52 league stages gave twelve different
pairs, from 3 of 7 to 7 of 12. The saves and the main career's hash were
unchanged afterwards.

Not run: any pair other than the three above against FM; cups and group stages
(their rule is not mapped, so they show nothing); a season with a play-off
stage made (it then shows no substitution rows); the Macs and Game Pass, where
no layout places the season; editing.

## Registration, career plans and scouting knowledge on Windows (15 November 2026)

Three readers, nothing written. A player's Contract tab says whether he is
registered for his league ("League squad"), his Career tab lists his career
plans, and a member of staff's Career tab lists his scouting knowledge of
nations, 0 to 100. Steam build 26577676, the packaged app, a copied career on
18 July 2028.

| Check | FM Lens | FM |
|---|---|---|
| Arsenal's league squad, read by the probe | 18 registered, 6 not, 32 not read | Squad Registration page: "18/25", 24 senior players |
| David Raya | League squad: Registered | Switched on |
| Cristhian Mosquera | League squad: Not registered | Switched off |
| Kepa, Gabriel, Saliba, Pacho, Calafiori, Hincapie, read by the probe | Registered | Switched on |
| Rui Silva, read by the probe | Not registered | Switched off |
| Julian Brandt at Ajax, whose league registers nobody in this career | No League squad row | Not compared |
| Julian Brandt's career plans | Club: SV Werder Bremen. Nation: France, China PR, Saudi Arabia | FM has no screen for them |
| Txiki Begiristain's scouting knowledge | Spain 100, England 73, France 57, then Germany, Italy, Portugal and Argentina at 30 | Scouting Knowledge panel: Spain Complete, England Exceptional, France Extensive, then Germany, Italy, Portugal and Argentina Very Good, in that order |

The probe read three more clubs: Chelsea 25 registered and 12 not, Coventry 24
and 5, Real Madrid 24 and 2. Across the career 7,951 players hold 8,809 plans:
8,354 for a club, 212 for a nation, 192 for a competition and 51 for a
continent, every one named. The saves and the main career's hash were unchanged
afterwards.

Not run: the other clubs' counts against FM; cup and continental registration
and a player on loan (not decoded, so the row speaks only for the league of the
team he is in); a player aged 20 or younger, whom FM exempts and the reader
shows as not registered; career plans against anything in FM; the four words
FM uses for a knowledge level against the numbers, beyond the one scout;
knowledge of regions and a club's total; the Macs and Game Pass, where no
layout places any of the three, so nothing shows there; editing.

## Ownership, income and kit colours on Windows (15 November 2026)

Three readers, nothing written. A club's Overview shows its ownership type
under Club info, its income by source for this season and for last season
under Finances, and the main and trim colours of the shirt, shorts and socks
of each kit beside the kit's picture. Steam build 26577676, the packaged app,
a copied career on 18 July 2028. FM shows dollars at 1.3476 to the pound; the
app showed pounds.

| Check | FM Lens | FM |
|---|---|---|
| Arsenal, ownership | Private company | FM has no screen for the type |
| Chelsea's women's club, ownership | Consortium, private | FM has no screen for the type |
| Arsenal, gate receipts last season | £24,760,246 | Income page, Last Season: $33,367,379 |
| Arsenal, season tickets last season | £67,946,659 | $91,566,213 |
| Arsenal, TV revenue last season | £131,333,156 | $176,987,064 |
| Arsenal, merchandising last season | £52,365,353 | $70,568,548 |
| Arsenal, players sold last season | £162,877,961 | $219,497,444 |
| Arsenal, prize money last season | £142,167,646 | $191,587,829 |
| Arsenal, interest last season | £1,841,264 | $2,481,322 |
| Arsenal, sponsorship last season | £159,391,511 | $214,799,038 |
| Arsenal, match day income last season | £3,374,776 | $4,547,912 |
| Arsenal, grants last season | £786,808 | $1,060,317 |
| Arsenal, fundraising last season | £5,388,853 | $7,262,121 |
| Arsenal, other last season | £427,615,582 | $576,262,907 |
| Arsenal, corporate facilities last season | £10,658,844 | $14,364,061 |
| Arsenal, loan income last season | £1,613,898 | $2,174,920 |
| Arsenal, the fourteen sources summed by the probe | this season £493.4M, last season £1,192M | Income page totals: "$664M" and "$1.6B" |
| Arsenal's kits | Home red and white, Away dark with gold, Third gold with dark | Club Profile, Uniforms: red and white, dark with gold, gold |
| Chelsea's kits, read by the probe | Home #2040C0 with #F0D050, Away #002020 with #E0C020, Third #F8F8F8 with #202060 | Uniforms: blue, near black with yellow, white with navy |

The probe's slots for this month matched FM's This Month rows too (gate
receipts, season tickets, TV revenue, merchandising, players sold, interest,
grants and other). The probe read Real Madrid, Barcelona and a club with no
finance record and no ownership type (Casarano), which shows kits and neither
of the other two. Ownership across the career: 13,393 clubs with none, then
2,110, 475, 4,331, 790, 205, 69, 240 and 62 for the eight types. The saves and
the main career's hash were unchanged afterwards.

Not run: any ownership type against FM or an outside source in the app beyond
the census, and the two rarest types rest on elimination
(recon/fm27-club-ownership-income-kits.md); This Season's rows one by one;
investments, affiliate club and solidarity payments, which were $0 and are
not read; spending by kind; a club in another currency setting; kits of a
club other than Arsenal and Chelsea against FM, goalkeeper kits, kit styles
and national teams; a kit FM changes at a new season; the Macs and Game Pass,
where no layout places any of the three, so nothing shows there; editing.
Staff allowances and club vision are not read on any platform.

## Instalments and buy-backs on Windows (15 November 2026)

Packaged Windows app built from the branch, Steam build 26577676, on a copy of
an Arsenal career at 19 July 2028. A player's Contract tab lists each fee still
being paid for him (who pays whom, pounds for each month, months left, how
often, the day agreed) and the buy-back clause on him (holder, fee, the days
it runs between). The amount, the months left, the buy-back fee and both of
its days can be edited; each edit is a row in Changes with its own Undo.

| Step | FM Lens and the probe | FM |
|---|---|---|
| Bruno Guimaraes before | Arsenal pays Newcastle United £1,500,000 a month, every 12 months, 12 months left, agreed 13 Jul 2026 | Clauses: "$24.25M (12-Monthly)" to Newcastle, paid in July until 2029, one more instalment owed |
| Per month to 2,000,000, months left to 24 | probe: 2000000 a month, 24 months left | "$32.34M (12-Monthly)", paid in July until 2030, "another 2 installments of $32.34M each" |
| Undo of the months edit | probe: 2000000 a month, 12 months left | "$32.34M", until 2029, one more owed |
| Floyd Samba's buy-back before | Manchester City, £36,898,002, 2 Jan 2028 to 3 Jan 2030 | not shown to Arsenal |
| Fee to 40,000,000, from 1 Jul 2028, until 30 Jun 2031 | probe: 40000000, 2028-07-01 to 2031-06-30; three rows in Changes | not shown to Arsenal |
| Undo of the end day | probe: 2028-07-01 to 2030-01-03 | not shown to Arsenal |
| Save in FM, load the save | probe: Bruno Guimaraes 2000000 a month, 12 left; Samba 40000000, 2028-07-01 to 2030-01-03 | Clauses after the load: "$32.34M (12-Monthly)", until 2029 |

FM shows dollars at about 1.347 to the stored pound. The main career's hash
was unchanged afterwards.

Not run: a payment falling at an edited amount (the next is July 2029), or
what FM does when months left is set off its payment month; an edited
buy-back in FM's own pages, since FM shows a buy-back only to the clubs in it
and Arsenal holds none; a buy-back being used after an edit; a player with
more than one instalment edited; quit and relaunch; the Macs and Game Pass,
where no layout places these records, so the groups do not show.


## Remove unhappiness lifts the mood on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The edits were made on a copy of a career written
with FM's Save As, at 18 July 2028; the main career's SHA-256 was the same
before and after. Memory was read with the read-only probe.

Remove unhappiness (a profile's "Remove all", Inspire, and the team action)
now ends the lasting reasons, then sets morale to 20, happiness to 100 and
playing time happiness to 100, in that order, and takes the manager of the
player's club out of his disliked people. Each is a change of its own in
Changes, and undoing any one of them takes the whole removal back.

| Check | Result |
|---|---|
| Patson Daka (13158264), Hamburger Sport-Verein, before | Morale 2, happiness -40, playing time happiness -52, one lasting reason, his manager Steffen Baumgart (12306) disliked at strength 25 |
| "Remove all" on his profile | Morale 20, happiness 100, playing time happiness 100, "Nothing makes him unhappy", the reason given an end date, Baumgart gone from his preferences (4 to 3). Changes: five rows |
| Undo on the "Reasons to be unhappy" row | All five undone at once: the reason open again, Baumgart back at strength 25, the three values as before |
| "Remove all" again | The same five changes |
| A lone edit on Warren Zaïre-Emery (2000179712), who had one lasting reason: happiness 20 to 90, then morale 10 to 15, then playing time happiness 20 to 70, each applied by itself | One row in Changes each time; the other two values and the reason stayed as they were |
| "Remove unhappiness" on Arsenal's first team, 10 unhappy players | 40 changes in one batch, four per player (none disliked the manager): reasons ended, morale to 20, happiness and playing time happiness to 100. The button then read "Nobody in this team is unhappy" |
| FM, no save and load | Ebere Eze (29156522), morale 2 before, showed "Delighted" on his page. FM hides the happiness of a player who is not scouted, so Daka's page showed nothing |
| Save, then Continue to 19 July 2028 | Daka still 20, 100 and 100, no reason, Baumgart not disliked. Willian Pacho (86075795): morale 18, happiness 100, playing time happiness 100, no reason |
| Save and load | The same values and lists after the load |

Not run: a quit and relaunch, a player who dislikes you as his manager (the
test career has none), what FM does over days with a lone happiness edit
outside its band (the bands above say it puts it back), Game Pass, and the
Macs.

## macOS parity (15 November 2026)

FM27 Steam build 26577676 on Apple Silicon, on a copy of a career
(`FM-Lens-MacParity-2026-11-15`), with a debug build of the branch and the
read-only probe. Each item below was Windows only before.

| Item | Result on macOS arm64 |
| --- | --- |
| Save name | The app's header showed the loaded copy's name |
| Ownership, income by source, kit colours | Read and shown on a club's profile |
| League registration, career plans, scouting knowledge, award bonuses | Read and shown |
| Instalments and buy-backs | Listed on the Contract tab; a buy-back fee edit to 20,000,000 read back |
| Add a language, add a dislike | Each applied through the game's own call and read back |
| Board seat swap | One swap across clubs showed in the app and the probe; not undone |
| End a loan that has a future fee | The player was back at his club in the app and the probe |
| Season substitutions | The stages sit at `+0x1D8` of the loaded rule data (Windows `+0x1C0`). The probe read 5 and 9 for the Premier League, the Championship and the Bundesliga and 5 and 12 for the Spanish First Division, the numbers Windows gave; the app showed 5 and 9 for the Premier League |
| Top players by division | England narrowed to the Championship listed Championship clubs' players |
| In-game scout card | See recon/fm27-scouting-research.md |

### Intel under Rosetta, then a save, quit and reload

The same build's Intel half was run under Rosetta on the same copy, with the
universal helper built from the branch.

| Item | Result on macOS Intel (Rosetta) |
| --- | --- |
| Save name | The header showed the loaded copy's name, and the new name after Save As with no reload |
| Reads | The app connected and the pages the edits below use filled |
| Add a language | German at level 10, read back |
| Add a dislike | Tottenham Hotspur at strength 100, read back |
| Buy-back fee | 19,510,082 to 20,000,000, read back |
| End a loan that has a future fee | The player was back at Arsenal and the £58,000,000 fee was gone |
| Board seat swap | A president and Arsenal's chairperson traded seats, read back |
| In-game scout card | Shown over FM in a window, his peak under Shift, stayed with the pointer on it, and a click opened him in FM Lens |

The Intel process then saved the career with FM's Save As as
`FM-Lens-MacParitySaved-2026-11-15`. FM was quit and started again on Apple
Silicon, the copy loaded from Load Game, and the probe read all five edits
back: the language, the dislike, the buy-back fee, the player at Arsenal and
both board seats. In FM after the reload the player's Personal page listed
German (Fluent) and FM's search listed the recalled player at Arsenal. The
main career's SHA-256 was the same before and after.

Not run: FM's own pages for the dislike, the buy-back and the board seats (All
Staff and FM's search do not list a board member), an Apple Silicon save of
these edits loaded on Intel, the pointer's shape on the card under Rosetta,
the card over a full-screen FM, a packaged build, and Game Pass.

## National team job on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The moves were made on a copy of a career written
with FM's Save As, at 19 July 2028; the main career's file was not loaded or
written. Memory was read with the read-only probe.

"National team" on your manager's profile has the game make you the manager
of a nation's senior team, as its own editor does. The dialog searches the
nations, shows who loses the job and which national team you leave, and the
change is logged as one nothing undoes.

| Check | Result |
|---|---|
| England, whose senior team had no manager | The probe read the human manager in England's manager slot. FM Lens logged "National team" with no Undo. FM's header gained an England switcher, and its England portal showed the welcome, the FA's expectations and the fixtures; the news said he takes charge of England |
| The club job after it | Unchanged: Arsenal, the same wage, the same dates, the probe reading the same contract as before |
| Germany, managed by Jürgen Klopp (9318) | The dialog named Klopp as losing his job. After it the probe read the human manager as Germany's manager and Klopp with no job |
| The national job held before | Left: England's manager slot was empty again, and FM's inbox had "England boss resigns" and the FA's "Confirmation of your resignation". The game allows one national job |
| The team you manage already | Refused in the plan: "You manage this national team already" |
| Save and load | FM's save details read "Arsenal / Germany". After the load the probe read Germany's manager, England's empty slot, Klopp with no job and the club contract as before; FM's Germany inbox had its three introductions and "German FA indicate their expectations" |

Not run: a day passing (FM asks for Germany's introductions first), a women's
team, a nation FM does not let you manage, a quit and relaunch, Game Pass,
and the Macs, where the move is not built: the button does not show there.

## Undo of Cancel transfer on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676. The packaged app was
built from this change. The checks ran on a copy of a career written with
FM's Save As, at 19 July 2028; the main career's file was not loaded or
written. Memory was read with the read-only probe.

Cancel transfer can be undone when FM Lens agreed the signing itself this
session. Undo has the game agree the same signing again, with the same club
and day, and the signing's own row then undoes the new offer. A deal FM
agreed itself stays cancelled, and the dialog says it can't be undone.

| Check | Result |
|---|---|
| A free agent signed by Barcelona to join on 1 August 2028 | The probe read 7 transfers agreed for a later day, 6 before |
| Cancel transfer on it | The dialog had no "It can't be undone." line. After it the probe read 6 again, and Changes showed the cancel with Undo |
| Undo of the cancel | The probe read the signing again, Barcelona on 1 August 2028, 7 in all; the signing's row in Changes had Undo again |
| Undo of the signing after it | The probe read 6, with no transfer for the player |
| Cancel transfer on a club deal FM agreed itself | The dialog read "It can't be undone."; Keep it left the deal |
| Save and load, after a second cancel and Undo | The probe read the signing after the load, and FM's profile had the Trn badge: "Transfer arranged, joining Barcelona on 8/1/2028" |

Not run: a day passing to the joining day, a player who gained another
transfer before Undo (refused in the code with "the player has a transfer
agreed for a later day already"), a quit and relaunch, Game Pass, and the
Macs. The change adds no game addresses, so it runs on macOS through the same
calls as Sign later and Cancel transfer there.

## Youth intake on Windows (15 November 2026)

Windows Server 2022, FM27 27.0.1, Steam build 26577676, FM Lens 1.0.0 with the
national team build. The checks ran on copies of a career written with FM's
Save As, taken from 14 March 2028 to the intake by holidays; the main career's
file was not loaded or written. Memory was read with the read-only probe.

| Check | Result |
|---|---|
| Before the intake | FM's Youth Candidates screen previewed 16 players by position and rating; the probe found no player objects for them |
| The intake | Came between 23 and 30 March 2028. FM's "Youth Candidate Evaluation Decisions" listed 16 players, 3 top prospects |
| Where they are | 16 new players with no contract in Arsenal's under-18s list, the game's youth candidates team (kind 22) empty. FM Lens's U18 tab listed all 16 |
| A candidate's profile | Traye Borders: CA 78, PA 158, DM and MC, 188 cm, left foot 12, right foot 20 in FM Lens and the probe; FM showed DM, M (C), 6'2" and right foot Very Strong |
| Edit | Aggression 15 to 18 and left foot 12 to 16 in FM Lens; the probe read 18 and 16, and FM's profile showed 18 and left foot Strong at once |
| Save As and load | After a Save As under a new name and a load of it, the probe read 18 and 16, and FM's profile showed both |

The Squad tab no longer shows the youth candidates team while the game leaves
it empty; that change was checked in the app's tests, not in the packaged app.

Not run: signed and released candidates (FM's staff offer contracts when the
trial contracts end), CA, PA and height edits on a candidate, a quit and
relaunch, Game Pass, and the Macs.

## Club names (15 November 2026)

Works in FM and is kept when the save is loaded again, for every career in
that FM install, through a name change file FM Lens writes in FM's folder. A
club's name and short name are renamed from
the Rename button in the club's profile (`rename_club`), on Steam build
26577676 on macOS and Windows, where `[club_names]` is in the layout. Intel
Macs (FM under Rosetta) use the macOS layout and were checked too.

What was read from the running game (Apple Silicon, read-only): a club holds a
pointer to its name at `+0xC0` and to its short name at `+0xC8`. The game keeps
one copy of each text and counts its holders: a record of the size of what
follows (`u32`), `0x78` (`u32`), the count (`u32`), the length (`u32`), the
UTF-8 text and a zero byte, with the pointer at the length. Two clubs with the
same name point at the same text, so the text is never written over. A full
name had one holder; a short name had two, the club and a list of clubs sorted
by UID in 0x30-byte records that begin with the pointer and hold the UID at
`+0x10`.

How the rename is made: FM Lens sets aside memory in the game
(`mach_vm_allocate`, `VirtualAllocEx` on Windows), writes the new name there in the game's layout with a
count of holders (`0x40000000`) the game never brings to zero, reads it back,
and points the club at it. For a short name the list's record is found by
scanning the game's data for the old pointer with the club's UID after it; the
rename is refused where there is no such record or more than one. The old text
is left as it was. Undo points the club, and the list, back at the names they
had, provided they still hold the new ones. The rename waits for no screen
lock other than the one every structural edit checks.

Refused: a name that is empty, longer than 50 characters or holding a control
character; the names the club has already; a club whose row no longer matches
the game.

Checked: `cargo test --locked --workspace` (the name's layout, what counts as
a name, the list finding a renamed club by its new name),
`cargo test --locked -p fmlens-mem --no-default-features` (memory set aside in
a process can be written), `npm --prefix app test` (the dialog sends only the
name that changed, refuses an empty one and shows a refusal), and the browser
preview on sample data: a rename showed in the profile and the list, the
Changes view listed it with the short name under it, and Undo brought both
names back.

Checked in FM (15 November, Apple Silicon, packaged debug build, on the copy
FM-Lens-MacParity-2026-11-15): renaming a club to "Methil Rovers", short name
"Methil", showed at once in the league table ("Methil"), the club's page
("Methil Rovers") and news items. A women's club with the same old text kept
its name. The Changes view listed the rename, and Undo brought both names back
in FM and in FM Lens.

Not kept on reload by the game change alone. Ipswich Town (UID 667) renamed and saved as
FM-Lens-Rename-2026-11-15, then Ipswich Wanderers (UID 5103819) saved as
FM-Lens-Rename2-2026-11-15: FM quit, started again and loaded each save, and
showed the old names. The save file holds the new names: decompressed, the
club's record has "Methil Rovers" and "Methil", and the second save holds no
"Ipswich Wanderers" at all. So FM takes club names on load from somewhere other
than the save, by UID (its database or language files), and the rename lasts
only until the save is loaded again. Ipswich Town also has a record with its
codes ("IPS", "IT") pointing at its name, which the save does not hold;
Ipswich Wanderers has none, and still reverts.

Kept on reload through a name change file. FM names clubs from its database by
UID whenever a save loads, and reads name change files (`.lnc`) from
`fm.app/Contents/PlugIns/game_plugin.bundle/Contents/Resources/shared/data/database/db/<newest>/lnc/all/`
when it starts, for every save. A line is
`"CLUB_LONG_NAME_CHANGE"`, the UID, the name in quotes and `""` (every
language), apart by tabs (`CLUB_SHORT_NAME_CHANGE` for the short name), in
UTF-8 with a byte order mark. FM does not read `.lnc` files from its
`editor data` folder in Application Support, with `dont_scan` true or false in
its `config.xml` (checked, then put back as it was). So FM Lens keeps its own
file there, `fm lens club names.lnc` (`NameFile` in `name_file.rs`): a rename
writes the club's names to it (written beside it and moved over it) before the
game is changed, and puts the old entry back if the game change fails. Undo
puts back the entry the club had before the rename, and the file is removed
when it holds no club. A name holding `"` is refused. The rename is off where
the folder is not found.

macOS App Management keeps FM Lens out of `fm.app` until the user allows FM
Lens in System Settings, Privacy & Security, App Management: the write fails
with permission denied (`club.nameFileBlocked`), nothing is changed, and the
rename dialog shows a button that opens that settings page
(`x-apple.systempreferences:com.apple.preference.security?Privacy_AppBundles`).

Checked in FM (15 November, Apple Silicon, packaged debug build opened with
`open`, on the copy FM-Lens-Rename2-2026-11-15): before App Management was
allowed the rename was refused with the message and button, and the button
opened App Management. Once allowed, renaming Ipswich Wanderers (UID 5103819)
to "Leven Athletic", short name "Leven", wrote the file with both lines; Undo
removed the file. Renamed again, FM quit and started, and the save loaded
again without being saved: FM Lens read "Leven Athletic" / "Leven" and FM's
search found the club as "Leven". The test file was then removed.

Undo works only until FM restarts: the Changes view then shows the rename as
"Earlier game" with no Undo. To take a kept name out later, the file also
notes the names the game gave the club before its first rename, on lines FM
does not read (`# "CLUB_LONG_NAME_WAS"`, the UID and the name; the same with
`CLUB_SHORT_NAME_WAS`). While the club has a kept name, the rename dialog
shows "Use original names" (`game_club_names`), which fills in those names;
renaming to them takes the club out of the file, and the file is removed when
it holds no club. Renaming again keeps the names noted at the first rename.

App Management is given to one build: FM Lens is signed ad hoc, so each
rebuild (and so each update) is a new app to macOS and must be allowed again.
A rebuilt debug build was refused until it was started from the shell, which
writes with the shell's permission.

Checked in FM (15 November, Apple Silicon, debug build started from the shell,
on the copy FM-Lens-Rename2-2026-11-15): renaming Ipswich Wanderers (UID
5103819) to "Leven Athletic", short name "Leven", wrote both change lines and
both `#` lines with "Ipswich Wanderers". FM quit, started and loaded the save
without saving: FM read the file with the `#` lines and FM Lens read "Leven
Athletic". The dialog showed "Use original names"; it filled in "Ipswich
Wanderers" for both, the rename gave the club those names and removed the
file. FM quit, started and loaded the save again: FM Lens read "Ipswich
Wanderers", and the dialog showed no "Use original names". The seven other
career files' hashes were unchanged.

Windows (read-only, Steam build 26577676): the club holds its name at `+0xC0`
and its short name at `+0xC8`, as on macOS, and the text's record is the same
but for the gap, `0x15e`. Ipswich Wanderers had one text of size 26 with three
holders, used as its name and its short name. FM reads name change files from
`shared\data\database\db\<newest>\lnc\all` beside `fm.exe`, where every
user may write, so there is no App Management step and no message for it.

Checked in FM (15 November, Windows Server 2022, release build, on the copy
FM-Lens-YouthPost-2026-11-15): renaming Ipswich Wanderers to "Leven Athletic",
short name "Leven", showed in FM Lens at once and wrote the file as on macOS.
FM was closed without saving, started, and the copy loaded: FM Lens read
"Leven Athletic". "Use original names" gave back "Ipswich Wanderers" for both
and removed the file. After another restart and load FM Lens read "Ipswich
Wanderers". All 47 career files' hashes were unchanged.

Checked in FM on Intel (15 November, FM under Rosetta with the bridge, FM Lens
1.1.0 debug build): renaming Ipswich Wanderers to "Leven Athletic", short name
"Leven", wrote the file as on Apple Silicon. FM was quit without saving,
started under Rosetta and FM-Lens-Rename2 loaded: FM Lens read "Leven
Athletic". Use original names gave back "Ipswich Wanderers" and removed the
file; after another restart and load FM Lens read "Ipswich Wanderers" with no
Use original names. All nine career files' hashes were unchanged.

## Game Pass 0.9.2435.0 (16 November 2026)

Not checked by FM Lens. Game Pass moved to 0.9.2435.0, the full release of 10
November, and every install on it connected read-only: 7 installs from 11 to
15 November, 0 edits. `profiles/fm27/gamepass-0.9.2435.0.toml` is ported from
tozmoz's FMLibreEditor (GPL-3.0, its commit c1bbd53), where the probe's
profile check passed all 10 checks on a Game Pass save of 3 January 2028. It
places the arrays, the in-game date and the retirement manager; no function is
traced, so the features that call into the game stay off on this build.
Neither `scripts/check-build.sh` nor the write checks have run on it, since no
Game Pass install is at hand. Run both the next time one is.

## Scout card over a full screen FM on macOS, 16 November 2026

Issue 307: on macOS the card showed with FM in a window and not with FM full
screen. macOS keeps a plain window of an app that is not in front off another
app's full screen space, so the card's window is now a panel that does not
activate FM Lens. Checked on Apple Silicon, macOS 27.2, Steam build 26577676,
with a debug build of FM Lens from the branch, by hover only (no edits).

| Item | Result on macOS Apple Silicon |
| --- | --- |
| Card with FM in a window | Shown by the pointer over FM's own card |
| Card with FM full screen (Preferences, Mode, Fullscreen) | Shown by the pointer over FM's own card |

Not run: macOS Intel (Rosetta), and Windows, whose code did not change.

## Moving your own player by the write route on macOS, 16 November 2026

Issue 308: where FM's transfer cannot be called, a player of your club was
refused. He now moves by the write route like any other. Checked on Apple
Silicon, macOS 27.2, Steam build 26577676, on a copy of a career
(`LensOwnClubMove`, Arsenal, 8 April 2028). The app takes FM's transfer on
this build, so the write route was run with a probe built with writes on:
`fmlens-probe move 28106491 617`, Declan Rice from Arsenal to Brentford.

| Item | Result on macOS Apple Silicon |
| --- | --- |
| Move | 11 writes; club Brentford, wage and expiry kept, signed and joined 8 April 2028, squad number cleared |
| Squads | Gone from Arsenal's first team, listed in Brentford's |
| Tactics | His M(C) slot showed None Selected, no crash |
| Squad, Training, Individual Training, Tactical Effectiveness | Opened as normal, without him |
| Continue | Three days to 11 April 2028, two press conferences sent to the assistant |
| Match | The assistant's suggested team filled the slot; Arsenal v Benfica played by Instant Result |
| Save and load | Saved, loaded again; he is still at Brentford and not in Arsenal's squad |

The Squad screen's count in its heading stayed at 29 right after the move.

Not run: swap and release of your own player by the write route, a watched
match, macOS Intel (Rosetta), and Windows.

## Game Pass 0.9.2562.0 (26 November 2026)

Not checked by FM Lens. Game Pass moved to 0.9.2562.0 on 24 November, the
update Steam calls 27.1.1. One install connected on it, read-only, from 25
November. `profiles/fm27/gamepass-0.9.2562.0.toml` is ported from tozmoz's
FMLibreEditor (GPL-3.0, its commit e0fe879), where the probe's profile check
passed all 12 checks on a Game Pass save of 4 August 2027. It places the
arrays, the in-game date, the retirement manager and the corporate facilities
byte of the club finance record, the same keys as the 0.9.2524.0 profile. The
arrays and the retirement manager sit 0x1FE0 before those of 0.9.2524.0 and the
date 0x2000 before; the object layout is unchanged. No function is traced, so
the features that call into the game stay off on this build.

FMLibreEditor's file also names the game's own object, the tactics and
training managers, the national team arrays and a tactics offset. FM Lens
leaves them out, as it did for 0.9.2524.0: it uses them only with traced
functions, which this build does not have.

Neither `scripts/check-build.sh` nor the write checks have run on this build,
since no Game Pass install is at hand. Run both the next time one is.

## Game Pass 0.9.2524.0 (20 November 2026)

Not checked by FM Lens. Game Pass moved to 0.9.2524.0 on 17 November, the
update Steam calls 27.1.0, and every install on it connected read-only: 6
installs from 17 to 20 November, 0 edits.
`profiles/fm27/gamepass-0.9.2524.0.toml` is ported from tozmoz's FMLibreEditor
(GPL-3.0, its commit 37c0cfa), where the probe's profile check passed all 12
checks on a Game Pass save of 18 January 2028. It places the arrays, the
in-game date, the retirement manager and the corporate facilities byte of the
club finance record; no function is traced, so the features that call into the
game stay off on this build.

FMLibreEditor reads the corporate facilities at `0x8AD` on this build (30 of 30
clubs) and on Steam build 26620374. FM Lens read them at `0x8AA` on Steam
build 26620374 at the time, from one club (Arsenal, 20). The Game Pass profile takes
`0x8AD`, which was read on Game Pass. Settled on 17 December 2026: Steam keeps
it at `0x8AD` too (see the corporate facilities entry of that date).

Neither `scripts/check-build.sh` nor the write checks have run on this build,
since no Game Pass install is at hand. Run both the next time one is.

## Average ticket price on macOS, 20 November 2026

Debug app from `Iamdejman/edit-ticket-price`, FM27 Steam build 26620374 (27.1.0,
Apple silicon), Arsenal (UID 602), game date 24 March 2028, 00:00.

- The profile showed £50.75, as the read-only probe did (`finance.ticket_price`).
- Set to 62.50 and applied: "1 change applied", and the probe read 62.50.
- Continue to 09:00, then past midnight to 25 March: the probe still read 62.50.
  FM did not recalculate it. No save was written.
- Set back to 50.75 through the app; the probe read 50.75.

FM's panels did not refresh after Apply, since the game held the 1.1.4 release
bridge and the debug app did not understand its capability answer.

### FM's own screen and gate receipts, same day

Same build and debug app, game date 26 March 2028. Ten clubs had the price set
to five times its value (Arsenal 50.75 to 253.75) and five were left alone; the
probe read every new value back. The game then ran to 7 April.

- FM's own screen: Club > Club Profile showed "Average ticket price £254" for
  Arsenal.
- Gate receipts rose with the price. Rise in `gate_receipts` over the period,
  beside the season total before it:

  | Club | Price | Rise | Season so far |
  | --- | --- | --- | --- |
  | Norwich City | 170.00 | 1,552,363 | 6,573,144 |
  | Ipswich Town | 205.00 | 1,415,610 | 6,645,795 |
  | Swansea City | 135.00 | 1,341,158 | 5,023,068 |
  | Wolverhampton Wanderers | 170.00 | 1,143,633 | 6,246,888 |
  | Arsenal | 253.75 | 989,458 | 20,788,528 |
  | Millwall | 190.00 | 433,571 | 4,071,208 |
  | Blackburn Rovers (not edited) | 26.00 | 120,977 | 3,838,515 |

  Edited clubs took 11 to 27 percent of their season's receipts in the period,
  the unedited club with a home match took 3 percent. Arsenal's one home match
  was the FA Cup tie with Hull, whose receipts rose by 976,681 (the shared gate),
  so it does not show the effect. Derby, Stoke, Wrexham, Middlesbrough,
  Sunderland and West Bromwich Albion had no home first team match.
- The number of home matches each club played was not read, so the size of the
  effect is approximate.
- Every price was set back through the app and read back. Pressing Continue on
  match day sent the manager on holiday to 7 April, and FM autosaved during the
  run.

Not checked: macOS Intel (Rosetta) and Windows.

## Club and favourite edits on Windows, 21 and 22 November 2026

FM27 27.1.0, Steam build 26620374, Windows, a packaged build of the branch, on
a disposable copy of a career. The main career's file hash was the same before
and after.

| Edit | Result |
| --- | --- |
| Stadium name | Arsenal's ground renamed: FM's Club Profile and Facilities pages showed the new name at once and after save, quit and reload. The name file held the `STADIUM_NAME_CHANGE` line; renaming back to the original removed the file |
| Family ties on a favoured person | Father, Brother, Son and Relative written on Arsenal players. FM's Personal page showed "Father", "Brothers", "Sons" and "Relations". A favoured player added with no tie showed "Team-mates" (it showed "Father" before this change). After save, quit and reload FM still showed "Sons" and "Relations", and FM Lens read every tie back, with Son on the manager's own list |
| Kit colours, rivalries, ownership, season tickets, Heal with fitness, Protect squad, Freeze money with the ticket price | Applied and read back in the packaged build on 21 November |

- FM keeps a player's Personal page as first drawn: a tie changed after the
  page was opened shows the old reason until the save is reloaded.
- A tie to the manager is refused on the player's side (the manager cannot be a
  target), so "my son" is written on the manager's list as Son.
- The reason shown for a favoured member of staff was not read in FM.
- Pointing a team at another club's stadium changed what FM Lens read but not
  FM's Club Profile or Facilities pages, so sharing a stadium is not offered.
- The ticket price hold was not run against a change by the game.

Not checked: macOS arm64 and macOS Intel (Rosetta).

## Director of Football move on Windows (26 November 2026)

Windows Server 2022, FM27 27.1.1, Steam build 26797085. The packaged app was
built from this change. The moves were made on the test career
`FM-Lens-Max-2026-11-25`, at 20 July 2028, where FM runs in US English and
calls the job General Manager. Memory was read with the read-only probe; the
club's director pointer is at club + 0x148.

| Check | Result |
|---|---|
| To a club without a director: Julian Ward (28087384), Liverpool, to Barnsley (606) | Dialog "Same job and contract." and "Liverpool → Barnsley". After: his contract on Barnsley's teams, signed and joined 20 July 2028, £30,000 a week to 30 June 2031; Liverpool's pointer null, Barnsley's on him. FM's Barnsley Staff page listed him as General Manager |
| Undo | Contract teams and both dates as before, Liverpool's pointer on him, Barnsley's null. FM's Barnsley Staff page no longer listed him |
| To a club with a director: Ward to Arsenal (602), whose director was Markus Krösche (6000747) | Dialog "Julian Ward: Liverpool → Arsenal" and "Markus Krösche: Arsenal → Liverpool". After: each on the other club's teams with his own wage (£30,000 and £69,000), signed and joined 20 July 2028; Arsenal's pointer on Ward, Liverpool's on Krösche. FM's profiles: Ward at Arsenal and Krösche at Liverpool, both General Manager |
| Changes | "Julian Ward, Club, Liverpool → Arsenal, Swapped with Markus Krösche" |
| Continue, two hours | A "Staffing Advice" message to Arsenal's manager from "Julian Ward, General Manager" |
| Save, quit FM and load | Probe: Ward at Arsenal and Krösche at Liverpool on the same contracts, each club's pointer on its new director. FM Lens after Connect: Julian Ward, Director of Football, Arsenal |
| Change job lists Director of Football | Offered on a director's Contract tab and in the New job list |
| Giving the job: Alec Chamberlain (2003718), Scout at Burnley (622), which had no director | Contract job Director of Football, Burnley's pointer on him, its scouting list one shorter (12 to 11). FM's search listed him as General Manager |
| Taking the job away: Chamberlain back to Scout | Burnley's pointer null and he is in the scouting list again, at its end |
| Undo of both job changes | Burnley's pointer null, the scouting list as before with him first |
| Giving the job where there is a director: Mark Gower (2004253), Scout at Liverpool | Refused, "The club has a Director of Football already". Nothing written |
| A director leaving the job at a club whose lists are full: Ward at Arsenal to Coach, Scout and Physio | Each refused with the list's "no room" message (41, 16 and 25). Nothing written |

Every club read after the load had staff lists with no spare room (end equal
to capacity), so a job that joins a list is refused until the game has grown
that list.

Not run: a full day of Continue (FM's set piece introduction was in the
way), and macOS arm64 and macOS Intel (Rosetta), where the pointer was only
read.

## Staff moves into full lists on Windows (26 November 2026)

Windows Server 2022, FM27 27.1.1, Steam build 26797085, the packaged app
built from this change, the test career `FM-Lens-Max-2026-11-25` at 20 July
2028. Memory was read with the read-only probe. How the game makes the move
is in `docs/recon/fm27-staff-signing.md`.

A move by rewriting the lists is still tried first and can still be undone.
Where the new club's list has no spare room FM Lens now has the game sign the
member instead, so nothing is written past the end of a list.

| Check | Result |
|---|---|
| Employed, into a full list: Dassler Marques (28123248), Scout at Liverpool on £1,680 a week to 30 June 2032, to Burnley (622) | Dialog "Same job and contract.", "Liverpool → Burnley" and "It can't be undone.". After: Scout at Burnley, £1,680 a week to 30 June 2032, signed and joined 20 July 2028 |
| Change job into a full department: Marques, Burnley Scout to Coach | "It can't be undone." under New job before Apply. After: Coach, the wage, expiry and both dates as before |
| Probe, the same call: Mark Gower (2004253), Scout at Liverpool, to Arsenal (602) | Arsenal's scouting list from 16 of 16 to 17 of 24, grown by the game; Liverpool's one shorter |
| Changes | "Dassler Marques, Club, Liverpool → Burnley" and "Job, Scout → Coach", each with a hyphen for status and no Undo |
| Save, quit FM, load (saved as `FM-Lens-Staff-2026-11-26` on 22 July 2028) | Marques still Coach at Burnley, £1,680 a week, signed and joined 20 July 2028, to 30 June 2032. FM's Burnley Staff page lists him: Senior Squad, Coach, $118K a year |

Undo: none for a move the game makes. The game frees the old contract, and
FM Lens has nothing it could write back to rebuild it. The dialog says so
before the move.

## Signing unemployed staff on Windows (26 November 2026)

Same machine, build, app and career.

A member of staff without a club has a Sign button on their profile. The
dialog asks for the club and the job (Coach first), and FM sets the wage and
dates.

| Check | Result |
|---|---|
| As Director of Football where there is one: Markus Krösche (6000747), unemployed, to Arsenal (602), whose director was Julian Ward (28087384) | Dialog "Sign", "FM sets the wage and dates.", "Unemployed → Arsenal", "Julian Ward is released." and "It can't be undone.". After: Krösche Director of Football at Arsenal, £17,159 a week, signed 20 July 2028, to 30 June 2033; Arsenal's director pointer on him; Ward without club or contract. FM's profile: Krösche, Arsenal, General Manager, $1.2M a year to 6/30/2033. FM's inbox: "Ward sacked. General Manager Julian Ward has had his contract terminated." |
| As Scout: Jürgen Klopp (9318), unemployed, to Burnley (622) | Scout at Burnley, £3,648 a week to 30 June 2032 |
| Probe, the same call: Antonio Conte (8088), unemployed, to Arsenal as Coach | FM's profile: Arsenal, Coach, $146K a year to 6/30/2033 |
| Changes | "Markus Krösche, Club" and "Jürgen Klopp, Club", no Undo. The rows read "Free agent → Arsenal" in this build; the wording was changed afterwards to "Unemployed → Arsenal" and that is covered by the tests only |
| Save, quit FM, load | Krösche still Director of Football at Arsenal, £17,159 a week to 30 June 2033; Klopp still Scout at Burnley, £3,648 a week to 30 June 2032; Ward still without club or contract |

Undo: none, as above.

## Stopping staff retirement on Windows (26 November 2026)

Same machine, build, app and career, from 20 July 2028.

A member of staff's Career tab has a Retirement section with the planned date
and a Prevent retirement button, the same control a player has.

| Check | Result |
|---|---|
| Prevent: Joselu (823506), unemployed Head Coach, "Plans to retire 21 Jul 2028" | After: "No retirement planned", the button greyed out. Probe: not planned. Changes: "Retirement on 21 Jul 2028 prevented" with Undo |
| Undo, then prevent again | Undo: the probe reads 21 July 2028 again and Changes counts one undone. Prevented again: not planned |
| Prevent: Joseph Yobo (6600696), unemployed Assistant Coach, planned for 22 July 2028 | Not planned |
| Control, left alone: Óscar Gurría (842), planned for 21 July 2028 | On 21 July FM's profile reads "Retired, 55 years old" |
| Continue past the dates, to 22 July 2028 14:00 | FM's profiles: Joselu still a Free Agent Head Coach on 21 July, Yobo still a Free Agent Assistant Coach on 22 July. No new retirement planned for either |
| Nothing planned: Dassler Marques (28123248) | "No retirement planned", the button greyed out |
| Save, quit FM, load | Joselu and Yobo not planned; Gurría retired; Florentino Pérez (810186), employed and never touched, still 12 August 2028 |
| Player with nothing planned: William Saliba (49039004) | The button is live. Pressed: trait 49 (plays as long as possible) set, the button greyed out, Changes "Retirement, Will play on" with Undo. Undo: trait 49 off again |

Not covered: an employed member of staff (five on this save had a date, none
was tried); more than two days of Continue, so whether FM plans a retirement
again later is not known.

Not run for any of the three sections above: macOS arm64 and macOS Intel
(Rosetta).

## Player league filter (12 December 2026)

The frontend build and all five tests in `app/tests/scouting.test.tsx` passed locally.
The new interaction test distinguishes two Premier Leagues by country, checks the
division UID sent to search, removes the chip and checks saved filter parsing.
Run `cargo test --locked -p fmlens-core league_filter` for the matching test
with a missing division, equal names, different IDs and an age bound.

### Live comparison on Apple Silicon (13 December 2026)

Released FM Lens 1.2.2, Steam build 27154886, validation copy dated 8 April
2028. The read-only probe confirmed the save name and native module UUID.
All 12 health checks passed.

1. Open FM’s Premier League overview. In FM Lens select Players → Filters →
   League → Premier League · England. The list went from 31,216 to 1,562.
2. Export the filtered list as CSV. All 1,562 player UIDs were distinct.
   The set of clubs matched all 20 in FM’s standings, with no extras.
3. Set maximum age to 21. The 987 matches agreed with the age count in the
   export. Save the search and remove only League. The age limit remained
   and 13,090 players matched. Choosing the saved search restored both
   filters and 987 matches. Delete the test search and clear the filters
   to restore 31,216 players.

No game edits or saves. The main and validation files retained their SHA-256
hashes. This checked club membership against FM, not each individual roster.
Other leagues, Intel and Windows were not checked live in this run.


## Editor backlog (12 December 2026)

Local development from `38eb2081`. No connection to FM, game edit, save, UI
interaction or Windows run in this pass. No career file was accessed. The
[handoff](internal/EDITOR-BACKLOG.md) covers the remaining editor work and
the decision about shared scouting records.

### Checks to repeat in FM

Use a verified build and a named disposable copy. Hash the main career before
and after testing. Keep reports under ignored `reports/`. Pause FM before each
read and record the game date, UID and initial value. For edits check readback,
Undo, stale-value refusal, Continue, save, quit, restart and reload the copy.

- Run `scripts/scout club UID --sharing` on both clubs at a known shared ground
  and at two unrelated grounds with the same name. Compare owners and senior
  tenants with FM. Read each affiliate's reverse listing without assigning
  rights or inferring the kind of agreement.
- On Windows Steam, compare `scripts/scout player UID` and the Contract tab
  against FM's Loan Club tab. The [mapped cases](recon/fm27-contracts.md)
  include different playing and unused monthly fees, match counts past the
  threshold, competition conditions sharing the optional sentinel, preferred
  roles and exceptions for parent clubs in cups. The original evidence is
  from build 26577676. The reader also opts in 26620374, 26797085 and 27154886
  based on layout continuity. Check each build independently. Other profiles
  should retain the original loan summary. No new terms are editable.
- Preview a deferred signing, then let FM change the pending deal before
  confirmation. Check refusal and a fresh preview. Compare a signing scheduled
  here with a move FM agreed independently. Check every club, date and Undo
  warning in a multi-offer case. Undo of a scheduled signing must refuse a
  second pending deal. Cancellation Undo still only re-agrees an exact
  current-session signing. Check both club histories, budgets, obligations and
  registration against a control. There is no transaction across game calls.
- Use `scripts/scout teams CLUB` before and after the intake, then
  `scripts/scout teams CLUB --track UID1,UID2` for two FM-confirmed candidates.
  Sign one and release the other in FM. Repeat after trial expiry and reload.
  Match birth dates, team kinds, current club and contract dates to FM.
  Missing rows and unreadable contracts alone do not prove release.
- `scripts/scout clauses` groups the raw competition bonus word at +8 with an
  example UID per value. No trigger is inferred. `scripts/scout competitions NAME --season`
  lists profile rules and stage substitutions. The profile already incorporates
  agreeing league stages. Neither output establishes rule editing.
  `scripts/scout staff-member UID` now prints both possession formation IDs.

### Local results

- `npm --prefix app ci`, `npm --prefix app run build` and `npm --prefix app test`
  passed. Eight Node tests and 193 Vitest tests passed, including display of
  unknown loan terms, multiple transfers and stale preview rejection.
  All three dictionaries cover the same 37 role IDs. The English names match
  the contract notes. Spanish and Turkish labels are translations.
- `cargo fmt --all --check`, workspace and separate app Clippy with
  `--locked --all-targets -- -D warnings`, and `cargo test --locked --workspace`
  passed (270 passed, six ignored). The separate
  `cargo test --locked -p fmlens-mem --no-default-features` passed 12 tests.
  Rust checks used `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`.
- `cargo build --locked -p fmlens-probe -p fmlens-bridge` passed. Checked
  `scripts/scout` help for club, teams, player, staff-member, clauses, nation,
  registered, competitions and awards. Only argument parsing was exercised.
- From `app/`, `npm run tauri -- build --debug --bundles app --config src-tauri/tauri.scout.conf.json`
  produced the ad hoc signed macOS app. `codesign --verify --deep --strict`
  passed. The bundle was not launched. Native interaction, Windows CI and the
  copied-career checks above remain outstanding.

### Shared stadiums, second batch

Stadiums now filters to grounds used by at least two senior clubs. Men's and
women's sides count separately where FM lists them as different clubs. A UID
search matches any tenant. The first club still supplies the ground's row ID.
Ownership alone does not count as tenancy. On a club's Overview, expanding
Clubs playing here loads the stadium index on demand and lists its senior
tenants. Reload after changes in FM. No tenancy writes were added.

- The production frontend build and frontend suite passed again (8 Node and
  196 Vitest tests). Tests covered filter save, clear and restore, searching
  by the second tenant, opening the list from that club, and keeping a sample
  ground intact through a tenant rename.
- Rust formatting, both Clippy checks, workspace tests (270 passed, six
  ignored) and the separate memory suite (12 passed) passed again. The
  shared-ground test checks all three member UIDs, a single-club ground and
  the distinction between search and row identity.
- On a disposable career, compare the read-only probe's sharing output with
  both clubs' Overview lists and FM. Check the owner separately, filter to
  shared grounds, search by each UID and inspect the same ground after reload.
  These native checks and Windows CI remain open.
- The probe, bridge and macOS debug bundle rebuilt successfully. The bundle passed strict code signature verification.

### Linked club navigation, third batch

The isolated branch advanced to `c27967e1` (league filter, #352) before the
combined checks. A club's listed affiliates, the other senior clubs at its
ground, and the club that owns the ground now open Overview by club UID.
Stadium profiles link to every listed tenant and owner. These actions go
through the pending-edit prompt. Following a link replaces the current club
search with the UID and clears active club filters, leaving saved filters intact.

The three targeted frontend tests exercised the same-name men's and women's
clubs, navigating from the women's side to the men's club across a filter and
then to an affiliate, and fixture renames on both ends of a link. The first
test run checked the Overview tab before the profile arrived. It passed after
waiting for the tab to render. This is sample data. Compare both clubs' links
with FM and verify the discard prompt, keyboard focus and layout at different
zoom levels in the native app. No affiliation creation or tenancy change is enabled.

Combined checks on 13 December 2026 passed the production frontend build,
type check, eight Node tests, Rust formatting, workspace Clippy and workspace
tests (271 passed, six ignored). The full Vitest run passed 197 of 200.
Two list tests exceeded 20 seconds and the third missed the Best for heading.
A default-timeout retry also had failures. All 29 tests in those three files
passed together with one worker, a 120-second test timeout, a 60-second hook
timeout and a 15-second Testing Library wait in an ignored local configuration.
The repository's regular timeouts are unchanged.
After load dropped, all 29 passed again with the repository timeouts using
`cd app && ./node_modules/.bin/vitest run --maxWorkers=1 tests/list-filters.test.tsx tests/list-columns.test.tsx tests/row-ticks.test.tsx`.
Separate app Clippy, the probe and bridge build, the Tauri macOS debug build
and strict signature verification passed. The bundle was not launched.

### Deferred signing safeguards (13 December 2026)

FM drops the first dated record it finds for the player. A record without a
pending offer, or one whose offer names someone else, now blocks cancellation
and deferred signing. A malformed nonzero list header cannot establish absence
of a deal. Scheduling and restoring a signing use the same check for an existing
deal. After signing, the single pending deal must match the new offer ID,
player, destination and date before FM Lens logs an undoable change.
If FM has already acted when readback fails, inspect the player in FM before
retrying. The check cannot roll the action back.

On a named disposable copy, schedule a free agent, compare the joining day
and club with FM and try to schedule him again. Cancel, arrange a replacement
deal, and check that Undo of the earlier cancellation leaves the replacement
untouched. Undo the replacement, restore the original deal, and check that
the original signing's Undo cancels the new offer. Repeat with a control
through transfer day and payday, save, quit and reload. Check the original
career hash again. Do not manufacture broken records in a running career.

Local checks passed the production frontend build, test type checking,
eight Node tests and all 200 Vitest tests together with two workers and
default timeouts. The fixture exercised duplicate scheduling and a conflicting
replacement before Undo. Rust workspace tests passed (272 passed, six ignored),
including single-deal readback with wrong player, destination, date and offer
cases. The separate memory tests passed (12). Formatting, workspace and app Clippy, the
probe and bridge build, macOS debug bundle and strict signature verification
passed. No live FM, native interaction, Windows run or career access. The
malformed list and mismatched person checks have code review only.

### Native player filters and club links (13 December 2026)

On Steam 27154886, Apple Silicon UUID ACF6B30F-5992-3577-A193-257A78A01735,
made a byte-identical copy of a previous ARM64 test career and selected
FM-Lens-Editor-Dec13 in FM's Load Game dialog. The probe and debug app
confirmed that name and 8 April 2028. All twelve health checks passed.
The main career and its two versioned files retained their SHA-256 hashes.

- The native Players list showed 31,216 players. Opening Filters left eight
  rows visible at the tested window size. Checked Player, Contract, Ability
  & roles and Development. After tightening the layout, rebuilt and checked
  the inline Add buttons, the complete development label and the Player group
  again. Other zoom levels and Windows remain unchecked.
- On Arsenal (602), Clubs playing here listed the women's team. Following it
  opened Overview for 2000104296, the owner link returned to 602, and the
  affiliate opened Boreham Wood (109212) with Meadow Park. The read-only
  probe agreed on both Emirates tenants, the owner and Arsenal's outgoing
  link. No reverse link was visible. Clubs 1099 and 1135 had grounds with
  the same name and capacity but distinct records. No link rights inferred.
- The probe read 713 contracts with competition bonuses. The +8 word
  0xffffffff occurred with four different +16 values (0, 3, 6, 10). The
  paired report also showed (20, 0) and (0x7738fb63, 1). Compare these
  against FM's contract wording before assigning a bonus trigger.
- Arsenal's team kinds 0, 10, 12 and 22 held 29, 28, 17 and 0 players.
  Tracking two U18 players showed contracts signed 21 March 2028, expiring
  30 June 2030. This is a baseline after signing, not intake lifecycle proof.
  The Premier League profile and league stage both read five used, nine named.
- The frontend build, eight Node tests and 201 Vitest tests passed after
  scoping the category test to avoid the Contract column header. The final
  spacing and label changes passed six scouting tests and the native build.
  Probe Clippy, probe test and build passed. No editing, Continue or save
  was performed during this read-only check.

### Staff knowledge and affiliations (13 December 2026)

Steam 27154886, native Apple Silicon, 8 April 2028. The 12 health checks
passed on the disposable `FM-Lens-Editor-Dec13` career. The main career and
two backups retained their original SHA-256 hashes.

- A local survey of 20,247 unshifted staff knowledge headers found 42,403
  entries and no repeated entry addresses. Txiki Begiristain (7449788) knew
  Spain 100, England 88, France 42 and Germany, Italy, Portugal and Argentina
  30 each. FM showed France as Very Good. A local harness used
  `Session::write_field_if` on `knowledge.769` to change 42 to 90. All seven
  levels read back as expected. A stale change from 42 to 75 failed. A
  conditional reversal restored 42 and a second application set 90.
- FM cached the old description. Continue opened messages without advancing
  the date. Saved as `FM-Lens-Knowledge-Dec13.fm`, quit, confirmed process
  exit, relaunched via Steam, checked the build again and selected that copy
  in Load Game. FM showed France as Outstanding above England. Running
  `scripts/scout staff-member 7449788` confirmed 90 and six unchanged levels.
  In the debug app, Staff → Career → Scouting knowledge showed France 90.
  Changing it to 89 produced one pending edit. Changes showed 90 → 89 after
  Apply and Undone after Undo. The probe confirmed 90. Only this profile
  enables single-person edits to existing positive levels (1–100). Regions,
  adding or removing entries and retention after advancing remain unverified.
- The only unnamed nonzero formation observed across both slots was 68
  (23 occurrences). Coaching Info showed Pablo Contreras (121014, 68/68)
  with 5-2-3 DM Wide twice and Jaime Pizarro (5250060, 68/22) with 5-2-3 DM
  Wide and 4-4-2 2DM. The debug app matched Pizarro. IDs 35 and 68 share a
  label. The selectable IDs have not changed. All 12,821 distinct tendency lists
  with allocated storage inspected had no spare capacity. Only 2,195 were
  sorted. Adding a tendency needs a verified way to grow the list.
- Across 16,470 affiliation observations, the current club occupied the first
  endpoint 8,521 times and the second 7,949 times. This corrects the earlier
  assumption that the second endpoint always identifies the other club.
  At Arsenal (602), FM listed the women's team (2000104296, £0) and Boreham
  Wood (109212, £100,000), both starting 18 May 2024. The fee at +0x10 and
  date at +0x20 agreed. `scripts/scout club 602 --sharing` and the same check
  for 109212 found both directions. The debug app showed the fee and date at
  Boreham Wood and navigating back to Arsenal showed both links. FM said
  Arsenal pays Boreham Wood. The reader does not infer a payer or rights.
  Creation and editing remain unavailable.

Checks for this batch passed. The frontend build, 8 Node tests, 203 Vitest
checks across 42 files and five targeted knowledge and link checks passed.
Rust formatting, strict workspace and separate app Clippy, workspace tests
(274 passed, 6 ignored), 12 separate writable-memory tests, probe and bridge
builds, the debug Tauri bundle, strict codesign verification and
`git diff --check` passed. No Windows game check was performed for this batch.

### Contract clause safety and bonus comparisons (13 December 2026)

Source and fixture checks only. Save and Remove now send the displayed
index, kind, amount and condition. The backend compares them with the planned
row. Before writing and undoing, it resolves the player's current contract,
checks its owner and compares the header, storage, capacity and full clause
list with the expected snapshot. A replacement or intervening change causes
a refusal. The backend also refuses changes to unknown condition units,
including the unverified conditions on release clauses. Existing amounts and
supported conditions use the same units as before.

The fixture removed an appearance fee, then tried both Save and Remove on
the old row while a goal bonus occupied it. Both failed and the new occupant
stayed intact. Undo restored the original list. A changed amount also blocked
stale removal. Rust tests exercised replacement storage, reordered entries,
removal, insertion, a changed amount and unrecognized condition kinds.
Scouting levels now use a single validated list read for the profile and a
fresh lookup for each mutation. Tests reject repeated addresses, duplicate
nation IDs and unreadable entries, and omit expired zero levels.

For the next game check, run `scripts/scout clauses --club 602` and compare
with the club's Contract pages, then `scripts/scout clauses --competition-index 637`
for other players in that competition. Both filters can be combined. The
index is the competition's table position. Check each amount and FM wording
before interpreting either word. The earlier copy yielded Diakité (12078756,
index 8, £300,000, +8 all ones, +16 = 3) and Kramarić (24004434, index 2945,
£107,378, +8 = 0x7738fb63, +16 = 1). The comparison test distinguishes an
unset amount from zero. The CLI help and conflicting player/club arguments
were checked. No new bonus meaning or write is enabled.

The frontend build, 8 Node tests and 204 Vitest tests in 43 files passed.
Rust formatting, strict workspace and app Clippy, workspace tests (278 passed,
6 ignored), the 12 separate writable-memory tests, probe and bridge builds,
debug macOS Tauri packaging, strict codesign verification and `git diff --check`
passed. Repeat the stale row and Undo checks on a disposable career. The
previous native scouting result predates the single-pass read change.

The follow-up fixture now checks the whole clause list on Undo. After two
changes to separate rows, undoing the first failed and preserved both values.
Undoing the second and then the first restored the original list. The frontend
build, 8 Node tests, 205 Vitest tests in 43 files and whitespace check passed.
The running ARM64 module matched the expected UUID, but no career was loaded.
Computer Use failed to connect, so this follow-up has no new FM evidence.
The main save and two backup hashes matched the baseline.

### Champions League bonus comparison (13 December 2026)

After desktop access returned, launched FM via Steam and selected
`FM-Lens-Knowledge-Dec13` in Load Game. The probe confirmed that name,
8 April 2028, Apple Silicon Steam 27154886 and all 12 health checks.
Begiristain's France level still read 90. No changes were made in FM.

`scripts/scout clauses --club 602` returned three entries. FM's Contract
page showed “Winning the UEFA Champions League” for all three.

| Player | UID | Stored GBP | FM |
|---|---|---:|---:|
| Declan Rice | 28106491 | 850,975 | £850K |
| David Raya | 29111433 | 454,588 | £450K |
| Khvicha Kvaratskhelia | 59130638 | 1,001,203 | £1M |

All 311 entries from `scripts/scout clauses --competition-index 637` had
20 at +8 and 0 at +16. Only the three above were inspected in FM. This
sample cannot isolate the meaning of either word. Compare another competition
with differing pairs before generalizing. No payout or edit was tested.
The protected career and both backup hashes matched before and after.

### Competition bonus conditions (13 December 2026)

Rechecked the fingerprint, career name and all 12 health checks on
`FM-Lens-Knowledge-Dec13`, Steam 27154886 native Apple Silicon, 8 April 2028.
Compared `scripts/scout clauses --competition-index 7` with individual
`scripts/scout clauses UID` reads and FM's Contract screen. The 21 Premier
League entries included one win, nine with code 6 and eleven with code 10.
The four FM comparisons below distinguish the league index at +20 from
the qualification target index at +4. Offsets in this table are decimal.

| Player UID | +4 | +8 | +16 | Stored GBP | FM bonus and displayed sum |
|---|---:|---:|---:|---:|---|
| Šeško 62246208 | -1 | -1 | 0 | 732,999 | Win Premier League £725K |
| Hartman 37071180 | -1 | -1 | 6 | 241,326 | Avoid Premier League relegation £240K |
| Martínez 14167329 | 637 | -1 | 10 | 416,562 | Qualify for UEFA Champions League £425K |
| Gnonto 43500350 | 639 | -1 | 10 | 282,641 | Qualify for UEFA Europa League £275K |

All four had -1 at +12. The earlier Champions League win examples instead
had 20 at +8. Both win patterns are recognized. Diakité and Cannon (code
3) and Kramarić (code 1) showed Scouting Required, leaving their meanings
unverified. Unresolved targets, unknown combinations, awards and other
profiles keep the existing generic labels. This is read-only evidence.
No payment, condition edit or season progression was tested. The protected
career and both backups matched their baseline hashes.

Requested full scouting for Cannon and Kramarić in the disposable career.
On 15 April both still required scouting. After the seven-day holiday the
probe read Begiristain's France level as 90 with all six other levels intact.
All 12 health checks passed. This is a one-week observation on one coach.

The frontend build, 8 Node tests, 206 Vitest tests across 43 files,
formatting, strict workspace and standalone app Clippy, workspace tests
(279 passed, 6 ignored), 12 separate writable-memory tests, probe and bridge
builds, the debug Tauri bundle and strict signature verification passed.

### Extended scouting and stage conditions (13 December 2026)

After returning on 15 May 2028 on the same disposable copy, all 12 health
checks passed. The game autosaved on holiday. The main career and both
backups kept their original hashes. The seven levels for staff 7449788
were unchanged after 37 simulated days, including France at 90.
In the rebuilt debug app, Players → 43500350 → Contract showed “Qualify
for UEFA Europa League via Premier League” and £282,641.

Cannon's Championship entry was no longer present on 15 May. This does
not establish a payout. Kramarić (24004434) had a completed scouting report.
FM showed “Reaching the League Phase of the UEFA Conference League” and
£105K. The probe found £107,378, +4 and +12 unset, +8 = 0x7738fb63,
+16 = 1. The table index 2945 resolved to competition UID 31051584.
The label requires that UID and that exact combination on the verified
profile. The same words were present for Vieira (83174759). Code 1 alone
does not identify a stage.

Full scouting on the same copy from 15 May to 5 June gave two further
comparisons. Vieira at Wolfsburg showed the same Conference League league
phase and £105K as Kramarić. Diakité (12078756) at West Brom showed
“Promotion from the Sky Bet Championship” and £300K. The probe found
£300,000 with +4, +8 and +12 unset, +16 = 3 and table index 8. The app
requires Championship UID 12 for that condition. These labels give the
terms of the contracts. They do not prove a payout or enable editing.

The copy passed all 12 health checks on 5 June. Begiristain now read Spain
100, England 73, France 57 and the same four countries at 30. The original
90 survived reload and 37 simulated days but had changed by 4 June. FM also
changed the unedited England level. No particular cause or decay rate was
established. FM autosaved during these runs. All three protected hashes
still matched after the second holiday.

FM’s 5 June Scouting Knowledge panel showed Spain Complete, England
Exceptional and France Extensive in that order. Germany, Italy, Portugal
and Argentina each showed Very Good. This confirms the new order in FM.

The final debug bundle connected to the 5 June copy. Looking up 12078756
in Players and viewing Contract showed Promotion from Sky Bet Championship
and £300,000. Repeating with 83174759 showed Reach the UEFA Conference
League league phase and £107,378. Both matched FM's conditions. The frontend
build, 8 Node tests, 208 Vitest tests (43 files), Rust formatting, strict
workspace and app Clippy, workspace tests (281 passed, 6 ignored), 12
separate writable-memory tests, probe and bridge builds, debug Tauri
packaging, strict codesign verification and whitespace check passed.

### Club sponsorships, 13 December 2026

Apple Silicon Steam 27154886 only. On 5 June 2028 in the disposable career, compare Arsenal (UID 602) in FM's sponsorship screen with `scripts/scout club 602`. Club +0x130 points to a list header. Its eight pointers lead to agreements with FM dates at +0 and +4, total and annual pounds at +8 and +12 and type at +20. Only the expiry date is shown. All eight types, expiry dates and amounts agreed at FM's display precision. FM rounds or truncates amounts, so it cannot independently confirm the last digits.

| Type | Per season (£) | Total (£) | Until |
|---|---:|---:|---|
| 22 Kit manufacturer | 75,000,000 | 600,000,000 | 30 Jun 2030 |
| 1 Main kit | 46,000,000 | 184,000,000 | 4 Jun 2032 |
| 19 Shirt sleeve | 20,000,000 | 100,000,000 | 30 Jun 2031 |
| 19 Shirt sleeve | 12,656,737 | 88,597,159 | 6 Jun 2034 |
| 3 Stadium | 13,413,818 | 67,069,090 | 5 Jun 2033 |
| 4 General | 1,747,945 | 8,739,725 | 2 Jun 2033 |
| 7 Club membership | 6,258,073 | 6,258,073 | 5 Jun 2029 |
| 4 General | 666,540 | 1,999,620 | 1 Jul 2030 |

The seven non-membership annual figures sum to this season's sponsorship income (£169,485,040). Membership matches fundraising (£6,258,073). Do not assume those relationships hold across seasons or all clubs. The profile keeps duplicate types, labels unfamiliar types Other and hides unavailable or invalid lists. No writes. Verify additional types, relegation adjustments, rollover, expiry and income booking before editing agreements.

FM's Debts and Loans screen separately showed a bank loan from 8 June 2027 through 1 June 2052, £177M original, £172M remaining, £64.4M interest and £811K monthly. A similar amount alone cannot identify the loan.

The locally built debug app connected to the same copy. In Clubs, search 602, open Arsenal → Overview and inspect Sponsorships. All eight summaries appeared. Opening Kit manufacturer and the 2034 Shirt sleeve independently showed £75,000,000 / £600,000,000 and £12,656,737 / £88,597,159. The 2031 sleeve stayed collapsed. No career edits, advancement or persistence test in this read-only check.

Local checks passed for the frontend build, 8 Node and 209 Vitest tests, workspace formatting and strict Clippy, 282 workspace tests (6 ignored), 12 separate writable-memory tests, strict app Clippy, probe and bridge builds, debug Tauri bundle and strict signature verification. No Windows run for this batch.

### Club loans, 13 December 2026

Apple Silicon Steam 27154886 only. On 5 June 2028 in the disposable career, compare Club → Finances → Debts and Loans in FM with `scripts/scout club 602`. Arsenal's single bank loan showed £177M original, £811K monthly, 8 June 2027 to 1 June 2052. The corresponding terms read £177,411,740 and £811,947, consistent at FM's display precision. The original amount plus £176,972,433 transfer debt minus £192,118,238 balance equals the displayed £162,265,935 net debt in this case. This does not establish a general formula. FM separately showed £172M remaining, so the profile labels the original amount explicitly.

Club info +0x50 holds a list of pointers to 28-byte entries. Some addresses are aligned to four bytes only. Original pounds at +0, monthly payment at +4, end and start FM dates at +16 and +20 respectively, type byte at +24. Across 120 clubs, 229 records had positive original amounts and ordered dates. Eighteen had zero monthly payments, which the app omits. Only type 1 is labelled Bank loan. The probe returned three agreements for UID 680, including two with equal dates and distinct amounts, and one type 16 for UID 630. These other clubs were not compared in FM.

Check a repayment boundary, a deferred loan, interest, other lenders, expiry and the next financial statement before considering edits. Outstanding principal, transfer debt and net debt are not derived or editable. No game writes in this batch.

In the rebuilt native debug app, Clubs → 602 → Overview → Club loans showed the original amount, payment and both dates above. Switching to 680 removed the Arsenal terms. Expanding the second agreement alone showed £2,986,401 per month from 10 June 2026 to 10 June 2031. The first and third stayed collapsed.

Local checks passed for the frontend production build, 8 Node and 210 Vitest tests, workspace formatting and strict Clippy, 283 workspace tests (6 ignored), 12 separate writable-memory tests, strict app Clippy, probe and bridge builds, debug Tauri bundle and strict signature verification. No Windows run, simulation or persistence test in this read-only batch.

### Staff allowances baseline, 13 December 2026

On 5 June 2028, Arsenal → Club → Staff → Overview in FM showed coaching 22/27 (12/13 coaches, 6/10 performance analysts), recruitment 17/36 (11/20 scouts, 3/12 recruitment analysts, 0/1 technical director), medical 14/14 (6/6 physios, 4/4 sports scientists). Remaining listed jobs were each 1/1. A bounded comparison of nearby club and finance data did not establish a job-to-limit mapping. Compare an individual board-approved change and a second club before treating any values as allowances.

### Club vision, 13 December 2026

**Read-only on 13 December.** The post-Continue save failed to reload twice. See the [subsequent controlled comparison](#club-vision-control-and-trial-14-december-2026). Do not treat the first successful reload as proof of safety.

Apple Silicon Steam 27154886, Arsenal UID 602, disposable copy on 5 June 2028. The senior team's +0xA0 leads to management, +0xC8 there to manager details and +0x78 there to a plan that must point back to the club at +0x30. That link held for 110 AI clubs and the human club. Other teams did not consistently point back, so the profile requires the human manager details class, senior team and both club links. Only the first list was decoded.

On Club → Club Vision → Board, compare Culture and Actionable Objectives against `scripts/scout club 602`. Five numeric targets matched, with kind at +0x2C and parameter at +0x28. Future signings under 18 (0x69), first-team signings under 23 (0x68), maximum one-year contracts over 32 (0x51), maximum two-year contracts over 30 (0x52), minimum four-year first-team deals (0x54). Only the first was tested for writing. The range 18–23 occurred in observed future-signing targets. The editor checks the type, class, subject, owner, dates and unique match again on write and Undo. The field key includes the start date. A mismatched date and an AI club were refused.

Using the guarded core on the copy, set the future target dated 8 June 2027 from 18 to 19. Readback returned 19. A stale request expecting 18 and asking for 20 was refused. Conditional Undo restored 18. Reapplied 19. Switching tabs in FM still showed 18. Used Save Game As to create FM-Lens-Vision-Dec13, fully quit, confirmed process exit, relaunched through Steam and selected the named copy in Load Game. All 12 health checks passed. Both readback and FM's Club → Overview → Board Vision → Culture showed 19. The first-team target stayed at 23. Marked inbox items read on the copy and used Continue from midnight to 08:15 the same day. FM still showed 19 and 23. No claim about scoring a signing, the next board review or other platforms.

The post-Continue save initially failed under disk pressure. After reclaiming generated worktree build files, Save As to the same disposable name succeeded and the game kept the earlier overwrite backup. A probe build also ran out of space. The serial rerun passed formatting, strict workspace and app Clippy, 284 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, the debug Tauri bundle and strict signature verification. Frontend build, 8 Node tests, 210 Vitest tests and the separately run club vision Vitest test passed. The final reader also requires the manager details to point back to the senior team at +0x40. Unconditional writes to the age field are refused.

Two attempts to load the later save after restarting through Steam crashed in the same game-plugin frames. The first attempt queried load status. The second ran with FM Lens disconnected and no probing during the load. Both reported EXC_BAD_ACCESS in __bzero. This does not isolate a cause. The earlier saved copy had already loaded once with the changed value. The later save followed a failed write under disk pressure. Preserved the failed file and made a byte-identical disposable copy of the earlier overwrite backup. Before considering edits again, compare a fresh unchanged control and a fresh edited copy through Continue, Save As, quit and another reload with enough disk space. Never use the protected careers for this comparison.

After disabling vision edits, the production frontend build, 8 Node tests, 211 Vitest tests, workspace formatting, strict workspace and app Clippy, 285 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, local debug Tauri bundle and signature verification passed. This includes a profile test ensuring that no build enables the write path.

Closed the previous debug process and loaded FM-Lens-Vision-Recovery, a byte-identical copy of the earlier backup, with FM Lens closed. All 12 health checks passed. The rebuilt app's Arsenal Overview showed 19, 23, 32, 30 and 4 as static text even in Edit mode. Apply remained disabled. Closed FM Lens without making changes. Repeated the inbox and Continue steps from midnight to 08:15 and used Save As to create FM-Lens-Vision-Replay. The failed file, recovery source and earlier backup were unchanged. Fully quit FM again.

Relaunched through Steam with FM Lens closed. Selected FM-Lens-Vision-Replay explicitly and waited for the dashboard before probing. At 08:15 on 5 June, Board Vision → Culture showed 19 and 23. The probe confirmed the replay name, the same ARM64 fingerprint, 12 passing health checks and the five values 19, 32, 4, 23 and 30 by kind. The earlier failed save, overwrite backup and all three protected careers still matched their hashes. Repeating Continue and saving under a new name worked. The cause of the two failed loads remains unknown. Keep the write path off pending an independent comparison through a full day and board evaluation.

### Player loan terms on Apple Silicon, 13 December 2026

Steam 27154886, FM-Lens-Vision-Replay, 5 June 2028. Compare Contract → Contract → Loan Club in FM with `scripts/scout player UID` and the FM Lens Contract tab. The reader checks the class, owner and base fee before showing extra terms. Of 695 loan contracts inspected, all matched the base fee and one had a negative monthly amount. Suppress the extra terms for that case. The word at +0xD4 differed from the weekly wage on 39 records. Do not treat it as a duplicate or edit it.

| UID | FM monthly playing / unused | Stored pounds | Purchase shown by FM | Cannot terminate | Can play against parent B team |
|---|---|---|---|---|---|
| 67211760 | £67K / £106K | 66,649 / 106,069 | Mandatory £22.5M (£28M) | Yes | Yes |
| 29141472 | £75K / £75K | 75,000 / 75,000 | Mandatory £58M | Yes | Not listed |
| 2000030816 | £0 / £0 | 0 / 0 | Optional £51M | Not listed | Not listed |
| 2000046214 | £360 / £0 | 362 / 0 | None | Not listed | Not listed |

Monthly fees use +0xCC and +0xD0. The two clauses track bits 0x10 and 0x80 at +0xB1. Only decode simple purchase conditions with +0x9C = 255 and both competition references absent. Marker 100 at +0xF7 indicates mandatory and 254 optional. Merino's base fee was £22,272,527. The higher amount in parentheses is not reconstructed. All four allowed cup appearances, so no negative comparison exists. Leave cups, recall, parent exceptions, preferred roles, matches and competition conditions hidden on this profile. No new fields are editable.

### Career plan targets, 13 December 2026

On the same Apple Silicon replay, the reader returned 6,089 named targets across 5,785 players. These comprised 5,562 clubs, 54 continents, 258 nations and 215 competitions. The longest list contained eight. Unlike the Windows sample in [player extras](recon/fm27-player-extras.md#career-plans), +0x0A varied from 0 to 86 and +0x0E was always zero. The first byte after the target pointer included 3 and 5 as well as 1, 2 and 7.

Compare `scripts/scout player UID` with Personal → Overview → Dynamics → Plans on 5 June 2028.

- Gilberto Mora (2000496104) had Europe as a stored continent and FM showed a long-term preference to play in Europe. The short-term first-team goal was separate.
- Bruno Guimarães (19297055) had Premier League and Asia. FM showed no short-term plans and a possible coaching career long term.
- Gabriel (19242094) had Manchester City. FM showed no short-term plans, with captaincy and management long term.
- Julian Brandt (91119265) had Werder Bremen, France, China PR and Saudi Arabia. FM required scouting for both sections. Werder was separately listed as a favoured club.

The read-only section names stored targets. It cannot establish desire, avoidance, timing or the full set of current intentions. Do not edit the targets on this evidence.

The rebuilt read-only probe returned the stated monthly values and simple conditions for all four loans. In the debug app connected to the replay, searched for 67211760 and scrolled Contract to Loan. The two monthly amounts, mandatory condition and both Yes values were static, with no recall or cup rows. Searched for 2000496104 and scrolled Career to Career plan targets. Continent showed Europe. Closed FM Lens without making changes.

### Squad registration comparison, 13 December 2026

Apple Silicon Steam 27154886. In FM-Lens-Vision-Replay on 5 June 2028, Squad → First Team → Squad Registration showed the Premier League only, closed for ten more days, with 21 of 25 places filled. Arsenal had 21 current-team relations of kind 4, code 0x19, value 8. The same code had 22 entries with value 0 and 24 with value 19. Meslier had 8 and 19, Zaïre-Emery had 0 and 19, and Nwaneri had 19 only. Compare these players individually against another competition before interpreting those values.

Closed FM Lens. Explicitly selected FM-Lens-Editor-Dec13 dated 8 April 2028. The ARM64 build was unchanged and all 12 health checks passed. In Squad → First Team → Squad Registration, switched the competition dropdown between UEFA Champions League and Premier League without changing any player. Compare `scripts/scout registered 602 --values` against the 24 visible rows. Each value is counted once per player and requires the player's current team, relation kind and relation code. An empty list means no matching entries. Unavailable means the record could not be established.

All 22 players switched on for Europe had value 0, including Zaïre-Emery and Mora. Lewis-Skelly and Nwaneri were switched off and lacked 0. For the league, those four were off and the other 20 visible players were on. The 21st value 8 was Meslier, absent from the visible list. Value 19 did not separate the lists. A June record persisted after the competition disappeared from the selector. Do not equate 0 with current eligibility, a competition UID or a universal cup flag. Check another competition, a new submission, expiry and match day. No registration edits.

### Earlier club finances, 13 December 2026

On the April copy, Club → Finances → Sponsorship showed Continental Competition £346K, one year, until 31 August 2028. Type 16 read £346,149 annual and total with that date. Club membership showed 168,753 members and £5.38M to 8 May 2028. Type 7 read £5,388,853 with a date of 5 June. Omit the membership expiry on every record. The general deal ending 1 July 2030 showed a 10% relegation reduction, which is not decoded. FM and the reader both showed £158,669,426 sponsorship income.

Debts and Loans showed £308,577,177 net debt and £201,165,437 transfer debt. The original £177,411,740 plus transfer debt less the £70,000,000 balance matches that figure. Remaining debt was £173M with £64.84M interest. The unchanged monthly £811,947 includes a possible interest component of £220,575 at +8. Using 294 whole 30-day periods until expiry yields £173,863,368 principal and £64,849,050 interest. On 5 June, 292 periods yield £172,680,624 and £64,407,900. These examples involve one loan only. Do not derive outstanding amounts for display or change the agreement on this evidence.

Selected FM-Lens-Knowledge-Dec13 (v03), dated 20 May 2028. The probe confirmed that exact name and the ARM64 UUID. All 12 health checks passed. FM showed £172M remaining with £64.4M interest, consistent with 292 complete periods despite 16 more days until expiry than the June observation. Net debt £302,863,042 again matched original principal plus transfer debt £189,068,935 less balance £63,617,633. These three observations do not test another loan or establish FM's actual interest calculations. The sponsorship screen now showed membership until 23 May. The rebuilt probe omitted that date and identified type 16. The registration totals remained 22, 21 and 24 for 0, 8 and 19 respectively.

An older debug process initially retained the old labels. After closing that process, the newly launched worktree bundle connected to the May copy. In Clubs → 602 → Overview, expanded Club membership and Continental competition independently. Membership showed £5,388,853 annual and total without an expiry. Continental competition showed £346,149 annual and total to 31 August 2028. Closed the debug app and confirmed process exit. The May copy remained loaded. No new game writes or saves for these comparisons. All three protected hashes matched.

Final checks passed for the production frontend build, 8 Node and 212 Vitest tests, formatting, strict Clippy for workspace and app, 287 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, ad hoc debug Tauri bundle, strict signature check and git diff whitespace check. An intermediate Vitest run missed the filtered club row during concurrent compilation. Two subsequent complete runs passed. No Windows validation for this batch.

### Board-approved physio increase, 13 December 2026

On the disposable FM-Lens-Knowledge-Dec13 (v03) copy on Apple Silicon Steam 27154886, confirmed 12 health checks, the 20 May 2028 date and Arsenal UID 602. Club → Staff → Overview showed six of six physios, four of four sports scientists and 14 of 14 medical staff. In Club → Overview → Board Request → Staff → Physios Allowed selected Arsenal, then advanced on holiday for three days. FM reported an increase. On 23 May there were still six physios but eight allowed, with 14 of 16 medical staff. Coaching remained 22/27 and recruitment 17/36. No hire or FM Lens edit was made.

Comparing candidate values before and after the board decision produced no verified limit field. The changes from six to seven during processing did not match the final limit. The apparent six-to-eight changes were inside a pointer or overlapping views of a repeating 24-byte record whose nearby values also changed. Do not expose them as staff limits. Next compare a different role and test whether the board stores an adjustment rather than the absolute count. The changed copy has not been saved or reloaded.

### Contract condition limits, 13 December 2026

On 23 May 2028 in the same disposable Apple Silicon career, a read-only count of contract rows found 11,157 entries of kind 22 with one to three years. Kind 3 had 6,056 rows from 5 to 100 percent. Kind 15 had 3,259 from 20 to 45 percent. Kind 20 had seven, all 100 percent. The six mapped milestone kinds spanned 5 to 100 in this sample. Of 6,303 release clauses of kind 0, 192 had a condition whose meaning remains unknown. Preserve it. Kinds 54, 56, 58, 59 and 63 were present and remain unidentified.

To reproduce individual comparisons, run `scripts/scout clauses --kind 22`, then repeat with the desired kind and optionally `--club 602`. Compare the player's current contract in FM. A stored amount does not establish a clause's purpose. The editor now accepts whole percentages from 1 to 100, extensions from 1 to 3 years and milestone counts from 1 to 1,000. These are editor limits. The sample does not establish the full set of values FM permits. Unnamed kinds cannot be changed or removed. No clause was written or saved during this comparison.

The example of kind 56 belonged to Bournemouth's Raúl Asencio, UID 2000126407. FM showed Scouting Required for clauses. The £36,312,892 entry is distinct from his £48,761,200 kind 17 row. Check the scouted contract before assigning a name.

### Signed youth contracts, 13 December 2026

On 23 May 2028 in the disposable Apple Silicon copy, `scripts/scout teams 602` returned the same 17 U18 UIDs as on 8 April. Team kind 22 remained empty. Tracking the 16 UIDs 2002085017 through 2002085032 with `scripts/scout teams 602 --track` and a comma-separated list returned team kind 12 and current club 602 for all 16. All had a signing date of 21 March 2028 and an expiry of 30 June 2030. The joining date was absent. Ten earned £90 per week and six earned £320.

In FM, search for Daniel Silk-Walker (2002085019) and Scott Barnes (2002085017). Open Contract → Contract on each Arsenal U18 profile. Both showed Youth Contract with the same start and expiry as the probe and gross wages of £90 and £320 respectively. A higher wage alone does not distinguish a professional contract. These two checks cover signed players only. No new signing was performed.

After checking the build, copy name and 12 health checks, used Contract → Release On A Free on Barnes in FM. Confirmed the £33K compensation warning on the disposable copy. The menu dropped the release option. Before advancing, the profile still showed Arsenal U18s, and two reads with `scripts/scout teams 602 --track 2002085017,2002085019` still showed both U18 contracts. The club balance, transfer budget and weekly wage total were unchanged in the immediate comparison. The menu change alone cannot establish release or payment. The game was left unsaved without advancing after this decision due to low disk space. All three protected hashes matched afterward.

Repeat on a pre-intake copy and track the same players through decisions, advancement and a full reload. Compare a signed player's termination separately from an unsigned candidate's release.

### Extra first-team staff places, 13 December 2026

Apple Silicon Steam 27154886 only. The senior team's manager must be a human manager in the same club. FM computes the total and separately tracks occupied jobs. The editor changes the additional places granted on top of the base. In Club → Staff → Overview, refresh after passing a day.

The staff-limit transfer check at game_plugin +0x2DBDE38 uses GAME_STAFF_NUMBERS methods +0x40 (allowances) and +0x38 (counts). The former, +0x215B774, adds bounded adjustments at +0x215E15C through +0x215E4C8. Follow the senior team manager's +0x388 pointer. The senior adjustments are +0x116C coaches, +0x116F physios, +0x1175 sports scientists, +0x1178 performance analysts, +0x117F scouts and +0x1180 recruitment analysts. Keep the adjacent squads, flags and last notification snapshot (+0xFB0) intact. The snapshot still showed 20 scouts when FM showed 21.

Loaded FM-Lens-StaffLimits-Dec13 explicitly, checked the build and 12 health checks, and compared Arsenal UID 602 on 8 April 2028. Asked the board for more senior physios. On 11 April the adjustment moved from 0 to 2 with six physios employed and the limit went from 6 to 8. Applied one additional scout through the guarded core. A different manager UID and a different club failed lookup. A stale baseline was refused. Undo returned to zero, then applied one again. Navigating away and back alone showed the old figure. After a day FM showed 11/21 scouts and 17/37 recruitment staff.

On 12 April separately tested the other five adjustments with readback, stale refusal, Undo and reapplication. Each went up by one, including physios from 2 to 3. After another day FM showed the following figures.

| Department | Before editor changes | 13 April | Roles after edits |
| --- | --- | --- | --- |
| Coaching | 22/27 | 22/29 | Coaches 12/14, performance analysts 6/11 |
| Recruitment | 17/36 | 17/38 | Scouts 11/21, recruitment analysts 3/13 |
| Medical | 14/16 | 14/18 | Physios 6/9, sports scientists 4/5 |

Saved separately as FM-Lens-StaffLimits-Verified13 and confirmed process exit. These checks do not establish that the board accepts a particular hire, that the base stays fixed across a board review, or that a different squad or platform uses these fields.

Relaunched through Steam, checked the Apple Silicon UUID, selected FM-Lens-StaffLimits-Verified13 explicitly in Load Game and verified the loaded name and all 12 health checks. On 13 April 2028 FM's Staff Overview still showed 22/29, 17/38 and 14/18 with all six role limits as above. The three protected career hashes and the untouched validation baseline matched.

Local checks passed for the production frontend build, 8 Node tests, 214 Vitest tests, formatting, strict workspace and app Clippy, 289 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, the debug Tauri bundle and strict signature verification. No Windows or Intel game test.

On 14 December, rechecked the build, selected FM-Lens-StaffLimits-Verified13 in FM and confirmed the loaded name and 12 health checks. In the native debug app, opened Arsenal (602) → Overview → Edit → Extra first-team staff places. Scouts showed 1. Entered 2, checked one pending change and applied it. The profile showed +2 and Changes showed Arsenal, Scouts, 1 → 2. Used Undo and confirmed one undone change. Reopening Overview showed Scouts +1 again and the other five adjustments unchanged. Closed the debug app without saving in FM.

### Board objective comparison, 14 December 2026

Apple Silicon Steam 27154886. Rechecked the UUID, loaded name and 12 health checks on FM-Lens-StaffLimits-Verified13, Arsenal 602, 13 April 2028. On Club → Club Vision → Board, Culture showed 18 for future signings and 23 for first-team signings, both Disappointed. A separate upper age policy showed 30, Delighted. Its record remains unidentified. Actionable Objectives showed the one-year threshold at 32, two-year threshold at 30 and first-team minimum at four years, all Not Judging. The five mapped values and their 8 June 2027 start date matched the probe. Do not equate the separate upper age policy with the two-year contract threshold.

The candidate edit path binds the kind, manager UID and start date to a single field and rechecks the senior manager and objective on resolution. Only explicitly listed kinds can receive a key. At this stage every profile had an empty allowlist. No live vision edits were attempted in this run.

Prepared FM-Lens-Objectives-Control and FM-Lens-Objectives-Trial from the same unedited vision baseline, FM-Lens-Knowledge-Dec13. The three SHA-256 hashes matched. Disk space dropped to 268 MB before starting the holiday, so cancelled it and quit FM without saving. The three protected careers, the inspected career and both comparison copies and source retained their hashes.

With adequate space, load Control explicitly, confirm the build, loaded name, game date, health and five targets. Advance through a day and board evaluation, record the board feedback and save under a fresh name. Quit fully and reload it through Steam. Repeat from Trial with one guarded future-signing age change, checking stale refusal and Undo before reapplying. Compare FM text, judgments and linked objectives before and after the evaluation and reload. Test other objective kinds independently before granting each permission. Priority, progress, competition targets and adding or removing objectives are outside this mapping.

Passed formatting, 197 fmlens-core tests, strict fmlens-core Clippy with all targets, the frontend production build, three focused Vitest tests across club vision and staff places, and `git diff --check`. These preliminary checks preceded the native build.

### Club vision control and trial, 14 December 2026

Resumed with 12 GiB free. Verified identical starting hashes for FM-Lens-Objectives-Control, FM-Lens-Objectives-Trial and their source. Both careers started on 3 June 2028 at Arsenal (602). Checked the running Steam 27154886 Apple Silicon UUID, loaded filename and 12 health checks on each. Used Calendar → Go On Holiday for seven days, inspected Club → Club Vision → Board, then took another 23 days with the same settings. FM rotated the two disposable careers’ autosaves. Inspected the Monthly Manager Performance Review dated 1 July and saved each run under a new name on 3 July.

| Existing board objective | Control | Trial | FM judgment on 10 June |
| --- | ---: | ---: | --- |
| Future signings under | 18 | 19 | Disappointed |
| First-team signings under | 23 | 22 | Disappointed |
| Maximum one-year contracts over | 32 | 33 | Not Judging |
| Maximum two-year contracts over | 30 | 31 | Not Judging |
| Minimum first-team contract years | 4 | 3 | Not Judging |

On the trial only, tested each objective separately through the guarded core before advancing. Each rejected the wrong club, manager and start date. Each passed readback, stale expected-value refusal, conditional Undo and reapplication. Advanced all five together. The Board screen showed the corresponding values in Culture and Actionable Objectives after seven days. Both July reviews showed B overall and C+ for Club Vision. This establishes that FM issued a review with the edited thresholds in place. It does not show how a particular signing would be scored, or isolate each change’s effect on the grade.

After saving FM-Lens-Objectives-ControlJuly, confirmed full exit, restarted via Steam and selected that file in Load Game. All 12 health checks passed. The probe and FM showed the five original targets and the board still showed C+.

Saved FM-Lens-Objectives-TrialJuly, confirmed full exit, restarted via Steam and explicitly reloaded it. The ARM64 UUID, filename, date and all 12 health checks matched. FM showed C+ and all five trial values with the judgments in the table. The probe confirmed the same values and unchanged start dates. The original failed file’s cause is still unknown. Only these five kinds are enabled on this fingerprint. No change to objectives’ importance, progress, creation or removal, competition targets or supporter plans.

In the locally signed debug app, connected to the reloaded TrialJuly copy on 3 July, opened Clubs → Arsenal → Overview → Edit → Club vision and confirmed five number inputs. Changed Future signings under from 19 to 20, checked one pending change, applied it and confirmed the highlighted value. Changes showed Arsenal, Future signings under, 19 → 20. Undo reported one undone change. Reopening Arsenal showed 19 again with the other four values intact. Closed FM Lens without saving in FM. A fresh probe read agreed. Both July save hashes and the three protected career hashes matched.

After enabling the profile, 8 Node tests, 215 Vitest tests, formatting, strict workspace and app Clippy, 291 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, frontend build, debug Tauri bundle and strict signature verification passed. No Intel or Windows game test.

### Board priorities and competition goals, 14 December 2026

Apple Silicon Steam 27154886, Arsenal UID 602. Saved TrialJuly separately as Board14 on 3 July 2028. Confirmed the ARM64 module UUID, loaded name, all 12 health checks, manager contract, board ownership and protected hashes. In a local validation build, for each change separately, refused the wrong manager and club, applied with an expected value, read back, refused the stale value, undid, compared all board fields against their baselines and reapplied.

| Board objective | Before | After one day in FM |
| --- | --- | --- |
| Future signings under 19 | Desired (7) | Required (10) |
| Minimum three-year deal | Favoured (3) | Preferred (6) |
| Win FA Cup | Favoured (1) | Desired (7) |
| Community Shield | Be competitive (33) | Win (1) |

The old culture rating was still cached before advancing. On 4 July all four changes were visible on Club Vision → Board. Saved as BoardResult14 and fully exited FM.

The priority is separate from the numeric target. Competition subject, table entry, runtime class, index and linked competition must agree. Keep the existing stage, position and other linked requirements intact. A competition with a stage or position cannot switch goal using the kind alone. The goal and priority keys share a stable competition, date range and manager, so a change to one does not invalidate Undo for the other.

No progress override. Objectives with matching flags had different judgements (Satisfied and Disappointed), while identical target data also produced different judgements over time. Completion date and historical outcome do not establish current progress. No creation or deletion. FM's removal path tracks removed objectives separately and disposes of linked records. Editing list length, reusing a row or changing its expiry would skip those operations. No validated pair of game actions for insertion and removal is available in the bridge.

Explicitly selected BoardResult14 dated 4 July 2028 after the Steam restart. FM displayed the four edited values in Actionable Objectives and Culture. A fresh session confirmed the same values, all five numeric targets, the ARM64 module UUID, loaded filename and 12 health checks. In the signed local FM Lens debug app on that copy, selected Be competitive instead of Win for the Community Shield, checked the pending value and previous Win, applied one change and inspected the highlighted field. Changes showed #1301428 · Goal, Win → Be competitive. Undo reported one undone change. Reopening Arsenal → Overview showed Win and priority 1, with future signings at Required (10). Closed FM Lens without saving again. The initial local diagnostic bound competition priority to the goal kind. The final field identity omits this mutable value so that goal and priority can be undone independently, tested together in the mock.

The manager details at +0x2e0 point to a confidence report, with a vector at report +0x78 of 0x58-byte VISION_CONFIDENCE entries. In this build the routine at 0x1f3dac0 copies kind, target and importance from the objective to +0x48, +0x30 and +0x4b of a confidence entry. The reloaded report held 18 and 7 for future signings while the plan and FM showed 19 and 10. The five stored targets still matched the earlier baseline (18, 23, 32, 30, 4). Do not use this snapshot as the current judgement. For removal, the path at 0x23d8cc4 uses plan lookup, removal tracking, destruction and compaction. No call to this path was made. A future validation needs a game-led objective addition and removal, a comparison of both collections and the next review, and a verified action handler before enabling either control.

Local checks passed on Apple Silicon: 8 Node tests, 216 Vitest tests, frontend build, rustfmt, strict app and workspace Clippy, 293 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge builds, debug Tauri bundle and strict signature verification. No Windows or Intel checks. The Community Shield result itself, later board scoring, other competition formats and a season rollover remain untested.

### Linked competition targets, 14 December 2026

Apple Silicon Steam 27154886, Arsenal UID 602, disposable BoardResult14. Compared current-season competition requirements across clubs before editing. Verified the loaded name, module UUID, all 12 health checks and protected hashes. For each transition checked wrong manager and club refusal, expected-value apply, individual and batch readback, stale refusal, Undo against all original board values and reapply. Advanced one day through FM for each row and compared Club → Club Vision → Board → Current Season.

| Date in 2028 | Premier League (11) | UEFA Champions League (1301394) |
| --- | --- | --- |
| 4 July, baseline | Win | Win |
| 5 July | Top half | Win |
| 6 July | Mid-table | Reach the latter stages |
| 7 July | Avoid relegation | Challenge for the title |
| 8 July | Attempt to avoid relegation | Challenge for the title |

Saved Stages14 on 8 July. Confirmed the process exited, restarted via Steam and explicitly loaded Stages14. Both final goals and priorities were visible in FM. A fresh session passed all 12 health checks and matched both records for both goals. In the local debug app, confirmed all five league choices. Changed the Champions League target from Challenge for the title to Reach the latter stages, checked the pending value and original, applied one change, inspected Changes, undid it and reopened Arsenal. Both selectors and a fresh read matched the 8 July baseline. The two disposable save hashes and all three protected career hashes matched. Intermediate choices were checked after advancing, not individually saved and reloaded. These tests do not establish end-of-season scoring, an arbitrary finishing place, other competitions or other builds.

Combined trial with a Premier League change. On 4 July the FA Cup's Win objective accepted the same shape as another club's latter-stages objective and reversed cleanly in memory. After one day it acquired status 3, a date and an additional linked record. FM showed Win at Favoured instead of the edited objective at Desired. Stages14 contains that historical experiment. Do not reuse it as a clean FA Cup baseline. FA Cup stage switching remains unavailable.

Each edit checks the exact competition-specific kind, parameter, stage, position, rule and absence of a linked qualification target. The objective's parameter and kind change together with the applicable fields on its first linked record. Patches check their old values and read back, with best-effort rollback. This is not atomic. Undo resolves the current objective and linked record again. After inspecting the reloaded records, an additional guard excludes goal edits when the third link at +0x50 is populated, as observed on the assessed rows. The second link can refer to a separate league and is left intact.

Further findings on this build. The scoring routine at 0x1f48000 uses different inputs by objective. Signing rules use counts at confidence +0x38 and +0x40 and a small-sample branch. Commercial growth compares revenue amounts. A single writable progress percentage has not been established. The 0xf20e80 area constructs records from a save stream, and 0xf16cac grows a container and transfers ownership. Neither is a verified live board action. The loaded manager's board request menu offered no vision renegotiation. Creation, removal and progress controls remain unavailable.

The final build with the third-link guard passed the same live core check on the reloaded Stages14 copy with its embedded profile, changing Challenge for the title to Reach the latter stages and Attempt to avoid relegation to Top half separately. Undid each without saving. Each edit rejected stale input, and a fresh read of the whole board matched the post-reload baseline. The Stages14 and three protected hashes matched again. The native selector test preceded that final guard.

For signing progress, the report builder at 0x1f3e6e8 calls 0x1f41060 and 0x1f41500 twice each to populate four counters. The first routine walks records and passes the objective kind and target into 0x1f434d0. The later score uses the resulting counts. Editing that snapshot would leave the records used for the next calculation unchanged. A live override would need a verified persistent input that leaves actual transfers and player histories intact.

Final checks passed on Apple Silicon: 8 Node and 217 Vitest tests, frontend production build, rustfmt, strict app and workspace Clippy, 294 workspace tests (6 ignored), 12 separate writable-memory tests, probe and bridge build, Tauri debug app, strict signature verification and git diff whitespace checks.

### FA Cup stage trials (14 December 2026)

Apple Silicon Steam 27154886, Arsenal (602), English FA Cup (1301426). Reloaded the disposable BoardResult14 save dated 4 July 2028 and checked the build, career and 12 health checks. The objective ran from 16 September 2028 to 30 May 2029. Win at Desired (7) stayed open through 5 July without edits.

On 5 July a validation-only build changed only the FA Cup objective from Win to kind 9, parameter 2, stage 18, rule 0x02010002, position 255. Checked current manager and club, batch refusal, readback, stale input refusal, undo and reapply. After one day FM displayed Win at Favoured. The edited row retained kind 9 and priority 7 but acquired a date, status 3 and a third link with stage 8 and rule 0x060c0020. The league goal stayed unchanged. Discarded this run without saving. The earlier combined trial used kind 10, parameter 3, stage 17 and rule 0x03010004 and also closed the row.

Clubs 676, 679 and 728 had matching first-link stage requirements but different deadlines and linked league requirements. Those differences do not establish a correction. At that point FA Cup goals stayed disabled. See the later Be competitive trial below. Goal edits now require an explicit competition and a matching requirement even for Win and Be competitive. For the Community Shield the first link must have no stage, position or qualification target. Recheck any future candidate against an unedited run, then inspect the active objective, its outcome and the displayed priority after advancement and a full save, quit and reload.

Reopened BoardResult14 and confirmed the 4 July baseline and all 12 checks. Disk pressure interrupted the unedited replay before 6 July. FM stopped responding and the disposable process was terminated without saving. Both test files and all three protected careers matched their SHA-256 baselines afterward. The same-date control is outstanding. After tightening the competition checks, 201 core tests, strict core Clippy, core build, workspace formatting and diff whitespace checks passed. The desktop bundle was not rebuilt for this last change.

### FA Cup matched control and board lifecycle (14 December 2026)

Relaunched through Steam on Apple Silicon build 27154886. Confirmed BoardResult14 in Load Game and via the probe, then replayed 4 to 5 and 5 to 6 July 2028 as separate one-day holidays with no edits. All 12 checks passed on all three dates. Arsenal (602) retained an open Win at priority 7, stage 20 and two links throughout. On 6 July Club Vision showed Win the FA Cup, Desired and Reserving Judgement. This completes the same-date control for both July trials. Among 40 open FA Cup rows inspected, clubs 676, 679 and 728 had stage targets starting 16 September and ending 24 May. Arsenal's deadline was 30 May.

The removal action on this build resolves a board plan from the action arguments, looks up an objective at 0xf126b0, compares rows at 0xf1f6d4, invokes virtual destructors, moves owned entries and changes the list end. The two callers of 0x23d89ec check action 0x2c and game state. Some objectives also produce a separate tracking entry. Do not invoke an internal deletion directly or shorten the array. No matching live creation and restoration action has been verified. The board meeting's editable session and the live plan have distinct ownership.

The five signing and contract targets now check the same open status, priority and unset assessment date as the board priority fields, as well as the in-game start date. Tested truncated records, future starts, invalid priorities, a changed assessment date and statuses 1 through 3. All 201 core tests, strict core Clippy, the core build, rustfmt, five focused frontend tests and the whitespace check passed. A fresh read using this core on the separate FASeptember14 holiday copy found all five active targets, rejected a fabricated FA Cup goal key and listed only its priority. This check used the core directly.

Saved the unedited 6 July control separately as FASeptember14. Advanced 74 days to 18 September with FM's holiday function. The copy autosaved during the holiday. Club Vision still showed Win the FA Cup at Desired and Reserving Judgement after the objective's start date. Saved and hashed that baseline. A separate validation executable changed only Win to the latter stages (kind 10, parameter 3, stage 17, rule 0x03010004). Identity checks, expected value, stale refusal, undo and reapply passed. On 19 September FM showed Win at Favoured and the row had status 3, an assessment date and a third link at stage 8 with rule 0x060c0020. The first link still had stage 17. Waiting past 16 September did not prevent the failure. The trial was discarded. The normal Tauri debug build and strict signature verification passed with FA Cup targeting disabled.

### FA Cup Win and Be competitive (14 December 2026)

On the same Apple Silicon build, all 36 open Be competitive FA Cup rows in the September comparison used kind 33, parameter 6, stage 8 and rule 0x06010020, position 255. That differs from the outcome record whose rule is 0x060c0020. Reloaded the original FASeptember14 copy dated 18 September. Wait for the board itself to resolve after loading, even if the career name and date already match. Confirmed all 12 checks and Arsenal's original Win at priority 7, parameter 0, stage 20, rule 1, position 255. Both choices require an open, started FA Cup objective with no third link and a second link to the Premier League title requirement (no qualification target, no stage, rule 1 and position 0).

Using an isolated validation build, changed Win to Be competitive. Rejected a different manager, a different club and stale input, checked readback, undid, verified the baseline and reapplied. One day later FM displayed Be competitive in the FA Cup at Desired with Reserving Judgement. The first link had stage 8, the league link was unchanged and no assessment had appeared. Saved as FAResult14. Confirmed full process exit, restarted through Steam, picked FAResult14 dated 19 September in Load Game and checked the fingerprint, save name, date and all 12 checks. Club Vision still displayed Be competitive at Desired with Reserving Judgement. Both requirements matched the saved values.

Against the reloaded copy, the final core reversed Be competitive to Win, rejected stale input and undid without saving. Compared all exposed board fields and both linked requirements against the pre-edit values. FM displayed Be competitive at Desired after undo. Exited FM. SHA-256 matched for FAResult14, FASeptember14, BoardResult14, Stages14 and the three protected careers. The reverse change was not independently advanced or saved. No evidence for the end-of-season assessment, kinds 9 or 10, other league requirements, objective creation or removal, or a progress override. Checked 202 core tests, strict core Clippy, core build, five focused frontend tests, rustfmt and diff whitespace.

The September report comparison still found a distinct 20-entry confidence list. For future signings, first-team signings, one-year contracts, two-year contracts and minimum contract length, the report targets remained 18, 23, 32, 30 and 4 on both 18 and 19 September. The corresponding plan targets were 19, 22, 33, 31 and 3. Both signing entries contained 1, 0, 5 and 2 in the four counter slots. No confidence entry had a competition subject in its first word. This comparison does not locate a second FA Cup target or prove that the report determines current progress. No confidence entry was changed.

Final local desktop checks for this change passed on Apple Silicon. The frontend test command ran its TypeScript check, 8 Node tests and 217 Vitest tests in 45 files. The production frontend build, debug Tauri app bundle and strict code signature check passed. This was a local build.

### Board edit session and desktop checks (14 December 2026)

On ARM64 Steam 27154886 the edit session routine at 0x22c3ac0 selects a history entry, destroys the destination rows and rebuilds two owned collections. The call at 0x22c3c44 uses 0xf20a74, which takes each source row through its virtual method at +0x28 and appends the returned object, growing the container through 0xf16cac when required. The session separately copies the second collection at +0x18. This explains why inserting an existing objective pointer or editing a vector length is unsafe. The routine copies an existing plan. It does not establish an independent way to create a new live objective. No edit-session routine was called.

On a further launch of FAResult14 dated 19 September, the initial debug app exposed the FA Cup priority without a goal button, even after Reload. The same build's standalone core returned both keys, the raw values 7 and 33, both valid and unlocked, and the same goal key in club details. Club field definitions had been retained for the whole connection. The app now refreshes them alongside the current values because eligibility can change on Continue. This cache was a possible contributor, not a confirmed cause. Named competition labels replace numeric IDs for the five mapped competition names. Unknown IDs retain their numeric label.

In the rebuilt native app on FAResult14, opened Arsenal (602) → Overview → English FA Cup. The selector offered Win and Be competitive. Changed Be competitive to Win, checked the original and the one pending edit, applied it and checked Changes. A fresh read showed kind 1, stage 20 and rule 1. Priority stayed at Desired (7) and the separate league requirement was unchanged. Undo marked the change undone. Reopening Overview and independently reading the board confirmed kind 33, stage 8 and rule 0x06010020. Both linked records matched their pre-edit contents. This was an unsaved reversal test.

That session still showed #1301426 in Changes. On a fresh launch of the signed local bundle, Overview and the open selectors showed FA Cup · Goal and FA Cup · Priority with Be competitive and Desired (7). Changes was empty in the new session, so the named history entry was not separately observed. The frontend type check, 8 Node tests, 219 Vitest tests in 46 files, production frontend build, debug app bundle and strict signature check passed. After confirming FM exited, SHA-256 matched for all four disposable saves and the three protected careers.

Read-only comparison on 19 September found separate league requirements on the active competition objectives for each club. Arsenal's four objectives ended on 30 May and each had a Premier League title requirement. The objectives examined for clubs 676, 679 and 728 ended on 24 May. Their FA Cup rows had league positions 2, 1 and 7 respectively, with linked qualification targets for 676 and 679. The deadlines and league requirements were consistent within each club across competitions. There is no evidence for changing either to force a cup stage. For another trial, first find a naturally open stage 17 or 18 row with the same league requirement as the test club and trace the assessment that produces the third link. Keep unsupported stage changes disabled.

### FA Cup stage eligibility and Tottenham trial (14 December 2026)

Steam 27154886 on Apple Silicon. In the objective assessment at 0x205372c the dispatch at 0x2053e9c takes kinds 9 and 10 to 0x20548d8 and 0x2054748. Both paths check the actual competition and compare its reputation at +0x188 with the competition at the first team's +0x98, falling back through team +0xa0 then +0xe0. A higher reputation on the team side returns 3 at 0x2054920. The caller at 0x20525bc passes a nonzero result to the status action at 0x2054ec0, which sets the status and date. A separate assessment path uses 0x2055094 and can reject a different competition outright. Do not edit the team's entries, competition reputation, deadline or outcome to force eligibility.

On the reloaded FAResult14 copy, 19 September 2028, Arsenal's reference was the Champions League (200) and the FA Cup was 159. This is consistent with the earlier failed trials. The three naturally open stage targets among 40 active FA Cup rows belonged to clubs 676 (reference reputation 141), 679 and 728 (both references absent). All 18 open Champions League rows whose first requirement was the Champions League pointed to that same competition at team +0x98. The stage comparison does not use the team's division at +0x50.

Used Save As for Spurs14, verified its name, build, date and 12 checks, and hashed it before the test. Only on that copy, used the existing manager move action from Arsenal to Tottenham (728), which displaces the sitting manager. Re-read the human manager and plan. FM kept Reach the latter stages of the FA Cup, Desired (7) and Reserving Judgement. The new deadline was 28 April 2029. Both competing references were absent. The second requirement was Premier League position 7, rule 0x07040001, with no qualification target.

Changed only this goal from kind 10 (parameter 3, stage 17, rule 0x03010004) to kind 9 (parameter 2, stage 18, rule 0x02010002). Checked wrong club and manager rejection, readback, stale input refusal, Undo, all original board values and reapply. After a one-day holiday to 20 September, FM showed Challenge for the FA Cup at Desired with Reserving Judgement. The stage and rule held, the league requirement was unchanged and there was no third link. Saved as SpursResult14 and confirmed process exit.

Restarted via Steam, selected SpursResult14 dated 20 September in Load Game and verified the new process, ARM64 UUID, filename, date and all 12 health checks. Club Vision showed Challenge for the FA Cup at Desired with Reserving Judgement. The stored stage, rule, priority, separate league requirement and absence of an outcome matched. With the final core, switched back to Reach the latter stages, rejected stale input, undid the edit and compared both linked records and all exposed board fields with the reloaded baseline. The ordinary FA Cup goal key could not resolve the stage row. The reverse change was not independently advanced or saved.

The stage pair requires an existing open kind 9 or 10, start date reached, exact first requirement, the separate Premier League position 7 requirement above, both competing references null and no outcome. The separate Win and Be competitive pair still requires its original league title link. No switching between pairs, arbitrary rounds, final scoring, other league links or other platforms were verified.

### Board plan insertion and removal (14 December 2026)

On the reloaded SpursResult14 copy, read-only inspection confirmed that the service at module +0x580edc0 has the table at 0x571a920, slot +0x70 at 0x2046d94 and status slot +0x168 at 0x2054ec0. At 0xf06bc0 the game allocates a 0x40-byte object, builds it with 0xf1f508 from a separate input and passes its owner to 0xf09608. That routine tests 0xf07364 to set bit 2 at +0x3c, transfers ownership to a temporary and calls slot +0x70. If ownership remains with the caller, it destroys the object. The insertion path checks priority, a separate tracking list, duplicate pointers and conflicts with existing unresolved rows via 0xf11f50. It consumes the object on acceptance and can grow the list. This does not establish a safe independent constructor, caller context or rollback.

The removal path at 0x23d8cd0 skips adding a tracking entry for kinds 1–16 and 27–38. For the other kinds the tracked record contains club, resolved subject, kind and scope. The insertion path checks these same four values against the list at +0x48 of the object at module +0x57e28c0. That list was empty in this copy. No constructor, insertion, deletion or status routine was invoked directly. A valid removal test must account for re-creation being rejected by the tracking list, including when restoring an ordinary signing objective.

In FM, Tottenham's maximum three-year contract rule over age 28 matched kind 0x53, value 28, priority 4. Culture's restriction on signings over 30 matched 0x6b, value 30, priority 4. These are single read-only comparisons. The contract rules and wage budget both had +0x3b equal to 1 despite Not Judging versus Reserving Judgement. No writable judgement follows from this byte.

The reloaded Spurs manager details had the expected class and team back-reference but a null report at +0x2e0. Club Vision still showed Reserving Judgement and Not Judging. An absent report is not an empty set of objectives or zero progress.

### Native FA Cup stage controls (14 December 2026)

The first FM Lens process showed only the Carabao Cup after reconnecting and reloading the lists. After fully exiting and launching the rebuilt local debug app, Tottenham (728) → Overview exposed the FA Cup goal and priority. A list reload alone did not pick up the new controls. The goal selector contained exactly Challenge for the FA Cup and Reach the latter stages. Selected the latter, checked the original beside the pending change, applied one change and confirmed Changes named FA Cup · Goal and showed both values. Undo marked one undone. Reopened the profile and confirmed Challenge for the FA Cup and Desired (7). An independent comparison of the objective and both linked requirements matched the pre-UI read. Exited both apps without saving another change. SHA-256 matched for Spurs14, SpursResult14, FAResult14, FASeptember14, BoardResult14, Stages14 and the three protected careers.

Passed 203 core tests, strict core Clippy, core build, rustfmt, frontend test type check, 8 Node tests, 7 focused Vitest tests in the club vision and board fields suites, production frontend build, debug Tauri bundle, strict local signature verification and diff whitespace check. No Intel or Windows validation for this change.

### Board lookup and judgement checks (15 December 2026)

Read-only on Steam 27154886, Apple Silicon. Steam and FM exited during the first load. Rechecked hashes, relaunched through Steam and verified the new process and ARM64 UUID. Selected each copy by filename in Load Game. Checked `save-name`, the game date and 12 passing health checks before running `fmlens-probe club <UID> --board`. Reversing the clubs refused diagnostics in both careers. The probe includes historical rows and compares a numeric policy only when its report match is unique.

* SpursResult14, 20 September 2028, UID 728. All 24 rows had distinct kind, scope and packed subject combinations. The report was absent.
* FAResult14, 19 September 2028, UID 602. There were 37 rows and 33 combinations. Independent inspection found an assessed row before an open row for each duplicate. These were Premier League and Champions League wins and kind 0x3c in scopes 1 and 2. The 20 report entries retained the five older targets listed in the September comparison. In the same order (future, first team, one year, two years, minimum), plan priorities were 10, 4, 3, 1, 6 and report priorities were 7, 1, 1, 1, 1. Treat the report as a snapshot.

Both calls to removal (0xa7b4c and 0xa7b90 to 0x23d89ec) require action 0x2c and bit 0 at module +0x5810ca4. That byte was zero on both copies while +0x580f780 was one. Lookup at 0xf126b0 can select the first matching kind and scope, also comparing the resolved subject when supplied. Dates, assessment and priority cannot disambiguate it. The probe groups raw subjects, so zero duplicates alone cannot certify safe removal. The negotiation path at 0x22c49f8 transfers owned plan data through stream operations at 0xf059b4 and 0xf05bcc. No independent create and restore operation was established.

The status service at 0x2054ec0 returns immediately for zero. For changed nonzero values it writes +0x39, notifies other services and stamps +0x2e. Further processing can reach 0x2741770. On Arsenal all 30 zero statuses had the unset date, six status 1 rows had dates and a status 2 row had an unset date. A missing stamp alone cannot identify an open objective. The board and supporter scores from 0x1dd9cf0 (called at 0x1e1413c and 0x1e14150) aggregate filtered entries and can default to 500. Neither score establishes an individual progress or judgement override. No game action, memory write or save was attempted in these checks.

After quitting FM, SHA-256 matched both copies and all three protected careers. Passed 205 core tests, 2 probe tests, probe build, strict core and probe Clippy, rustfmt and diff whitespace checks. No new editor controls or persistence tests in this pass.

### Signing score and contract negotiation (15 December 2026)

On ARM64 Steam 27154886, `club 602 --board` now shows the cached signing sample and primary base score only for unique open board entries of kinds 0x68 and 0x69. At 0x1f3dd68 the source scope and final status are copied into report +0x49 and +0x4a. The elapsed period at +0x34 is derived from dates. Eligibility at 0x1f41edc depends on game mode, flags, counts and time. The primary calculation at 0x1f481bc uses +0x38 and +0x40 with a small-sample fallback. At 0x1f482fc cached priority weights the distance from 500. A caller at 0x254c3cc builds a temporary report, checks eligibility, uses 500 when deferred and can further adjust the score from +0x4f. That adjustment comes from a separate history lookup at 0x2090798. Never treat this base score as the displayed judgement or a writable percentage.

Compared the Rust decoder with isolated ARM64 emulation of the eligibility and score routines for 10,560 synthetic combinations in mode 0. Both signing kinds, priorities 1/4/7/10, eight elapsed periods from 0 to 356 days, totals 0–5 and 11, every matching count and flags 0/4/8/16/32 agreed on eligibility and, where eligible, score. No executable game code or capture is part of the repository.

On the reloaded FAResult14 copy, FM showed Disappointed for both the under-19 and under-22 policies. The cached targets remained 18 and 23 with one qualifying record out of five over 356 days. Cached priorities 7 and 1 yielded 359 and 409. FM showed Not Judging on the three contract policies. Requested a new contract, saved separately as Negotiation15 and advanced from midnight to 16:00. The board declined and cited a recent deal during the meeting. My Contract showed 29 April 2028 to 30 June 2032. The probe still showed 37 rows, four duplicate keys and unchanged signing samples.

Selected Editor-Dec13 on 8 April 2028 and saved as April15 before the request. The plan had 28 rows, the report had ten. Under-18 future signings matched target 18 and priority 7 in both, with 0/3 over 323 days and a calculated base score of 84. FM showed Disappointed. The board agreed on 9 April and offered a deal on 10 April. Saved as Offer15 before entering talks. The renewal exposed contract terms only. Finalised the simulated offer unchanged. On 11 April My Contract confirmed 10 April 2028 to 30 June 2032. The same 28 rows retained their kinds, scopes, subjects, dates, values, priorities and status bytes before the offer, during negotiation, immediately after agreement and the next day. This renewal did not negotiate a new vision.

### Annual vision meeting (15 December 2026)

Selected Knowledge-Dec13 (v03), 23 May 2028, Arsenal UID 602, saved as Review15. After a five-day holiday FM reported a Champions League final defeat. At midnight on 28 May the Win row still had status 0. By 14:00 the board had reported the objective failed. The only status change in the plan was this row going to 2 with an assessment date and outcome record. On 29 May before opening the meeting the same row still had status 2 while +0x3b had changed from 1 to 6. The plan had changed from 28 to 29 rows and the report from ten to 20 entries before any user proposal.

Saved the 29 May 09:00 invitation as Meeting15. Messages → Club vision and expectations meeting → Negotiate → Board Vision → Informational Objectives. Removed only Maximum one-year contracts for players over the age of 32. Undo restored the displayed row. Removed again and chose Suggest. The chair agreed. The active plan retained all 29 rows throughout draft removal, agreement, Confirm and Next. The Premier League and Champions League Don't Judge boxes remained unchecked when clicked. End Meeting removed kind 0x51 (scope 1, value 32, priority 3) and added board Premier League Win and Champions League Reach Semi Final rows. Saved this 30-row result as Removed15. All operations used FM's own UI.

Reloaded Meeting15 and confirmed the unmodified plan, using the same competition defaults. The control produced 31 rows. Comparing sorted rows by kind, scope, subject, dates, target, priority and status bytes against the removal trial left only the missing 0x51. Both competition additions were automatic. Reloaded Removed15 in the same process, then took a one-day holiday to 30 May. All 30 rows still matched. Club Vision → Actionable Objectives omitted the one-year limit but retained the minimum four-year and maximum two-year rules. The 20-entry confidence report still included the old one-year rule at 32. Report membership cannot establish that an objective exists. No full process restart between those loads.

The edit-session server at 0xf1c68 handles action 0x29 using the current proposal at session +0x10 indexed by +0x28. At 0x22c3b80 the completion path tests the manager details byte at +0x74 for values 1, 3 or 4. At 0x22c3bb0 it calls 0x25e32b8 with the selected proposal and meeting context, then calls a further service. The routine allocates and copies the plan via 0xf11bd0, replaces details +0x78, destroys the previous plan and passes the proposal and context to 0x29d7760. This explains why the meeting is a poor proxy for deleting a single active row. No handler was called directly. The annual meeting offered removal and Undo, with no arbitrary creation or individual progress override observed.

FM Lens now re-resolves the current board row before and after a write and uses expected-byte patches for single-value edits too. These checks narrow the window for replacement during an edit. They cannot make writes atomic or identify every replacement between a preview and a later apply. With the standalone writable core on Removed15, 30 May, checked that the removed policy could neither be read nor written through its original field key. Changed future signing age 18 to 19, priority 7 to 8, and Champions League kind 10 to 9, separately. Each read back, refused stale input and reverted. All twelve available fields and a separate comparison of plan rows and Champions League links matched the baseline after Undo. No persistence claim for these reverted changes.

Verified Steam ARM64 UUID, filename, date and 12 health checks on the validation copies. Passed 207 core tests, two probe tests, strict Clippy for both, rustfmt, probe and standalone core builds and diff whitespace check. Closed FM without saving the last advance. SHA-256 matched the three protected careers and ten checked test files. No native FM Lens bundle rebuild or other platform check this pass.

### Removing, adding and settling objectives (15 December 2026)

ARM64 Steam 27154886, Arsenal UID 602, disposable copies only. FM Lens now calls three of the game's own routines through the bridge (docs/recon/fm27-club-vision.md): remove an objective, add one of the five numeric policies (kinds 0x69, 0x68, 0x51, 0x52, 0x54) when the plan has none of that kind, and mark an open objective achieved or failed. Each compares the plan with what the request named, runs on a known build for the managed club only, and reads the plan again afterwards. None has an Undo. All calls below used the writable core against the running game; the plan was listed before and after every step.

Remove. On Actions15 (8 April 2028, 28 rows) removed Maximum one-year contracts (0x51). The call returned success, the plan had 27 rows with only that row gone, and Club Vision → Actionable Objectives no longer listed it. Adding 0x51 back was declined by the game and the plan was unchanged: the remove routine records the removal and the add path refuses a recorded kind.

Settle. On the same copy marked the minimum contract length (0x54) achieved and the two-year limit (0x52) failed. Only those two status bytes changed. Settling either again was refused before any call. Saved as Settled15, quit FM from its menu, relaunched through Steam and loaded Settled15: 0x51 absent, 0x54 status 1, 0x52 status 2, every other row identical. FM shows Not Judging on contract policies whatever their status. Then marked Work within wage budget (0x2c) failed and Challenge for the Premier League title (0x05) achieved. FM's panel kept the old On Course and Very Pleased until a one-day holiday to 9 April, then showed Failed and Passed. The rest of the plan matched after the day. Saved as Judged15; that copy was not reloaded after a quit.

Add. Loaded Removed15 (29 May 2028), where FM's own annual meeting had dropped 0x51: 30 rows, none of kind 0x51. Added 0x51 with value 34 and priority 5. Exactly one new row appeared (board scope, open, start date copied from the plan's own policy used as the template). FM listed "Maximum one-year contracts for players over the age of 34", Preferred, Not Judging. Saved as Added15, quit, relaunched through Steam and loaded it: 31 rows identical to before the quit and the row shown in FM. A one-day holiday to 30 May left the plan identical.

Limits. A settled objective cannot be reopened. A kind removed in FM Lens cannot be added again in that career. Only the five numeric policies can be added. The board's judgement (Pleased, Disappointed and so on) is computed by FM and has no stored value. Only the club you manage has a plan. Intel and Windows have no addresses for these routines and the actions stay off there.

App. The Apple Silicon debug bundle, connected to Judged15 (9 April 2028): Club vision showed a Change list on each open objective and Add objective under the policies. Change, Remove on First-team signings asked "Remove: First-team signings under. This can't be undone." and Confirm removed the row; Change, Failed on the UEFA Champions League goal did the same and FM's panel showed Failed. Changes listed both with no Undo, and the plan differed from before by that row and that status byte only. Those two edits were not saved. On Removed15, Add objective offered only One-year contracts over age, the one policy the plan lacked; choosing it added one 0x51 row (value 34, priority 5), shown in the profile at once, and was not saved. After loading the other copy the earlier changes read Earlier game. Cancel on the confirm line was checked on sample data in a browser. The first build offered every policy without an open row and the game declined the ones with a settled row, so the list now comes from the plan itself. A policy removed through FM Lens is still offered, and the game's refusal shows as "FM can't take that objective here."

Settled objectives stay listed (15 December, build 27154886, Apple Silicon). Marking an objective achieved or failed made it leave Club vision, because the listing only accepted open rows. On FM-Lens-Sponsor-Saved15, Future signings under (0x69) marked achieved in the app read status 1 at +0x39 and a real date at +0x2e where an open row has the unset date, so the Settle note above, that only the status bytes changed, missed that stamp. The listing now reads a settled row as it was when open and carries its outcome: the debug bundle showed "18 Achieved" in view state and no inputs on that row in edit state, with the four open policies unchanged. Its menu, which should offer Remove only, was not opened natively. Edits still take open rows only. No value was changed and nothing was saved. Not run: Rosetta, Windows.

SHA-256 of the main career, (v02), (v03) and the earlier test files matched the hashes taken before the run. Removed15 on disk was not overwritten. Passed the workspace tests, strict workspace Clippy, rustfmt, the app tests, the debug bundle build and a browser check on sample data. Not run: Rosetta, Windows, relay tests, a quit and reload of Judged15.

## Club debts on Apple Silicon (15 December 2026)

Debug build of this branch, Steam build 27154886 (27.2.0), native ARM64, on the
disposable copy FM-Lens-Debt-Dec15 dated 8 April 2028. Layout and reader are in
[recon/fm27-club-debts.md](recon/fm27-club-debts.md).

1. `fmlens-probe club 602` listed one debt: bank loan, £177,411,740 borrowed,
   £811,947 a month (£220,575 interest), 8 June 2027 to 1 June 2052. FM's
   Debts And Loans page for Arsenal showed the same loan.
2. In FM Lens open Arsenal, Overview, Debts. Monthly payment 811,947 to
   900,000: logged in Changes, and the probe read £900,000.
3. Interest a month 950,000 was refused (above the monthly payment). Nothing
   was written.
4. Monthly payment 900,000 to 950,000, then Undo of the older change: refused,
   FM has changed this since. Undo of the newer change restored £900,000.
5. Borrowed to 150,000,000, Interest a month to 300,000 and Ends to
   1 June 2040: each logged, and the probe read all three.

In FM, month end and reload, the same day, with the debug bundle of the branch
rebased on main:

6. Baseline on FM's Debts And Loans page: Original £177M 08/06/2027, Remaining
   £173M (£64.84M interest), Payable £811K, Until 01/06/2052, Net Debt
   £308,577,177.
7. In FM Lens: Monthly payment to 900,000, Interest a month 950,000 refused,
   Interest a month to 300,000, Borrowed to 150,000,000, Ends to 1 June 2040.
   Changes listed four rows with Undo. The probe read £150,000,000, £900,000
   a month (£300,000 interest), 8 June 2027 to 1 June 2040.
8. FM's page, reopened: £150M 08/06/2027, Remaining £88.2M (£44.1M interest),
   Payable £900K, Until 01/06/2040, Net Debt £263,465,437.
9. A 25-day holiday to 3 May 2028. The probe read the same loan. FM's
   Expenditure breakdown showed Loan Repayments and Interest £900,000 this
   month and £811,947 last month, so FM charged the edited payment. FM's
   Remaining still read £88.2M (£44.1M) after that payment; how FM derives it
   is not established.
10. Save Game As FM-Lens-Debt-Saved15, Quit Game and Exit, process gone,
    relaunch through Steam, load FM-Lens-Debt-Saved15 (the probe's save name
    agreed). The probe read the same edited loan, and FM's page showed £150M
    08/06/2027, £88.2M (£44.1M), £900K, 01/06/2040.

Not done: Undo and the stale Undo were not repeated in the second run. FM
shows Finances only for your own club, so no other club's debts were compared
with FM. Kinds other than a bank loan, the Intel half under Rosetta and
Windows were not checked; debts are not mapped there. SHA-256 of the main
career, (v02), (v03) and the earlier test files matched the hashes taken
before the run. Passed the app tests, the workspace tests, strict workspace
and app Clippy, rustfmt, the no-default-features memory test and the debug
bundle build. Relay tests were not run.

## Club sponsorship edits on Apple Silicon (15 December 2026)

Debug build of this branch, Steam build 27154886 (27.2.0), native ARM64, on the
disposable copy FM-Lens-Sponsor-Dec15 dated 3 May 2028. The records are the
ones read in [Club sponsorships, 13 December 2026](#club-sponsorships-13-december-2026).

1. Load FM-Lens-Sponsor-Dec15 from FM's Load Game dialog (the probe's save
   name agreed). `fmlens-probe club 602` listed eight deals; the General deal
   read £666,540 a season, £1,999,620 in total, until 1 July 2030. FM's
   Sponsorship page showed General £666K, 1/7/2030, 3 Years, £1.99M and a
   total of £158,669,426.
2. In FM Lens open Arsenal, Overview, Sponsorships. Club membership shows its
   values without inputs; the other deals are editable.
3. General, Per season 2,500,000 was refused (above the total). Nothing was
   written and the field went back.
4. General: Per season to 700,000, Total to 2,800,000, Expires to 30 June
   2031. Each was logged in Changes and the probe read all three. FM's page,
   reopened without Continue: General £700K, 30/6/2031, 4 Years, £2.8M.
5. Stadium, Per season 4,000,000 to 5,000,000, then to 6,000,000. Undo of the
   older change was refused, FM has changed this since. Undo of the newer
   change restored 5,000,000 and Undo of the older then restored 4,000,000.
6. A 30-day holiday to 2 June 2028. FM renewed the Main kit, Stadium and
   Continental competition deals and reordered the list, so General moved
   from position 6 to 7 with its edited values intact. FM's new season
   sponsorship income, £166,925,623, is the sum of the six sponsor deals
   including the edited £700,000. FM's page showed the same total and General
   £700K, 30/6/2031, 4 Years, £2.8M. The profile followed the new order.
7. Undo of the expiry change, made before the reorder, restored 1 July 2030
   on the General deal at its new position. Expires was then set to 30 June
   2031 again from the profile.
8. Save Game As FM-Lens-Sponsor-Saved15, Quit Game and Exit, process gone,
   relaunch through Steam, load FM-Lens-Sponsor-Saved15 (the probe's save name
   agreed). The probe read General £700,000 a season, £2,800,000 in total,
   until 30 June 2031, and FM's page showed £700K, 30/6/2031, 4 Years, £2.8M.

A deal is found by its position in the club's list and the value it held, so
an edit aimed at a position FM has since given to a deal with another value
is refused; two deals with the same value are not told apart. Undo goes by
the stored record and its bytes. Changes rows read Per season,
Total and Expires and do not name the deal. Not done: a deal reaching its
edited expiry, FM's renewal of an edited deal, relegation clauses, kinds
other than General and Stadium, any club but Arsenal, the Intel half under
Rosetta and Windows; sponsorship edits are not mapped there. Club membership
is not editable. SHA-256 of the main career, (v02) and (v03) matched the
hashes taken before the run. Passed the app tests, the workspace tests, strict
workspace and app Clippy, rustfmt, the no-default-features memory test and
the debug bundle build. Relay tests were not run.

## Club sponsorships added and removed on Apple Silicon (15 December 2026)

Debug build of this branch, Steam build 27154886 (27.2.0), native ARM64, with
the bridge rebuilt for the two new calls, on the disposable copy
FM-Lens-Sponsor-Saved15 dated 2 June 2028. The routines are described in
[recon/fm27-sponsorships.md](recon/fm27-sponsorships.md).

1. Load FM-Lens-Sponsor-Saved15 from FM's Load Game dialog (the probe's save
   name agreed). `fmlens-probe club 602` listed eight deals, the smallest a
   General deal of £700,000 a season.
2. In FM Lens open Arsenal, Edit, Sponsorships, Add sponsorship, General. The
   probe read a ninth deal: kind 4, £1,000,000 a season, £3,000,000 in total,
   until 30 June 2031. About 20 seconds later FM had sorted its list by
   amount, so the new deal sat above the £700,000 one. A first build that
   went by list position refused Remove at that point (FM has changed this
   since); deals are now numbered by record and shown largest first.
3. Add sponsorship, Shirt sleeve: the probe read kind 19, £1,000,000 and
   £3,000,000. After FM's re-sort, Remove on that deal took it out again.
4. Changes listed Shirt sleeve Added and Removed. Undo of Added was refused
   while the deal was gone. Undo of Removed put it back, and Undo of Added
   then removed it; the probe agreed after each.
5. FM's Club, Finances, Sponsorship page showed General £1M, 30/6/2031,
   3 Years, £3M among nine rows.
6. Save Game As FM-Lens-Sponsor-Added15, Quit Game and Exit, process gone,
   relaunch through Steam, load FM-Lens-Sponsor-Added15 (the probe's save name
   agreed). The probe and FM's page both still showed the added General deal.
7. In FM Lens on the reloaded copy, the added deal's Per season was set to
   1,500,000 (the probe agreed), then Remove. The probe listed eight deals
   and FM's page, reopened, no longer showed it.

A new deal starts today at £1,000,000 a season for three seasons, ending on
30 June; its terms are then edited like any other deal. Main kit, Stadium,
General, Shirt sleeve and Kit manufacturer can be added. Not done: Continue
after an add or a remove, FM booking an added deal's income, an added deal
reaching its expiry or renewal, a removal saved and reloaded, adding Main
kit, Stadium or Kit manufacturer, any club but Arsenal, the Intel half under
Rosetta and Windows; neither action is offered there. Club membership cannot
be removed. SHA-256 of the main career, (v02) and (v03) matched the hashes
taken before the run.

## Club benefactor on Apple Silicon (15 December 2026)

Debug build of this branch, Steam build 27154886 (27.2.0), native ARM64, on
the disposable copy FM-Lens-Sponsor-Added15 dated 2 June 2028. The byte is
described in [recon/fm27-club-benefactor.md](recon/fm27-club-benefactor.md).
FM has no screen that shows a club's benefactor kind, so every reading below
is the probe's.

1. `fmlens-probe save-name` agreed with the loaded copy. `fmlens-probe club
   602` read benefactor 1 (foreground) for Arsenal.
2. In FM Lens open Arsenal, Edit, Club info, Benefactor, Background, Apply.
   The probe read 2. Changes listed Foreground to Background.
3. Undo in Changes: the probe read 1 again.
4. Benefactor, Underwriter, Apply: the probe read 3.
5. Save Game As FM-Lens-Benefactor-Dec15, Quit Game and Exit, process gone,
   relaunch through Steam, load FM-Lens-Benefactor-Dec15 from the Load Game
   dialog (the probe's save name agreed). The probe still read 3.

Not done: Continue or a season end after a change, so no effect on budgets,
losses or the funding news is observed; None and a club holding the unnamed
value 4; any club but Arsenal; the Intel half under Rosetta; Windows, where
the field is not placed. SHA-256 of the main career, (v02) and (v03) matched
the hashes taken before the run.

## Ground moves and affiliations on Apple Silicon (16 December 2026)

Debug build of this branch, Steam build 27314995 (27.2.1), native ARM64, on
the disposable copy FM-Lens-Grounds-Dec15 dated 2 June 2028, made from
FM-Lens-27314995-Mac-arm64. The routines are described in
[recon/fm27-ground-moves.md](recon/fm27-ground-moves.md) and
[recon/fm27-club-links.md](recon/fm27-club-links.md).

1. In FM Lens open Brentford (ID 617), Edit, Stadium, Move to another club's
   ground, Fulham. FM Lens showed Craven Cottage, 29,600, owner Fulham. FM
   posted "Brentford complete relocation" and Brentford's page showed Stadium
   Craven Cottage.
2. Undo in Changes. FM Lens and FM showed Gtech Community Stadium again
   (16,043, can grow to 25,000). The news item stays.
3. Affiliated clubs, add Woking with Brentford as the senior club. Set the
   annual fee from 0 to £25,000 and first option to Yes. FM's Affiliates page
   listed four clubs, Woking from 2/6/2028 with the £25K fee, loan and first
   option lines.
4. Remove Woking: three clubs in FM Lens and FM. Undo in Changes: four again
   in both, with the same terms.
5. Move Brentford to Fulham's ground again. Save Game in FM, quit, process
   gone, relaunch through Steam, load FM-Lens-Grounds-Dec15 from the Load Game
   dialog. FM showed Stadium Craven Cottage and the four affiliates with
   Woking's terms. FM Lens after reconnecting showed the same, with an empty
   Changes list.
6. After the move in step 1 the capacity inputs kept the old ground's numbers
   until Done and Reload. With that fixed and the app rebuilt, a move to
   Chelsea's ground showed Stamford Bridge 40,343 / 40,343 / 40,343 / 55,000
   in the inputs at once; it was undone and not saved.

Not done: stale-value refusal; rent and finance inspection; Continue or a
match after a move; undo of an added affiliation or of a fee or first option
edit; an end date edit; adding with the club as the feeder; any club but
Brentford; build 27154886; the Intel half under Rosetta; Windows, where the
ground move is placed but unrun and affiliations are not placed. SHA-256 of
the main career and of the source test career matched the hashes taken before
the run.

## Club vision, objectives and sponsorships on Windows (16 December 2026)

Release build of this branch on the Windows test machine (Windows Server
2022), Steam build 27314995 (27.2.1), on the disposable copy
FM-Lens-27314995-Windows dated 19 July 2028, Arsenal (UID 602). How the
Windows values were placed is in
[recon/fm27-windows-club-vision.md](recon/fm27-windows-club-vision.md).
Readings are `fmlens-probe club 602` unless FM is named.

1. Read: the policies, competition goals and priorities FM Lens lists matched
   FM's Club Vision screen (5-Year Plan and Culture). The profile also showed
   the bank loan (borrowed, monthly payment, interest, 8 June 2027 to 1 June
   2052), eight sponsorships, the first-team staff places and benefactor 1.
2. Add sponsorship, Main kit: a ninth deal read back (type 1, 1,000,000 a
   season, until 30 June 2031). Remove on it, and on the deal in the middle
   of the list (Other): each left the list without it and FM kept responding.
   Windows has no removal routine, so FM Lens takes the deal out of the list
   and calls the game's routine that frees it.
3. Undo of both removals and of the add, from Changes: the list sorted equal
   to the eight deals the run began with.
4. Change, Remove on Minimum first-team deal (years), Confirm: the board
   target and its objective were gone.
5. Add objective, First-team signings under: board target 0x68 with value 23
   and an objective of importance 5 read back. FM's Club Vision, Culture tab
   listed Sign players under the age of 23 for the first team, Preferred.
6. Two-year contracts over age 30 to 31, Apply: read 31. Undo in Changes:
   read 30.
7. Change, Achieved on Carabao Cup, Confirm: the probe listed it as settled
   (achieved) and FM Lens showed Achieved. FM's screen still showed Reserving
   Judgement the same day, as on macOS, where FM shows the outcome from the
   next day.

Not done: saving the copy, a quit and reload, or Continue after any of
these; Failed; a priority or goal change; a sponsorship amount or date, a
debt, the benefactor or a staff place edited; the first-team staff places
and the stage-competition fields compared with FM; any club but Arsenal;
Windows build 27154886, whose values are matched in the game file and not
run; the Intel profiles. The objective added in step 5 showed its value and
priority as text, without inputs, in FM Lens. The user's main career is not
on this machine.

## Game Pass 0.9.2701.0 profile (17 December 2026)

- Ported from the upstream editor's profile at commit 5a27479a (15 December, FM 27.2.1 on Game Pass). Upstream's probe passed its 12 checks on a save of 9 October 2033.
- Only the plugin's size and link time differ from 0.9.2667.0; the arrays, the date, the retirement manager and the corporate byte are where that build keeps them. No function is traced, so game actions stay off there.
- Not run against a game here: FM Lens has no Game Pass copy. Checks run: `cargo fmt --all --check`, `cargo test --locked -p fmlens-core`, Clippy on fmlens-core.
- Seen while comparing with upstream: upstream keeps corporate facilities at 0x8AD on Steam builds 26620374 and later and on Epic 27.1.0, where FM Lens had 0x8AA. Settled the same day, in the entry below.

## Corporate facilities offset (17 December 2026)

- What was wrong: on Steam builds 26620374 and later and on Epic 27.1.0, FM Lens read and edited a club's corporate facilities at 0x8AA of the finance record. The value is at 0x8AD, where the upstream editor has it. All 13 profiles now set 0x8AD.
- How it was checked: Windows test box, FM 27.2.1 (build 27314995), the disposable copy `FM-Lens-27314995-Windows` (Arsenal, 19 July 2028). `fmlens-probe` read both bytes for the 48 English clubs with a full finance record, and FM's Facilities screen was read for six of them. Nothing was edited or saved.
- FM's Corporate label against the two bytes (0x8AA, 0x8AD): Tottenham Hotspur Excellent (17, 20), Liverpool Excellent (19, 16), Bolton Wanderers Good (12, 15), Burnley Average (13, 11), Sheffield Wednesday Adequate (11, 6), Plymouth Argyle Adequate (10, 6). The labels rise with 0x8AD and not with 0x8AA, which puts Bolton (Good) below Burnley (Average).
- The byte at 0x8AA runs close to academy coaching and 0x8AB close to youth recruitment (Arsenal 20 and 15, Manchester City 19 and 20). What they are is not established. A corporate facilities edit made with an earlier FM Lens on these builds changed the byte at 0x8AA.
- Not checked: the macOS builds against FM (they take the same offset, as the record has the same shape there and upstream reads 0x8AD on them), builds 26620374, 26797085 and 27154886 on any platform, Epic, and an edit of the corrected field in the app.
- After the fix: a probe rebuilt on the Windows box with the corrected profile read corporate facilities as 20 (Tottenham Hotspur), 16 (Liverpool), 15 (Bolton Wanderers), 11 (Burnley), 6 (Sheffield Wednesday) and 6 (Plymouth Argyle), in step with FM's labels.
- Checks run: `cargo fmt --all --check`, `cargo test --locked -p fmlens-core`, Clippy on fmlens-core.

## Monthly loan fees on Apple Silicon (16 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16 dated 2 June 2028,
made from FM-Lens-27314995-Mac-arm64. The two fields are the loan record's
monthly fee when playing (+0xCC) and when unused (+0xD0), described in
[recon/fm27-contracts.md](recon/fm27-contracts.md).

1. Andre Harriman-Annous (ID 2000407507), Arsenal, on loan at Huddersfield
   Town from 6 July 2027 to 29 June 2028. FM Lens showed both monthly fees as
   £1,614.
2. Edit, Contract, Loan: playing fee 1,614 to 5,000 and unused fee 1,614 to
   3,000. FM Lens applied two changes and read back £5,000 and £3,000.
3. Undo of the unused fee in Changes. FM Lens showed £1,614 again.
4. FM, player, Contract, Loan Club: Monthly playing fee £5K, Unused Monthly
   Fee £1.6K.
5. Saved over the copy, quit FM (process exited), relaunched through Steam and
   loaded FM-Lens-Loans-Dec16 by name. FM Lens, reconnected, listed the old
   change as Earlier game with no Undo and showed £5,000 and £1,614. FM's Loan
   Club tab showed £5K and £1.6K.

The main career's SHA-256 was the same before and after.

Not run: a refusal after the game changed a fee, a month end to see the fee
paid (the loan ends on 29 June 2028), Intel under Rosetta and Windows. The
fields are in both shared layouts, so Intel and Windows builds offer the edit
unchecked. Checks that ran for the commit: `cargo fmt --all --check`,
`cargo test --locked -p fmlens-core` (217 passed), the app type-check and
`npm test --prefix app`.

## Loan rules and future fee on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16 dated 2 June 2028.
The fields are the five loan rules in the record's rules word and the future
fee with its condition, described in section 3.3 of
[recon/fm27-contracts.md](recon/fm27-contracts.md).

Rules, on Andre Harriman-Annous (ID 2000407507), Arsenal, on loan at
Huddersfield Town:

1. Before: FM Lens showed recall No, cups Yes, facing the parent club No, its
   B team No, early termination barred No. FM's Loan Clauses listed only "Can
   play in cup matches".
2. Recall and facing the parent club set to Yes. FM Lens read both back. FM,
   after leaving the page and finding the player again, listed "Can be
   recalled", "Can play against own team" and "Can play in cup matches".
3. B team and early termination barred set to Yes. FM added "Loan cannot be
   terminated" and "Can play against parent club's B team".
4. Undo of early termination barred in Changes. FM Lens showed No again.

Future fee, on Cristhian Mosquera (ID 2000030816), Arsenal, on loan with an
optional future fee of £50,747,118:

5. Fee set to 40,000,000 and condition to Mandatory. FM Lens read both back.
   FM's Loan Options showed "Mandatory Future Fee £40M".
6. Undo of the fee in Changes: £50,747,118 again, the condition still
   Mandatory. A fee typed above the limit was marked invalid and Apply stayed
   off. Fee set to 45,000,000 and read back.
7. Saved over the copy, quit FM (process exited), relaunched through Steam
   and loaded FM-Lens-Loans-Dec16 by name. FM showed "Mandatory Future Fee
   £45M" for Mosquera, and for Harriman-Annous the recall, own team, cup and
   B-team clauses without "Loan cannot be terminated". FM Lens, reconnected,
   read the same: recall, cups, parent club and B team Yes, early termination
   barred No.

The main career's SHA-256 was the same before and after.

Before this, FM Lens showed recall, cups and facing the parent club only on
Windows. The macOS layouts now read them from the same rules word, which is
what step 1 compares with FM.

A read of all 31,785 players in this copy (`fmlens-probe fields --stats
player`) found 701 loans and 194 with a mandatory or optional fee; every fee
and condition read was in range.

Not run: the cup rule toggled, a refusal after the game changed a value, a
recall or a purchase at the loan's end to see the game act on the edit, Intel
under Rosetta and Windows. The fields are in both shared layouts, so Intel
and Windows builds offer the edits unchecked.

## Offers and interested clubs on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16 dated 2 June 2028.
Read-only: nothing was written. The records are described in
[recon/fm27-bids-interest.md](recon/fm27-bids-interest.md).

A player's profile lists the offers in for him (club, kind, value, the day
it was made) and the clubs interested in him, under Contract. Each was
compared with the Offers, Active Interest and Rumoured Interest tabs of FM's
Transfer Status page:

| Player | FM Lens | FM |
| --- | --- | --- |
| Andrian Kraev, Hapoel Tel-Aviv | Hapoel Be'er-Sheva, Transfer, £674,512+, 31 May 2028 | Hapoel Be'er-Sheva, Transfer, £675K+, 31/05/2028 |
| Eddy Doué, Al Qadsiah | Middlesbrough, Transfer, £3,139,345+, 1 Jun 2028; interested: AFC Bournemouth | Middlesbrough, Transfer, £3.1M+, 01/06/2028; rumoured interest: Bournemouth |
| Jakov Medić, Norwich City | N.E.C. Nijmegen and sc Heerenveen, Transfer, £0, 30 May 2028 | sc Heerenveen and N.E.C., Transfer, £0, 30/05/2028 |
| Djené, Getafe | interested: Abha (probe read) | rumoured interest: Abha |

The value is the fee up front plus the instalments, with a plus when the
offer carries fees due on a condition, which is how FM's Value column reads.

`fmlens-probe bids` over all 31,785 players: every offer list and interest
list read, 1,380 players with interested clubs, 2,136 clubs in all, each
resolved to a club. An offer agreed for a later day stays under Future
transfer and is left out of Offers; a club with an offer in is left out of
the interested clubs, as in FM.

The main career's SHA-256 was the same before and after.

Not established: whether a club's interest is active or rumoured (the app
shows one list), a loan, trial or enquiry offer compared with FM, an offer
from or for your own club, the lists after Continue, Intel under Rosetta and
Windows. The Windows layout does not place these records, so the lists are
empty there. Withdrawing or rejecting an offer and adding or removing
interest are not built.

## Withdraw offers on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16 dated 2 June 2028.
The action runs the game's own routine for a player's offers
([recon/fm27-bids-interest.md](recon/fm27-bids-interest.md)); it has no
Undo.

Jakov Medić (UID 24055490, Norwich City) had two transfer offers in, 698
from N.E.C. Nijmegen and 699 from sc Heerenveen, both live (status 8).

1. His Actions menu showed Withdraw offers. The dialog named both clubs and
   said it can't be undone.
2. After confirming, `fmlens-probe bids 24055490` read both offers as
   finished (status 16). Andrian Kraev's offer 702 and offer 700 on another
   player were still live.
3. Changes listed two Offer rows, sc Heerenveen and N.E.C. Nijmegen, each
   to a hyphen, with no Undo.
4. FM's Transfer Status page for Medić showed Offers (0), No Data Available.
5. James Maddison, whose move is agreed for a later day, showed Cancel
   transfer and no Withdraw offers.
6. Saved in FM, quit FM, relaunched through Steam, confirmed the filename
   FM-Lens-Loans-Dec16 in Load Game and loaded it. FM still showed Offers
   (0) for Medić and the probe still read 698 and 699 as finished.

The main career's SHA-256 was the same before and after.

Checks: `cargo fmt --all --check`, workspace Clippy, `cargo test --locked
--workspace` (313 passed), the `fmlens-mem` no-default-features test, app
Clippy, `npm test --prefix app` and the Tauri debug bundle.

Not established: a loan, trial or enquiry offer, an offer from or for your
own club, the clubs' and player's reactions after Continue, Intel under
Rosetta and Windows. The Windows layout places the two lists from reading
the binary (0x30 further from the person block than on macOS), unread from
a running game. One offer cannot be withdrawn alone, and rejecting an offer and
adding or removing interest are not built.

## Release clause expiry and more clause kinds on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16. A release
clause's condition is its expiry, counted in days from the contract's start
([recon/fm27-contracts.md](recon/fm27-contracts.md), 1.2). The add row now
offers fifteen clause kinds.

Declan Rice (UID 28106491, Arsenal), contract from 28/7/2026 to 30/6/2030,
had three clauses: a yearly wage drop, an appearance fee of £68,998 and an
unused substitute fee of £17,249.

1. The clause dialog said there was no room for another clause and showed
   no add row.
2. Removed the unused substitute fee. The add row appeared with a kind
   picker.
3. Added a minimum fee release clause of £90,000,000.
   `fmlens-probe clauses 28106491` read kind 0, amount 90000000, condition
   0xffff.
4. Set its expiry to 1 Feb 2029. The probe read condition 0x0397 (919
   days). FM's Contract page showed Minimum Fee Release Clause £90M, Expires
   on 1/2/2029, and no unused substitute fee.
5. Undo of the earlier add, with the expiry since changed, was refused: "FM
   has changed this since. Press Reload and try again."
6. Undo of the expiry change put the condition back to 0xffff.
7. Set the expiry to 15 Mar 2029 (0x03c1, 961 days). Saved in FM, quit FM,
   relaunched through Steam, confirmed the filename FM-Lens-Loans-Dec16 in
   Load Game and loaded it. FM showed £90M, Expires on 15/3/2029, and the
   probe read the wage drop, the appearance fee and kind 0 with 90000000
   and 0x03c1.

The main career's SHA-256 was the same before and after.

A census on the copy found no contract with kinds 56 or 57, and none of
30,785 clause lists with room for another entry.

Checks: `cargo fmt --all --check`, workspace Clippy, `cargo test --locked
--workspace` (316 passed), the `fmlens-mem` no-default-features test, app
Clippy, `npm test --prefix app` (222 passed) and the Tauri debug bundle.

Not established: adding any kind but the minimum fee release clause, an
expiry on the other release clause kinds, whether FM honours the expiry
after Continue, kinds 56 and 57 on a save that has them, Intel under
Rosetta and Windows. Competition and award bonus amounts and conditions
are still read-only.

## Contract bonus amounts on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16. The clause dialog
now lists a contract's competition and award bonuses under its clauses,
each with an amount and Save. Only the amount is written
([recon/fm27-contracts.md](recon/fm27-contracts.md)); a bonus cannot be
added, removed or given another condition.

Declan Rice (UID 28106491, Arsenal) had a Champions League win bonus of
£850,975 and World Footballer of the Year and World Golden Ball bonuses of
£821,180 each.

1. Set the Champions League bonus to 900,000 and the Golden Ball bonus to
   750,000. `fmlens-probe clauses 28106491` read the competition entry's
   amount as 0xdbba0 and the second award bonus as 750000; the first award
   bonus was unchanged.
2. Set the Champions League bonus to 910,000 and the World Footballer
   bonus to 700,000. Changes listed four Contract bonus rows.
3. Undo of the Golden Ball change put it back to 821,180.
4. Undo of the first Champions League change, with the amount since
   changed again, was refused: "FM has changed this since. Press Reload
   and try again."
5. FM's Contract page showed Winning the UEFA Champions League £900K (it
   had shown £850K; FM rounds these to £25K), World Footballer of the Year
   £700K and World Golden Ball £825K.
6. Saved in FM, quit FM, relaunched through Steam, confirmed the filename
   FM-Lens-Loans-Dec16 in Load Game and loaded it. The probe read 0xde2b0
   (910,000), 700000 and 821180, and FM's Contract page showed £900K,
   £700K and £825K.

The main career's SHA-256 was the same before and after.

Checks: `cargo fmt --all --check`, workspace Clippy, `cargo test --locked
--workspace` (316 passed), the `fmlens-mem` no-default-features test, app
Clippy, `npm test --prefix app` (223 passed) and the Tauri debug bundle.

Not established: whether FM pays the edited amount when the bonus falls
due, a bonus's condition, adding or removing a bonus, Intel under Rosetta
and Windows.

## Interested clubs added and removed on Apple Silicon (17 December 2026)

Debug build of branch Iamdejman/loan-terms, Steam build 27314995 (27.2.1),
native ARM64, on the disposable copy FM-Lens-Loans-Dec16 dated 2 June 2028,
with the bridge of that build installed. With Edit on, a player's
Interested clubs list has Add club and a Remove beside each club. Both run
the game's own routines
([recon/fm27-bids-interest.md](recon/fm27-bids-interest.md)) and have Undo.

Declan Rice (UID 28106491, Arsenal) had no interested club. Djéné Dakonam
(UID 211232, Getafe) had one of FM's own, Abha.

1. Rice: Add club, Liverpool. FM Lens listed Liverpool and Changes showed
   Interested clubs, a hyphen to Liverpool. `fmlens-probe bids 28106491`
   read interest from Liverpool. FM's Transfer Status page showed Rumoured
   Interest (1): Liverpool, Premier League, Transfer, reason Unknown, at
   once and without Continue.
2. Undo of that row: the probe read no interested club.
3. Added Liverpool and Chelsea, then Remove on Liverpool: Chelsea only.
   Undo of the older add row, with Liverpool already gone, was refused: FM
   has changed this since. Undo of the removal: the probe read Chelsea and
   Liverpool and FM showed Rumoured Interest (2).
4. Djéné: added Sevilla beside Abha, removed Abha, undid the removal. FM
   showed Rumoured Interest (2) with Abha's own reason still there. Removed
   Abha again: FM showed Rumoured Interest (1), Sevilla.
5. Saved in FM, quit FM, relaunched through Steam, confirmed the filename
   FM-Lens-Loans-Dec16 in Load Game and loaded it. The probe, FM's Transfer
   Status page and FM Lens all showed Chelsea and Liverpool for Rice and
   Sevilla alone for Djéné.
6. The club search lists the clubs of the player's own side of the game
   first: for Rice, Sevilla, Sevilla B and the other men's clubs came before
   Sevilla Women.

The main career's SHA-256 was the same before and after.

Checks: `cargo fmt --all --check`, workspace Clippy, `cargo test --locked
--workspace`, the `fmlens-mem` no-default-features test, app Clippy,
`npm test --prefix app` (223 passed), `npm run build --prefix app` and the
Tauri debug bundle.

Not established: what an added club does after Continue (an offer, a
scouting report, the interest lapsing), a player whose club is yours being
told of it, Active rather than Rumoured interest (an added club is always
Rumoured, with reason Unknown), Intel under Rosetta and Windows. The
Windows remove address is inferred from the add beside it and unrun. The
refusals for the player's own club and a club already listed are covered by
code only, since the search leaves those clubs out.

## Award prestige and eligibility on Apple Silicon (17 December 2026)

Build 27314995, native ARM64, the debug FM Lens bundle, on FM-Lens-Loans-Dec16
(a copy; 2 June 2028). Four award fields are plain stores in the award record:
prestige (0 to 20), minimum and maximum age (0 means none) and minimum games
as a percent of the competition's matches. Only an award the game gives in
the loaded save can be edited: 223 of the 3,902 here. The awards were the
French Youth Invitational's, whose period ran 27 May to 10 June 2028.

1. Baseline, no edits: a ten-day holiday to 12 June, then quit without
   saving and restored the copy file. FM's award page gave Best Player 2028
   to players aged 18, 20 and 19 (first to third) and Best Goalkeeper to 16,
   19 and 16.
2. Reloaded the copy. Health passed 13 of 13, awards 3,902 of 3,902. Both
   awards read prestige 4, no age limits, minimum games 66.
3. Best Goalkeeper (ID 208974): prestige 4 to 5 and minimum age none to 18.
   The probe read 5 and 18. A maximum age of 17 beside the minimum of 18 was
   refused: the youngest age is above the oldest.
4. Best Player (ID 85092570): prestige 4 to 6 and maximum age none to 17,
   read back. Prestige 6 to 7, then Undo on the older 4 to 6 change was
   refused (changed again after this); Undo on 6 to 7 restored 6.
5. An award the game does not give here (Vietnamese Golden Ball) showed no
   Edit.
6. Save Game As FM-Lens-Awards-Dec17, quit FM, relaunched through Steam,
   confirmed that filename in Load Game and loaded it. The probe read
   prestige 6 and maximum age 17, and prestige 5 and minimum age 18.
7. The same ten-day holiday to 12 June. FM's award page gave Best Player
   2028 to players aged 17, 16 and 16, and Best Goalkeeper to 19, 18 and 19.
8. After the restart the earlier changes showed Earlier game with no Undo.
   Best Goalkeeper minimum games 66 to 50 read back and Undo restored 66.

The main career's SHA-256 was the same before and after.

Checks: `cargo fmt --all --check`, workspace Clippy, `cargo test --locked
--workspace`, the `fmlens-mem` no-default-features test, app Clippy,
`npm test --prefix app` (223 passed), `npm run build --prefix app` and the
Tauri debug bundle.

Not established: the two holidays played different matches, so the placings
compare age limits and not the same performances. Minimum games and prestige
have readback and, for prestige, a reload; neither was seen changing who
wins or how FM ranks the award. A monthly, yearly or staff award, Intel
under Rosetta and Windows. The pointer that says the game gives an award is
unrun on Intel and Windows; an edit is refused there if it does not check
out. The refusal for an award the game does not give is covered by code
only, since the profile hides Edit.

## Competition match rules and single offers, not yet run in a game (18 December 2026)

Run on Apple Silicon on 22 December: see Competition rules, single offers and
bonus conditions on Apple Silicon.

Branch Iamdejman/loan-terms, build 27314995 profiles. This is code and local
checks only. No part of it has run against a game, on any platform, so none
of it may merge or ship until the run below is done.

What was built:

- Competition profile, three fields: `substitutions`, `var` and `goal_line`.
  VAR and goal-line technology are the kind byte of the two technology
  records the competition points at (VAR 1 to 3 in use and 4 none; goal-line
  100 on and 5 off), a plain guarded write. Substitutions writes the
  competition's own rule byte and then runs the game's routine that gives
  every match still to play that rule (-1 puts each stage's own rule back);
  if the routine does not run, the byte is written back. The 54 rules offered
  are the ones whose numbers were decoded from the ARM64 binary's rule
  tables: 38 plain and 16 with three stoppages.
- One offer: Withdraw and Reject on each live transfer or loan offer in a
  player's Offers group, through the routines FM runs for each, holding a
  reference to the offer as Cancel transfer does. No Undo. An agreed move is
  refused, as are other offer kinds.

Checks: `cargo fmt --all --check`, `cargo clippy --locked -p fmlens-core
--all-targets -- -D warnings`, `cargo test --locked -p fmlens-core`,
`npx tsc --noEmit` and `npm test --prefix app` (223 passed).

To run on a disposable copy before this is enabled anywhere:

1. VAR and goal-line: set each on a league, compare FM's Rules page, play a
   match, save, quit, reload. Name VAR kinds 1, 2 and 3 from FM's screen;
   the app shows them as Yes (1) to Yes (3) until then.
2. Substitutions: pick a rule on a league and on a cup, compare the Rules
   page and the bench size and substitutions FM allows in the next match,
   undo, then Default. Save, quit, reload.
3. Withdraw one of two offers for a player and reject the other; compare
   FM's Transfer Status page and the news each side gets, Continue a day,
   save, quit, reload. Try a loan offer and an offer made by your own club.
4. The same on Intel under Rosetta and on Windows: every address there comes
   from reading the binaries.

Not built: a competition's level. A bonus's condition, the day of clause
kinds 58 and 59 and the youth candidate mark were built the same day, also
without a game: see the next section.

## Bonus conditions, youth candidates and dated clauses, not yet run in a game (18 December 2026)

Run on Apple Silicon on 22 December: see Competition rules, single offers and
bonus conditions on Apple Silicon.

Same branch and profiles, built on request before any game run. Code and
local checks only: nothing here has run against a game on any platform, so
none of it may merge or ship until the run below is done.

What was built:

- A competition bonus's condition, in the Bonuses and clauses dialog. Only a
  bonus whose condition the app already names gets a choice, and never one
  for reaching the league phase. Offered: Win for any competition; Avoid
  relegation and Qualify for a competition that belongs to a nation;
  Promotion only for the one league it was read on. Qualify takes a target
  from the international competitions of the same continent and sex; that
  list is a guess at what FM allows and may hold national-team competitions.
  The write is one guarded entry: the condition code at +0x10, the target at
  +0x04 (none for the others) and +0x08 and +0x0C set to none, after
  checking the entry still holds the terms the old condition is read from.
  Undo restores the entry. The 27314995 Windows profile now carries
  `bonus_conditions`, unchecked there; 27154886 Windows still does not.
- Youth candidates, read-only. A player with no contract of his own whose
  loan slot holds a `db::YOUTH_TRIAL_CONTRACT` that is his shows a Youth
  candidate group on the Contract tab: club, intake day and Decide by (the
  trial's expiry). The class name is in both layouts. This comes from the
  game's code alone (reports/youth-intake/findings.md): no save looked at
  held a candidate. The count preview before the intake, signing and
  releasing are not built: the manager static and both routines are located
  on ARM64 only.
- Clause kinds 58 and 59 show the day they run out, counted from the
  contract's start as a release clause's is, and stay read-only. Kinds 54,
  58, 59 and 63 are still Unknown clause: nothing in the game's data names
  them, so naming them needs FM's contract screen.

Checks on 18 December, none of them against a game: `npm test --prefix app` (225 tests), `npm run build --prefix app`, `cargo fmt --all --check`, workspace Clippy and tests, `cargo test --locked -p fmlens-mem --no-default-features`, app Clippy, and the probe and bridge build. In the browser preview with sample data: a bonus changed from Win to Qualify with a competition chosen, its Changes entry and Undo, and the Youth candidate group on a clubless player. The desktop bundle was not built.

To run on a disposable copy before this is enabled anywhere:

1. Bonus condition: on a player FM shows the contract of, change a league
   Win bonus to Avoid relegation, compare FM's contract page, undo, then to
   Qualify with a target, compare, save, quit, reload. Check that FM's own
   contract offer screen can produce each result, and whether a cup takes
   Avoid relegation or Qualify (the app offers both for any domestic
   competition). Advance to a season end on a throwaway copy to see whether
   the changed bonus pays.
2. Youth candidates: load a save on its intake day (or holiday to it),
   open a candidate in FM Lens, compare club, intake day and Decide by with
   FM's Youth Candidates page; sign one and release one, and confirm the
   group goes from both. Save, quit, reload on the day in between.
3. Dated clauses: find a contract with kind 58 or 59 (two were seen on the
   27.0.0 save), compare the day with anything FM shows, and note what FM
   calls the clause.
4. The same on Intel under Rosetta and on Windows.

## Min team actions, not yet run in a game (18 December 2026)

Branch `Iamdejman/min-actions`. Built and merged on request without a game
run. Code and local checks only: nothing here has run against a game on any
platform.

What was built: a Min for each Max in the Squad tab's More menu.

- Min morale: morale 1 for every player of the team, the same guarded field
  write as Max morale. FM may raise it again at the next Continue.
- Min attributes: every attribute to 1, injury proneness and dirtiness to
  20, and CA and PA to 1, as Max attributes takes them to 200. It asks
  first. The profile's "all attributes" control at 1 now lowers CA and PA
  to 1 too; at other values it still leaves them alone.
- Min cohesion: 0 over each player's existing familiarity with his club,
  with the same compare-before-write and undo as Max cohesion. A player
  with no entry has nothing to lower and is skipped without an error.
- Min tactics: FM Lens's own write, since the game's editor action only
  raises. For each player it writes 0 over every familiarity value in his
  tactics record in place (each list and the store), keeps the two flag
  bits above the 14-bit value in the 4-byte list entries, leaves every
  list length alone and sets the record's changed byte to 1. Undo is Max
  tactics' undo: it writes the old bytes back if the record still holds
  what was written. It needs only the tactics layout, not the game call,
  so it shows wherever a build places that layout.

Unknown until it runs: whether FM accepts a familiarity of 0 or clamps it,
whether the changed byte is enough for FM to recompute Tactical
Effectiveness and Team Cohesion, whether CA and PA of 1 hold past a
Continue, and what a human manager's own knowledge of his players does
after Min tactics.

Checks on 18 December, none of them against a game: `npm test --prefix app` (229 tests, 4 new in `min-actions.test.tsx`), `npm run build --prefix app`, `cargo fmt --all --check`, workspace Clippy and tests (fmlens-core 231), `cargo test --locked -p fmlens-mem --no-default-features`, app Clippy, and the probe and bridge build. In the browser preview with sample data: the More menu listed the four Max and four Min actions, Min morale gave "48 changes made" with every row at 1 / 20 and an Undo, and Min attributes asked "Lower every attribute of 48 players to 1?" first. The desktop bundle was not built locally.

To run on a disposable copy:

1. Min morale and Min attributes on a team: compare a player in FM, undo,
   apply again, Continue a day, save, quit, reload.
2. Min cohesion: FM's Dynamics > Team Cohesion before and after, undo, then
   again with a save, quit and reload.
3. Min tactics: FM's Tactical Effectiveness before and after on your own
   team and an AI team, undo (byte compare with the probe), Continue a day
   and confirm FM keeps running, save, quit, reload. Then Max tactics on
   the lowered team.
4. The same on Intel under Rosetta and on Windows.

## Release 1.2.6 without the owed runs (18 December 2026)

1.2.6 was released on request without the game runs listed in the three
"not yet run in a game" sections above (competition match rules and single
offers; bonus conditions, youth candidates and dated clauses; the Min team
actions), and without the Intel and Windows runs for the loan, offer,
clause, bonus, interest and award work of 16 and 17 December. Those
sections' runs are still owed. The release notes tell people to try the
unrun edits on a copy of their save first.

## Min fitness and Min happiness, not yet run in a game (18 December 2026)

Branch `Iamdejman/min-fitness-happiness`. Code and local checks only:
nothing here has run against a game on any platform.

What was built: two more entries in the Squad tab's More menu, under Min
morale.

- Min fitness: the opposite of Refresh fitness, through the same guarded
  field writes: condition 0, match sharpness 0 and jadedness 1000, the
  most the field table takes.
- Min happiness: morale 1, then the contract's happiness -100 and playing
  time happiness -100, written in that order because the game holds
  happiness in a band set by morale when no reason to be unhappy lasts.
  It adds no reason to be unhappy, so FM's Happiness panel lists no
  complaint and Remove unhappiness, which counts lasting reasons, does not
  count these players. Raising a real reason needs the game's own function
  and the rest of the 28-byte record, neither of which is mapped.

Both are logged per field as one batch and undone like Max morale.

Unknown until it runs: what FM does with a player at 0% condition (it may
clamp, or treat him as unable to play), whether jadedness 1000 shows as
needing a rest, how far FM lets happiness sit below what morale 1 allows,
and how quickly a Continue moves any of these back.

Checks on 18 December, none of them against a game: `npm test --prefix app` (230 tests, one new in `min-actions.test.tsx`), `npm run build --prefix app`, `cargo fmt --all --check`, app Clippy and `cargo test --locked -p fmlens-app`. The rest of the Rust workspace ran in CI only. In the browser preview with sample data the More menu listed both, and they took a 48-player team to 0% energy and sharpness, Jaded and morale 1 as one batch with Undo.

To run on a disposable copy: apply each to a team, compare a player's
Condition, Match Sharpness and Happiness in FM, undo, apply again,
Continue a day and a week, save, quit, reload; then Refresh fitness and
Max morale on the same team. The same on Intel under Rosetta and on
Windows.

1.2.7 was released on request with these two actions and without the run
above.

## A squad shown empty from an out-of-date player list (19 December 2026)

Reported on 1.2.7, Apple Silicon, build 27314995: a club's first team showed
0 players and no captain while FM listed 34 senior players. Reload brought
them back.

Cause: the squad view matches the team's live list against the players as
last read, and leaves out anyone no longer at the place he was read at. FM
Lens read the game again by itself only when a list of players, staff or
clubs moved or changed length, so a player FM had given a new object, in a
list left where it was, went unnoticed.

Seen with the read-only probe on the same career, 22 May to 31 May 2027 in
game: of that club's 94 players one had a new object, Kenny McLean
(61014825), who became a player with a staff record over those days (person
block 0x278 after the object before, 0x370 after). The other 93 were where
they had been. What moved a whole first team at once was not seen again.

Change: the check now also sums the objects each list points at, in any
order, so a member replaced where the list stands counts as a change and
the game is read again. Until it is, a team that would lose a moved player
answers with the "FM has moved its data" message, not a shorter squad.

Checks: `cargo fmt --all --check`, Clippy on the app and the core,
`cargo test --locked -p fmlens-core` (232), `cargo test --locked -p
fmlens-app` (25). The probe built from this change listed the club's three
teams as before (34, 36 and 24 players). Not run: the app itself against a
game through a player's object being replaced, Intel, Windows.

1.2.8 was released on request with this change and without those runs.

## More staff jobs, a job on a staff move, your club first (19 December 2026)

FM27 Steam build 27314995 ARM64, on `Iamdejman/staff-move-jobs` from `main`
at 004d7dc8. Read-only against a running career (31 May 2027); nothing was
written to the game.

Where clubs keep each job: the probe's new `staff-jobs` command counts, for
every job code, which staff list of their clubs holds its holders.

| Job | Medical | Coaching | Scouting |
|---|---|---|---|
| 62 Head Performance Analyst | 0 | 164 | 6 |
| 38 Chief Doctor | 255 | 0 | 0 |
| 46 Doctor | 310 | 0 | 0 |
| 86 Loan Manager | 0 | 3 | 89 |
| 88 Technical Director | 1 | 3 | 128 |

The fourteen jobs offered before read the same way as their table in
`staff_move.rs` (Coach 863 coaching, Physio 1150 medical, Scout 1085
scouting, and so on). The five are now given and taken away like them:
Head Performance Analyst with the coaches, the doctors with the medical
team, Loan Manager and Technical Director with the scouts.

A move of a member of staff who has a club now offers the job too, with the
one he has picked. Keeping it is the editor's move as before, with Undo.
Another job is FM's own signing, which was already there for a full list and
for staff without a club: it cannot be undone. The picker shows only where
FM can be asked to sign.

A club picker for a person lists the clubs you manage first, unless the
person is at that club.

Checks: `cargo fmt --all --check`, Clippy on the core, the app and the
probe, `cargo test --locked -p fmlens-core -p fmlens-app` (232 and 25),
`npm test --prefix app`, `npm run build --prefix app`. Not run in a game:
giving or taking away any of the five jobs, a move with another job, FM's
signing for the five jobs, and all of it on Intel and Windows.

1.2.9 was released on request with this change and without those runs.

## Release 1.3.0 without the packaged-app runs (19 December 2026)

1.3.0 changes how every screen is drawn and nothing about what an edit
does: no Rust, relay or game-data code changed. It was released on request
without the packaged-app run against FM on Apple Silicon, Intel under
Rosetta or Windows, so the new icon in the Dock, the taskbar and the
installer was not seen there either. What ran: the 231 app tests, the app
build, Validate FM Lens on macOS and Windows with the Windows installer
build, and every screen in the browser preview with sample data, in light
and dark. The three packaged-app runs are still owed, with the runs the
sections above already list.

## Release 1.3.1 without the packaged-app runs (19 December 2026)

1.3.1 carries one change since 1.3.0: Vite, the tool that builds the app's
pages, moved from 8.3.5 to 8.4.4 to close a dev-server advisory. No app,
Rust, relay or game-data code changed. It was released on request without
the packaged-app run against FM on Apple Silicon, Intel under Rosetta or
Windows. What ran: the 231 app tests, the app build, and Validate FM Lens
on macOS and Windows with the Windows installer build. The three
packaged-app runs owed for 1.3.0 are still owed and now cover 1.3.1.

## App hardening from the security audit, run in the packaged app on the Mac and Windows (21 and 23 December 2026)

What changed, none of it an edit to the game:

- A graphics pack's `config.xml` can no longer name a picture outside the
  pack (`..`, a root or a drive). A link inside a pack is still followed.
- Any window but the main one can call only the seven reads the scout card
  uses. There is still no backend editing switch: the write guards are the
  known build, the current career and the memory layer, as before.
- A recording keeps the app's own labels and text without letters, and
  masks every other text character by character. The switch and its
  default are unchanged.
- One read of game memory is at most 1 GiB, and a list of more than 2^22
  entries is an error. A session whose list reads that long is no longer
  the current career until it reads sanely again.
- A Steam config nested more than 64 blocks deep is refused.
- Open and Show in folder take only a `.csv`, `.json`, `.png` or `.log` that is a
  plain file in the exports folder, not a link.
- The Ko-fi panel is sandboxed: scripts, forms, its own origin and popups.

Checks: `cargo fmt --all --check`, Clippy on the workspace and on the app
alone, `cargo test --locked --workspace` (core 234, app 39, memory 14),
`cargo test --locked -p fmlens-mem --no-default-features` (16),
`npm test --prefix app` (235 and 8), `npm run build --prefix app`. The pack
test fails with the path check taken out.

Run again on 23 December 2026 with `main` at #394 merged in: the same checks
(core 236, app 39, memory 14 and 16, `npm test --prefix app` 258 and 12). In
the browser preview the support dialog loaded the sandboxed Ko-fi panel and
closed with Escape. No payment was tried.

Packaged app on the Mac, 23 December 2026: a universal release build of
`5294fd67` with FM27 27.2.1, once with both apps native ARM64 and once with
both under Rosetta. Each run used its own test copy of a career dated
2 September 2026. No edit and no save, and the SHA-256 of all 11 career files
was the same before and after.

- Scout card over the game: a player (Isak, and Tonali on ARM64), a member of
  staff (Barry Hunter) and a club (Brighton) each showed, and a click opened
  each in the main window. On ARM64 one early click on Isak reached the game
  instead; the same steps worked in two repeats and in the Rosetta run.
- Graphics pack with subfolders: a club logo, a flag and a portrait showed.
  An entry naming `../../outside/secret` was refused and the game's own logo
  stayed.
- Players export with Show in folder and Open (ARM64 only): worked.
- Ko-fi panel (Rosetta only): the sandboxed panel loaded, and Tip opened the
  payment step with its card, PayPal and SEPA buttons. No payment was made.
- Recordings of both runs, read back from PostHog as raw snapshots, about
  123,000 strings: the app's own labels and numbers are readable, names and
  typed text are asterisks. None of the player, staff, club, career or user
  names seen in the runs appears. Picture addresses carry the game's ids.

Packaged app on Windows, 23 December 2026: CI's installer for `ea808382`,
which has 1.3.2 merged in (SHA-256 `205279081adef7f3…`), over an installed
1.3.1, with the test career dated 19 July 2028 loaded in FM27. No edit and no
save, and the SHA-256 of all 51 files in the games folder was the same before
and after. 1.3.1 and its data were put back from copies afterwards.

- Scout card over the game: a player (Bukayo Saka), a member of staff (Albert
  Stuivenberg) and a club (Brighton) each showed, and a click opened each in
  the main window. While the test script was being set up, two of its clicks
  reached the game: one ticked a row on the squad list, one opened a message.
- Graphics pack with subfolders: a club logo, a flag and a portrait showed. An
  entry naming `../../outside/secret`, a picture that was there, was refused
  and the game's own logo stayed.
- Ko-fi panel: the sandboxed panel loaded, and Tip opened the payment step. No
  payment was made.
- Export full log in Changes: the copy was byte for byte the log, and its
  folder opened with it selected. The log was a synthetic one of three valid
  entries, put in place for the check, since nothing was edited.

Not run: a real payment in the Ko-fi panel, Export full log on the Mac, and
the players export on Windows.

## Section opening and the profile header on Apple Silicon (22 December 2026)

A debug build of the packaged app, read-only throughout, against a running
career dated 2 June 2028. No edit, save or restart of the game.

1. Connect, then open Clubs, Staff, Stadiums, Competitions, Awards, Officials
   and Nations for the first time, each captured right after it was chosen.
   None showed the "Loading…" view. Stadiums was still reading its rows.
2. Open a player with a wide panel, then narrow the window from 1280 to 960.
   The abilities went under the text and the status chips moved down with
   them. The build before this change drew the ability ring over a chip.

Not run: Intel under Rosetta, Windows, and the header while editing.

## Bridge, launcher and write guard checks (22 December 2026)

Steps 6 to 9 ran against FM: step 6 at its main menu, the others with a
disposable copy of a career.

What changed: the launcher loads only the bridge it was built for; the editor
connects on macOS only to a process signed by the game's developer team and
takes bridge answers only from that process; the write guard refuses thread
stacks; on Windows the editor holds the bridge library open once it has checked it.

What ran, on an Apple Silicon Mac:

1. Tests and Clippy for the memory, bridge and core crates, the app build and
   `cargo fmt --all --check`. The stack test fails without the new guard.
   The Windows code ran only in CI at this point. Its first stack check let a
   write to a stack through there, and was corrected.
2. `npm run bridge --prefix app`, and the launcher's `--check` natively and
   under Rosetta. With a stand-in for the game, the launcher passed on the
   right library and started the stand-in without a swapped or missing one.
3. The signature check against two running signed apps: each was accepted for
   its own team and refused for another, in 34 to 80 ms.
4. A stand-in signed ad hoc with the game's own entitlements and the hardened
   runtime, with the bridge loaded: `codesign` still called the running program valid.
5. The game plugin of the five Mac builds kept so far and the installed game
   carry the same team, 3JJX9QL35J.
6. Against the running game (plugin UUID 82818D44-7C55-3BFB-A26A-8A1DCE7805C9),
   started by the 1.3.1 launcher with the 1.3.1 bridge: the signature check
   accepted it and refused another team, in 14 ms natively and 340 ms from an
   Intel build under Rosetta. The read-only probe got the task port through the
   bridge, passed the check and stopped at the player list, since no save was
   loaded.
7. The packaged debug app, natively, with its own launcher and bridge installed
   and FM (build 27314995, the same plugin UUID) started from Steam through
   them. `codesign` still accepted the running game for its team with the new
   bridge loaded. FM Lens connected and named the save, and the probe's 14
   checks passed. For player UID 28122642 one edit took Corners from 50 to 55
   and, with it, current ability from 189 to 190. The probe read both back.
   Undo in Changes restored 50 and 189, and the 14 checks passed again. FM was
   quit without saving, the hash of every save was unchanged, and the 1.3.1
   launcher and bridge were put back.

8. The same packaged app, launcher and bridge again, for a game action, with FM
   started from Steam and a fresh disposable copy. Natively, Revoke on the
   Contract tab took the England work permit of player UID 59130638 away, and
   Undo in Changes gave it back. The probe read the permit as gone and then as
   active, with every other value it reads the same as before. The 14 checks
   passed before and after.
9. Step 8 with FM, FM Lens and the probe all as Intel builds under Rosetta
   (plugin UUID 0C3C149C-84F0-3E0D-92F7-773921574D79). FM was started directly
   with the bridge loaded, not through Steam or the launcher. `codesign`
   accepted the running game, and FM Lens connected and named the save. The
   permit was revoked and restored, then Corners went from 8 to 9 and back. The
   probe read each change, found the player the same as before at the end, and
   its 14 checks passed before and after.

After steps 8 and 9 FM was quit without saving, the hash of every save was
unchanged, and the 1.3.1 launcher and bridge were put back.

Not tried in steps 7 to 9: the refusal to undo a value the game has changed
since, a look at the permit on FM's own screens, a save and reload with the
change in place, and the launcher starting FM under Rosetta.

What ran on Windows (23 December 2026), against FM 27.2.1 (build 27314995) with
a disposable career loaded:

10. CI's installer for this change connected and named the save, and the probe's
    14 checks passed. Corners of player UID 59130638 went from 9 to 10, the
    probe read 10, and Undo in Changes left the record the same as before. The
    game's own actions were not offered, because that installer has no bridge
    library in it (see below).
11. The same source built on the test machine, with `FMLENS_BRIDGE_DLL` naming the
    library it had just built. After connecting, the placed library could be read
    but not opened for writing. Revoke on the Contract tab took the England work
    permit away, which was the only difference the probe found, and Undo gave it
    back. The record was then the same as before and the 14 checks passed.

Nothing was saved. The hash of all 49 saves was unchanged, and the installed
1.3.1 and its data were put back. Not tried on Windows: the thread stack refusal
against FM, and replacing the library while the app runs, beyond opening it for
writing.

What ran on the Mac again (23 December 2026), with `main` at #403 merged in,
which changed how requests are sent to the bridge. The packaged debug app and the
universal release launcher and bridge were built from f9c2b12a, whose `--check`
passed natively and under Rosetta. Both runs used a disposable copy of a career
and player UID 59130638:

12. Natively, with FM started from Steam through the launcher. `codesign`
    accepted the running game for team 3JJX9QL35J, and FM Lens connected and named
    the save. Corners went from 8 to 9, the only difference the probe found, then
    Revoke took the England work permit away and nothing else. After undoing each
    in Changes the record was the same as at the start, and the 14 checks passed
    before and after.
13. Step 12 with FM, FM Lens and the probe all as Intel builds under Rosetta, and
    FM started directly with the bridge loaded. The results were the same.
14. The launcher under Rosetta, with a stand-in program. It started an Intel-only
    program as Intel with the bridge loaded, and a universal one as Apple silicon,
    since it asks for that first. So on an Apple silicon Mac it cannot start FM as
    Intel, and that needs an Intel Mac.

FM was quit without saving, the hash of all 11 careers and of `config.xml` was
unchanged, and the 1.3.1 launcher and bridge were put back.

Not tried in steps 12 to 14: FM's own screens, a save and reload, and the refusal
to undo a value the game has changed since.

What ran on Windows again (23 December 2026), with the same merge in, against FM
27.2.1 (build 27314995), already running with a disposable career loaded:

15. CI's installer built from f9c2b12a (Validate run 51282830644), installed over
    1.3.1. FM Lens connected, named the save and offered the game's own actions.
    Corners of player UID 59130638 went from 9 to 10, then Revoke took the England
    work permit away, and the probe read both changes. After undoing each in
    Changes the record was the same as at the start, and the 14 checks passed.
    While FM Lens was open its bridge library could be read, but not opened for
    writing or with sharing off. After it closed, both worked.
16. The same installer and career, in a second run. Two addresses in each of the
    game's 68 thread stacks were given to the write guard. It recognised 134 of
    the 136 and refused to put the same byte back at each. The two it missed are
    in one Unity thread, whose 1 MB stack is committed whole and has no guard
    page. Nothing was written there. None of the game's 957 other writable areas
    was wrongly refused.
17. In the same run, a loan of player UID 29156522 from Arsenal to Norwich City
    went through, and Undo put the record back exactly. A 20m transfer of player
    UID 37076092 from Arsenal to Brighton moved the player and changed both clubs'
    balances as it did on #396's build. With the loan made again, that transfer
    and Corners at 10 for UID 59130638 in place, the career was saved under a new
    name and loaded in the same FM process. The three players and three clubs read
    the same, and FM's own screens showed the transfer and the loan. FM Lens
    followed the new career and marked the edits Earlier game, with no Undo.

The 14 checks passed after steps 16 and 17. The only new save is the one step 17
made: the hash of all 51 others was unchanged, and 1.3.1 and its data were put
back. This is not a full save, quit and reload check, because FM was not quit in
between. Replacing the library while the app runs, beyond opening it for writing,
was not tried either.

The guard has since been changed to look up the stacks of the game's own threads
too, so that a stack without a guard page is refused. What ran on Windows against
the same build and career (23 December 2026):

18. The write guard as of a596ee57, with two addresses in each of the game's 67
    thread stacks. It recognised all 134, against 132 with the guard page rule
    alone, and refused a real write to each. None of 994 ordinary writable areas
    was wrongly refused. A write took 2.2 ms on average over 200 calls, against
    1.3 ms with the guard page rule alone. The first version of this lookup, at
    673ed146, opened every thread in turn and took 14 to 15 ms.
19. CI's installer built from a596ee57 (Validate run 51428673583), installed over
    1.3.1. A mass edit added 1 to Corners for 428 players. FM Lens worked for 0.6 s
    to apply it and 0.6 s to undo it, against 6.3 s each at 673ed146. The probe
    read the new value for 12 sampled players, and after Undo their records were
    the same as at the start. The other 416 were not read one by one.

Nothing was saved, the hash of all 51 saves was unchanged, and 1.3.1 and its data
were put back. Steps 18 and 19 left out the largest mass edit, freezes, the health
checks, and a save and reload. They ran later the same day, with the installer of
step 19 (SHA-256
`3884ac7b3a2d52681a762449520ca7900abce4de9b052362858e893c1a8b6dbc`):

20. The largest mass edit: 1 added to five attributes of 9,755 players, 48,774
    changes. The writes took about 61 s, and an export showed that only those
    values had changed. Undo took about 68 s, and an export of 30,998 players was
    the same as before the edit. After each, the FM Lens window did not answer for
    about 13 minutes while it asked FM to redraw every player in turn. FM kept
    answering. That is older than this change, and the section on large mass edits
    at the end of this file has the fix.
21. Corners of one player went from 9 to 10, and the career was saved under a new
    name and loaded in the same FM process. He still had 10, three players and
    three clubs otherwise read the same, and the edit was marked Earlier game,
    with no Undo.
22. Attributes frozen for 728 players aged 32 or more, then a 30-day holiday (19
    July to 18 August 2028). 727 could be read afterwards and none had got worse,
    while 1,914 of 2,718 players of that age without a freeze lost ability. The
    other one had left the game, and stayed in the freeze list. A frozen transfer
    budget lowered in FM came back within 2 seconds, and stayed lowered once the
    freeze was off. A frozen coach did not change, but no coach without a freeze
    was compared.

The 14 health checks passed before, after the reload and at the end. They run on
connecting and on Reload, and Settings has no list of them. All 51 earlier
careers had the same hash, three new test saves were left, and 1.3.1 and its data
were put back. Between two loads of the same career the club goals that could be
edited were not always the same ones; the cause is not known.

CI's Windows installers have had no bridge library since 0.7.9, when CI moved to
Rust 1.100. Cargo's build folder is one level deeper there, so
`app/src-tauri/build.rs` looks for the library in the wrong place, prints a
warning and builds without it. The CI logs of all 27 releases from 0.7.9 to
1.3.1 have that warning for the release build; 0.7.6 to 0.7.8 do not. This
change did not cause that. #396 fixed it, and step 15 ran on an installer with
the library in it.

## The log of every change (22 December 2026)

Every change the app writes, and every undo, is also added to
`audit/edits.log` in the data folder (docs/DEVELOPING.md says how it is kept
and what it cannot show). No field, call or guard changed. Items 1 to 4 ran
without FM; the run in FM follows them.

1. Twelve tests of the log's own code: a chain that continues after a
   restart, a line altered, removed, moved or cut short, a write that fails,
   and the copy that Export full log saves. On macOS the file carried the
   append-only flag and could not be deleted until the flag was taken off.
2. 20,001 entries were written in 1.7 s and checked in 1.2 s, in a build
   without optimization.
3. In the browser preview with sample data, Export full log stood at the
   right of the Changes toolbar and a click raised no error. The two warnings,
   for a broken log and for a change that could not be logged, were checked by
   test only.
4. `relay/setup-logs.sh` ran against a stand-in for the AWS command line, for
   a first setup and for a second run. It has not run against AWS. Whether
   CloudTrail delivers to a bucket whose files are locked by default was not
   settled by AWS's documentation: check `LatestDeliveryError` after the first
   run, as docs/DEVELOPING.md shows.

### In the packaged app against FM (22 December 2026)

FM 27.2.1 (build 27314995) with a separate career copy on each platform, and
the app built from ae5e7125 with its data and exports in scratch folders. The
chain was checked by a script of its own, not by the app.

| Check | Apple Silicon | Intel (FM and the app under Rosetta) | Windows |
| --- | --- | --- | --- |
| App | Debug bundle, arm64 | Debug bundle, x86_64 | Release build |
| Copy | `FM-Lens-Grounds-Dec15` | `FM-Lens-Grounds-Dec15` | `FM-Lens-27314995-Windows` |
| Before the first change | No Export full log | No Export full log | No Export full log |
| One edit | Saka's Corners 16 to 17 (stored 81 to 85): one `write` line | The same | Haaland's Passing 13 to 14 (stored 65 to 70): one `write` line |
| Lock on the file | Append-only flag set | Append-only flag set | Read-only attribute set |
| Export full log, after the edit and after the undo | Both files equal the log byte for byte | The same | The same |
| Undo | One `undo` line, the chain checks, Corners reads 16 again after an app restart | The same | One `undo` line, the chain checks, Passing reads 13 again after an app restart |
| Changing the file from outside | Overwriting, deleting and renaming refused | Overwriting and deleting refused | Writing refused |
| A line altered with the lock taken off | "The full log was altered outside FM Lens, from entry 2." | The same | The same |
| A log that cannot be written | The edit went through; "1 change couldn't be saved to the full log." | The same | The same |
| Writable again | The next undo was logged, the chain went on and the flag came back | The same | The same, with the attribute back |

On the Mac the unwritable log was the altered copy with the `uchg` flag; on
Windows another process held the file open.

Found on Windows and fixed: `EditLog::open` took the read-only attribute off
before it opened the file, and left it off when that open failed, so the file
was unprotected until the next change that was logged. It now puts the
attribute back before it returns the error. On Windows the new test
`a_log_that_does_not_open_stays_read_only` fails without the fix and passes
with it. A release build with the fix was then checked against the same copy
while another process held the log open. Rice's Corners went from 17 to 18, the
warning showed, and the log kept its size and its read-only attribute. After
the file was let go the undo was logged, the chain checked, the attribute was
still set and Corners read 17 again. The Mac bundles were not rerun with the
fix.

FM was never saved. The nine saves on the Mac and the 47 on Windows match their
hashes from before the runs.

Not run: the edited values were read back in FM Lens only, not on FM's own
screens, and there was no save, quit and reload check. The log does not change
how a value is written.

## The shared UI library in the packaged app on Windows (22 December 2026)

Every screen now draws its controls from `app/src/ui`
(docs/internal/DESIGN-SYSTEM.md). No field, call, guard or profile changed, so
this run asks whether each control still does its job against a running game.

How it was checked: Windows test box (Windows Server 2022), FM 27.2.1 (build
27314995), the disposable copy FM-Lens-27314995-Windows (Arsenal, 19 July
2028). First the release build of `cf7eb413`, then FM Lens as installed by the
installer the Windows CI job built from the same commit. Nothing was saved in
FM.

| Check | Result |
| --- | --- |
| Installer | Pass. It ran over an installed 1.0.0, kept the app data, and FM Lens opened from its Finish page and from the Start menu |
| Sections, profile tabs, menus, search, Settings, dialogs | Pass. Each opened, drew and closed |
| Player edit, template, mass edit on one player | Pass. Previewed, applied, read back and undone. FM's profile showed Bukayo Saka's Heading change both ways |
| Undo of an older change under a newer one | Refused, as it should be |
| Staff edit | Pass. Albert Stuivenberg's Goalkeeping 1 to 18: FM's Coaching tab said Outstanding. Undone |
| Club edit | Pass. Arsenal's Training facilities 20 to 5: FM's Facilities page said Basic training facilities. Undone |
| Freeze | Pass for the switch: ticking it stored Nico Paz's attributes and unticking removed them |
| Heal | Pass. Florian Wirtz lost his injury badge in FM and showed Peak condition. Undone as one group |
| Transfer | Pass. Nico Paz to Barcelona, the club picked with the keyboard: FM showed him there. Undone |
| Release | Pass. Khvicha Kvaratskhelia, confirmed with the keyboard: FM showed him as a free agent. Undone |
| After both undos | Arsenal's Squad Numbers page, first opened after them, listed Paz as 16 and Kvaratskhelia as 18 |

All 47 career files had the same hash before and after.

FM keeps a page it has already drawn, so after an undo an open profile still
showed the changed value. Each check in FM used a page not opened before.

Not run: save, quit and reload; and whether a freeze holds over a game day.
The macOS runs are in the next section.

## The shared UI library in the packaged app on macOS (22 December 2026)

The same question as the Windows run above, on one Mac: first an ARM64 debug
bundle of `cf7eb413` with FM running natively, then an x86_64 debug bundle with
FM running as Intel under Rosetta with the bridge. FM 27.2.1 (build 27314995),
the disposable copy FM-Lens-Grounds-Dec15 (Arsenal, 2 June 2028), 31,785
players. Nothing was saved in FM.

| Check | Apple Silicon | Intel under Rosetta |
| --- | --- | --- |
| Sections, lists and the six player tabs | Pass | Pass |
| Comparison, Settings (theme and language), saved filter, Columns, Export, Share card, Report a problem | Pass | Not run |
| Bukayo Saka's Long Throws 6 to 18 | Pass. FM's profile showed 18. Undone | Pass, the same |
| Aaron Briggs's Goalkeeping 5 to 19 | Pass. FM said Outstanding. Undone | Pass, the same |
| Arsenal's Training facilities 20 to 4 | Pass. FM's Club page said Basic training facilities, and State of the art again after the undo | Pass, the same |
| Injury added to Declan Rice | Pass. FM showed him injured. Undone | Pass, the same |
| Mass edit on one player | Pass. Previewed, applied and undone | Not run |
| Transfer, by keyboard: Nico Paz to Barcelona | Pass. FM showed him there | Pass, the same |
| Release, by keyboard: Khvicha Kvaratskhelia | Pass. FM showed him as a free agent | Pass, the same |
| Undo of an older change under a newer one | Refused, as it should be | Refused, the same |
| Freeze money | Pass for the switch: on stored the club, off removed it | Pass, the same |
| Export full log | Pass. The file was the same size as the log | Pass, the same |

The transfer and the release have no Undo here, because the game makes them
itself, and the dialogs say so first. FM was closed without saving instead.

All ten career files had the same hash before and after each run, and the
installed bridge files did not change.

Not run: save, quit and reload; and whether a freeze holds over a game day.

## Competition rules, single offers and bonus conditions on Apple Silicon (22 December 2026)

The runs owed by the two 18 December sections above, on build 27314995 with a
copy of a career (Arsenal, 2 September 2026), saved as a new copy. The hashes
of the nine other careers were unchanged afterwards. Two builds ran: main at
ae5e7125, which found the faults below, then a debug build of the packaged app
with the fixes and its own helper loaded by FM.

Faults found and fixed:

- Reject on one offer crashed FM. The game's reject routine releases the
  reference in the slot it is given and empties the slot; the app then
  released the offer a second time by its address. Only the two 27314995 Mac
  profiles did this, and it is in v1.2.6 to v1.3.1. The app now releases what
  the slot holds, which is nothing after a reject. A save made between the
  reject and the crash was not tested.
- Reading a player's interested clubs could wait on itself forever when the
  club list had not been read yet. It came in after v1.3.1 and was seen in the
  probe.
- A cup's substitutions could not be edited: the row was hidden because a cup
  reads no season.
- The Qualify targets listed youth and extinct competitions. The list now
  holds only competitions that a qualification bonus somewhere in the career
  is for: three for the Bundesliga.

What ran:

1. Match rules. Carabao Cup and Premier League substitutions to 3 from 7, La
   Liga (Spanish First Division) VAR and goal-line technology to No. FM's
   Rules pages showed the Premier League and La Liga changes before the save.
   After save, quit and reload, memory and FM Lens gave the same values.
   FM's Rules pages were not opened again after the reload, and the Carabao
   Cup's was not opened at all.
2. Bonus conditions. Marcel Sabitzer's Win Bundesliga to Avoid relegation and
   Emre Can's to Qualify for the UEFA Champions League; Undo put a changed
   condition back. After the reload FM Lens read both changed bonuses.
   Neither player's contract page was opened in FM here; the Intel section
   has FM's wording for both.
3. One offer. Withdraw on a loan offer and Reject on a transfer and a loan
   offer for one player: statuses 3, 2 and 2, each left with the one reference
   the offers table holds. FM stayed up and its Transfer page showed only the
   two offers left.
4. Cancel transfer, which shares the changed release: an agreed January move
   went to status 16 with one reference, left the future transfers, and FM
   stayed up. Not saved.
5. Change club, Arsenal to Borussia Dortmund, to read contracts FM hides from
   other clubs. Not saved.

A build of FM Lens with this fix hides Withdraw, Reject and Cancel transfer
until FM restarts with the new helper.

Checks: app build and tests (237), `cargo fmt --all --check`, workspace and
app Clippy, workspace tests, and the `fmlens-mem` tests without default
features.

Not run: a match under a changed rule, Continue after an ended offer, an offer
made by your own club, a bonus paying out, a youth candidate (no save on an
intake day), and clause kind 59 (in no contract of this save). Windows and Intel
under Rosetta are in the next two sections.

## Competition rules, single offers and bonus conditions on Windows (22 December 2026)

The same checks as the section above on Windows build 27314995, with a copy of
another career (Arsenal, 19 July 2028) saved as a new copy. Of the 47 other
saves, 46 hashed the same afterwards; the 47th is FM's own `last save
overwrite backup.fm`, which it rewrites on each save.

Two more faults, both only on Windows, found and fixed:

- Offers with instalments could not be read. An instalment takes 12 bytes on
  Windows and 8 on macOS; the app read 8 on both, so 25 players in this career
  showed no offers. The size is now part of each layout.
- Every offer's type read as Other, which hid Withdraw and Reject. Windows
  names a class `.?AVLOAN_OFFER@@` and the app only knew the macOS form. It now
  reads both.

What ran:

1. Interested clubs for the whole career: 1,057 players and 1,669 clubs, none
   unread, and no wait on itself.
2. Offer values against FM's Transfer Status: Joachim Andersen's Mallorca offer
   ($8.5M with its instalment) and Anton Gaaei's Barcelona offer ($24.5M).
3. Match rules. Premier League and FA Cup substitutions to 3 from 7, La Liga
   (Spanish First Division) VAR and goal-line technology to No. FM's Rules
   pages showed all of them before the save, and Undo put the Premier League
   back once. After save, quit and reload, memory and FM's Rules pages gave the
   same values; the Spanish page has no technology section.
4. Bonus conditions. Dani Olmo's Win Spanish First Division to Avoid
   relegation, with Undo once, and Raphinha's to Qualify for the UEFA Champions
   League. After the reload memory and FM Lens gave both changed bonuses.
   Neither player's contract page was opened in FM.
5. One offer. Withdraw on a loan offer for Yeremaiah Ramos, and Reject on
   another for him and on Gaaei's Barcelona offer: statuses 3, 2 and 2, each
   left with one reference. FM stayed up, and before and after the reload its
   Transfer Status showed only the offers left: two for Ramos, one for Gaaei.
6. Cancel transfer. Bruno Duarte's agreed move to Angers went to status 16 with
   one reference and left the agreed moves (7 to 6). FM stayed up, and it held
   through the reload.
7. One player's interested clubs. For Gaaei, Everton removed and Fulham added.
   Both held through the reload, in memory and on FM's Transfer Status, where
   the added club is under Rumored Interest.

Checks, on macOS with `main` at 836b7ee6 merged in: app build and tests (258,
and 12 node tests), `cargo fmt --all --check`, workspace and app Clippy,
workspace tests (342), and the `fmlens-mem` tests without default features (15).
The run in FM was on the branch before that merge.

Not run: Withdraw offers for all of a player's offers, bonus amounts, an added
release clause, ground moves and affiliations, a match under a changed rule,
Continue after an ended offer, a bonus paying out, and a youth candidate. Intel
under Rosetta is in the next section.

## Competition rules, single offers and bonus conditions on Intel under Rosetta (22 December 2026)

The same checks on the Intel half of build 27314995, with FM and an Intel build
of FM Lens both running under Rosetta (`vmmap` gives X86-64 for each). The
career was another copy of the one used on Apple Silicon (Arsenal, 2 September
2026), saved as a new copy. The build had the fixes from both sections above,
with `main` at 836b7ee6 merged in. FM was started directly with the new helper,
so the installed one was not touched. The ten other careers hashed the same
afterwards, and FM left no crash report. No new fault was found.

What ran:

1. Match rules. Carabao Cup and Premier League substitutions to 3 from 7, La
   Liga (Spanish First Division) VAR and goal-line technology to No. FM's Rules
   pages showed all of them before the save, and Undo put goal-line technology
   back once. After save, quit and reload, FM's pages gave 3 from 7 for both
   English competitions and no technology section for La Liga, where FM Lens
   read No for both.
2. Bonus conditions. Marcel Sabitzer's Win Bundesliga to Avoid relegation, with
   Undo once, and Emre Can's to Qualify for the UEFA Champions League. After
   the reload FM Lens read both, and FM's contract pages said "Avoiding
   relegation from the Bundesliga" and "Qualifying for the UEFA Champions
   League". Clause kind 63 is on Sabitzer's contract and FM's page has no line
   for it, so it stays unnamed.
3. One offer. For Arkadiusz Milik, Reject on a transfer and a loan offer and
   Withdraw on another loan: statuses 2, 2 and 3, each left with one reference.
   FM stayed up. All three held through the reload, and FM's Transfer Status
   showed only the two offers left.
4. Cancel transfer. Jonathan Calleri's agreed January move to Boca Juniors went
   to status 16 with one reference. FM stayed up, and it held through the
   reload.
5. One player's interested clubs. Milik's opened without a wait on itself.
   Liverpool was added, removed and added again. It held through the reload, in
   memory and in FM under Rumoured Interest.
6. Change club, Arsenal to Borussia Dortmund, to read the two contracts. Not
   saved.

Not run: Withdraw offers for all of a player's offers, bonus amounts, an added
release clause, ground moves and affiliations, a match under a changed rule,
Continue after an ended offer, a bonus paying out, and a youth candidate.

## Dialogs in the accessibility tree after Actions (22 December 2026)

Once a player's Actions menu had been opened, every dialog opened next was
missing from the macOS accessibility tree until the profile closed. The cause is
in WebKit, and a page with no app code shows it: a `select` with a label, first
mounted under `display: none` and then shown, empties the tree for every later
modal dialog until the `select` is removed. In Actions it is the one under Set
all attributes. The closed menu is now `visibility: hidden` instead.

Two debug bundles, the shared UI library at `78714281` without and with the fix,
on the built-in sample career instead of FM. Each was built for ARM64 and for
x86_64, the second run under Rosetta, with the same results. Each control was
pressed through the accessibility API, and the tree read after each press.

| Check | Without the fix | With the fix |
| --- | --- | --- |
| Report a problem, Actions never opened | In the tree | In the tree |
| Report a problem, after Actions was opened and closed | Missing | In the tree, with its title, text box and buttons |
| Transfer and Release, from Actions | Missing | In the tree, with title and buttons. Cancel returned focus to Actions |
| Columns, after Actions was opened and closed | Missing | In the tree, with title and buttons. Done returned focus to More |

The same check with FM running, on 23 December: FM 27.2.1 (build 27314995), the
disposable copy FM-Lens-Grounds-Dec15 (Arsenal, 2 June 2028), FM Lens connected,
Bukayo Saka's profile. FM and FM Lens ran natively on Apple Silicon, then both as
Intel under Rosetta with the bridge. The fixed bundles were built from
`045a67b8`, the ones without the fix from `78714281`. Both platforms gave the
same results. With the fix all four dialogs were in the tree with title and
buttons after Actions, and focus returned to Actions and More. Without it Report
a problem was in the tree before Actions was opened, and Transfer was missing
after. That run ended there, because its Cancel could not be reached, so Release,
Columns and Report a problem after Actions were not opened without the fix.

On Windows the bug was never there. How it was checked: Windows test box
(Windows Server 2022), FM 27.2.1 (build 27314995), the disposable copy
FM-Lens-27314995-Windows (Arsenal, 19 July 2028), FM Lens connected, Raphinha's
profile. First the Windows CI build of #392, without the fix, then the one of
`045a67b8`, with it. Each control was focused through UI Automation and pressed
with Enter.

| Check | Without the fix | With the fix |
| --- | --- | --- |
| Report a problem, Actions never opened | In the tree | In the tree |
| Transfer and Release, from Actions | In the tree, with title and buttons. Cancel returned focus to Actions | The same |
| Columns, after Actions was opened and closed | In the tree, with title and buttons. Done returned focus to More | The same |
| Report a problem, after Actions was opened and closed | In the tree, with its title, text box and buttons | The same |
| Transfer, then Release, 40 times over | All 80 opened | All 160 opened, half of them with the More menu open |

Before those runs the build with the fix missed twice: Enter on Release did
nothing in one pass, and Enter on Actions did nothing in one round of an earlier
loop. Neither happened again, and the cause was not found.

Cancel in Report a problem does not return focus to its button, on macOS or
Windows, with or without the fix.

Nothing was edited or saved in FM. The 48 career files on Windows and the 11 on
the Mac had the same hash before and after, and the installed bridge files on
the Mac did not change.

## The bridge back in the Windows installer (23 December 2026)

The published Windows installers from 0.7.9 to 1.3.1 were built without the
bridge library. Cargo 1.100 added a folder level to a build script's output
path, so the app's build script looked for the library in the wrong folder and
only warned. The script now finds it in both layouts, and a release build
without it fails.

This run used the installer the Windows CI job built from `e0aa280c` (SHA-256
`9708bbbf11705f388c9245838fc43313dec7fff04e21c6f065c7693c1d3df529`, still
numbered 1.3.1), installed over 1.3.1 on Windows Server 2022. FM 27.2.1 (build
27314995), the disposable career FM-Lens-27314995-Windows (Arsenal, 19 July
2028). Nothing was saved in FM and Continue was not pressed.

| Check | Result |
| --- | --- |
| Windows CI job, Rust 1.100.1 | Pass. No missing-library line for the release build, and the job read the library back out of `FM Lens.exe` |
| Release build with the library missing, Cargo 1.99.1 on the test machine | Failed, as it should: `fmlens_bridge.dll is missing` |
| Khvicha Kvaratskhelia's Contract tab | England Active with Revoke. His Actions menu had Transfer and Release |
| Revoke | Pass. The app showed None and Request permit, and the probe no longer listed a permit |
| Undo from Changes | Pass. The app showed Active and Revoke, and the probe `England: active` |
| Probe health afterward | Pass on every line |

The probe is a separate program that reads the game itself. FM's own screens
were not opened for this check.

All 49 career files had the same hash before and after. The published 1.3.1 and
its app data were put back.

Not run: loans, transfers, injuries and free agent moves with this installer;
save, quit and reload; and the packaged Mac apps, which this change does not
touch.

## Release 1.3.2 (23 December 2026)

1.3.2 carries #388, #389 and #391 to #397. The runs in the first table, on FM
27.2.1 (build 27314995) with disposable careers, cover its parts. The packaged
app of the release as a whole is under The packaged app below.

| Change | Apple Silicon | Intel under Rosetta | Windows |
| --- | --- | --- | --- |
| Lists on connecting and sections opening (#388, #389), in the runs of `cf7eb413` | Run | Run | Run |
| The log of every change (#391) | Run | Run | Run |
| The shared UI library (#392) | Run | Run | Run |
| Offers, cup substitutions, bonus list (#394) | Run | Run | Run |
| Dialogs after Actions (#395) | Run | Run | Run |
| The bridge in the installer (#396) | Not affected | Not affected | Run, before `main` was merged in |
| Focus after closing a dialog (#397) | Run without FM | Run without FM | Run, FM open but not connected |

### Focus after closing a dialog (#397)

Windows, 23 December: the CI installer from run 51215533156 (`3acd4461`,
SHA-256 `26035fc3...`, without #395 and #396) against the published 1.3.1, with
FM running and FM Lens not connected. Focus was read through UI Automation after
each close. On 1.3.1 all 11 cases left focus on the page. With the change all
11 returned it: Report a problem and Wishlist to their own buttons (keyboard
then Cancel, keyboard then Escape, mouse then Cancel), Support FM Lens at the
foot of the app to its button (Done, Escape, mouse then Done), and Support FM
Lens opened from Settings to Settings (keyboard and mouse, Done). Keyboard
means focus was set on the button through UI Automation and Enter pressed; it
was not reached by Tab.

Apple Silicon and Intel under Rosetta: debug bundles built from the same
source, FM closed, buttons pressed through the accessibility API. Report a
problem and Wishlist closed with Cancel, and Support FM Lens closed with Done
from the foot, Settings and the Help menu, returned focus on both. On Intel,
11 of 12 repeats of the first two passed; in the other macOS returned no
window for the app, so focus could not be read. The cause is not known.

Not checked: any of this while connected to FM, sending a report or a wish, or
a real screen reader; on Mac, Escape and real clicks and key presses in the
packaged app (Escape is covered by `app/tests/dialog-focus.test.tsx`); on
Windows, Escape on Support FM Lens opened from Settings and Escape after
opening with the mouse.

### The packaged app

Mac: the universal release bundle built from the version commit before it was
squashed into `1af0da2b`, which has the same source. The published Mac files
were built again from `1af0da2b` and not run. FM was started with the helper
that bundle installs, first as Apple silicon and then as Intel under Rosetta, on
the career FM-Lens-Owed-Dec22 (Arsenal, 2 September 2026).

Windows: `FM Lens_1.3.2_x64-setup.exe` from Validate run 51225110962 on
`1af0da2b`, SHA-256
`26f7da5c8922c333593815221b479d13b8b839ba8fd89274b2c383f619819183`, installed
over 1.3.1 on Windows Server 2022, on the career FM-Lens-27314995-Windows.

| Check | Apple Silicon | Intel under Rosetta | Windows |
| --- | --- | --- | --- |
| Connects, version 1.3.2 | Pass | Pass | Pass |
| Injury added through the game's own action | Pass, undone | Pass, undone | Pass, healed |
| FA Cup substitutions, Default to 5 from 5 | Pass, undone | Pass, undone | Not run |
| Reject a transfer offer, withdraw a loan offer | Pass, FM stayed up | Pass, FM stayed up | Not run |
| Loan to another club, then Undo | Not run | Not run | Pass, except that the squad number stayed empty |
| Report a problem after Actions, focus back on Cancel | Pass | Not run | Not run |

Nothing was saved. On the Mac all 11 career files had the same SHA-256 before
and after. The empty squad number after undoing a loan is in 1.3.2.

### Not run for the release

FM restarted on Windows with this installer; days passing after a loan,
transfer or signing made with the installed Windows app; whether a freeze holds
over a game day; and a match under a changed competition rule. No connection
times were measured.

## Squad number after undoing a loan (23 December 2026)

FM empties the squad number in a player's own contract when a loan starts, and
ending the loan does not bring it back, so undoing a loan left him without a
number. Undo now writes the number he had, if it is still empty and nobody at
his club took it meanwhile. Undoing End loan does the same with a number set
while he was away.

### Windows

The installer was built on the test machine from `a5943f67` (SHA-256
`3496112E76AFE31556EDE71D1F782E0EE2914156F4473B82D19E7D06A646A138`, still
numbered 1.3.1) and installed on Windows Server 2022. FM 27.2.1 (build
27314995), the disposable career FM-Lens-27314995-Windows (Arsenal, 19 July
2028). Numbers were read with the probe, a separate program.

| Check | Result |
| --- | --- |
| Eberechi Eze, number 10, loaned to Norwich | On loan, number empty |
| Undo from Changes | Pass. At Arsenal with number 10, in the probe and on FM's profile |
| Number 97 set while on loan, then End loan | At Arsenal with number 97 |
| Undo of that End loan | Pass. On loan at Norwich again, number 97 kept |
| Undo of the loan with 97 in place | Pass. At Arsenal, 97 left alone |
| Loaned again from 97, Noni Madueke given 97, then Undo of the loan | Pass. Eze at Arsenal without a number, Madueke kept 97 |
| Loan and Undo once more, saved as a new career file and loaded again | Pass. At Arsenal with number 10, in the probe and on FM's profile |
| Probe health afterward | Pass on every line |

All 50 career files from before had the same hash afterward. The one new file
is the test copy. The published 1.3.1 and its app data were put back.

Not run on Windows: quitting FM before the reload, and days passing after the
Undo. The write has no unit test, because it needs a running game.

### Apple Silicon and Intel under Rosetta

The packaged debug apps were built for each processor from `a5943f67`. FM 27.2.1
(build 27314995), the disposable career FM-Lens-Owed-Dec22 (Arsenal, 2 September
2026). On the Intel run both FM and FM Lens ran as x86_64 under Rosetta. The
helper in FM was the released one already installed on the Mac.

| Check | Apple Silicon | Intel |
| --- | --- | --- |
| Eberechi Eze, number 10, loaned to Norwich | On loan, number empty | On loan, number empty |
| Undo from Changes | Pass. At Arsenal with number 10, in the probe and on FM's profile | Pass, the same |
| Probe health afterward | 14 of 14 | 14 of 14 |

Nothing was saved, and all 11 career files had the same hash afterward.

Not run on the Mac: the other rows of the Windows table, including save and
load, and an Intel Mac itself.

## Release 1.3.3 (23 December 2026)

1.3.3 carries #386, #387, #399, #402 and #403. The runs in the table, on FM
27.2.1 (build 27314995) with disposable careers, cover its parts, each before
the others were merged in.

| Change | Apple Silicon | Intel under Rosetta | Windows |
| --- | --- | --- | --- |
| App hardening and masked recordings (#387) | Run | Run | Run |
| Squad number after undoing a loan (#399) | Run | Run | Run |
| Focus on Settings while the app is busy (#402) | Run | Run | Run |
| The search for a hung game (#403) | Run with a stand-in game | Run with a stand-in game | Not affected |

The relay changes (#386) are live on the relay and not part of the app.

### The packaged app

Windows: `FM Lens_1.3.3_x64-setup.exe` from Validate run 51287738345 on
`2ae87cf9`, the version commit before it was squashed into `cd8ca89d`, which has
the same source. SHA-256
`5a01f2673b5e9acf55777d48c05c0818e52c82fda1f39941b16a4216b0c176cf`, installed
over 1.3.1 on Windows Server 2022, on the career FM-Lens-27314995-Windows
(Arsenal, 19 July 2028). The published installer comes from Validate run
51318727619 on `cd8ca89d`, SHA-256
`2408123911e099a9234560681e9afe4a5248a2964e1ce3833b63968f3ebe8a70`, and was
not run.

Mac: the universal release bundle built from `2ae87cf9`, opened as Apple
silicon. FM was started with the helper that bundle installs and reached its
start menu. No career was loaded, because FM could not be kept in front while
the Mac was in use, and the release was published without the rest. The
published Mac files were built again from `cd8ca89d` and not run.

| Check | Apple Silicon | Intel under Rosetta | Windows |
| --- | --- | --- | --- |
| Opens, shows 1.3.3 and all five lines of What's new | Pass | Not run | Pass |
| Connects to a career | Not run | Not run | Pass |
| Eze, number 10, loaned to Norwich City, then Undo | Not run | Not run | Pass. At Arsenal with number 10 |
| Injury added through the game's own action, then healed | Not run | Not run | Pass |
| Probe health afterward | Not run | Not run | 14 of 14 |

Nothing was saved. All 51 career files on Windows and all 11 on the Mac had the
same hash afterward, and 1.3.1 and its app data were put back on Windows.

### Not run for the release

Every check in the table marked Not run, and an action sent to a hung game,
outside the tests.

## Large mass edits and the FM Lens window (23 and 24 December 2026)

After an edit or an undo, FM Lens asked FM to redraw every edited player on his
own, and each request holds the window for about 80 ms on Windows. Past 20
different players, members of staff or clubs it now asks once for the open
screens. Undo also searched the whole list of changes twice for each change it
took back, and now finds each one directly.

The edit was the same everywhere: 1 added to Corners, Crossing, Dribbling,
Finishing and First Touch for every player with a current ability of 109 or
more. That is 48,774 changes for 9,755 players on Windows and 48,767 for 9,754 on
the Mac. The table gives the last moment the FM Lens window did not answer,
counted from the button press, and whether FM kept answering.

| | Windows before | Windows | Apple Silicon | Intel under Rosetta, two runs |
| --- | --- | --- | --- | --- |
| Apply | About 13 minutes | 63 s | 9 s | 24 s and 18 s |
| Undo | About 13 minutes | 63 s | 9 s | 24 s and 29 s |
| FM | Always answered | Always answered | Always answered | Always answered |

What is left of the wait is the writing itself.

| Check | Windows | Apple Silicon | Intel under Rosetta |
| --- | --- | --- | --- |
| Export after Apply | Pass. Only the five attributes of those players changed | Pass, the same | Pass, the same |
| Export after Undo against the one before | Pass. 0 of 30,998 players differ | Pass. 0 of 36,627 differ | Pass. 0 of 36,627 differ |
| A player's page open in FM through Apply and Undo | Pass on the first commit | Pass | Pass |
| One player's Corners raised by 1, then Undo, with his page open in FM | Pass. The page followed both | Pass, the same | Pass, the same |

After Apply, 8 values on Windows and 1 on Apple Silicon showed the same number as
before: they were so low that a step of 1 does not reach the next number shown.

Windows: the installer GitHub built from `7285e11d` in run 51453316290, SHA-256
`6f9710d5657c1cccfe6f2aec208452382c2ed79fd4ee5b040e33f7310de2c635`, FM 27.2.1
(build 27314995), the disposable career FM-Lens-27314995-Windows (19 July 2028).
The first commit, `366f98c3`, was tested the same way with the installer from run
51445028942, SHA-256
`f4c41549af9da7d4b2583fbb3b3c6c4490902737aeb60f3345435d3bdbbe710b`. It has only
the change to the redraw. Undo left the window without an answer for 72 s there,
18 s on Apple Silicon and 77 s to over 90 s under Rosetta.

Mac: packaged debug apps built from `7285e11d` for each processor, with FM started
on the helper built from the same source, and a copy of the Arsenal career (2
September 2026). On the Intel run FM and FM Lens both ran as x86_64.

Nothing was saved. All 54 career files on Windows and all 11 on the Mac had the
same hash afterward, and 1.3.1 and its app data were put back on Windows.

Opening Changes checks the whole edit log, and an edit or undo made during that
check waits for it, with the window not answering and FM's screen behind until
then. With 195,000 entries in the log the wait was 3.4 to 3.6 s on Windows. The
debug apps are slower: 22 s on Apple Silicon with as many entries, and 37 s under
Rosetta with 390,000. The edit log came before this change, and this change does
not touch it.

Not run: a save and reload after a mass edit with this change, the largest mass
edit of staff or clubs, and an Intel Mac itself.

## Editing while Changes checks the edit log (24 December 2026)

An edit or undo made while Changes checked the edit log waited for the whole
check, and so did the first edit after opening FM Lens. The check now reads a copy
and leaves the log free, and the first edit finds the end of the log without
checking it.

Every run used the same edit log of 195,104 entries (76 MB). Changes was opened and
Undo pressed about half a second later. The table gives the longest time the FM
Lens window did not answer.

| | Windows before | Windows | Apple Silicon | Intel under Rosetta |
| --- | --- | --- | --- | --- |
| First edit after opening FM Lens | 1,912 ms | 133 ms | Under 1 s | Under 1 s |
| Undo during the check | 3,474 ms | 49 ms | Under 1 s | Under 1 s |

On the Mac the window is asked every quarter of a second and counted as not
answering after 1 s, and it never was. Before this change the undo waited 22 s on
Apple Silicon with as many entries and 37 s under Rosetta with 390,000, in the run
of the section above.

| Check | Windows | Apple Silicon | Intel under Rosetta |
| --- | --- | --- | --- |
| The value in FM followed the edit and the undo | Pass | Pass | Pass |
| Three undos in a row during one check | Pass. 51 ms at most | Not run | Not run |
| Undo during Export full log | Pass. 43 ms | Pass. Under 1 s | Pass. Under 1 s |
| Log and exported file: every hash, number and link checked by a separate script | Pass. 195,114 and 195,113 entries | Pass. 195,108 and 195,107 | Pass. 195,108 and 195,107 |
| One digit changed in the log beforehand | Not run | Pass. Changes named entry 77,173, and an edit and an undo went on without a wait | Not run |

Windows: the installer GitHub built from `615e86ef` in run 51461632583, SHA-256
`26203c1e7c056b7f5f18e7530eb3ad0885b41f63e2e6463df94d9de7edd5f6ef`, FM 27.2.1
(build 27314995), the disposable career FM-Lens-27314995-Windows. The runs before
the change used the installer of the section above, from `7285e11d`.

Mac: packaged debug apps built from `615e86ef` for each processor, with FM started
on the helper built from the same source, and a copy of the Arsenal career (2
September 2026). On the Intel run FM and FM Lens both ran as x86_64.

Nothing was saved. All 54 career files on Windows and all 11 on the Mac had the
same hash afterward, and 1.3.1 and its app data were put back on Windows.

Not run: a save and reload, a check while a mass edit is being written, and an
Intel Mac itself.

## Release 1.3.4 (24 December 2026)

1.3.4 carries #385, #390, #410, #412, #413 and #414. The runs in the table, on FM
27.2.1 (build 27314995) with disposable careers, cover its parts, each in the
packaged app of its own branch. The sections above have the details.

| Change | Apple Silicon | Intel under Rosetta | Windows |
| --- | --- | --- | --- |
| Bridge, launcher and write guard (#390) | Run | Run | Run |
| An update put in place only as FM Lens ends (#410) | Run | Run | Run |
| Stacks without a guard page refused (#412) | Not affected | Not affected | Run |
| Large mass edits and their undo (#413) | Run | Run | Run |
| Editing while Changes checks the edit log (#414) | Run | Run | Run |

The builds that ran #413 and #414 both had #390, #410 and #412 in them, but neither
had the other. After those runs only the version, its texts, the build scripts and
three packages changed: serde_json 1.0.157, url 2.5.9 and form_urlencoded 1.2.3.

### Not run for the release

The final build with a career loaded, on any of the three. A save and reload after
a mass edit, the largest mass edit of staff or clubs, and an Intel Mac itself.

## Release 1.3.5 (27 December 2026)

1.3.5 carries #417 and the disk image fix. #417 only satisfies the lints of Rust
1.101 and does not change what the app does.

`hide_extensions` in `scripts/dmg/settings.py` gave the app in the disk image a
`com.apple.FinderInfo` attribute, which `codesign --verify --deep --strict` refuses.
Two disk images were built from the published 1.3.4 app, one with the setting and
one without:

| Check on the app in the mounted image | With the setting | Without |
| --- | --- | --- |
| `codesign --verify --deep --strict` | Refused | Pass |
| Name shown | FM Lens | FM Lens |

### Not run for the release

1.3.4 or 1.3.5 with a career loaded, on any of the three. The Mac's screen was
locked when the 1.3.4 run was due. A save and reload after a mass edit, the largest
mass edit of staff or clubs, and an Intel Mac itself.
