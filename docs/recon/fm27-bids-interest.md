# FM27 transfer offers and interest: where a player's are kept

Build 27314995 (27.2.1), Apple Silicon. Read from the game's code first, then from a running game on a career copy on
17 December 2026 and compared with FM's Transfer Status screen (docs/EDITING-VALIDATION.md, Offers and interested
clubs). Windows was read from a running game on 22 December 2026; the Intel half from the binary only. Intel is laid
out as ARM64, and on Windows the two lists sit 0x30 further from the person block (`[P + 0x320]` offers,
`[P + 0x340]` interest, with `person_block = 0x288`), while an offer is the same on all three and its clause data
differs only in the size of an instalment. Addresses are RVAs in the ARM64 half. "TM" is the transfer manager, "P" a
player object.

## Offers

An offer is one of the transfer manager's objects, the ones `[future_transfer]` already reads once a move is agreed
for a later day: the vector of pointers at TM+0x20, where an offer's position is its id.

A player's own list: `[person_block + 0x68]` is null, or points at a `(begin, end)` of u32 offer ids (getter
0xCD9C30, walked by the finder at 0x18647CC). The game leaves the ids of dropped offers in it, as -1 or naming an
empty slot, so a reader checks each: the offer's id at +0x5C is the id asked for and its person is the player.

| In an offer | Type | Holds | Evidence |
| --- | --- | --- | --- |
| +0x00 | pointer | the class: `FULL_TRANSFER_OFFER`, `LOAN_OFFER`, `TRIAL_OFFER`, `ENQUIRY_OFFER`, `B_CLUB_MOVE_OFFER`; named `.?AVLOAN_OFFER@@` on Windows and `10LOAN_OFFER` on macOS | read live |
| +0x38 | pointer | the player's identity block, or a stand-in the game has not looked up | code |
| +0x40 | pointer | the bidding team | matches FM |
| +0x50 | pointer | the selling team, once the game has looked it up; null for a free agent | read live |
| +0x58 | s32 | the fee up front, pounds | matches FM with instalments |
| +0x5C | s32 | the offer's id | code, read live |
| +0x74 | date | the day the offer was made | matches FM's Offer Date on three players |
| +0x8D | u8 | status | see below |
| +0xA8 | pointer | the offer's clause data, null when it has none | read live |

Other dates sit at +0x6C, +0x70, +0x78 and +0x7C; what they are is not established.

Clause data (200 bytes): `(begin, end, capacity)` lists of 8-byte entries, an s32 amount first, then a count and a
type byte.

- +0x00: instalments. FM's Value column is the fee up front plus these: 473,164 + 201,348 shows as £675K, and
  2,701,125 + 438,220 as £3.1M.
  On Windows an instalment takes 12 bytes: the amount, the count at +0x04, 0x7F at +0x05 and the months between two
  at +0x08. The conditional fees below stay at 8 (read live on 22 December 2026).
- +0x18 and +0x30: fees due on a condition, one entry seen live in each. FM marks an offer that has any with a plus
  after the value. +0x48 and +0x60 are lists of the same kind in the code (docs/recon/fm27-transfer-terms.md,
  section 3) and were empty in the offers read.
- +0xC4 and +0xC5: sell-on percentages of the fee and of the profit (20 seen at +0xC5), not read by the app.

A finished offer can keep a pointer to clause data the game has freed (one enquiry did), so the app reads the clause
data of live offers only.

Status, counted over every player's list on the test career:

| Status | Seen on | Taken as |
| --- | --- | --- |
| 0 | 2 transfers | live: a bid awaiting an answer; FM lists it under Offers |
| 8 | 145 transfers | live: FM lists it under Offers, the player shows Bid |
| 19 | 183 transfers | live: agreed for a later day (the Future transfer the app already shows) |
| 2, 3, 15, 16, 20 | the rest | finished |

The game's own mask of finished statuses (0x0211801C) also names 4 and 25, which were not seen.

## Interest

`[person_block + 0x88]` is null, or points at a sorted `(begin, end)` of u32 club indexes. A club's index is the u32
before its UID. The app maps an index to its club through its own list of clubs, built once for a session, and
checks the index of each club it finds. 1,380 players had a list, 2,136 clubs in all, and every one resolved.

FM splits these into Active Interest and Rumoured Interest, and leaves out a club that has an offer in. The level is
not on the player: it is in the club's own records under `[club + 0x108]`, which are not read. The app shows one
list, without the clubs that have a live offer.

