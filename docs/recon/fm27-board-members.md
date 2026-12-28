# FM27 board members: owners, chairpersons and directors (Steam 26577676, Windows)

Scope: how the game ties an owner, chairperson, president, managing director or director to a
club, what else points at such a person, and what a change of board member would have to write.
Method: read-only probe readings (`club`, `staff`, `lists`, `refs`, `holders`, `dump`, `find`,
`types`) on a copy of a career, game date 28 January 2028. Seven clubs were read: Manchester
United, Inter Miami, Arsenal, Chelsea, Barcelona, Newcastle United and Wrexham. The readings
wrote nothing. Two guarded swaps were then tried on copies of that career (section 7).
Addresses are RVAs (game_plugin.dll+0x...). macOS was not read.

Offsets are from the staff object start unless another record is named.

## Summary

| Item | Status | Confidence |
|---|---|---|
| 1. Where a club keeps its board | found | high (seven clubs) |
| 2. Board contract record | found | high for layout, low for `+0x24` |
| 3. Staff record on Windows | found | high |
| 4. Everything else that points at a board member | found | medium |
| 5. People without a club | found | medium |
| 6. The game's own board classes | names only | low |
| 7. Changing who holds a seat | two swaps tried, one moving a seat's place in the list | medium |
| 8. Removing or adding a seat | not safe yet | - |
| 9. A player as a board member | not possible | high |

## 1. Where a club keeps its board

Status: found.

Where:
- Club object `+0x110` is a pointer to a 0x20-byte block: `+0x00` first entry, `+0x08` end,
  `+0x10` end of room. Each entry is a pointer to a staff object start.
- `+0x18` of that block was zero at all seven clubs on the first readings. After a second
  career load in the same FM process it held a pointer at four of the seven, two of them
  clubs no swap had touched. It is not part of the list.
- The list held every board member and nobody else at all seven clubs: Manchester United 15,
  Chelsea 7, Newcastle United 7, Wrexham 9, Arsenal 3, Inter Miami 2, Barcelona 1.
- Jobs seen in the lists: 4 chairperson, 6 director, 8 managing director, 66 owner,
  70 president. This matches `BOARD_JOBS` in `crates/fmlens-core/src/best.rs`.
- Entries are in ascending uid order at all seven clubs, not by job. The owner was first at
  Manchester United, a director first at Newcastle.
- Count equals room at every club on 28 January 2028, so the list starts full. After FM
  replaced a Manchester United director by itself (section 7, Trial), that club's list sat in a
  new block with 15 entries and room for 22. A save and load put it back in a block with room
  for 15.
- FM shows the board on the club's Staff page (First Team, Staff, All Staff) with the jobs
  Owner, Chairperson and Director. FM's search does not find board members.
- The medical, coaching and scouting lists at club `+0x60`, `+0x78` and `+0x90` hold no board
  member. Nothing in the team records points at one.
- Club uid is at club `+0x0C`. Club records are 0x170 apart.

Guard: the club's uid matches, `+0x110` is not zero, count is 1 to 60 and no more than room,
the entries are in ascending uid order, and every entry is a staff object whose contract names
this club's senior team with a board job.

## 2. Board contract record

Status: found. The meaning of `+0x24` is a guess.

Where:
- 0x28 bytes, vtable `+0x4C05078`. Records of different clubs sit back to back in one block.
- `+0x08` person block of the holder (staff object `+0x100`).
- `+0x10` team and `+0x18` senior team. Both were the club's senior team for all 44 board
  members read.
- `+0x20` wage per week, u32. Zero for most directors.
- `+0x24` u16: 157 for the owner, 38 for directors, 1 for chairpersons and presidents, 2 for
  managing directors, 0 for people the game made during the career. A goalkeeping coach had 0
  and a physio 10. It looks like the database's job title number. It belongs to the seat.
- `+0x26` job, u8. `+0x27` zero.
- The only pointer to a board contract is its holder's staff object `+0x1A8`.
- FM reuses these records. The record of a director who left during play later held a
  chairperson of another club (section 7, Trial).
- Coaches and medical staff use a longer record with dates, vtable `+0x4C04B08`. The class
  names `GAME_CONTRACT` and `GAME_FULL_CONTRACT` exist. Which vtable is which was not confirmed.

Guard: vtable is `+0x4C05078`, `+0x08` is the holder's person block, team equals senior team,
job is one of the five board jobs, `+0x27` is zero.

## 3. Staff record on Windows

Status: found.

Where:
- Staff objects are 0x240 apart. `+0x00` vtable `+0x4E90848`, `+0x08` vtable `+0x4DB6758`,
  attributes from `+0x10`.
