# FM27 club debts: records, reader and guarded edits

Build 27154886 (27.2.0), macOS ARM64 slice (UUID ACF6B30F-5992-3577-A193-257A78A01735). Read from a running game
through the read-only probe on a disposable career copy dated 8 April 2028. Windows has its own
`[club_debts]` since 16 December 2026, read on build 27314995 ([fm27-windows-club-vision.md](fm27-windows-club-vision.md)).
The Intel slice uses the macOS layout and was not run. No debt was edited on either.

## Where the records are

- club +0x100 is the pointer to the club's info record.
- info +0x50 is a vector (begin, end, capacity) of pointers to `db::STARTING_CLUB_DEBT` records.
- A record is 0x1C bytes, 4-byte aligned.

| Offset | Type | Meaning |
| --- | --- | --- |
| +0x00 | i32 | Amount borrowed |
| +0x04 | i32 | Monthly payment |
| +0x08 | i32 | Interest part of each monthly payment |
| +0x0C | i32 | 0 in every record read |
| +0x10 | date | End date |
| +0x14 | date | Start date |
| +0x18 | u8 | Kind: 1 is a bank loan; 2, 8 and 16 were seen and are not named |
| +0x19 | u8 | 1 in every record read |

Dates are the game's usual `[u16 day of year with flags][u16 year]`. The day is the low 9 bits; a write keeps the
flag bits above them.

## What matched FM

FM shows Finances only for your own club, so one record was compared on FM's screen: Arsenal's bank loan. FM's
Debts And Loans page showed Original £177M, started 08/06/2027, £811K per month, until 01/06/2052. The record held
177,411,740 borrowed, 811,947 a month (220,575 of it interest), 8 June 2027 to 1 June 2052.

The probe also read Tottenham (4 debts), Liverpool (3), Manchester United (3), Barcelona (2) and Hitchin (none).
Those were not compared with FM.

FM's Remaining figure is not stored in the record. It was close to (days to the end date / 30) x (monthly payment
- interest); that is a reading of one loan, not an established formula. Where FM keeps Net Debt and Transfer Debt
is not mapped.

## Reader

`read_debts` in crates/fmlens-core/src/clubs.rs returns `None` when the layout does not place debts and an empty
list when the club has none. A record is refused when its amount or payments are negative, interest exceeds the
monthly payment, or either date does not decode. `fmlens-probe club <uid>` prints each debt.

## Edits

`Session::plan_debt(club, index, field, from, value)` plans one field of one debt and `apply_debt` writes it with
the expected old bytes. `undo_debt` restores it only if the game still holds the value FM Lens wrote.

| Field | Range |
| --- | --- |
| `amount` | 1 to 2,000,000,000 |
| `monthly` | the interest part to 2,000,000,000 |
| `interest` | 0 to the monthly payment |
| `ends` | the day after today or the start date, whichever is later, to 31 December 2100 |

The start date and the kind are read-only. Debts cannot be added or removed.

## Not established

- How FM derives Remaining on its Debts And Loans page: it did not fall after a monthly payment. FM charged an edited monthly payment at the month end and the edits held after save, quit and reload (see docs/EDITING-VALIDATION.md).
- Kinds other than 1, and other clubs' debts on FM's own screen.
- The Intel slice under Rosetta, and an edit on Windows.