Compared with FM: Djené (Getafe) had Abha, rumoured, in both. Eddy Doué had Bournemouth in both, and Middlesbrough
in the game's list and under Offers in FM.

## Adding and removing an interested club

The game keeps the list with two routines, `(owner, club)`, where the owner is the object that holds the list.

| | ARM64 27.2.1 | Intel 27.2.1 | Windows 27.2.1 | Owner | List in the owner |
| --- | --- | --- | --- | --- | --- |
| add | 0xCE2288 | 0xD8B620 | 0x19EAF20 | macOS: the person block. Windows: the person block + 0x28 | macOS +0x88, Windows +0x90 |
| remove | 0xCE37D8 | 0xD8CE00 | 0x19EBD20 | the same | the same |

Add returns 0 for a null club and for the person's own club. Otherwise it puts the club's index in the sorted list,
making the list's 24-byte header first where the pointer was null, and calls 0xCE29D0 on the owner, which works a
u16 at owner +0x100 out again. Remove takes the index out, frees the list and nulls the pointer when it was the last,
and ends in the same 0xCE29D0. Neither was seen to touch the club's own records under `[club + 0x108]`, where FM's
Active or Rumoured level is. The Windows remove is a jump into protected code, as `withdraw_offers` and
`remove_work_permit` are there; its address is inferred from the add beside it.

The layouts place the owner as `[bid] interest_owner`, and the action is off where a layout has none. The app
refuses a club that is listed already, one that is not listed on a remove, and the player's own club, and reads the
list again after the call.

In a running game on ARM64 (17 December, [EDITING-VALIDATION.md](../EDITING-VALIDATION.md#interested-clubs-added-and-removed-on-apple-silicon-17-december-2026)):
an added club showed at once on FM's Transfer Status page under Rumoured Interest, type Transfer, reason Unknown,
for a player with no list and for one with a list of FM's own. Removing FM's own club and adding it back kept its
reason, so the reason is not in this list. The lists held through save, quit and reload. Nothing was advanced past
Continue.

## Withdrawing a player's offers

`withdraw_offers` (ARM64 27.2.1 0x2DA6BA4, Intel 0x30BE8A0, Windows 0xD11E30) is in every profile already, so it
needs no new bridge. The app calls it as `(TM, identity, 1, 0, 0, 0, 0)`. It walks the person's offers, skips the
statuses in mask 0x0211C01C (2, 3, 4, 14, 15, 16, 20, 25) and cancels each of the others through the game's own
cancel routine (0x2D71BE0, kind 1), which sets status 16 and drops the dated transfer. It does not skip status 19, an
agreed move, so the app refuses while any live offer is agreed: that one is Cancel transfer's job. There is no way
to name one offer in this call: it is all of a player's live offers or none.

On Jakov Medić (UID 24055490) offers 698 and 699 went from status 8 to 16, and the offers of other players
(700, 702) stayed at 8. The offer ids stay in the player's list as finished records.

## Ending one offer

| Routine | ARM64 27.2.1 | Intel 27.2.1 | Windows 27.2.1 | Arguments as read |
| --- | --- | --- | --- | --- |
| withdraw one offer | 0x2D711D0 | 0x3085940 | 0xCD6CD0 | `(TM, &offer, 0, 1, 0, 1, 0)` as the user's own handler passes them |
| reject an offer | 0x2DD1110 | 0x30EC9F0 | 0xD41120 | `(TM, &offer, 0, ...)`, not traced to a user call |
| accept an offer | 0x2D7FDB8 | - | - | not called by the app: starts contract talks; not safe to call alone |

`&offer` is a slot, a pointer and a u32, that holds a reference to the offer. The count is the u32 at offer+0x08. The
two routines treat the slot differently: withdraw leaves it as it was, reject gives its reference back and empties it.
So what is left must be released through the slot, never by the offer's address. `ref_assign` (ARM64 0x79DB58, Intel
0x7D7CA0) with an empty second slot does that, and does nothing for a slot that is empty already.

The Mac profiles released it by address with `ref_drop` until 22 December. After a reject that was one release too
many: the count reached 0, the offer was destroyed while the game's offer table still pointed at it, and FM crashed
soon after. Withdraw was not affected.

On ARM64 in a running game (22 December), a live offer at rest had a count of 2, and 1 after either call with
`ref_assign`: status 2 after a reject, 3 after a withdraw. Windows gave the same the same day, called at its own
addresses. The Intel addresses come from reading the binary only; neither routine was called there.

Writing either list directly would leave the club's records out of step, so edits go through these or stay off.
