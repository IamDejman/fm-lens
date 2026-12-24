# Developing FM Lens

How the editor works, how to build and release it, and how to use the command-line probe.
For installing and using the app, see the [README](../README.md).

## Goals

- Attach to a running FM27 and edit players, staff and clubs live, in the spirit of
  FMRTE and FM Live Editor, but free and open source.
- First-class support for the **Game Pass / Microsoft Store** and **Steam** builds; Epic
  later. The **Steam build on macOS** too.
- A modern interface that feels like FM: attribute colours, a pitch position map,
  faces and logos from your installed graphics packs, mass editing with a preview,
  and an undo history.
- Survive game patches: find the game's data again automatically, and fall back to
  read-only whenever something does not check out.

## How it works

FM27's interface is Unity (IL2CPP), but the game itself, its database and
simulation, lives in a native, anti-tamper protected module: `game_plugin.dll`.
FM Lens runs as a separate process and reads that module's heap data with
`ReadProcessMemory`. To edit, it writes values back with `WriteProcessMemory`, and
only into the game's heap. It never patches the game's code and never allocates
memory in the game. For the game's own actions, such as signing a player, a small library
of ours, the bridge, runs the game's function on its main thread (see [On Windows](#on-windows)
and [On macOS](#on-macos)).

Before every write it checks four things:
- the object still belongs to the same person;
- the new value is one the field can take;
- the current value looks like that field's (otherwise the layout does not fit);
- the value reads back as written.

If any check fails, nothing changes.

### After an update of the game

Each build of the game moves its static data. A build profile in `profiles/` (identified by `game_plugin`'s headers)
places the entity arrays, the in-game date and the retirement manager for each build the editor was checked with.
For a build without one, the editor still finds the arrays by scanning, and then:
- **No writes by default.** The app says that this version of the game is new to it. It writes nothing until the user
  presses Edit anyway, which lasts until the app is closed or connects again.
- **Checks before any write** (`crates/fmlens-core/src/health.rs`), on every build. Each check samples up to 2,000
  players, members of staff or clubs, and looks for what a layout that reads the wrong bytes cannot fake:
  - every player rates 20 in his natural position;
  - goalkeepers are better at goalkeeping than outfield players, strikers at finishing and centre-backs at tackling;
  - goalkeeping coaches, physios and scouts are better than others at what their job is about;
  - contracts point back at their players, and some were signed after the player joined;
  - teams list their players, and clubs' senior teams point back at them.

  A check that does not pass leaves what it covers read-only: its fields, or for the contracts, teams, staff and clubs,
  every change to the game's lists and records. The app lists such checks under the masthead.
- **No date read from the wrong place.** The in-game date is only used when nearly every sampled contract was signed
  before it, and the latest not long before. Otherwise the app shows no ages, rather than wrong ones.

Each check was tried against a layout broken on purpose (a field group moved by a byte or a pointer's width), and each
such layout failed its check. After an update, `fmlens-probe health` shows what the checks find, and `calibrate`
where the arrays are. A new build profile takes their RVAs and the date's, which `find` locates as in the
[Game Pass 0.9.2409.0 notes](recon/fm27-gamepass-0.9.2409.md), or on macOS as in the
[notes on 27.0.0 there](recon/fm27-steam-macos.md#2700-steam-build-26340721).

### On Windows

The editor reads and writes the game's memory directly. For a game action it puts the request
in a shared section only its own user can open, hooks the messages of the game's main thread
with the bridge (`fmlens_bridge.dll`) and posts the game's window one message. Windows loads
the bridge into the game to deliver it; the bridge runs the request there, only for a build and
function the profiles allow, and writes the answer back. The editor then removes its hook and
Windows unloads the bridge, so nothing of FM Lens stays in the game between actions. The app
carries the bridge inside `FM Lens.exe` and writes it to its local data folder when it starts.

### On macOS

macOS lets no app read another app's memory unless the other app allows debugging, and
Football Manager does not: it is signed with Apple's hardened runtime. Unless System
Integrity Protection is turned off, macOS lets no other app attach to it. What the game
does allow is loading extra libraries named in `DYLD_INSERT_LIBRARIES` (Steam's overlay uses
the same door), so FM Lens comes with a small one, the bridge (`crates/fmlens-bridge`).

Steam on macOS runs a launch option as a program, with the game among its arguments, so the
launch option names a small launcher, `fmlens-launch`, that comes with the bridge. The
launcher puts the bridge in `DYLD_INSERT_LIBRARIES` (in front of the libraries Steam names
there) and then turns into the game, so Steam keeps following the process it started. The
bridge hooks nothing, patches nothing and reads none of the game's data. It only answers the editor of the
same user with the game's task port, macOS's handle to a process's memory. From there the
editor works as it does on Windows: it reads with `mach_vm_read_overwrite`, writes with
`mach_vm_write` into the game's heap only, and makes the same four checks before every write.

The connect panel of the app sets the bridge up (**Set up the bridge**) or takes it out
again. Setting up copies the bridge and the launcher to
`~/Library/Application Support/FM27Scout/` and puts the launcher in front of FM27's
launch options in Steam, which only works while Steam is closed; Steam keeps the launch
options to itself while it runs. With Steam open, set the launch option yourself: right-click
Football Manager 27 in Steam, then **Properties › General › Launch Options**, and enter

```text
'/Users/<you>/Library/Application Support/FM27Scout/fmlens-launch' %command%
```

The panel shows the line with your own folder in it. Launch options you already have stay,
behind the launcher; another tool's launcher among them is started in turn.

> **Before you delete these files by hand,** take the launch option out: Steam cannot start
> the game through a launcher that is not there. **Remove the bridge** in the app does both,
> in the right order. Without the bridge library, the launcher starts the game as it is.

The launcher also starts the game without the bridge when the library is not a plain file,
when another user could change it, or, in a release build, when its bytes are not the ones
the launcher was built for. `npm run bridge` (`scripts/build-bridge.sh`) builds and signs the
library first and gives the launcher its SHA-256, so signing the library again needs that
script run again. `fmlens-launch --check` says whether a launcher accepts the library beside
it. A process of the same user can still replace the launcher itself.

Before it reads anything, the editor asks macOS whether the process with the game's name is
signed by the game's developer team (`GAME_TEAM` in `crates/fmlens-core/src/game.rs`), and it
takes a bridge answer only from that process. Any process of the same user can still ask the
bridge for the game's task port.

## Repository layout

| Path | Contents |
|---|---|
| `crates/fmlens-mem` | Process access on Windows and macOS: processes, modules, memory regions, PE and Mach-O headers, guarded writes |
| `crates/fmlens-bridge` | The library that runs the game's own actions on its main thread; on macOS it also hands the game's memory to the editor, with the launcher Steam starts the game through |
| `crates/fmlens-core` | Football Manager logic: game detection, calibration, decoders, editable fields |
| `crates/fmlens-probe` | Command-line probe |
| `profiles/` | Object layouts per edition and addresses per game build |
| `app/` | Tauri 2 desktop app (React + TypeScript) |
| `docs/` | Install guide, roadmap and reverse-engineering notes (`recon/`) |
| `docs/design/` | The interface's design system (`DESIGN.md`) and product notes (`PRODUCT.md`) |
| `site/` | The website, [getfmlens.com](https://getfmlens.com) (see [The website](#the-website)) |
| `relay/` | The service Report a problem sends to (see [The report relay](#the-report-relay)) |

## Building

Requirements: Windows 10/11, Rust stable (via [rustup](https://rustup.rs)),
Visual Studio Build Tools with the C++ workload, and Node.js 20+ for the app.

```powershell
cargo build --release -p fmlens-probe
cd app; npm install; npm run tauri dev     # run the desktop app, with the bridge
npm run release                            # build target\release\FM Lens.exe
npm run release:windows                    # build the installer people download
```

`npm run release` builds the bridge, then a stand-alone `FM Lens.exe` with the bridge
inside, without an installer. `npm run release:windows` builds the same app into
`target\release\bundle\nsis\FM Lens_<version>_x64-setup.exe`, an installer for the
current user that needs no administrator. Both need the WebView2 runtime, which Windows 10
and 11 already have; the installer fetches it where it is missing. To embed a bridge built
elsewhere, set `FMLENS_BRIDGE_DLL` to its path. A release build stops when it finds no
bridge, and `npm run release:windows` checks that the app it built carries it
(`scripts/check-windows-bridge.mjs`). A debug build only warns, and has the game's own
actions off. `tauri.windows.conf.json` builds the bridge before `npm run tauri dev`, so they
work in development too.

The installer is not signed with a code-signing certificate, as the Mac app is not
notarized. Windows SmartScreen stops the first run of a downloaded copy until the user
chooses **More info**, then **Run anyway**.

On macOS: Xcode's command line tools, Rust stable with the Intel target as well
(`rustup target add x86_64-apple-darwin`, for the bridge to load in Intel builds of the
game), and Node.js 20+.

```sh
cargo build --release -p fmlens-probe -p fmlens-bridge
cd app; npm install; npm run tauri dev     # run the desktop app
npm run release:mac                        # build FM Lens.app, universal, with the bridge
```

`npm run release:mac` writes the app to
`target/universal-apple-darwin/release/bundle/macos/FM Lens.app`, signed ad hoc: it
has no Developer ID and is not notarized. macOS opens a copy downloaded from the internet
only once it is allowed in **System Settings › Privacy & Security** (**Open Anyway**).

`npm run dev` in `app/` serves the interface in a plain browser with made-up sample
players, for working on the UI without the game.

The app reads graphics packs from
`Documents\Sports Interactive\Football Manager 27\graphics` on Windows and from
`~/Library/Application Support/Sports Interactive/Football Manager 27/graphics` on macOS.
If FM keeps its user data somewhere else, set the environment variable `FMLENS_GRAPHICS`
to that graphics folder before starting the app.

The app remembers what was frozen in each save in `frozen.json` in its data folder
(`%APPDATA%\local.fm.lens` on Windows,
`~/Library/Application Support/local.fm.lens` on macOS). A save is told
apart by the storefront and the UIDs of its human managers. A debug build uses
`local.fm.lens.dev` instead, so it never shares that file with the installed app. To test
without touching either, set `FMLENS_DATA` to another folder before starting the app.

Every change the app writes to the game, and every undo, is also added to `audit/edits.log` in the data folder
(`app/src-tauri/src/audit.rs`), which is kept across sessions, unlike the Changes list. Each line is a SHA-256 hash, a
space and the change as JSON, and the JSON holds the hash of the line before, so a line that is altered, removed or
moved breaks the chain from there on; the Changes view then says from which entry. The file only takes new lines: on
macOS it carries the append-only flag (`uappnd`), on Windows it is read-only. To delete it, or the data folder, on
macOS, take the flag off first:

```sh
chflags nouappnd ~/Library/Application\ Support/local.fm.lens/audit/edits.log
```

The same user of the computer can take the flag off too, and write a whole new chain or, while the app is closed, cut
lines off the end. What shows that is a copy kept somewhere else: **Export full log** in the Changes view copies the log
to the exports folder under the first 12 digits of its last hash, and an untouched log still holds that hash. The app
never sends the log anywhere. A change that cannot be logged is still made, and the view says how many were missed.
Values a freeze puts back are not logged, as they are not in the Changes list.

Exports go to `Documents\FM Lens\Exports` (`~/Documents/FM Lens/Exports` on
macOS); `FMLENS_EXPORTS` names another folder. The columns and the JSON keys are in
`crates/fmlens-core/src/export.rs`.

### Releasing

FM Lens is released for macOS and Windows, from a Mac, to the public repository
[IamDejman/fm-lens-releases](https://github.com/IamDejman/fm-lens-releases).

1. **Bump the version** in these places, and commit the bump:
   - `version` in the root `Cargo.toml` (`[workspace.package]`), and `Cargo.lock`;
   - `app/package.json` and `app/package-lock.json`;
   - `app/src-tauri/tauri.conf.json`.
2. **Write what is new** in `docs/release-notes.md`, its only section, keeping its last
   line, which asks for a star on GitHub, and in short under `update.changes` in
   `app/src/i18n/en.ts`, `es.ts` and `tr.ts`: copies that update themselves show that list
   once, after they relaunch as the new version.
3. **Merge to `main`** and wait for its Validate run: its `windows-installer` job builds
   the installer (the `fm-lens-windows-installer` artifact) with no cache restored.
4. **Build and publish** from a clean checkout of `origin/main`:
   `scripts/release.sh --publish`. It installs the locked npm packages, downloads that
   run's Windows installer, builds the universal Mac app with the bridge, signs both updates
   with the updater key, checks each signature against the public key
   (`scripts/verify-update-signature.mjs`), tags the commit `v<version>` and publishes the
   latest release with:
   - `FM-Lens-<version>-macos-universal.dmg` and `.zip` to download on a Mac, and
     `FM-Lens-<version>-macos-universal.app.tar.gz` to update from;
   - `FM-Lens-<version>-windows-x64-setup.exe` to download on Windows and to update from;
   - `latest.json`, with `darwin-aarch64`, `darwin-x86_64` and `windows-x86_64`;
   - `FM-Lens-macos-universal.dmg` and `FM-Lens-windows-x64-setup.exe`, the two downloads
     again without the version: `releases/latest/download/<name>` always leads to them;
   - `SHA256SUMS`, what the downloads and the update archive hash to.

   The site offers those two when GitHub's API does not answer it, so it needs no change
   for a release.

   Without `--publish` it only writes these files to `target/release-files/<version>/`.
   Either way it takes the installer only from a passing Validate run that a push to
   `main` started for the commit checked out: a pull request's run is never signed.

   The disk image opens on a window with the app, an arrow and Applications. dmgbuild
   (installed for the run by `pip`, as the files `scripts/dmg/requirements.txt` hashes)
   lays it out from `scripts/dmg/settings.py`, on the background
   `scripts/dmg/background.py` draws; run that again after changing the layout. The Windows
   installer shows the FM Lens icon, and on its first and last pages the wordmark that
   `scripts/nsis/sidebar.py` draws.

The updater key is `~/.tauri/fm-lens-updater.key` (or the file `FM_LENS_UPDATER_KEY`
names); its public half is `plugins.updater.pubkey` in `app/src-tauri/tauri.conf.json`.
Keep a backup of it: installed copies accept only updates signed with it, so without it
everyone has to download the next version by hand.

#### Updates from inside the app

When its window opens, the app reads `latest.json` from the latest release of
fm-lens-releases (the endpoint in `app/src-tauri/tauri.conf.json`). When that names a newer
version, the macOS app downloads it in the background, without asking: Tauri's updater plugin
fetches the `.app.tar.gz` and checks its signature against the public key (`download_update`).
The colophon then shows **Relaunch to update**, which puts the new version in place of the app's
bundle and starts it (`restart_app`; macOS asks for an administrator's password where the user
may not change the bundle). Quitting puts it in place too, unless that takes a password, so it
runs the next time the app opens. It never happens while the app carries on: macOS refuses file
panels to an app whose bundle was replaced and deleted under it, and asking for one, with Attach
say, ended the app. At startup an app run from its bundle puts its bridge and launcher in place
of the installed ones where they differ (`bridge_setup::refresh`), so the game loads the new
bridge the next time it starts.

On Windows the app downloads the new installer in the background and checks its signature
the same way, but runs it only when the user presses **Relaunch to update**: the installer
closes the app, installs without questions (`/P`, for the current user, so no administrator)
and starts the new version. Windows has no app menu, so **Check for Updates** sits in
Settings, About.

A macOS app that macOS runs from where it was downloaded (App Translocation), a Windows
`FM Lens.exe` run outside its installed folder (no `uninstall.exe` beside it) and development
builds cannot replace themselves (`can_self_update`): their notice names the new version and
opens its release page. A debug build shows DEBUG beside its version at the foot of the window
(`debug_build`), so it is never taken for the installed app. Offline, or before the first release, the check fails quietly and
the app works as before. Versions up to 0.5.0 have no updater: install the next one by hand.

The key never goes to GitHub, and no build is given it: CI builds the Windows installer
unsigned for updates, and `scripts/release.sh` signs both updates on the Mac after they are
built (`tauri signer sign`) and writes `latest.json` from the signatures. Only
`npm run release:mac` (`tauri.bridge.conf.json`) makes updater files itself, and Tauri makes
them only with a key to sign them with: `scripts/release.sh` gives that build a key made for
it alone and drops its signature. `npm run release` and `npm run release:windows` need none.

### The website

[getfmlens.com](https://getfmlens.com) is the static site in `site/`: plain HTML and CSS
with the app's two typefaces. `.github/workflows/site.yml` publishes it to GitHub Pages
when `site/` changes on `main`; the domain's DNS at Namecheap points at GitHub Pages. To look
at it locally, run `python3 -m http.server 4321 --directory site`.

What is published is `site/` as `scripts/build-site.mjs` builds it: the release notes are
written into `releases/index.html`, so search engines and readers without scripts get them,
each page's last change into `sitemap.xml`, and a Content-Security-Policy into every page's
head, which allows only what the site loads (a new outside host goes in the policy in
`scripts/build-site.mjs`). `scripts/release.sh --publish` starts the
workflow again after a release, so the published notes include it; until then the page
fetches the newer notes in the browser, as it does unbuilt. To see the built site, run
`node scripts/build-site.mjs _site` and serve `_site` instead.

`site/llms.txt` tells AI assistants what FM Lens is, in the words of the home page: change
it when the home page's description or its list of features changes. `site/robots.txt`
lets every crawler read every page; `site/unsubscribe/` and `site/confirm/` stay out of search with their own
`noindex`, which a crawler kept out by `robots.txt` would never read.

The files people download stay on the releases in fm-lens-releases. `site/release.js` asks
GitHub's API for the latest release, so the home page shows its version and
[getfmlens.com/download](https://getfmlens.com/download/) starts its disk image, or its
Windows installer for a visitor on Windows (`?for=mac` or `?for=windows` picks one,
`?version=0.7.3` an older release). A new release needs no change to the site. Installed copies keep reading `latest.json` from
fm-lens-releases, as above.

The app asks for an email address before it opens for the first time on a computer
(`app/src/EmailGate.tsx`), and sends it to the report relay's `POST /subscribe` (below), which
keeps FM Lens's email list. The site's downloads don't ask, so nobody is asked twice: the browser
and the app can't tell each other an address was given. In the browser preview, type any address
once, or set `fmlens.email` to `given` in the page's local storage. The relay emails the address a link to
`site/confirm/`, and the link at the foot of every email opens `site/unsubscribe/`. Neither page sends analytics, as
its address carries the email address.

### The report relay

Report a problem sends its report to `relay/`, an AWS Lambda function
(`fm-lens-report-relay`, us-east-1) behind a public function URL, which the app holds in
`app/src/report.ts`. The relay files the report as an issue in this repository with its own
fine-grained GitHub token (Issues: read and write, on this repository only), set as the
function's `GITHUB_TOKEN`; without one it answers 503. It keeps no reports, only counts in
the DynamoDB table `fm-lens-report-relay`, which the function may update and which drops
them once they are old: 5 an hour and 10 a day from one sender (an IPv4 address, or an IPv6 /64 network), 200 an
hour and 1,000 a day in all. The app's Wishlist posts to `POST /wish` with what the user wrote, the app's
version, the FM build and the system, which the relay files as a feature request (label `enhancement`), counted apart from reports with the same
limits. Screenshots and videos (up to 5 images
of 10 MB and one MP4 or MOV video of 50 MB) never pass through it: the app asks it for presigned upload addresses
(`POST /uploads`, counted like reports), puts each file under the private `uploads/` of the S3 bucket named by the
function's `UPLOAD_BUCKET`, and sends the report with the files' keys; the relay checks each is there and starts as
a file of its kind does (a page or a program sent as a picture is turned away), copies it to `reports/` and links it
in the issue. A file is filed once: a second report that names it is turned away, so nothing is put where an issue
already links. The bucket serves `reports/` publicly, as the issues are public, only over TLS and for 90 days
(`REPORT_DAYS`), after which an issue's pictures are gone, and drops `uploads/` after a day, so a file no report
names is never public. What the sender wrote goes in the issue as code blocks, where GitHub reads no mention, no
reference to another issue, no heading and no link, and the title's mentions and references are broken, so a report
notifies no one and writes nowhere else. `relay/setup-attachments.sh` sets the bucket, its policy, CORS and
lifecycle, the role's permission to put, read and copy files and `UPLOAD_BUCKET` up; run it again before deploying a
relay that needs a change there. Without it, reports without files work as before. `node --test` in `relay/` runs
its tests, and CI runs them too.

A web page may post to the relay only from the app's window (`tauri://localhost`, `http://tauri.localhost`, and
`http://localhost:1420` in development) or from the site (`ORIGINS` in `relay/index.js`); any other page gets 403,
which the log notes. A request that names no page, as an email app's unsubscribe button or a script sends, is
answered as before, so this stops other sites sending through their visitors' browsers and nothing else. A change to
the app's or the site's address needs its origin added there, and the relay deployed, first.

### The email list

The app's email screen posts `{ email }` to the same function (`POST /subscribe`). The
relay checks it looks like an address, counts it apart from reports (5 an hour and 10 a day from one sender, 100 an
hour and 500 a day in all, as each is emailed) and keeps it, in lower case, in the DynamoDB table
`fm-lens-subscribers` (`SUBSCRIBERS_TABLE`), one row for each address with its `status` (`pending`, `active`,
`unsubscribed`, `bounced` or `complained`), a random `token` for its unsubscribe links, another, `confirmToken`, for
its newest link to confirm, and when it was `subscribed`, last `asked` to confirm, `confirmed` and `unsubscribed`.
Neither token does the other's work, so an email passed on lets its reader take the address off and never put it back.
An address starts `pending`, and the relay emails it a link to `site/confirm/`, so nobody is put on the list by
someone else. An address already on the list is not emailed, a pending one at most once a day, and one that
unsubscribed, bounced or complained never again: to put one back, set its row's `status` to `pending` and remove
`asked` by hand, then have it subscribe. The relay answers `{ "subscribed": true }` in each of these cases, and once
the address is kept even when the email could not be sent, so the app opens; 400 `invalid` for an address it turns
down, and 502 when the table can't take it now. It logs no address.

`POST /confirm?email=…&token=…` makes a pending address `active` when the token is the one in the last link it was
sent, within a week of that email, and answers `{ "confirmed": true }`, or 400 `invalid`. Confirm links are counted
by sender (20 an hour and 40 a day, 1,000 an hour and 6,000 a day in all), and unsubscribe links apart from them and
far more loosely (200 an hour and 1,000 a day, 2,000 and 10,000 in all), since email apps send them for many people
from one address. The
confirm page posts it when its button is pressed, so a program that opens the links in an email confirms nothing. Only `active` addresses are emailed and counted. Addresses given before
the relay asked for confirmation stay `active`. The relay's role needs `ses:SendEmail`, which `relay/setup-email.sh`
grants: run it again before deploying a relay that confirms.

`POST /unsubscribe?email=…&token=…` takes an address off the list when the token is its `token`, which does not
expire, as a dead unsubscribe link earns a spam complaint, and answers
`{ "unsubscribed": true }`, or 400 `invalid` for any other token. The unsubscribe page posts it, and so do email apps'
own unsubscribe buttons, from the `List-Unsubscribe` headers of every email.

`scripts/send-email.mjs` sends an email to everyone on the list from `news@getfmlens.com`, with Amazon SES in
eu-west-1, where the account may send to anyone. Run it with `AWS_PROFILE` set for the relay's account: with only the
email file it sends nothing and prints the email and how many it would go to, `--test <address>` sends it to one
address, and `--send` to everyone. The email file is plain text, the subject on the first line, a blank line, then
paragraphs. A file named `<email file>.design.html` beside it is sent as the HTML in its place, with `{{unsubscribe}}`
where the unsubscribe link goes; its pictures live in `site/images/email/`. It skips the addresses SES won't send to after a bounce or a complaint and marks them so on the list, and
keeps who it sent to in `<email file>.sent`, so running it again after it stops sends only to the rest.

`--counts` prints how many of that email were sent, delivered, opened, clicked and bounced in the last 30 days. SES
counts them in CloudWatch under the email's tag, its file name, so they are totals and say nothing of who: one person
opening twice counts twice, an email app that hides pictures counts none, and Apple Mail opens every email by itself.
Emails sent with `--test` are counted together under `test`.

`relay/setup-email.sh` sets all this up once: the table (recoverable for 35 days), the role's permission to update and
count it, getfmlens.com in SES with its configuration set `fm-lens` and that set's counts, and the schedule below. It prints the DNS records
getfmlens.com needs at Namecheap: three DKIM CNAMEs and DMARC. The domain's MX and SPF stay on Namecheap's email
forwarding, which takes no other MX record, so bounces go to SES's own domain and DMARC passes on the DKIM signature.

### Counts for the dashboard

Every 15 minutes the EventBridge schedule `fm-lens-counts` runs the relay with `{ "job": "report-counts" }`. It sends
PostHog the download counts over every release in fm-lens-releases (`release_downloads`: `mac_downloads`, the disk
images and zips; `windows_downloads`, the installers, which installed copies on Windows also download to update;
`mac_updates`, the `.app.tar.gz` files; `update_checks`, `latest.json`, which every copy reads when it opens; and
`latest_version`) and how many addresses are on the list (`email_subscribers`: `subscribers`), for the "FM Lens growth"
dashboard. To run it now:

```sh
aws lambda invoke --function-name fm-lens-report-relay --cli-binary-format raw-in-base64-out \
  --payload '{"job":"report-counts"}' /dev/stdout
```

### The relay's audit trail

`relay/setup-logs.sh` sets this up once, after `setup-email.sh` and `setup-attachments.sh`:

- the relay's own log in CloudWatch is kept for 90 days (`LOG_DAYS`);
- the private bucket `fm-lens-audit-<account>` (`LOG_BUCKET`) keeps each file written to it for as long with S3 Object
  Lock, then drops it. In the default `GOVERNANCE` mode only someone given `s3:BypassGovernanceRetention` can delete a
  file sooner. With `LOCK_MODE=COMPLIANCE` nobody can, the account's owner included, and a file's lock cannot be
  shortened. Object Lock cannot be turned off on a bucket in either mode;
- the CloudTrail trail `fm-lens-audit` writes there, with signed digests: changes to the setup of the whole AWS account,
  whatever they are for, every use of the relay's two tables and every write to its report files. What the relay itself
  does is left out, as an entry can name the address it was about; one for a change made by hand can too;
- the policy `fm-lens-limits` keeps the relay's role to the calls the relay makes, on its own tables and files, whatever
  its other policies allow. A relay that needs a new permission needs it in that policy too;
- both tables have deletion protection.

CloudTrail charges for table and file events, and S3 for the files. The first files arrive some minutes after the
script; `LatestDeliveryError` is absent when they do. The second command checks them against their digests:

```sh
aws cloudtrail get-trail-status --name fm-lens-audit
aws cloudtrail validate-logs --start-time <date> \
  --trail-arn arn:aws:cloudtrail:<region>:<account>:trail/fm-lens-audit
```

### Deploying the relay

To send new code, run `relay/deploy.sh` with `AWS_PROFILE` and
`AWS_REGION` set for the account the function is in. The app's content security policy (`security.csp` in
`app/src-tauri/tauri.conf.json`) names the relay and the bucket, as it names every address the window may reach: a new
relay, bucket or service goes there too, or the app cannot reach it.

## Using the probe

Start FM27, load a save, then run:

```powershell
fmlens-probe info                                   # process, storefront, modules, game_plugin.dll layout
fmlens-probe calibrate                              # identify the build and locate players, staff, clubs
fmlens-probe health                                 # the checks the editor makes before it writes, and what each found
fmlens-probe players "arda guler"                   # search players (accents ignored), best first
fmlens-probe players --position st --max-age 20 --min-pa 170 --sort pa   # wonderkid strikers
fmlens-probe players --max-age 21 --export young.csv   # every match to a file, as the app's Export writes it (.json: JSON; --semicolon)
fmlens-probe player 7458500                         # everything read for one player
fmlens-probe staff arteta                           # search staff; staff-member <id> for details
fmlens-probe clubs tottenham                        # search clubs; club <uid> for details
fmlens-probe fields player                          # what the editor can change (also: staff)
fmlens-probe get player 7458500                     # those fields' values for one player
fmlens-probe set player 7458500 attribute.finishing 18 --shown   # change one: this writes to the game
fmlens-probe move 13200568 1139 --restore           # move a player to a club and back: this writes too
fmlens-probe swap 13200568 72048035 --restore       # two players swap clubs and back: this writes too
fmlens-probe transfer 2000216551 603 --fee 1000000  # FM transfers a player from your club: this writes, for good
fmlens-probe release 91100466 --restore             # release a player from his club and back: this writes too
fmlens-probe staff-move 4000571 1139 --restore      # move a member of staff to a club and back: this writes too
fmlens-probe staff-job 4000571 14 --restore         # give a member of staff another job and back: this writes too
fmlens-probe injuries 728                           # the current injuries of a club's players
fmlens-probe heal 37055843 --heal --restore         # heal a player and list his injuries again: this writes too
fmlens-probe bans                                   # every player with a ban; bans <uid> for one player's
fmlens-probe bans 29120248 --lift --restore         # lift a player's bans and list them again: this writes too
fmlens-probe ties 2000138835                        # secondary nationalities and homegrown status, numbered
fmlens-probe tie-set 2000138835 0 --nation 765 --restore   # point tie 0 at England and back: this writes too
fmlens-probe teams 680                              # a club's teams: kinds, captains, players' fitness and morale
fmlens-probe captain 680 43425040 --restore         # make a player captain (--vice: vice-captain) and back
fmlens-probe scan                                   # find arrays of game objects in game_plugin.dll
fmlens-probe refs 0x1a5a5396990 --span 0x3c8        # every pointer into an object (holders, lists, squads too)
fmlens-probe dump game_plugin.dll+0x1000 --len 0x100
fmlens-probe element game_plugin.dll+0x5681dc0 0    # follow an array and dump element 0
fmlens-probe column game_plugin.dll+0x5681dc0 0x294 --find 7458500   # find a player by UID
fmlens-probe find "18 July 2026"                    # search memory for text (UTF-8 and UTF-16)
fmlens-probe find "c7 80 ea 07" --as hex --module game_plugin.dll
```

Addresses and lengths are hexadecimal. Add `--json report.json` to `info` or `scan`
to save the results. `calibrate --scan` ignores the build profile and finds the
arrays the way it would on an unknown build.

Only `set`, `move`, `swap`, `release`, `staff-move`, `staff-job`, `heal --heal`,
`bans --lift`, `tie-set`, `tie-add`, `tie-remove` and `captain` write to the game. Unlike the app, the probe writes to
a build without a profile too, as far as the checks allow, so that a new build can be mapped.
- `set` changes one field after the checks above. Values are as stored:
  attributes run 0–100, or 1–20 with `--shown`.
- `move` moves a player to a club's senior team; `release` leaves him a free agent.
- With `--restore`, each one puts the old values back straight away, to test
  without changing the save. `set`, `move`, `release`, `heal`, `bans`, the `tie`
  commands and `captain` also take `--hold <seconds>` to wait first, so the change
  can be looked at in the game.

If Windows denies access, run the probe from an administrator terminal.

On macOS, `fmlens-probe bridge` shows whether the game loads the bridge;
`fmlens-probe bridge setup` installs the bridge and the launcher built next to the probe
and sets the launch option (quit Steam first), and `fmlens-probe bridge remove` takes them
out again.
Then start FM27 from Steam: the other commands work as on Windows, with `game_plugin` in
place of `game_plugin.dll` in addresses.

