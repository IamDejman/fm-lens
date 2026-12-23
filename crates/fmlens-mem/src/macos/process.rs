use std::ffi::c_int;
use std::ops::Range;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use mach2::kern_return::KERN_SUCCESS;
use mach2::mach_port::{mach_port_deallocate, mach_port_mod_refs};
use mach2::port::{MACH_PORT_RIGHT_SEND, mach_port_t};
use mach2::traps::{mach_task_self, task_for_pid};
use mach2::vm::{mach_vm_allocate, mach_vm_read_overwrite, mach_vm_write};
use mach2::vm_statistics::VM_FLAGS_ANYWHERE;
use mach2::vm_types::mach_vm_size_t;

use super::bridge::request_task;
use super::module::list_modules;
use super::region::region_at;
use crate::error::{Error, LONGEST_READ, Result};

/// A process seen in the process list; not opened.
#[derive(Debug, Clone)]
pub struct ProcessEntry {
    pub pid: u32,
    pub exe_name: String,
}

/// Lists running processes whose executable name equals `exe_name`, ignoring case.
pub fn find_processes(exe_name: &str) -> Result<Vec<ProcessEntry>> {
    let needed = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    if needed < 0 {
        return Err(Error::last_posix("proc_listallpids"));
    }
    // Room for processes that start meanwhile.
    let mut pids = vec![0 as c_int; needed as usize + 64];
    let size = (pids.len() * size_of::<c_int>()) as c_int;
    let count = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), size) };
    if count < 0 {
        return Err(Error::last_posix("proc_listallpids"));
    }
    pids.truncate(count as usize);

    let mut found = Vec::new();
    for pid in pids.into_iter().filter(|&pid| pid > 0) {
        // The name is the executable's file name, cut to 32 bytes.
        let mut buf = [0u8; 64];
        let len = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
        if len <= 0 {
            continue;
        }
        let name = String::from_utf8_lossy(&buf[..len as usize]);
        if name.eq_ignore_ascii_case(exe_name) {
            found.push(ProcessEntry { pid: pid as u32, exe_name: name.into_owned() });
        }
    }
    Ok(found)
}

/// Whether this process runs as root. That does not open the game on macOS, unlike being
/// an administrator on Windows; it is reported all the same.
pub fn is_current_process_elevated() -> bool {
    unsafe { libc::geteuid() == 0 }
}

/// When the process `pid` started, as the system says.
fn started(pid: u32) -> Option<SystemTime> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    let size = std::mem::size_of::<libc::proc_bsdinfo>() as c_int;
    let read = unsafe { libc::proc_pidinfo(pid as c_int, libc::PROC_PIDTBSDINFO, 0, info.as_mut_ptr().cast(), size) };
    if read != size {
        return None;
    }
    let info = unsafe { info.assume_init() };
    let since = Duration::from_secs(info.pbi_start_tvsec) + Duration::from_micros(info.pbi_start_tvusec);
    SystemTime::UNIX_EPOCH.checked_add(since)
}

/// How long the places of the modules are trusted before they are read again.
const MODULES_FRESH: Duration = Duration::from_secs(30);

/// A process opened through its task port, for reading memory, and for writing it only when
/// opened with [`Process::open_read_write`].
pub struct Process {
    task: mach_port_t,
    pid: u32,
    writable: bool,
    /// Where the modules are mapped, and when that was read: a write never goes there.
    modules: Mutex<Option<(Instant, Vec<Range<u64>>)>>,
    /// Cached only for this opened process, never across FM restarts.
    capabilities: OnceLock<Option<super::bridge::Capabilities>>,
    /// What was read, while a list is (see [`Process::keep_reads`]).
    pages: crate::pages::Pages,
}

// A task port is a number in this process's port space; Mach calls on it are thread-safe.
unsafe impl Send for Process {}
unsafe impl Sync for Process {}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { mach_port_deallocate(mach_task_self(), self.task) };
    }
}

impl Process {
    pub fn open_read(pid: u32) -> Result<Self> {
        Self::open(pid, false)
    }

