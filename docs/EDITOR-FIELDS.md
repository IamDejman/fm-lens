# FM Lens mapped editing fields

This catalog contains field definitions, not a claim that every operation has
passed in-game save/reload validation. See ROADMAP.md and PERSONAL-SCOUT.md.

The current FM27 layouts, macOS and Windows alike, define 180 player fields, 112 staff fields,
17 static club fields, 37 nation fields, 11 official fields, 4 award fields and 3 competition fields. The staff total excludes the per-nation knowledge fields of Steam builds 27154886 and 27314995. Two staff fields are manager-only bits of the human manager's
flags word, located only on FM27 Steam builds 26340721 (27.0.0), 26385295 and
26577676 (both 27.0.1), 26620374 (27.1.0), 26797085 (27.1.1), 27154886 (27.2.0) and 27314995 (27.2.1), on macOS ARM64, macOS Intel and Windows, for an object of class
`db::HUMAN_NON_PLAYER`; every other build and member of staff reads them as
missing. The checks below ran on build 26340721, ARM64; Windows has apply,
readback and undo only, and no check of either flag is recorded on 27.0.1.
`manager.unsackable` (bit 1) passed bounded apply/undo and save/reload
persistence on a copied career, but dismissal protection remains unverified.
`manager.registration_anytime` (bit 8) passed the same apply/undo and
save/reload checks there; FM changed registration outside the window and kept the
change through save/quit/reload.
See EDITING-VALIDATION.md. A missing record, unsupported build, changed career storage,
failed layout check, stale value or invalid current/new value prevents a write.
Fields use stored scales; the interface converts attributes and percentages.

Player templates accept CA/PA, attributes (including hidden values and feet),
personality, positions and traits only. Identity, nationality, contracts and club
records cannot be imported through a template.

