# FM27 club sponsorships: records and the game's add and remove routines

Build 27154886 (27.2.0), macOS ARM64 slice (UUID ACF6B30F-5992-3577-A193-257A78A01735). Read from the slice and
from a running game on a disposable career copy dated 2 June 2028. Windows and the Intel slice are not mapped:
`add_sponsorship` and `remove_sponsorship` exist only in profiles/fm27/steam-27154886-macos-arm64.toml, and every
other build offers neither action.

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