    /// Opens `pid` for reading and also for writing its memory with [`Process::write_bytes`].
    pub fn open_read_write(pid: u32) -> Result<Self> {
        if cfg!(feature = "read-only") {
            return Err(Error::ReadOnly);
        }
        Self::open(pid, true)
    }

    fn open(pid: u32, writable: bool) -> Result<Self> {
        Ok(Self {
            task: task_port(pid)?,
            pid,
            writable,
            modules: Mutex::new(None),
            capabilities: OnceLock::new(),
            pages: Default::default(),
        })
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Whether the process was opened for writing.
    pub fn can_write(&self) -> bool {
        self.writable
    }

    /// When the process started, as the system says.
    pub fn started(&self) -> Option<SystemTime> {
        started(self.pid)
    }

    pub(crate) fn task(&self) -> mach_port_t {
        self.task
    }

    /// Read-only discovery; None is an earlier helper whose supported calls remain available.
    pub fn bridge_capabilities(&self) -> Result<Option<&super::bridge::Capabilities>> {
        if self.capabilities.get().is_none() {
            // A transient discovery error must not disable calls for the whole connection.
            let discovered = super::bridge::capabilities(self.pid)?;
            let _ = self.capabilities.set(discovered);
        }
        Ok(self.capabilities.get().and_then(Option::as_ref))
    }

    /// Has the bridge in the game run `program`, steps of the game plugin's own functions, on the
    /// game's main thread ([`crate::call`]). `plugin_uuid` names the build they were written for and
    /// `allowed` the functions its profile lists. Only on a process opened for writing.
    pub fn call(
        &self,
        plugin_uuid: [u8; 16],
        program: &crate::call::Program,
        allowed: impl Fn(u64) -> bool,
    ) -> Result<crate::call::Outcome> {
        if cfg!(feature = "read-only") || !self.writable {
            return Err(Error::ReadOnly);
        }
        // Before anything else is read for it: what was kept may not be what the process holds.
        self.pages.forget();
        // The app's profile and the helper each retain their own allowlist. Discovery only
        // narrows availability; it never grants a call that either side would refuse.
        if let Some(reason) = crate::call::refusal(&program.steps, &allowed) {
            return Err(Error::Bridge { pid: self.pid, reason });
        }
        if let Some(caps) = self.bridge_capabilities()? {
            if caps.plugin_uuid != plugin_uuid {
                return Err(Error::Bridge { pid: self.pid, reason: "the game is not the build the editor expected" });
            }
            if !caps.supports(plugin_uuid, program) {
                return Err(Error::BridgeUnsupported { pid: self.pid });
            }
        }
        super::bridge::call(self.pid, plugin_uuid, program, allowed)
    }

    /// Full path of the process executable.
    pub fn image_path(&self) -> Result<PathBuf> {
        let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
        let len = unsafe { libc::proc_pidpath(self.pid as c_int, buf.as_mut_ptr().cast(), buf.len() as u32) };
        if len <= 0 {
            return Err(Error::last_posix("proc_pidpath"));
        }
        buf.truncate(len as usize);
        Ok(PathBuf::from(std::ffi::OsString::from_vec(buf)))
    }

    /// Whether the program is signed by the developer `team` and still is what was signed.
    pub fn is_signed_by(&self, team: &str) -> bool {
        super::signature::is_signed_by(self.task, team)
    }

    /// Always `None`: games on macOS come as plain app bundles, with no package identity
    /// like the Microsoft Store's.
    pub fn package_full_name(&self) -> Result<Option<String>> {
        Ok(None)
    }

    /// Fills `buf` from target memory at `addr`; fails unless every byte could be read.
    pub fn read_into(&self, addr: u64, buf: &mut [u8]) -> Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        if self.pages.fill(addr, buf, |at, piece| self.read_now(at, piece).is_ok()) {
            return Ok(());
        }
        self.read_now(addr, buf)
    }

