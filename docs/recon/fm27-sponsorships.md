# FM27 club sponsorships: records and the game's add and remove routines

Build 27154886 (27.2.0), macOS ARM64 slice (UUID ACF6B30F-5992-3577-A193-257A78A01735). Read from the slice and
from a running game on a disposable career copy dated 2 June 2028. The Intel slice has the two
routines from 15 December 2026, matched in the file and not run (see "The Intel slice" below). Windows adds
and removes deals too, by its own route, run on build 27314995 ([fm27-windows-club-vision.md](fm27-windows-club-vision.md)).

## The record

Club +0x130 points to a list header whose vector holds pointers to 24-byte records.

| Offset | Type | Meaning |
| --- | --- | --- |
| +0x00 | date | Start date |
| +0x04 | date | End date |
| +0x08 | i32 | Total |
| +0x0C | i32 | Amount per season |
| +0x10 | u16 | 0 in every record read |
| +0x12 | u16 | The club's reputation when the deal was agreed |
| +0x14 | u8 | Kind: 1 main kit, 3 stadium, 4 general, 7 club membership, 16 continental competition, 19 shirt sleeve, 22 kit manufacturer |
| +0x15 | u8 | 1 in every record read |
| +0x16 | u16 | 0 in every record read |

## The routines

- `0xE468E8(club, total, years, flag)` allocates a record, fills it as kind 10 starting today, and links it to
  the end of the club's list. FM Lens calls it with £1 for one year, checks that exactly one record of that shape
  appeared at the end, then writes the chosen kind, amounts and end date over it through the guarded patch path.
  If that write fails, the game takes the record out again.
- `0xE45614(list, position)` erases the pointer at that position and frees the record. FM Lens finds the position
  from the record's address at the moment of the call and first checks the record still holds the bytes it read.
- The game's own "new general deal" routine at 0x2706BA8 also sends news and books money. It is not used.

## The list moves

Within about 20 seconds of an add the game sorts the list by amount per season, largest first, and it reorders
the list again when it renews deals. A position in the game's list is therefore not an identity. FM Lens numbers
a club's deals by record address, shows them largest first, and resolves a number to a record again on every
edit, removal and undo.

## Not established

What the flag argument of the add routine does (FM Lens passes 0), whether kinds other than 1, 3, 4, 19 and 22
are safe to create (they are not offered), what FM does when an added deal expires or comes up for renewal, and
relegation clauses on a deal.

## The Intel slice

Matched in the game file on 15 December 2026, builds 27154886 and 27314995; neither routine was run against a game
on Intel. The two halves keep their functions in the same order, so each routine sits at the same place among its
neighbours, with the same sequence of sizes and call counts on either side.

| Routine | arm64 | Intel |
| --- | --- | --- |
| `add_sponsorship` | 0xE468E8 | 0xF08900 |
| `remove_sponsorship` | 0xE45614 | 0xF07560 |

On Intel `add_sponsorship` takes the club in rdi, the total in esi, the years in edx and the flag in ecx, calls
the record's filler and tail-jumps to the list's insert, as on arm64. `remove_sponsorship` takes the list in rdi
and the index in rsi. 0xF08D20 next to it is a sibling taking a club and one integer, not this routine. Both are
at the same addresses in both Intel builds, the same bytes once calls and rip-relative operands are masked. The
list at club +0x130 and the record are the Mac layout both halves share.
