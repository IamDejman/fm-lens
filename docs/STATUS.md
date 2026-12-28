# Status

Which builds, platforms and editor features have evidence, and the limits of each.
docs/EDITING-VALIDATION.md has the full record of every run.

## Verified builds

- The verified target is FM27 27.2.0, Steam build 27154886: native ARM64 module
  UUID ACF6B30F-5992-3577-A193-257A78A01735, Intel
  523F319A-C8DA-3ECC-AD7F-BCCFAA17FE67. It passed the docs/PATCH-VALIDATION.md
  run on 10 December on Apple Silicon, under Rosetta and on the Windows test
  box (Windows Server 2022 only); see the FM27 Steam build 27154886 entry in
  docs/EDITING-VALIDATION.md. Every function and static moved in it and the
  layouts held (docs/recon/fm27-steam-27154886.md). The Game Pass 0.9.2701.0
  and 0.9.2667.0 and Epic 27.1.0 profiles are ported from upstream and
  unchecked against a game. Build 27314995 (27.2.1, 15 December) has all three profiles (ARM64 UUID
  82818D44-7C55-3BFB-A26A-8A1DCE7805C9, Intel
  0C3C149C-84F0-3E0D-92F7-773921574D79). They passed a shorter run that day on
  Apple Silicon, under Rosetta and on the Windows test box: field edits, undo,
  work permit, loan, save and reload, plus an injury and Max tactics on
  Windows, not the other actions (docs/recon/fm27-steam-27314995.md). On
  Windows a transfer, a release and a heal also showed in FM and were undone
  on 22 December, without a save and reload. The same day a transfer, a
  release and an added injury showed in FM on Apple Silicon and under Rosetta,
  also without a save and reload. Build 26797085 (27.1.1) passed the same run on 24 November; every
  function moved a little (docs/recon/fm27-steam-26797085.md). Its profiles
  remain. Build 26620374 (27.1.0)
  passed the same run on 17 November; every function and static moved in it and
  the club finance record's corporate byte moved by four
  (docs/recon/fm27-steam-26620374.md). Its profiles remain.
  Build 26577676 (27.0.1) passed the same run on 12 November and the first
  27.0.1, build 26385295, on 10 November; their profiles remain. Most field, in-game and
  persistence evidence is from 27.0.0, build 26340721 (ARM64 UUID
  F4540355-2186-39CB-9119-C706A6A35346), whose profiles remain. The object
  layouts are unchanged in 27.0.1, but evidence dated before 10 November was
  not rerun there. Reinspect after game updates. The Intel half ships in the
  universal app.
- Offline verification covered FM Lens with network access denied against an
  already-running game, not a fresh Steam Offline Mode launch.

## Current editor boundaries

- Mapped player/staff/club fields are enabled on known builds. Windows has
  bounded app edit/undo checks on Server 2022. Edits held there through a save,
  quit and reload on 8, 10, 12, 22 and 26 November and 22 December; the roadmap's
  Platform evidence names them. The other fields have no such check. The published Windows
  installers from 0.7.9 to 1.3.1 left out the bridge, so the game's own
  actions (work permits, loans, transfers, injuries and the rest) are off in
  them. The 1.3.2 and 1.3.3 installers have it: a loan with Undo and an injury
  worked with each in game, unsaved. The Windows evidence for the other actions
  is from other builds. On Intel, edits saved under Rosetta held through a reload
  on 22 December only. The field catalog lists 180 player, 112 staff and 17
  club definitions. This does not mean every field has passed an in-game
  persistence test.
- A copied-career test demonstrated Saka finishing 15 -> 16, memory readback,
  conditional undo, saving, a full FM quit/relaunch, and FM displaying 16 after
  reloading the edited copy. See the validation document for the exact sequence.
- Clone/templates use versioned JSON with stored values and a strict whitelist:
  ability, attributes, personality, positions and traits. Never serialize raw
  addresses or allow imported identity, nationality, contract or club fields.
  Resolve against the destination layout; preview and use conditional batch
  apply/undo. The library lives locally, not in the repository.
- Staff attribute freeze is remembered for the save with the player and money
  freezes, and turned back on when FM Lens reconnects to that save. It holds
  only while FM Lens is connected. It stayed on over a 31-day holiday and came
  back on after FM restarted (8 November); no check has shown it stopping a
  real staff decline. Do not describe any freeze as stored in the save or as
  holding while FM Lens is closed.
- The nation browser lists nations represented by loaded players, staff and
  competitions, and every nation of the game's nation table where the build
  profile places it (251 nations read on Windows on 13 November, not read on
  macOS; the list falls back when the table does not check out). Guarded nation editing exists for
  mapped fields. On ARM64, England's population, men's reputation and
  nationality rules passed the 5 November save/quit/reload checks; not every
  nation field or platform has that evidence. Synthetic nation row IDs must never be mutation UIDs;
  mutation targets require the actual UID and current record.
- The stadium browser lists senior stadiums, one row per ground with every club
  that plays there, then the other stadiums of the game's stadium table where
  the build profile places it, on the same terms as the nation table (18,765
  read on Windows on 13 November). The list is read-only; a club's profile
  renames its ground, changes the capacities or moves the club to another
  ground. Competitions (substitutions, VAR, goal-line technology) and awards
  (prestige, ages, games) have a few mapped edits, listed with their evidence
  in docs/ROADMAP.md; the rest of their rules data is read-only and
  does not establish editing support.
- Officials have mapped CA/PA, reputation, birth-date and refereeing attribute
  edits. Readback after Continue is recorded, and a refereeing attribute held
  through a save and a load on Windows on 15 November. FM has no screen to
  compare them with.
- Player promises can be read and an existing open promise closed with
  conditional undo on macOS and Windows (Windows checked on 8 November).
  Creation and broader edits remain research. A build whose layout does not
  place promises reports unavailable data rather than No promises.
- Max cohesion and Max tactics have bounded ARM64 game/persistence checks,
  not complete simulation validation. Cohesion raises existing club entries
  only; tactics undo leaves some manager knowledge. See the roadmap.
- Club vision, objectives, sponsorships, debts, the benefactor and extra staff
  places are placed on Steam builds 27154886 and 27314995 only. Adding, removing
  or changing an affiliation is built on macOS ARM64 only.
- Youth-intake lifecycle, complete contracts/loans, broader nation settings and
  competition/award editing remain incomplete. docs/internal/EDITOR-BACKLOG.md
  lists what is open. Unsackable and squad registration
  at any time are manager flags, shown without an experimental label. The
  registration flag and an outside-window registration survived save/reload on
  ARM64; protection from dismissal remains unverified. Club and national-team
  moves must use the game's action handlers, never raw pointer writes. Club
  moves are implemented with irreversible job side effects. Taking a senior
  national team's job is implemented on Windows, run on build 26577676, the same way
  (the club job stays, the team's manager is dismissed, a national job held
  before is left); macOS is not built. Leaving a job remains research (see
  docs/recon/fm27-manager-moves.md).
- Future-transfer cancellation has bounded ARM64 game inspection and save/reload
  evidence from 7 November, not comprehensive deal-type/finance consistency.
  Undo agrees it again only for a signing FM Lens agreed this session (Windows,
  15 November). Windows action and app-edit evidence is listed separately in
  docs/EDITING-VALIDATION.md. Windows offsets cannot be copied into native ARM64.
- Transfers and other structural actions require linked-record validation,
  including history, finances, registration and simulation boundaries. A changed
  club pointer is not proof of a consistent transfer.
