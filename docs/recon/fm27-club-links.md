# FM27 club links: the record and the game's add and remove routines

Builds 27154886 (27.2.0) and 27314995 (27.2.1), read from the game's code. The add, fee and first option edits, remove and undo of remove were run on Apple Silicon 27314995 on 16 December
(docs/EDITING-VALIDATION.md, Ground moves and affiliations); Intel and Windows are unrun.

## The record

Club +0x118 points to the list of the club's links. A link is 0x38 bytes and both clubs list the same record.

| Offset | Type | Meaning |
| --- | --- | --- |
| +0x00 | pointer | Senior club |
| +0x08 | pointer | Other club |
| +0x10 | u32 | Annual fee |
| +0x14, +0x18 | u32 | Set by the game |
| +0x1C | u32 | Terms: 0x4 loans to the other club, 0x8 first option on its players, 0x200 a fee is paid |
| +0x20 | date | Start |
| +0x24 | date | End (1 January 1900 for none) |
| +0x30 | u8 | Kind |

FM Lens edits kinds 1 (from the database), 3 (agreed during a career) and 0x10 (partnership). Second teams,
academies, women's sides and the rest are shown and left alone. Kind 0x19 between a club and a stadium's owner
makes the rent there zero (docs/recon/fm27-ground-moves.md).

## The calls

| Item | ARM64, both | Intel, both | Windows 27.2.0 | Windows 27.2.1 |
| --- | --- | --- | --- | --- |
| `add_club_link` | 0x10B332C | 0x119A7A0 | 0xB25100 | 0xB25540 |
| `remove_club_link` | 0x114EADC | 0x124CCC0 | 0xBB3370 | 0xBB37B0 |
| `club_link_table` | 0x580EFB8 | 0x5DBD388 | 0x58D85C8 | 0x58D95C8 |

The table static is the one the profiles call `awards`. Each pair of builds was matched on the routine's size and
its instructions with addresses masked. Only the ARM64 profiles carry these entries.

`add_club_link(table, senior UID, other UID, kind, terms, &start, &end, word 0x14, word 0x18, fee, four bytes)`
makes the record, lists it with both clubs and returns it. `remove_club_link(table, senior club, other club, 1)`
takes clubs as pointers, removes the link from both lists and frees it.

## Why Intel and Windows are not enabled

`add_club_link` takes fourteen arguments. ARM64 packs the last six into two stack slots, so the call fits the
twelve arguments a bridge step carries. Intel and Windows give each its own slot, which needs fourteen. Until the
bridge carries more, adding a link cannot be called there, and removal is held back with it so the two stay
together. On Windows the routines also keep the link vector at table +0x850, not +0x908; FM Lens never reads that
offset itself.