## Players

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `current_ability` | u16 | plain | 1–200 |
| `potential_ability` | i16 | plain | 1–200 |
| `height` | u16 | plain | 140–220 |
| `nation` | pointer | plain | 65536–140737488355327 |
| `date_of_birth` | date | plain | 1940-01-01–2020-12-31, or to the game date once later |
| `asking_price` | i32 | plain | 0–2000000000 |
| `reputation.home` | u16 | plain | 0–10000 |
| `reputation.current` | u16 | plain | 0–10000 |
| `reputation.world` | u16 | plain | 0–10000 |
| `international.caps` | u16 | plain | 0–1000 |
| `international.goals` | u16 | plain | 0–1000 |
| `international.u21_caps` | u8 | plain | 0–255 |
| `international.u21_goals` | u8 | plain | 0–255 |
| `condition` | u16 | percent | 0 (0%)–10000 (100%) |
| `match_sharpness` | u16 | percent | 0 (0%)–10000 (100%) |
| `jadedness` | i16 | plain | -500–1000 |
| `morale` | u8 | plain | 1–20 |
| `attribute.corners` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.crossing` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.dribbling` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.finishing` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.first_touch` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.free_kicks` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.heading` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.long_shots` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.long_throws` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.marking` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.passing` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.penalty_taking` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.tackling` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.technique` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.aggression` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.anticipation` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.bravery` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.composure` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.concentration` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.decisions` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.determination` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.flair` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.leadership` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.off_the_ball` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.positioning` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.teamwork` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.vision` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.work_rate` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.acceleration` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.agility` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.balance` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.jumping_reach` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.natural_fitness` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.pace` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.stamina` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.strength` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.aerial_reach` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.command_of_area` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.communication` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.eccentricity` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.handling` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.kicking` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.one_on_ones` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.punching` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.reflexes` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.rushing_out` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.throwing` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.consistency` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.dirtiness` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.important_matches` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.injury_proneness` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.versatility` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.left_foot` | u8 | attribute | 1 (1)–100 (20) |
| `attribute.right_foot` | u8 | attribute | 1 (1)–100 (20) |
| `position.gk` | u8 | plain | 1–20 |
| `position.dl` | u8 | plain | 1–20 |
| `position.dc` | u8 | plain | 1–20 |
| `position.dr` | u8 | plain | 1–20 |
| `position.dm` | u8 | plain | 1–20 |
| `position.ml` | u8 | plain | 1–20 |
| `position.mc` | u8 | plain | 1–20 |
| `position.mr` | u8 | plain | 1–20 |
| `position.aml` | u8 | plain | 1–20 |
| `position.amc` | u8 | plain | 1–20 |
| `position.amr` | u8 | plain | 1–20 |
| `position.st` | u8 | plain | 1–20 |
| `position.wbl` | u8 | plain | 1–20 |
| `position.wbr` | u8 | plain | 1–20 |
| `personality.adaptability` | u8 | plain | 1–20 |
| `personality.ambition` | u8 | plain | 1–20 |
| `personality.loyalty` | u8 | plain | 1–20 |
| `personality.pressure` | u8 | plain | 1–20 |
| `personality.professionalism` | u8 | plain | 1–20 |
| `personality.sportsmanship` | u8 | plain | 1–20 |
| `personality.temperament` | u8 | plain | 1–20 |
| `personality.controversy` | u8 | plain | 1–20 |
| `contract.wage` | i32 | plain | 0–10000000 |
| `contract.expires` | date | plain | 2000-01-01–2100-12-31 |
| `contract.signed` | date | plain | 1950-01-01 to the game date (2100-12-31 where it is not read) |
| `contract.joined` | date | plain | 1950-01-01 to the game date (2100-12-31 where it is not read) |
| `contract.squad_number` | u8 | plain | 1–99 |
| `contract.squad_status` | u8 | plain | 1–40 |
| `contract.transfer_listed` | flag | plain | 0–1 |
| `contract.loan_listed` | flag | plain | 0–1 |
| `contract.loyalty_bonus` | i32 | plain | 0–10000000 |
| `contract.happiness` | i8 | plain | -100–100 |
| `contract.playing_time_happiness` | i8 | plain | -100–100 |
| `contract.unhappiness` | u32 | plain | 0–0 |
| `loan.wage` | i32 | plain | 0–10000000 |
| `loan.ends` | date | plain | 2000-01-01–2100-12-31 |
| `loan.monthly_playing` | i32 | plain | 0–100000000 |
| `loan.monthly_unused` | i32 | plain | 0–100000000 |
| `loan.against_parent` | flag | plain | 0–1 |
| `loan.cups` | flag | plain | 0–1 |
| `loan.recall` | flag | plain | 0–1 |
| `loan.cannot_terminate` | flag | plain | 0–1 |
| `loan.against_reserves` | flag | plain | 0–1 |
| `loan.future_fee` | i32 | plain | 1–2000000000 |
| `loan.fee_condition` | u8 | plain | 100 (mandatory) or 254 (optional) |
| `trait.0` | flag | plain | 0–1 |
| `trait.1` | flag | plain | 0–1 |
| `trait.2` | flag | plain | 0–1 |
| `trait.3` | flag | plain | 0–1 |
| `trait.4` | flag | plain | 0–1 |
| `trait.5` | flag | plain | 0–1 |
| `trait.6` | flag | plain | 0–1 |
| `trait.7` | flag | plain | 0–1 |
| `trait.8` | flag | plain | 0–1 |
| `trait.9` | flag | plain | 0–1 |
| `trait.10` | flag | plain | 0–1 |
| `trait.11` | flag | plain | 0–1 |
| `trait.12` | flag | plain | 0–1 |
| `trait.13` | flag | plain | 0–1 |
| `trait.14` | flag | plain | 0–1 |
| `trait.15` | flag | plain | 0–1 |
| `trait.16` | flag | plain | 0–1 |
| `trait.17` | flag | plain | 0–1 |
| `trait.18` | flag | plain | 0–1 |
| `trait.19` | flag | plain | 0–1 |
| `trait.20` | flag | plain | 0–1 |
| `trait.21` | flag | plain | 0–1 |
| `trait.22` | flag | plain | 0–1 |
| `trait.23` | flag | plain | 0–1 |
| `trait.24` | flag | plain | 0–1 |
| `trait.25` | flag | plain | 0–1 |
| `trait.26` | flag | plain | 0–1 |
| `trait.27` | flag | plain | 0–1 |
| `trait.28` | flag | plain | 0–1 |
| `trait.29` | flag | plain | 0–1 |
| `trait.30` | flag | plain | 0–1 |
| `trait.31` | flag | plain | 0–1 |
| `trait.32` | flag | plain | 0–1 |
| `trait.33` | flag | plain | 0–1 |
| `trait.34` | flag | plain | 0–1 |
| `trait.35` | flag | plain | 0–1 |
| `trait.36` | flag | plain | 0–1 |
| `trait.37` | flag | plain | 0–1 |
| `trait.38` | flag | plain | 0–1 |
| `trait.39` | flag | plain | 0–1 |
| `trait.40` | flag | plain | 0–1 |
| `trait.41` | flag | plain | 0–1 |
| `trait.42` | flag | plain | 0–1 |
| `trait.43` | flag | plain | 0–1 |
| `trait.44` | flag | plain | 0–1 |
| `trait.45` | flag | plain | 0–1 |
| `trait.46` | flag | plain | 0–1 |
| `trait.47` | flag | plain | 0–1 |
| `trait.48` | flag | plain | 0–1 |
| `trait.49` | flag | plain | 0–1 |
| `trait.50` | flag | plain | 0–1 |
| `trait.51` | flag | plain | 0–1 |
| `trait.52` | flag | plain | 0–1 |
| `trait.53` | flag | plain | 0–1 |
| `trait.54` | flag | plain | 0–1 |
| `trait.55` | flag | plain | 0–1 |
| `trait.56` | flag | plain | 0–1 |
| `trait.57` | flag | plain | 0–1 |
| `trait.58` | flag | plain | 0–1 |
| `trait.59` | flag | plain | 0–1 |
| `trait.60` | flag | plain | 0–1 |
| `trait.61` | flag | plain | 0–1 |
| `trait.62` | flag | plain | 0–1 |
| `trait.63` | flag | plain | 0–1 |

