# FM27 ground moves: the game's routine for a move to a rented stadium

Builds 27154886 (27.2.0) and 27314995 (27.2.1), read from the game's code on all three platforms. The move and its undo
were run on Apple Silicon 27314995 on 16 December (docs/EDITING-VALIDATION.md, Ground moves and affiliations); the
other builds and platforms are unrun.

## The calls

| Call | ARM64 27.2.0 | ARM64 27.2.1 | Intel, both | Windows 27.2.0 | Windows 27.2.1 |
| --- | --- | --- | --- | --- | --- |
| `stadium_rent` | 0xEBE6F8 | 0xEBE6F8 | 0xF868E0 | 0x147D440 | 0x147D880 |
| `move_to_stadium` | 0x3A0E824 | 0x3A0E82C | 0x3DFABA0 | 0x3798390 | 0x3798700 |

Each pair of builds was matched on the routine's size and its instructions with addresses masked. On Windows 27.2.1
`move_to_stadium` is the only function of that size near the old address, and it matches.

`stadium_rent(unused, club, stadium)` returns the yearly rent the club would pay there. It returns 0 for no stadium,
and when a club link of kind 0x19 joins the club and the stadium's owner.

`move_to_stadium(club, old stadium, new stadium, pointer, rent, byte, make news)` moves the club. The pointer is
only tested for null. With `make news` set it writes the changed-rented-stadium news item, using the byte. FM Lens
passes a null pointer, the rent `stadium_rent` gave, and no news. The routine adds a club history event (type 0x43)
and calls the stadium manager's change routine (ARM64 27.2.0: 0x402B584).

## What the stadium manager's change does

It does nothing when the team or the new stadium is null, or the team plays there already. Otherwise:

- The club's teams that played at the old stadium point at the new one (team +0x78).
- New stadium: flags at +0xAB gain 0x90. Its opening date (+0x30) becomes today only when it was unset or in the
  future. Pitch fields (+0x70, +0x74, +0x98, +0x9A, +0xA4, +0xA6) are filled only when zero. Capacity (+0x7C) is
  held to 140,000. When the move is not a rental, the owner (+0x90) becomes the club and +0xB7 becomes 1; a rental
  records the rent through the manager instead. Where that rent is kept was not found in the code.
- Old stadium: when the moving club owned it, the owner is cleared and +0xB7 becomes 2. When no other team plays
  there, +0xBA also gains 0x104.

## Undo

FM Lens keeps both stadium records (0xC0 bytes) from before the move. Undo runs the same routine back to the old
stadium with no rent, then puts back the bytes the two calls wrote in +0x30..0x34, +0x70..0x80 and +0x90..0xC0, each
only where it still holds what the move left. It refuses when the club has moved again. The history event and
whatever the manager recorded for the rent are not taken back.