- `+0xB8` u32 copy of the wage, 0xFFFFFFFF when there is none.
- `+0xBC` u32 copy of the club uid, 0xFFFFFFFF when there is none. Both copies matched the
  contract for 43 of the 44 board members. A chairperson the game made during the career had
  no club copy, and one person without a club still held an old club and wage, so the copies
  are not proof of a current job.
- `+0xC8` date joined (u16 day of year, u16 year; day 1 of 1900 means unset). The Manchester
  United owner read day 152 of 2005.
- `+0x100` person block, vtable `+0x4E908B8`. `+0x108` row number, `+0x10C` and `+0x110` uid.
- `+0x1A8` contract pointer, zero without a job.

Note: the macOS ARM64 build read in `fm27-staff-extras.md` has the person block at `+0xF8` and
the contract pointer at `+0x170`. The Windows offsets here are not the macOS ones.

## 4. Everything else that points at a board member

Status: found for one owner. Not repeated for a second person.

Where, for the Manchester United owner:
- Staff object: the club's board list and one game-wide sorted list of staff. Nothing else.
- Person block: two game-wide sorted lists of people, his contract, and three 16-byte entries
  in small lists. Each entry is a pointer followed by eight bytes of kind and strength. The
  entries beside them point at other people, a club and a team, so these are relationship
  lists. They follow the person, not the seat.

## 5. People without a club

Status: found.

Where: three staff without a job had a zero contract pointer and sat in no club list. Two had
0xFFFFFFFF in the club copy at `+0xBC`. One still held an old club uid and wage.

## 6. The game's own board classes

Status: names only.

Class names present: `BOARD_TAKEOVER_MANAGER`, `CONTRACT_MANAGER`, `GAME_CONTRACT`,
`GAME_FULL_CONTRACT`, `db::ACTUAL_NON_PLAYER`, `db::ACTUAL_PLAYER_AND_NON_PLAYER`,
`db::HUMAN_NON_PLAYER`. No class name holds OWNER or CHAIRMAN beyond news items. What the
takeover manager holds, and whether it names people, was not read.

## 7. Changing who holds a seat

Status: enabled on Windows as Swap seat on a board member's profile (15 November 2026), after
the two trials and the check of the app below, and on macOS,
run on Apple silicon and on Intel under Rosetta the same day. The seat (contract record and list slot) stays where it is and only the
person in it changes, so nothing is allocated or freed.

Swap two board members, A at one club and B at another:
- A's club board list: the slot holding A now holds B. B's club list: the slot holding B now
  holds A.
- Where the new uid does not sort in the old one's place, the entries between the old place
  and the new one move one slot, so the list stays in ascending uid order.
- A's contract `+0x08` becomes B's person block, and B's contract `+0x08` becomes A's.
- A's staff `+0x1A8` becomes B's old contract, and B's becomes A's old contract.
- The wage and club copies at `+0xB8` and `+0xBC` are exchanged.

Seat a person without a club in place of A:
- The list slot and A's contract `+0x08` take the new person.
- The new person's `+0x1A8` takes the contract and their copies take the seat's wage and club.
- A's `+0x1A8` becomes zero. A is then shaped like the game's own staff without a club.

Guard, on top of sections 1 and 2:
- Both people are staff objects (vtable `+0x4E90848`) with a person block whose uid is repeated
  at `+0x10C` and `+0x110`. Neither is a player or the human manager.
- The person leaving is in the board list once and in none of the club's other staff lists.
- The person arriving has a board contract at another club, or a zero contract pointer and no
  place in any club list.
- Every value is compared with what was read before it is written, then read back.

Trial (14 November 2026, career copy, game date 28 January 2028): the Manchester United owner
and an Inter Miami director were swapped with the eight writes above. Each value was compared
with the reading first and read back after.
- Before: FM's Staff page listed the owner at Manchester United with the job Owner and the
  director at Inter Miami with the job Director.
- Straight after the writes the probe read the new holders in both seats. FM's Staff page still
  showed the old holders, also after leaving the page and coming back.
- After saving under a new name and loading that save, FM's Staff page showed the former
  director at Manchester United with the job Owner, and the former owner at Inter Miami with
  the job Director. The former owner was no longer in Manchester United's list.
- The probe after the load read the same: the owner seat (wage 10000, `+0x24` 157, job 66) with
  its new holder first in Manchester United's list, and both copies at `+0xB8` and `+0xBC`
  matching the seats.
- Both lists stayed in uid order because each new uid fell in the old one's place. The second
  trial below covers a new uid that sorts elsewhere.
- Date joined at `+0xC8` was left with the person. A click on a board member's row selected the
  row and opened no profile.
- The career was then played on by holiday for seven days, from 28 January to 4 February 2028,
  through a league match, the close of the transfer window and the month end. FM kept
  responding. Both Staff pages and the probe still showed the swapped holders, and both lists
  read as before. Manchester United's Club Info page opened as usual.