    /// Fills `buf` from the process itself.
    fn read_now(&self, addr: u64, buf: &mut [u8]) -> Result<()> {
        let mut read: mach_vm_size_t = 0;
        let code = unsafe {
            mach_vm_read_overwrite(self.task, addr, buf.len() as mach_vm_size_t, buf.as_mut_ptr() as u64, &mut read)
        };
        if code != KERN_SUCCESS || read != buf.len() as mach_vm_size_t {
            return Err(Error::Read { addr, len: buf.len(), code: code as u32 });
        }
        Ok(())
    }

    /// Keeps the memory read from now on, until the answer is dropped, so that a long list is read a piece at a time
    /// and not a field at a time. Only for reading lists: what is kept is not read again, so nothing read meanwhile
    /// says what the process holds now. A write, a call or an allocation ends it early.
    pub fn keep_reads(&self) -> crate::KeptReads<'_> {
        self.pages.keep();
        crate::KeptReads(&self.pages)
    }

    pub fn read_bytes(&self, addr: u64, len: usize) -> Result<Vec<u8>> {
        if len > LONGEST_READ {
            return Err(Error::too_long(addr, len));
        }
        let mut buf = vec![0u8; len];
        self.read_into(addr, &mut buf)?;
        Ok(buf)
    }

    pub fn read_u64(&self, addr: u64) -> Result<u64> {
        let mut b = [0u8; 8];
        self.read_into(addr, &mut b)?;
        Ok(u64::from_le_bytes(b))
    }

    pub fn read_u32(&self, addr: u64) -> Result<u32> {
        let mut b = [0u8; 4];
        self.read_into(addr, &mut b)?;
        Ok(u32::from_le_bytes(b))
    }

    /// Writes `data` at `addr`; fails unless every byte was written.
    ///
    /// Only heap data can be written: the whole range must lie in one region of
    /// private, writable and non-executable memory that no file backs, outside every
    /// module. Anything else, such as a module's code or data, is refused before the
    /// kernel is asked.
    pub fn write_bytes(&self, addr: u64, data: &[u8]) -> Result<()> {
        if cfg!(feature = "read-only") || !self.writable {
            return Err(Error::ReadOnly);
        }
        // Before anything else is read for it: what was kept may not be what the process holds.
        self.pages.forget();
        if data.is_empty() {
            return Ok(());
        }
        let len = data.len();
        let end = addr.checked_add(len as u64).ok_or(Error::NotWritable { addr, len })?;
        match region_at(self, addr) {
            Some(region) if region.holds_data() && end <= region.end() => {}
            _ => return Err(Error::NotWritable { addr, len }),
        }
        // The kernel reports a module's data pages that the process has written to as the
        // process's own memory, so the modules' places decide.
        if self.in_a_module(addr..end)? {
            return Err(Error::NotWritable { addr, len });
        }
        let count = u32::try_from(len).map_err(|_| Error::NotWritable { addr, len })?;
        let code = unsafe { mach_vm_write(self.task, addr, data.as_ptr() as usize, count) };
        if code != KERN_SUCCESS {
            return Err(Error::Write { addr, len, code: code as u32 });
        }
        Ok(())
    }

    /// Has the process set aside `len` bytes of its own memory, zeroed, readable and writable, for data the editor
    /// places there and points one of the game's records at, such as a new name; gives the address. The memory is
    /// the process's own from then on and stays until it exits: nothing frees it.
    pub fn allocate(&self, len: usize) -> Result<u64> {
        if cfg!(feature = "read-only") || !self.writable {
            return Err(Error::ReadOnly);
        }
        // Before anything else is read for it: what was kept may not be what the process holds.
        self.pages.forget();
        let mut addr = 0u64;
        let code = unsafe { mach_vm_allocate(self.task, &mut addr, len as u64, VM_FLAGS_ANYWHERE) };
        if code != KERN_SUCCESS || addr == 0 {
            return Err(Error::Mach { op: "mach_vm_allocate", code });
        }
        Ok(addr)
    }
}

