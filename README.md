# FM Lens

![FM Lens logo](app/src/assets/brand/fm-lens-logo.png)

FM Lens is a free, open source live editor and companion for Football Manager 27 (FM27) on Mac and Windows. It reads
the career you have loaded and lets you search, compare and edit players, staff, clubs, nations and
competitions while FM runs.

**[Download FM Lens](https://getfmlens.com/download/)** for Apple Silicon and Intel
Macs or Windows from [getfmlens.com](https://getfmlens.com). FM Lens updates itself
after that.

![FM Lens with sample data: the player list and a player's profile](docs/images/fm-lens.png)

## What you need

- A Mac with Apple Silicon or Intel, or a 64-bit Windows PC. Built for Windows 10
  and 11; tested so far on Windows Server 2022.
- Football Manager 27 from Steam, version 27.2.1 (build 27314995), 27.2.0 (build 27154886), 27.1.1 (build 26797085), 27.1.0 (build 26620374), 27.0.1
  (build 26577676 or 26385295) or 27.0.0 (build 26340721), from Game Pass, version 0.9.2701.0, 0.9.2667.0, 0.9.2562.0,
  0.9.2524.0 or 0.9.2435.0, or from the Epic Games Store, version 27.1.0. Transfers, loans and the other actions that
  FM carries out itself need the Steam version. Other builds open read-only.
- A copy of your save to edit.

## Getting started

1. On a Mac, open the disk image and drag **FM Lens** onto **Applications**. The
   first time, open **System Settings › Privacy & Security** and choose **Open
   Anyway**. Then save and quit FM, quit Steam, and choose **Set up** in FM Lens.
   This adds a small helper that FM loads when Steam starts it.

   On Windows, run the installer. If Windows protected your PC, choose **More
   info**, then **Run anyway**. Windows needs no setup.
2. Start FM from Steam, load the copy of your save and choose **Connect**.

Edits go into FM when you press **Apply**. On the supported build, on Apple
Silicon, Intel or Windows, each successful Apply and Undo asks FM to refresh the
affected record and its active views, without advancing time. Attribute and
contract-expiry header refresh have been checked in FM on Apple Silicon and
Intel; other fields and panels have not all been verified.
**Changes** lists each one, with **Undo**. To take the Mac helper out again,
choose **Remove the helper** in FM Lens.

Found a problem? [Open an issue](https://github.com/IamDejman/fm-lens/issues/new/choose).
Questions go to [Q&A](https://github.com/IamDejman/fm-lens/discussions/categories/q-a). Ask for what FM Lens
should do next with **Wishlist** at the foot of the app, or in a
[feature request](https://github.com/IamDejman/fm-lens/issues/new?template=feature_request.yml).

## What it does

- Search, filter and sort players, staff and clubs. Browse nations, stadiums,
  competitions, awards and match officials.
- Edit players and staff: attributes, CA and PA, positions, traits, personality,
  reputation, happiness, languages, likes and dislikes, coaching licences and
  preferred formations.
- Edit contracts: wages, dates, clauses, bonuses, instalments and loan terms.
- Transfer, swap, loan, sign and release players. Withdraw or reject offers,
  change which clubs are interested, and cancel a move agreed for a later day.
- Move staff between clubs and jobs, sign unemployed staff and stop a planned
  retirement. Take another club's job yourself.
- Edit clubs: name, stadium and ground, kit colours, rivals, balances, budgets,
  ticket price, sponsorships, debts, facilities, and the board's vision and
  objectives.
- Edit nations, match officials, award rules and a competition's substitutions,
  VAR and goal-line technology.
- Grant work permits, add or heal injuries, lift bans, and set a whole team's
  morale, fitness, happiness, attributes, cohesion or tactics to the best or the
  worst.
- Freeze attributes and money, and protect a squad from injuries, bans and
  unhappiness while FM Lens is open.
- Copy a player's profile onto others with templates, previewed first.
- Scout with FM Lens's own estimates: find players like any other, today or at
  their peak; search by potential attributes and by role ratings; see each
  player's chance of reaching his potential and his progress rate; rank the
  best and most promising players by continent, country or division; and see how
  a player developed in your other careers. [How they work](docs/SCOUTING.md).
- Hover a player in FM to see his FM Lens card over the game, and save or copy a
  card to share.
- Show FM's own faces, logos, flags and kits, and those of the graphics packs you
  added to FM.
- See every change in **Changes**, and export the full log.
- Export to CSV or JSON. Light and dark appearance, 80 to 150% zoom and
  keyboard shortcuts.
- Drag a number sideways to change it. FM Lens reopens where you left it.

## Limits

- Not every field has been tested through a save and reload in FM.
- Moving, swapping and releasing players may not update every linked record,
  such as history and finances.
- An unsackable manager has not been tested against a real sacking.

Test results are in the [editing validation record](docs/EDITING-VALIDATION.md).

## Build from source

Requirements: Xcode command-line tools, Rust stable, Node.js and npm.

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --locked -p fmlens-probe -p fmlens-bridge
cd app
npm ci
npm run tauri -- build --debug --bundles app --config src-tauri/tauri.scout.conf.json
```

The app is `target/debug/bundle/macos/FM Lens.app`. Releases are built as
[Releasing](docs/DEVELOPING.md#releasing) describes.

## Documentation

- [Contributing and checks](CONTRIBUTING.md)
- [Developing and releasing](docs/DEVELOPING.md)
- [Feature status and roadmap](docs/ROADMAP.md)
- [Mapped editing fields](docs/EDITOR-FIELDS.md)
- [Scouting estimates](docs/SCOUTING.md)
- [Editing tests and remaining validation](docs/EDITING-VALIDATION.md)
- [Current build and live verification](docs/PERSONAL-SCOUT.md)
- [Brand assets and generation prompts](docs/brand/FM-LENS.md)
- [Agent instructions](AGENTS.md)

## Privacy

FM Lens and [getfmlens.com](https://getfmlens.com) count use anonymously with
[PostHog](https://posthog.com), to know how many people use them and which
features matter. The counts carry no names, no values you edit, no file paths
and nothing you type. PostHog does not keep the IP address. For the app it keeps
the country and city the connection came from; for the site, not even that.

The app sends these events with a random install id, the app version, the macOS
or Windows version and processor, and the app language:

- `app_opened`: the app started.
- `fm_connected`: FM Lens connected to FM, with FM's version and store, and the
  size and build time of FM's game file, which tell one FM version from another.
- `fm_connect_failed`: connecting to FM failed, with the kind of failure (such
  as `session.noCareer`) and FM's version and store, never its message.
- `readonly_seen`: FM Lens opened read-only on an FM version it does not know
  yet, with FM's version, store and the same two values of its game file, where
  in that file FM Lens found the lists of players, staff and clubs, and which of
  its checks passed. Nothing from your save is in it.
- `update_offered`: a newer FM Lens was found, with its version and whether it
  installed itself.
- `update_installed`: FM Lens opened for the first time after an update, with
  the versions before and after.
- `tab_viewed`: a section opened, such as Players.
- `edit_applied`: an edit went into FM, with its kind (`move_player`, or the
  field changed, such as `contract.wage`), never the value.
- `card_exported`: a player's share card was copied or saved, with its size
  and whether it shows CA and PA.
- `change_undone`, `players_exported`, `report_sent` and `wish_sent`.
- `star_asked`, `star_clicked` and `star_declined`: the ask for a star on GitHub
  was shown, followed or turned down.
- `support_opened`: Support FM Lens was opened, and from where in the app.

The app also records its own window with PostHog's session replay, under the
same install id: what FM Lens shows and where you click, so we can see where it
is hard to use. It never records FM or anything else on your screen. What you
type is hidden, and so is every text from your save or your computer, such as
names, clubs and file paths: each shows as asterisks. The app's own labels and
plain numbers are in the recording, along with the window's size, your time
zone and the system's version. PostHog keeps a recording for 30 days.

The app sends none of this until you pass its first screen, where **Share usage
and recordings of this window** turns both off. The same switch is in Settings.
Debug builds send nothing.

To show how a player developed in your other careers, the app keeps each
connected career's player ages and abilities in its own data folder on your
computer. They are never sent anywhere.

It keeps a log of every change it makes to your saves there too, with the names
of the players, staff and clubs changed. **Changes › Export full log** saves a
copy, and FM Lens never sends it anywhere.

Before it opens for the first time on a computer, the app asks for an email
address. FM Lens's own server keeps it, on Amazon Web Services, and emails it
a link to confirm. A confirmed address is on FM Lens's email list, and FM Lens
emails it from getfmlens.com with Amazon SES. It never goes
to PostHog. Amazon SES counts how many of each email are opened and how many
links are clicked, not who opened or clicked. Every email has a link to
unsubscribe.

The site counts page views and downloads started, without cookies or stored ids.
A link to the site can name where it was posted (`utm_source`, such as
`reddit`); the site keeps that name for the browser tab and sends it with
`download_started`.

Links posted for FM Lens use one of these names, so visits and downloads can be
told apart by where they came from:

| Posted on | Link |
| --- | --- |
| X | `https://getfmlens.com/?utm_source=x` |
| Reddit | `https://getfmlens.com/?utm_source=reddit` |
| YouTube | `https://getfmlens.com/?utm_source=youtube` |
| Forums | `https://getfmlens.com/?utm_source=forum` |
| Email | `https://getfmlens.com/?utm_source=email` |

## Security

Report security problems privately, as [SECURITY.md](SECURITY.md) describes, not
in a public issue.

## Attribution and license

GPL-3.0-or-later. See [LICENSE](LICENSE).

FM Lens derives from [FMLibreEditor](https://github.com/tozmoz/FMLibreEditor),
starting at commit `5fdb1e3e03a32b9855913f8c5ce7a885003e9c13`. Its Git history,
copyright notices and GPL-3.0-or-later license are retained.

Original implementation: [FMLibreEditor](https://github.com/tozmoz/FMLibreEditor)
and its contributors. Upstream credits memory-layout leads to
[fm-editor](https://github.com/barak14/fm-editor) by barak14.

The bundled [Geologica](https://github.com/googlefonts/geologica) and
[Instrument Sans](https://github.com/Instrument/instrument-sans) typefaces use the
SIL Open Font License 1.1; see
[app/licenses/Geologica-OFL.txt](app/licenses/Geologica-OFL.txt) and
[app/licenses/InstrumentSans-OFL.txt](app/licenses/InstrumentSans-OFL.txt).

FM Lens is not affiliated with or endorsed by Sports Interactive or SEGA.
