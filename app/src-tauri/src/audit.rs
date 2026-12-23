//! The edit log: every change the Changes view lists, and every undo, kept in the app's data folder so it outlasts the
//! session. What a freeze puts back every few seconds is in neither.
//!
//! The file is only ever appended to. Each line is `<hash> <entry>`: the entry is a JSON object that carries its place
//! in the log (`seq`) and the hash of the line before it (`prev`), and the hash is the SHA-256 of the entry's own bytes.
//! A line changed, removed or put in between breaks the chain from there on, and [`verify`] says where. The hash is
//! taken over the bytes as written, so checking never depends on how JSON is serialized again.
//!
//! On macOS the file carries the user append-only flag (`UF_APPEND`): it can be added to, but not rewritten, cut short,
//! renamed or deleted until `chflags nouappnd` clears it. On Windows it is marked read-only. On macOS only the user may
//! read it, and on Windows it has the rights of the user's own data folder. None of this stops the same user from
//! clearing the flag and writing a new chain, or cutting lines off the end while the app is closed; an exported copy
//! keeps the hash its last line had, against which a later log can be checked.

use std::fs::{File, OpenOptions};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

/// The log's folder and file, inside the app's data folder.
pub(crate) const EDIT_LOG_FOLDER: &str = "audit";
pub(crate) const EDIT_LOG_FILE: &str = "edits.log";

/// What the first entry names as the line before it.
const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The app's edit log; none when the app has no data folder, or in tests that do not open one.
static LOG: OnceLock<EditLog> = OnceLock::new();

/// Keeps the log at `path` for the rest of the app's run. Only the first call counts.
pub(crate) fn start(path: PathBuf) {
    let _ = LOG.set(EditLog::new(path, true));
}

/// Adds `change` to the app's log, if it has one. A change that cannot be logged has still been made in the game: it
/// is counted (see [`status`]) and said on stderr, and the edit goes on.
pub(crate) fn record(event: Event, save: Option<&str>, change: &impl Serialize) {
    if let Some(log) = LOG.get() {
        log.append(event, save, change);
    }
}

/// What the app's log holds, checked line by line; none when it has no log.
pub(crate) fn status() -> Option<Status> {
    LOG.get().map(EditLog::status)
}

/// The log's bytes as they are now, and what they hold; none when nothing has been logged.
pub(crate) fn snapshot() -> std::io::Result<Option<(Vec<u8>, Status)>> {
    LOG.get().map_or(Ok(None), EditLog::snapshot)
}

/// What happened to the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Event {
    /// A change was written.
    Write,
    /// A change was undone.
    Undo,
}

/// One line's entry. The hash before it on the line is not part of it.
#[derive(Serialize, Deserialize)]
struct Entry {
    seq: u64,
    /// When, in milliseconds since 1970.
    at: u64,
    event: Event,
    /// Which save the game had loaded, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    save: Option<String>,
    /// The change as the Changes view has it.
    change: Value,
    /// The hash of the line before.
    prev: String,
}

/// What [`verify`] found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Status {
    /// How many lines the log has.
    pub entries: u64,
    /// The hash of the last line; the genesis hash for an empty log.
    pub head: String,
    /// The first line, counted from 0, that is missing or whose hash, place or link to the line before is wrong; none
    /// when every line checks.
    pub broken_at: Option<u64>,
    /// Changes this run that could not be logged.
    pub failed_writes: u32,
}

struct EditLog {
    path: PathBuf,
    /// Whether the file is locked once it is open (see the module's notes); off in tests, which rewrite their files.
    lock: bool,
    state: Mutex<LogState>,
    /// Held while the log is checked: one check at a time, each with its own copy of the file.
    checking: Mutex<()>,
}

struct LogState {
    /// Where the next line goes on; none until the first write, and after one that failed, which may have left part of
    /// a line behind: the end is then read from the file again.
    tail: Option<Tail>,
    failed_writes: u32,
}

/// The open file and its end. The file stays open, so that a mass edit's thousands of lines are one write each.
struct Tail {
    file: File,
    next_seq: u64,
    head: String,
    /// The file ends within a line, which the next one must not be added to.
    torn: bool,
}

/// Where this run had left the log when it was copied to be checked.
struct Left {
    /// The next line's place and the last one's hash; none when nothing was open.
    end: Option<(u64, String)>,
    failed_writes: u32,
}