impl Process {
    /// Whether `range` overlaps a module (the executable, a library or a bundle).
    fn in_a_module(&self, range: Range<u64>) -> Result<bool> {
        let mut modules = self.modules.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let fresh = modules.as_ref().is_some_and(|(read, _)| read.elapsed() < MODULES_FRESH);
        if !fresh {
            let places = list_modules(self)?.iter().map(|module| module.base..module.end()).collect();
            *modules = Some((Instant::now(), places));
        }
        let (_, places) = modules.as_ref().expect("the places were just read");
        Ok(places.iter().any(|place| range.start < place.end && place.start < range.end))
    }
}

/// The task port of `pid`: this process's own, the one the bridge in the game hands over,
/// or the one macOS gives a debugger. macOS gives a debugger the game's only when System
/// Integrity Protection's debugging restrictions are off.
fn task_port(pid: u32) -> Result<mach_port_t> {
    let task = unsafe { mach_task_self() };
    if pid == std::process::id() {
        // Another reference to this process's own port, for Process to release.
        let code = unsafe { mach_port_mod_refs(task, task, MACH_PORT_RIGHT_SEND, 1) };
        return if code == KERN_SUCCESS { Ok(task) } else { Err(Error::Mach { op: "mach_port_mod_refs", code }) };
    }
    if let Some(port) = request_task(pid)? {
        return Ok(port);
    }
    let mut port = 0;
    match unsafe { task_for_pid(task, pid as c_int, &mut port) } {
        KERN_SUCCESS => Ok(port),
        _ => Err(Error::NoBridge { pid }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_read_no_list_of_the_game_is_as_long_as() {
        let process = Process::open_read(std::process::id()).expect("open this process");
        let here = [0u8; 8];
        let addr = here.as_ptr() as u64;
        assert_eq!(process.read_bytes(addr, 8).expect("read"), here);
        assert!(matches!(
            process.read_bytes(addr, LONGEST_READ + 1),
            Err(Error::Read { len, .. }) if len == LONGEST_READ + 1
        ));
        assert!(matches!(process.read_bytes(addr, usize::MAX), Err(Error::Read { .. })));
    }

    #[cfg(not(feature = "read-only"))]
    static IN_THE_IMAGE: [u8; 8] = [0; 8];
    // Writable, but part of the module's image all the same.
    #[cfg(not(feature = "read-only"))]
    static WRITABLE_IN_THE_IMAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    #[test]
    #[cfg(not(feature = "read-only"))]
    fn capabilities_reject_unsupported_programs_before_sending_and_preserve_local_guards() {
        use crate::call::{Program, SCRATCH_SIZE, Step};

        let process = Process::open_read_write(std::process::id()).unwrap();
        process
            .capabilities
            .set(Some(super::super::bridge::Capabilities {
                plugin_uuid: [7; 16],
                functions: vec![0x100],
                indirect: false,
                max_steps: 12,
                scratch_size: SCRATCH_SIZE,
            }))
            .unwrap();
        let mut program = Program::new();
        program.push(Step::new(0x200, &[]));
        // No bridge service exists in this test process: reaching the transport would
        // return NoBridge, so these checks establish preflight, not just reply handling.
        assert!(matches!(process.call([7; 16], &program, |_| true), Err(Error::BridgeUnsupported { .. })));
        program.steps[0].rva = 0x100;
        assert!(matches!(process.call([8; 16], &program, |_| true), Err(Error::Bridge { .. })));
        assert!(matches!(process.call([7; 16], &program, |_| false), Err(Error::Bridge { .. })));
        let read_only = Process::open_read(std::process::id()).unwrap();
        assert!(matches!(read_only.call([7; 16], &program, |_| true), Err(Error::ReadOnly)));
    }

    #[test]
    #[cfg(not(feature = "read-only"))]
    fn writes_heap_data_only() {
        let process = Process::open_read_write(std::process::id()).expect("open this process");
        let heap = vec![0u8; 64].into_boxed_slice();
        let addr = heap.as_ptr() as u64;

        process.write_bytes(addr + 8, &[1, 2, 3]).expect("write into the heap");
        assert_eq!(process.read_bytes(addr + 6, 6).expect("read back"), [0, 0, 1, 2, 3, 0]);

        // A module's own memory, data or code, is never written.
        WRITABLE_IN_THE_IMAGE.store(7, std::sync::atomic::Ordering::Relaxed);
        let image = IN_THE_IMAGE.as_ptr() as u64;
        assert!(matches!(process.write_bytes(image, &[1]), Err(Error::NotWritable { .. })));
        let data = WRITABLE_IN_THE_IMAGE.as_ptr() as u64;
        assert!(matches!(process.write_bytes(data, &[1]), Err(Error::NotWritable { .. })));
        let code = writes_heap_data_only as *const () as u64;
        assert!(matches!(process.write_bytes(code, &[0xCC]), Err(Error::NotWritable { .. })));
        assert!(matches!(process.write_bytes(0x10, &[1]), Err(Error::NotWritable { .. })));

        // Nor is a thread's stack, this one's or another's.
        let here = [0u8; 8];
        assert!(matches!(process.write_bytes(here.as_ptr() as u64, &[1]), Err(Error::NotWritable { .. })));
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let there = [0u8; 8];
                assert!(matches!(process.write_bytes(there.as_ptr() as u64, &[1]), Err(Error::NotWritable { .. })));
            });
        });

        let read_only = Process::open_read(std::process::id()).expect("open this process");
        assert!(matches!(read_only.write_bytes(addr, &[1]), Err(Error::ReadOnly)));
        drop(heap);
    }

    #[test]
    #[cfg(not(feature = "read-only"))]
    fn sets_aside_memory_the_process_can_be_written_in() {
        let process = Process::open_read_write(std::process::id()).expect("open this process");
        let addr = process.allocate(40).expect("set memory aside");
        assert_eq!(addr % 8, 0);
        assert_eq!(process.read_bytes(addr, 40).expect("read it"), [0; 40]);
        process.write_bytes(addr + 12, b"Methil").expect("write into it");
        assert_eq!(process.read_bytes(addr + 10, 9).expect("read back"), *b"\0\0Methil\0");

        let read_only = Process::open_read(std::process::id()).expect("open this process");
        assert!(matches!(read_only.allocate(40), Err(Error::ReadOnly)));
    }

    #[test]
    #[cfg(feature = "read-only")]
    fn scouting_build_refuses_writes_even_with_a_writable_process_flag() {
        assert!(matches!(Process::open_read_write(std::process::id()), Err(Error::ReadOnly)));
        let mut process = Process::open_read(std::process::id()).expect("open this process");
        let heap = vec![7u8; 64].into_boxed_slice();
        let addr = heap.as_ptr() as u64;
        assert!(!process.can_write());
        assert_eq!(process.read_bytes(addr, 3).expect("read heap"), [7, 7, 7]);
        // The compile-time guard must survive a higher layer accidentally marking the handle writable.
        process.writable = true;
        assert!(matches!(process.write_bytes(addr, &[1, 2, 3]), Err(Error::ReadOnly)));
        assert!(matches!(process.write_bytes(addr, &[]), Err(Error::ReadOnly)));
        let mut program = crate::call::Program::new();
        program.push(crate::call::Step::new(0x100, &[]));
        assert!(matches!(process.call([7; 16], &program, |_| true), Err(Error::ReadOnly)));
        assert_eq!(&heap[..3], &[7, 7, 7]);
    }

    #[test]
    fn finds_this_process() {
        let path = Process::open_read(std::process::id()).and_then(|p| p.image_path()).expect("own path");
        let name = path.file_name().and_then(|n| n.to_str()).expect("a file name");
        // proc_name cuts names to 32 bytes; test binaries are named longer.
        let short: String = name.chars().take(32).collect();
        let found = find_processes(&short).expect("list processes");
        assert!(found.iter().any(|p| p.pid == std::process::id()));
    }

    #[test]
    fn the_start_of_a_process_is_known() {
        let at = started(std::process::id()).expect("start time");
        let now = SystemTime::now();
        assert!(at <= now && now.duration_since(at).expect("before now") < Duration::from_secs(3600));
        assert_eq!(started(u32::MAX), None);
    }
}