## Staff

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `current_ability` | u16 | plain | 1–200 |
| `potential_ability` | i16 | plain | 1–200 |
| `reputation.home` | u16 | plain | 0–10000 |
| `reputation.current` | u16 | plain | 0–10000 |
| `reputation.world` | u16 | plain | 0–10000 |
| `nation` | pointer | plain | 65536–140737488355327 |
| `date_of_birth` | date | plain | 1920-01-01–2020-12-31, or to the game date once later |
| `attribute.attacking` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.defending` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.fitness` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.goalkeeping` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.possession` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.set_pieces` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.tactical` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.technical` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.working_with_youngsters` | u8 | plain | 1–20 |
| `attribute.authority` | u8 | plain | 1–20 |
| `attribute.determination` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.motivating` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.people_management` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.data_analysis` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.judging_ability` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.judging_potential` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.judging_staff` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.negotiating` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.tactical_knowledge` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.physiotherapy` | u8 | attribute | 0 (1)–100 (20) |
| `attribute.sports_science` | u8 | attribute | 0 (1)–100 (20) |
| `personality.adaptability` | u8 | plain | 1–20 |
| `personality.ambition` | u8 | plain | 1–20 |
| `personality.loyalty` | u8 | plain | 1–20 |
| `personality.pressure` | u8 | plain | 1–20 |
| `personality.professionalism` | u8 | plain | 1–20 |
| `personality.sportsmanship` | u8 | plain | 1–20 |
| `personality.temperament` | u8 | plain | 1–20 |
| `personality.controversy` | u8 | plain | 1–20 |
| `contract.wage` | i32 | plain | 0–10000000 |
| `contract.expires` | date | plain | 2000-01-01–2100-12-31 |
| `contract.signed` | date | plain | 1950-01-01 to the game date (2100-12-31 where it is not read) |
| `contract.joined` | date | plain | 1950-01-01 to the game date (2100-12-31 where it is not read) |
| `coaching_licence` | i8 | plain | 0 (none), 7 (National C) to 1 (Continental Pro) |
| `formation.in_possession` | u8 | plain | one of 3, 4, 7, 22, 28, 29, 30, 32, 33, 35, 63, 64 |
| `formation.out_of_possession` | u8 | plain | one of 4, 7, 22, 27, 30, 32, 33, 35, 63, 64 |
| `tendency.<id>` | u8 | plain | 1–20; the 67 ids FM names, and only one the member already holds |
| `knowledge.<nation UID>` | u8 | plain | 1–100, existing positive levels on unshifted staff only, one person at a time, on Steam builds 27154886 and 27314995 |
| `manager.unsackable` | flag (bit 1) | plain | 0–1 |
| `manager.registration_anytime` | flag (bit 8) | plain | 0–1 |

## Clubs

Staff places, club vision, debts and sponsorships below are placed by the macOS ARM64, macOS Intel and Windows profiles of Steam builds 27154886 and 27314995, and by no other profile. ROADMAP.md says which of them ran in a game, and where.

The six dynamic `places.<role>.<manager UID>` fields set **additional first-team places**. Enter 0 to return to the game's base allowance. The total refreshes after Continue. A human manager must still hold the senior job. These fields are excluded from mass edits and the static count.

| Role key | Extra places |
| --- | --- |
| `coaches` | 0–10 |
| `performance` | 0–5 |
| `scouts` | 0–15 |
| `recruitment` | 0–5 |
| `physios` | 0–10 |
| `sports` | 0–5 |

[Club vision](EDITING-VALIDATION.md#club-vision-control-and-trial-14-december-2026) supports five existing board objectives for the managed senior team. Keys use `vision.<name>.<YYYYMMDD>.<manager UID>` with the objective start date. Each is a single-club u32 edit with an expected value. Only open objectives whose start date has arrived and whose assessment date is unset qualify. When both maximum-term policies exist, keep the one-year threshold above the two-year threshold.

| Name | Board target | Range |
| --- | --- | --- |
| `future` | Future signings under | 18–23 |
| `firstTeam` | First-team signings under | 21–23 |
| `oneYear` | Maximum one-year contracts over | 30–34 |
| `twoYears` | Maximum two-year contracts over | 30–32 |
| `minimum` | Minimum first-team contract years | 2–4 |

[Board priorities and competition goals](EDITING-VALIDATION.md#board-priorities-and-competition-goals-14-december-2026) use single-club u8 fields. Each requires an open board objective, the current senior human manager and an expected value.

| Field | Values |
| --- | --- |
| `importance.<name>.<start>.<manager UID>` | 1–10 for the five targets above |
| `importance.<competition UID>.<start>.<end>.<manager UID>` | 1–10 for mapped current-season competition objectives |
| `goal.<competition UID>.<start>.<end>.<manager UID>` | English Community Shield (1301428) with no stage or position requirement offers Win (1) and Be competitive (33). The FA Cup and the two competitions below each require their own matching records. |

[English FA Cup (1301426)](EDITING-VALIDATION.md#fa-cup-win-and-be-competitive-14-december-2026) offers Win (1) and Be competitive (33) after the start date when the linked league requirement is a Premier League title with no qualification condition. The first requirement uses stage 20 for Win and stage 8 for Be competitive. A separate [FA Cup stage goals](EDITING-VALIDATION.md#fa-cup-stage-eligibility-and-tottenham-trial-14-december-2026) field, `goal.1301426.<start>.<end>.<manager UID>.stage`, switches between Challenge for the FA Cup (9, stage 18) and Reach the latter stages (10, stage 17). It requires an existing matching stage goal, a Premier League position 7 requirement with no qualification condition and neither competing reference populated. The two pairs cannot be mixed.

[Linked competition targets](EDITING-VALIDATION.md#linked-competition-targets-14-december-2026) use the same goal and priority keys for matching open board rows. Premier League (11) offers Win (1), Top half (7), Mid-table (32), Avoid relegation (36) and Attempt to avoid relegation (29). UEFA Champions League (1301394) offers Win (1), Challenge for the title (9) and Reach the latter stages (10). Only exact mapped requirements qualify. A populated third link blocks retargeting.

Dates use YYYYMMDD. The current competition table, class, index and linked competition must agree. The board's judgement is not stored and not writable. The objective list changes only through three game actions, none with an Undo: remove an objective, add one of the five numeric policies the plan lacks, and mark an open objective achieved or failed ([checks](EDITING-VALIDATION.md#removing-adding-and-settling-objectives-15-december-2026)).

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `reputation` | u16 | plain | 0–10000 |
| `facilities.training` | u8 | plain | 1–20 |
| `facilities.youth_facilities` | u8 | plain | 1–20 |
| `facilities.youth_coaching` | u8 | plain | 1–20 |
| `facilities.youth_recruitment` | u8 | plain | 1–20 |
| `facilities.corporate` | u8 | plain | 1–20 |
| `finance.balance` | i32 | plain | -2000000000–2000000000 |
| `finance.transfer_budget` | i32 | plain | 0–2000000000 |
| `finance.total_wage_budget` | i32 | plain | 0–100000000 |
| `finance.ticket_price` | f32 | pounds | 1.00–1000.00, one club at a time |
| `finance.benefactor` | u8 | plain | 0 none, 1 foreground, 2 background, 3 underwriter, one club at a time |
| `info.season_tickets` | u32 | plain | 0–250000, one club at a time |
| `info.ownership` | u8 | plain | one of the ownership types FM names, one club at a time |
| `stadium.capacity` | u32 | plain | 0–250000 |
| `stadium.seating` | u32 | plain | 0–250000 |
| `stadium.used` | u32 | plain | 0–250000 |
| `stadium.expansion` | u32 | plain | 0–250000 |

The wage budget used is read-only: the game works it out again from the contracts within seconds. A club that holds
the unnamed benefactor value 4 shows it as a number (see
[recon/fm27-club-benefactor.md](recon/fm27-club-benefactor.md)). A stadium's name is changed as a club's name is, see
[Changes made through the game](#changes-made-through-the-game).

A club's debts are edited one record at a time. They are not counted in the 17 club fields above. See [recon/fm27-club-debts.md](recon/fm27-club-debts.md).

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `debt.amount` | i32 | plain | 1–2000000000 |
| `debt.monthly` | i32 | plain | the interest part–2000000000 |
| `debt.interest` | i32 | plain | 0–the monthly payment |
| `debt.ends` | date | game date | after today and the start date, to 31 December 2100 |

A club's sponsorship deals are edited the same way and are not counted in the 17 club fields either. Club
membership is read-only. A deal can also be added or removed; see
[recon/fm27-sponsorships.md](recon/fm27-sponsorships.md).

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `sponsorship.annual` | i32 | plain | 1–the total |
| `sponsorship.total` | i32 | plain | the amount per season–2000000000 |
| `sponsorship.expires` | date | game date | after today and the start date, to 31 December 2100 |

## Nations

One nation at a time; none where the build's layout does not place nations.

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `reputation` | u16 | plain | 0–10000 |
| `youth_rating` | i16 | plain | 0–165 |
| `women.reputation` | u16 | plain | 0–10000 |
| `women.youth_rating` | i16 | plain | 0–165 |
| `game_importance`, `women.game_importance` | i8 | plain | 0–4 |
| `attendance`, `women.attendance` | u8 | plain | 0–16 |
| `style.depth`, `women.style.depth` | i8 | plain | 0–20 |
| `style.directness`, `women.style.directness` | i8 | plain | 0–20 |
| `style.flamboyancy`, `women.style.flamboyancy` | i8 | plain | 0–20 |
| `style.flexibility`, `women.style.flexibility` | i8 | plain | 0–20 |
| `style.free_roles`, `women.style.free_roles` | i8 | plain | 0–20 |
| `style.marking`, `women.style.marking` | i8 | plain | 0–20 |
| `style.offside`, `women.style.offside` | i8 | plain | 0–20 |
| `style.pressing`, `women.style.pressing` | i8 | plain | 0–20 |
| `style.sitting_back`, `women.style.sitting_back` | i8 | plain | 0–20 |
| `style.tempo`, `women.style.tempo` | i8 | plain | 0–20 |
| `style.playmaker`, `women.style.playmaker` | i8 | plain | 0–20 |
| `style.width`, `women.style.width` | i8 | plain | 0–20 |
| `points`, `women.points` (men's and women's FIFA points) | f32, typed to two decimals | plain | 0.00–3000.00 |
| `population` | u32 | plain | 1–2000000000 |
| `dual_nationality` | u8 | plain | 0 or 2 |
| `naturalisation` | u8 | plain | 1–99, or 255 (never) |

## Officials

One official at a time; none where the build's layout does not place officials.

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `current_ability` | u16 | plain | 1–200 |
| `potential_ability` | u16 | plain | 1–200 |
| `reputation` | u16 | plain | 0–10000 |
| `date_of_birth` | date | plain | 1940-01-01–2020-12-31, or to the game date once later |
| `attribute.allowing_flow` | u8 | plain | 1–20 |
| `attribute.discipline` | u8 | plain | 1–20 |
| `attribute.important_matches` | u8 | plain | 1–20 |
| `attribute.pressure` | u8 | plain | 1–20 |
| `attribute.refereeing` | u8 | plain | 1–20 |
| `attribute.running_line` | u8 | plain | 1–20 |
| `attribute.time_keeping` | u8 | plain | 1–20 |

## Awards

One award at a time, and only an award the game gives in the loaded save; none where the build's layout does
not place them. A minimum age above the maximum is refused.

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `prestige` | u16 | plain | 0–20 |
| `min_age` | u8 | plain | 1–99, or none |
| `max_age` | u8 | plain | 1–99, or none |
| `min_games` | u8 | percent of the competition's matches | 0–100 |

## Competitions

One competition at a time, where the build's layout places its match technology and substitution rule. Edits held
through save, quit and reload on Apple Silicon, Intel under Rosetta and Windows on 22 December; no match was played
under a changed rule (see EDITING-VALIDATION.md).

| Field | Storage | Scale | Writable range |
| --- | --- | --- | --- |
| `substitutions` | u8, then the game's own routine for the matches still to play | the game's rule code | one of 54 decoded rules, or default |
| `var` | u8 in the VAR record | kind | 1–3 in use, 4 none |
| `goal_line` | u8 in the goal-line record | kind | 100 on, 5 off |

## Changes made through the game

Some changes are not field writes: the game makes them itself through the
bridge, or FM Lens edits a list or record. ROADMAP.md lists each one, what has
been checked in FM and which have no Undo.

- Players: work permits, injuries (add, change the length, remove), bans, loans
  and their terms, transfers, swaps, releases, free-agent signings now or on a
  later day, cancelling a future transfer, instalments and buy-backs, offers
  (withdraw or reject) and interested clubs (add or remove), contract clauses,
  bonus amounts and conditions, closing an open promise, secondary
  nationalities and homegrown ties, a planned retirement and the captaincy.
- Staff: job changes, club moves, signing the unemployed, a planned retirement
  and a board member's seat swap.
- People: likes and dislikes (add one, change its strength, remove it, or point
  it at another club or person), a family tie on a favoured person, and
  languages (add one, change its level or remove it).
- Squads: the Max and Min team actions, Max tactics among them.
- Clubs: name and short name, stadium name, kit colours, rivals, a move to
  another club's ground, sponsorships, board objectives, and adding, removing or
  changing an affiliation (macOS ARM64 only). Names are kept on reload through a
  name change file in FM's folder, which on macOS needs App Management.
- Your manager: Change club, and a national team's job (Windows only).

## Unsupported systems

Competition editing beyond the three fields above, award editing beyond the four above, making or editing a
promise and youth-intake records do not yet have validated editing layouts in this fork. Moving your
manager to a national team on the Macs or out of a job, adding a ban, changing player
registration or career plans, adding or removing staff knowledge entries, a tendency a member of staff does not hold,
changing a club's income by source, a season ticket price or a wage cap, adding or removing a debt, affiliations on
Intel and Windows, base staff limits, club vision edits beyond the mapped fields and actions
and competition rule behavior also remain research work. These cannot be
enabled by adding inputs or reusing a Windows offset on macOS. Transfers are
made, but not every linked record (history, finances, registration) is
verified; see ROADMAP.md.
