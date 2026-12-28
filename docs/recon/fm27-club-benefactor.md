# FM27 club benefactor: the finance record's backer type

Build 27154886 (27.2.0), macOS ARM64 slice (UUID ACF6B30F-5992-3577-A193-257A78A01735). Read from the slice, from
FM's own data files and from a running game on a disposable career copy dated 2 June 2028. The offset sits in
profiles/fm27/layout-macos.toml (`club_finance.benefactor`), which every macOS build and the Intel half share;
only this build on Apple Silicon was read. Windows is placed since 16 December 2026 and was read there, not edited ([fm27-windows-club-vision.md](fm27-windows-club-vision.md)).

## The byte

The club finance record (club +0x150, `balance` at +0x0C) holds a signed byte at +0x34.

- The database property routine at 0xEB7BE0 lists the record's fields by name. It pairs the string `sugar_daddy`
  (0x51E280F, referenced at 0xEB7F28) with a one-byte load and store at record +0x34, between `bank_balance` and
  `wage_budget`.
- The season finance routine at 0x203292C reads the byte and builds `SUGAR_DADDY_WITHDRAWS_FUNDING_NEWS`. The budget
  routines at 0xEE4F60 and 0xEE3464 branch on the values 1, 2 and 4.
- The bytes at +0x30 to +0x33 are separate flags and are not mapped.

## The values

FM's data file `sugardaddy.edt` names three kinds and describes them. FM Lens shows them under these names:

| Value | FM Lens | The data file's description |
| --- | --- | --- |
| 0 | None | |
| 1 | Foreground | Money for the club to spend |
| 2 | Background | Spends enough to make the club a force at its level |
| 3 | Underwriter | Covers any loss at the end of the season |
| 4 | shown as 4 | Not named in the data file or in the game's strings |

On the disposable copy `fmlens-probe backers` counted 21,041 clubs at 0, 35 at 1 (Manchester City, Arsenal,
Chelsea, Paris Saint-Germain, Newcastle United, Al Hilal), 184 at 2, 348 at 3 and 67 at 4 (AS Monaco, Bristol City,
FC Nantes). The game's code tests for 4, so it is a real value, but nothing found names it. FM Lens reads it,
lets it be replaced by 0 to 3, and Undo puts it back; it cannot be chosen.

## What is not known

- FM has no screen that shows the kind, so there is nothing in the game to compare a read or an edit with.
- No season end was played after an edit, so the effect on budgets, losses and the withdrawal news is not observed.
- The data file's "Alter Starting Finances" flag is not mapped.
- The Intel half was not read, and no edit was made on Windows.