impl EditLog {
    fn new(path: PathBuf, lock: bool) -> Self {
        let state = Mutex::new(LogState { tail: None, failed_writes: 0 });
        EditLog { path, lock, state, checking: Mutex::new(()) }
    }

    /// The state, also after a panic elsewhere: a tail left by one is dropped, and the end read again.
    fn state(&self) -> MutexGuard<'_, LogState> {
        self.state.lock().unwrap_or_else(|poisoned| {
            let mut state = poisoned.into_inner();
            state.tail = None;
            state
        })
    }

    fn append(&self, event: Event, save: Option<&str>, change: &impl Serialize) {
        let mut state = self.state();
        if let Err(err) = self.write(&mut state, event, save, change) {
            state.tail = None;
            state.failed_writes += 1;
            eprintln!("A change could not be added to the edit log at {}: {err}", self.path.display());
        }
    }

    fn write(
        &self,
        state: &mut LogState,
        event: Event,
        save: Option<&str>,
        change: &impl Serialize,
    ) -> std::io::Result<()> {
        let tail = match &mut state.tail {
            Some(tail) => tail,
            None => state.tail.insert(self.open()?),
        };
        let line = line_of(&Entry {
            seq: tail.next_seq,
            at: crate::now_ms(),
            event,
            save: save.map(str::to_owned),
            change: serde_json::to_value(change)?,
            prev: tail.head.clone(),
        })?;
        let text = if tail.torn { format!("\n{}", line.text) } else { line.text };
        tail.file.write_all(text.as_bytes())?;
        tail.torn = false;
        tail.next_seq += 1;
        tail.head = line.hash;
        Ok(())
    }

    /// Opens the file to add to it, created with its folder when there is none, and locks it. The chain goes on from
    /// its end, even past a break.
    fn open(&self) -> std::io::Result<Tail> {
        if let Some(folder) = self.path.parent() {
            create_private_folder(folder)?;
        }
        // Not checked here: the edit being logged would wait for it.
        let bytes = self.read()?.unwrap_or_default();
        let (next_seq, head) = end_of(&bytes);
        // A file marked read-only does not open for writing; what is open already goes on being written to.
        #[cfg(windows)]
        if self.lock {
            set_read_only(&self.path, false);
        }
        let file = append_only(&self.path);
        // Before a failed open is returned too: on Windows the file was unlocked for it.
        if self.lock {
            lock_file(&self.path);
        }
        let file = file?;
        let torn = bytes.last().is_some_and(|last| *last != b'\n');
        Ok(Tail { file, next_seq, head, torn })
    }

    /// The file's bytes; none when there is no file.
    fn read(&self) -> std::io::Result<Option<Vec<u8>>> {
        match std::fs::read(&self.path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// The file's bytes as they are now, none when there is no file, and where this run left it. An edit waits only
    /// while the file is opened: what it adds comes after the bytes read here.
    fn copy(&self) -> (Left, std::io::Result<Option<Vec<u8>>>) {
        let state = self.state();
        let end = state.tail.as_ref().map(|tail| (tail.next_seq, tail.head.clone()));
        let left = Left { end, failed_writes: state.failed_writes };
        let opened = File::open(&self.path).and_then(|file| Ok((file.metadata()?.len(), file)));
        drop(state);
        let read = |(len, file): (u64, File)| {
            let mut bytes = Vec::with_capacity(usize::try_from(len).unwrap_or_default());
            file.take(len).read_to_end(&mut bytes)?;
            Ok(Some(bytes))
        };
        let bytes = match opened {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            opened => opened.and_then(read),
        };
        (left, bytes)
    }

    fn status(&self) -> Status {
        let _checking = self.checking.lock().unwrap_or_else(PoisonError::into_inner);
        let (left, bytes) = self.copy();
        // A file that is there but cannot be read has no line that checks.
        let (bytes, unreadable) = match bytes {
            Ok(bytes) => (bytes.unwrap_or_default(), false),
            Err(_) => (Vec::new(), true),
        };
        let mut found = left.check(&bytes);
        if unreadable {
            found.broken_at = Some(0);
        }
        found
    }

    fn snapshot(&self) -> std::io::Result<Option<(Vec<u8>, Status)>> {
        let _checking = self.checking.lock().unwrap_or_else(PoisonError::into_inner);
        let (left, bytes) = self.copy();
        Ok(bytes?.filter(|bytes| !bytes.is_empty()).map(|bytes| {
            let status = left.check(&bytes);
            (bytes, status)
        }))
    }
}

impl Left {
    /// What `bytes`, the whole file, hold. Lines this run wrote that are no longer at its end are a break too, which
    /// the chain alone would not show.
    fn check(&self, bytes: &[u8]) -> Status {
        let mut status = verify(bytes);
        status.failed_writes = self.failed_writes;
        if let Some((next_seq, head)) = &self.end
            && (*next_seq, head) != (status.entries, &status.head)
        {
            status.broken_at.get_or_insert(status.entries.min(*next_seq));
        }
        status
    }
}

/// A line ready to append, and its hash.
struct Line {
    text: String,
    hash: String,
}

fn line_of(entry: &Entry) -> std::io::Result<Line> {
    let body = serde_json::to_string(entry)?;
    let hash = hex_sha256(body.as_bytes());
    Ok(Line { text: format!("{hash} {body}\n"), hash })
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Checks every line of a log: its hash against its entry's bytes, its place, and its link to the line before. After
/// a break the lines go on being counted, and the head is the last line's own hash, so a log appended to after a break
/// goes on from its end.
pub(crate) fn verify(reader: impl BufRead) -> Status {
    let mut status = Status { entries: 0, head: GENESIS.to_owned(), broken_at: None, failed_writes: 0 };
    for line in reader.split(b'\n') {
        let Ok(line) = line else {
            status.broken_at.get_or_insert(status.entries);
            break;
        };
        if line.is_empty() {
            continue;
        }
        let checked = check_line(&line, status.entries, &status.head);
        if checked.is_none() {
            status.broken_at.get_or_insert(status.entries);
        }
        // Past a break, the line's own hash, whatever its entry, is where the next one links on.
        status.head = checked.unwrap_or_else(|| own_hash(&line));
        status.entries += 1;
    }
    status
}

/// How many lines a log of `bytes` has and the hash of the last, as [`verify`] finds them, without checking any.
fn end_of(bytes: &[u8]) -> (u64, String) {
    let lines = bytes.split(|byte| *byte == b'\n').filter(|line| !line.is_empty());
    let (count, last) = lines.fold((0, None), |(count, _), line| (count + 1, Some(line)));
    (count, last.map_or_else(|| GENESIS.to_owned(), own_hash))
}

/// The hash `line` gives itself, right or wrong.
fn own_hash(line: &[u8]) -> String {
    let own = line.split(|byte| *byte == b' ').next().unwrap_or_default();
    String::from_utf8_lossy(own).into_owned()
}

/// The hash of `line` when it is the `seq`th line and follows `prev`; none when anything about it is wrong.
fn check_line(line: &[u8], seq: u64, prev: &str) -> Option<String> {
    let space = line.iter().position(|byte| *byte == b' ')?;
    let (hash, body) = (std::str::from_utf8(&line[..space]).ok()?, &line[space + 1..]);
    let entry: Entry = serde_json::from_slice(body).ok()?;
    (hex_sha256(body) == hash && entry.seq == seq && entry.prev == prev).then(|| hash.to_owned())
}

/// The file opened to add to its end, created when it is not there. On Unix it is created readable by the user alone.
fn append_only(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

fn create_private_folder(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Keeps the file from being rewritten: append-only on macOS, read-only on Windows. Failing that
/// still leaves a usable log, so it is only said.
fn lock_file(path: &Path) {
    #[cfg(target_os = "macos")]
    set_append_only(path);
    #[cfg(windows)]
    set_read_only(path, true);
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = path;
}

#[cfg(target_os = "macos")]
fn set_append_only(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return;
    };
    // SAFETY: `name` is a NUL-terminated path that outlives both calls, and `st` is written by `stat` before it is read.
    unsafe {
        let mut st: libc::stat = std::mem::zeroed();
        if libc::stat(name.as_ptr(), &mut st) != 0 {
            return;
        }
        if st.st_flags & libc::UF_APPEND == 0 && libc::chflags(name.as_ptr(), st.st_flags | libc::UF_APPEND) != 0 {
            eprintln!("The edit log could not be made append-only: {}", std::io::Error::last_os_error());
        }
    }
}

#[cfg(windows)]
fn set_read_only(path: &Path, read_only: bool) {
    if let Ok(metadata) = std::fs::metadata(path) {
        let mut permissions = metadata.permissions();
        if permissions.readonly() != read_only {
            permissions.set_readonly(read_only);
            if let Err(err) = std::fs::set_permissions(path, permissions) {
                eprintln!("The edit log's read-only flag could not be changed: {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("fmlens-audit-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join(EDIT_LOG_FILE)
    }

    fn lines(path: &Path) -> Vec<String> {
        std::fs::read_to_string(path).unwrap().lines().map(str::to_owned).collect()
    }

    fn check(path: &Path) -> Status {
        verify(&std::fs::read(path).unwrap()[..])
    }

    #[test]
    fn appends_a_chain_that_checks() {
        let path = scratch("chain");
        let log = EditLog::new(path.clone(), false);
        log.append(Event::Write, Some("save"), &json!({"uid": 1, "field": "ca", "old": 120, "new": 150}));
        log.append(Event::Undo, Some("save"), &json!({"uid": 1, "field": "ca", "old": 120, "new": 150}));
        let status = log.status();
        assert_eq!((status.entries, status.broken_at, status.failed_writes), (2, None, 0));
        let written = lines(&path);
        assert_eq!(written.len(), 2);
        assert!(written[1].contains(&format!("\"prev\":\"{}\"", &written[0][..64])));
        assert_eq!(status.head, &written[1][..64]);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn goes_on_from_the_end_after_reopening() {
        let path = scratch("reopen");
        EditLog::new(path.clone(), false).append(Event::Write, None, &json!({"n": 1}));
        let again = EditLog::new(path.clone(), false);
        again.append(Event::Write, None, &json!({"n": 2}));
        assert_eq!(again.status().broken_at, None);
        assert_eq!(again.status().entries, 2);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_a_changed_value() {
        let path = scratch("changed");
        let log = EditLog::new(path.clone(), false);
        for n in 0..3 {
            log.append(Event::Write, None, &json!({"new": n}));
        }
        let tampered = std::fs::read_to_string(&path).unwrap().replacen("\"new\":1", "\"new\":9", 1);
        std::fs::write(&path, tampered).unwrap();
        assert_eq!(check(&path).broken_at, Some(1));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_a_removed_line() {
        let path = scratch("removed");
        let log = EditLog::new(path.clone(), false);
        for n in 0..3 {
            log.append(Event::Write, None, &json!({"new": n}));
        }
        let kept = lines(&path);
        std::fs::write(&path, format!("{}\n{}\n", kept[0], kept[2])).unwrap();
        assert_eq!(check(&path).broken_at, Some(1));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_a_rehashed_line_by_its_link() {
        let path = scratch("rehashed");
        let log = EditLog::new(path.clone(), false);
        for n in 0..3 {
            log.append(Event::Write, None, &json!({"new": n}));
        }
        // The middle line rewritten with a hash of its own that checks: the next line still links to the old one.
        let mut kept = lines(&path);
        let mut entry: Entry = serde_json::from_str(&kept[1][65..]).unwrap();
        entry.change = json!({"new": 9});
        kept[1] = line_of(&entry).unwrap().text.trim_end().to_owned();
        std::fs::write(&path, kept.join("\n") + "\n").unwrap();
        assert_eq!(check(&path).broken_at, Some(2));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn an_empty_log_checks() {
        let status = verify(&b""[..]);
        assert_eq!((status.entries, status.head.as_str(), status.broken_at), (0, GENESIS, None));
    }

    #[test]
    fn a_snapshot_is_the_file_and_what_it_holds() {
        let path = scratch("snapshot");
        let log = EditLog::new(path.clone(), false);
        assert!(log.snapshot().unwrap().is_none());
        log.append(Event::Write, None, &json!({"new": 1}));
        let (bytes, status) = log.snapshot().unwrap().unwrap();
        assert_eq!(bytes, std::fs::read(&path).unwrap());
        assert_eq!(status, log.status());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn an_edit_goes_on_while_the_log_is_checked() {
        let path = scratch("during");
        let log = EditLog::new(path.clone(), false);
        log.append(Event::Write, None, &json!({"new": 0}));
        log.append(Event::Write, None, &json!({"new": 1}));
        let (left, bytes) = log.copy();
        // This would never return if the copy still held the log.
        log.append(Event::Undo, None, &json!({"new": 1}));
        let during = left.check(&bytes.unwrap().unwrap());
        assert_eq!((during.entries, during.broken_at), (2, None));
        let after = log.status();
        assert_eq!((after.entries, after.broken_at), (3, None));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn the_end_is_found_as_checking_finds_it() {
        let path = scratch("end");
        let log = EditLog::new(path.clone(), false);
        for n in 0..3 {
            log.append(Event::Write, None, &json!({"new": n}));
        }
        let whole = std::fs::read(&path).unwrap();
        let mut spaced = whole.clone();
        spaced.extend_from_slice(b"\n\nno hash\n\xff\xfe");
        for bytes in [&b""[..], &b"\n"[..], &whole[..], &whole[..whole.len() - 1], &whole[..whole.len() - 90], &spaced]
        {
            let found = verify(bytes);
            assert_eq!(end_of(bytes), (found.entries, found.head));
        }
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_line_cut_short_does_not_take_the_next_one_with_it() {
        let path = scratch("torn");
        let log = EditLog::new(path.clone(), false);
        log.append(Event::Write, None, &json!({"new": 0}));
        log.append(Event::Write, None, &json!({"new": 1}));
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() - 10]).unwrap();
        let again = EditLog::new(path.clone(), false);
        again.append(Event::Write, None, &json!({"new": 2}));
        let status = again.status();
        assert_eq!((status.entries, status.broken_at), (3, Some(1)));
        assert!(lines(&path)[2].contains("\"new\":2"));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn finds_lines_cut_off_the_end_during_the_run() {
        let path = scratch("cut");
        let log = EditLog::new(path.clone(), false);
        for n in 0..3 {
            log.append(Event::Write, None, &json!({"new": n}));
        }
        let kept = lines(&path);
        std::fs::write(&path, format!("{}\n{}\n", kept[0], kept[1])).unwrap();
        assert_eq!(check(&path).broken_at, None);
        assert_eq!(log.status().broken_at, Some(2));
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn counts_what_could_not_be_logged() {
        let path = scratch("failed");
        // A folder where the file should be.
        std::fs::create_dir_all(&path).unwrap();
        let log = EditLog::new(path.clone(), false);
        log.append(Event::Write, None, &json!({"new": 1}));
        assert_eq!(log.status().failed_writes, 1);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_file_and_folder_are_the_users_alone() {
        use std::os::unix::fs::PermissionsExt;
        let path = scratch("private");
        EditLog::new(path.clone(), false).append(Event::Write, None, &json!({}));
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::metadata(path.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_locked_log_takes_appends_but_not_rewrites() {
        use std::os::unix::ffi::OsStrExt;
        let path = scratch("locked");
        let log = EditLog::new(path.clone(), true);
        log.append(Event::Write, None, &json!({"new": 1}));
        log.append(Event::Write, None, &json!({"new": 2}));
        assert_eq!(log.status().entries, 2);
        assert!(std::fs::write(&path, "rewritten").is_err());
        assert!(OpenOptions::new().write(true).open(&path).and_then(|file| file.set_len(0)).is_err());
        assert!(std::fs::remove_file(&path).is_err());
        let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
        // SAFETY: `name` is a NUL-terminated path; clearing the flags lets the test delete its file.
        assert_eq!(unsafe { libc::chflags(name.as_ptr(), 0) }, 0);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn a_log_that_does_not_open_stays_read_only() {
        use std::os::windows::fs::OpenOptionsExt;
        let read_only = |path: &Path| std::fs::metadata(path).unwrap().permissions().readonly();
        let path = scratch("held");
        EditLog::new(path.clone(), true).append(Event::Write, None, &json!({"new": 1}));
        assert!(read_only(&path));
        // Another program has the file open and lets others only read it (FILE_SHARE_READ).
        let held = OpenOptions::new().read(true).share_mode(1).open(&path).unwrap();
        let log = EditLog::new(path.clone(), true);
        log.append(Event::Write, None, &json!({"new": 2}));
        assert_eq!((log.status().entries, log.status().failed_writes), (1, 1));
        assert!(read_only(&path));
        drop(held);
        log.append(Event::Write, None, &json!({"new": 3}));
        assert_eq!((log.status().entries, log.status().broken_at), (2, None));
        assert!(read_only(&path));
        set_read_only(&path, false);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