- FM was then quit without saving and started again. The save made straight after the swap
  was loaded in the new process. The probe and FM's Staff page showed the swapped holders.
- That career was saved under a new name and played on by holiday for 165 days, from
  28 January to 11 July 2028, through the end of the 2027/28 season and into 2028/29. FM kept
  responding. The probe read the owner seat (wage 10000, `+0x24` 157, job 66) with the same
  new holder, first in Manchester United's list, and the former owner still a director at
  Inter Miami. FM's Staff pages showed the same and Manchester United's Club Info page opened
  as usual. The autosaves went to the new name only.

What FM did by itself during those 165 days, read after the fact:
- One Manchester United director left and a new one joined. The list moved to a new block,
  count 15 and room 22, still in uid order with the new director last.
- The director who left: his staff object remained with uid 0xFFFFFFFF at `+0x10C`, a zero
  contract pointer, wage copy 0 at `+0xB8` and the club copy at `+0xBC` still Manchester
  United. His contract record now named a chairperson of another club.
- The director who joined: a staff object in a different block from the 44 read before, wage
  copy 0xFFFFFFFF, club copy Manchester United, date joined unset, and a contract record
  inside the shared block with wage 0, `+0x24` 0 and job 6.

Second trial (14 November 2026, the same career at 11 July 2028): a Manchester United director
and an Inter Miami director were swapped. The Manchester United director was second in the
list of 15 and the arriving director's uid sorts seventh. The write moved the five entries
between them one slot down and put the new holder in the seventh slot. Thirteen writes in all:
seven list slots, two contract holders, two contract pointers and two pairs of copies. Each
value was compared with the reading first and read back after.
- Before: FM's Staff pages listed each director at their own club.
- Straight after the writes the probe read both lists in ascending uid order with the new
  holders. FM's Staff page still showed the old holders.
- After saving under a new name and loading that save, FM's Staff page listed the new director
  at Manchester United, in the new place among the directors, and the former Manchester United
  director at Inter Miami.
- The probe after the load read the same: the director seat (wage 5000, `+0x24` 38, job 6)
  with its new holder seventh in Manchester United's list, both lists in uid order, and the
  copies at `+0xB8` and `+0xBC` matching the seats.
- The career was then played on by holiday for seven days, to 18 July 2028. FM kept
  responding. The probe read both lists as after the load. Both Staff pages showed the same and
  Manchester United's Club Info page opened as usual.
- A list left out of uid order was not tried, so the write must keep the list sorted or
  refuse.

In the app (15 November 2026, packaged Windows build, the same career at 18 July 2028): Swap
seat on a board member's profile picks the other member's club, then the member, and shows
each one's new club and job before it writes.
- Across clubs: an Inter Miami director and the Manchester United owner. The probe read the
  new holders in both seats, both lists in uid order, and the wage and club copies with the
  seats. FM Lens showed the former director as Owner at Manchester United on the owner's wage.
- FM showed the change with no save and load once its Staff page was opened again. A Staff
  page that was already open kept its old rows until then.
- Changes lists the swap as one row, a change of club with "Swapped with" and the other
  member's name. Undo put both members back, in the probe and on FM's Staff page.
- Within one board: a Manchester United director and its chairperson. Only the contract
  holders, contract pointers and wage copies changed, and the list kept its order. FM's Staff
  page showed the former director as Chairperson and the former chairperson as Director.
  Changes lists it as a change of job.
- With both swaps in place the career was saved and loaded in the running game. The probe and
  FM's Staff page showed the same holders after the load.
- A chairperson whose club copy at `+0xBC` is unset (0xFFFFFFFF) and a director of the same
  board: the club copies were exchanged with the seats, FM's Staff page showed the former
  director as Chairperson, and Undo put both back.

Still to prove in FM:
- A director who leaves one board for another, read before and after. Only a director who
  left the game and one the game made have been read.
- A takeover in progress, and a takeover after the change.
- Whether the ownership kind at club-info `+0x129` (`fm27-nations-clubs-2.md`) needs to agree.
- FM's own page for a board seat changed on macOS.

## 8. Removing or adding a seat

Status: not safe yet.

- Removing a seat would leave its contract record in the shared block with a person and a team
  still named in it. Who walks that block is not known. FM hands a freed record to a later
  board member (section 7), so the record has to go back to the game the way FM returns it.
- Adding a seat needs room in a list that starts full, and a new contract record. FM moved a
  list to a larger block when it changed the board itself. Both steps need the game's
  allocator.

## 9. A player as a board member

Status: not possible.

A board seat names a staff object. A player has none unless the game has made him a
player and non-player (`db::ACTUAL_PLAYER_AND_NON_PLAYER`). A player who is still playing
cannot be seated without building a new record.
