use std::ffi::c_void;

use windows_sys::Wdk::System::Threading::{NtQueryInformationThread, ThreadBasicInformation};
use windows_sys::Win32::Foundation::{ERROR_INVALID_PARAMETER, ERROR_NO_MORE_FILES, STATUS_PENDING};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_IMAGE, MEM_PRIVATE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ,
    PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READWRITE, PAGE_WRITECOPY,
    VirtualQueryEx,
};
use windows_sys::Win32::System::Threading::{OpenThread, THREAD_QUERY_LIMITED_INFORMATION};

use super::handle::{OwnedHandle, create_snapshot};
use super::process::Process;
use crate::error::{Error, Result, last_error};

/// A run of pages with identical state and protection, as reported by `VirtualQueryEx`.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub base: u64,
    pub size: u64,
    pub allocation_base: u64,
    pub state: u32,
    pub protect: u32,
    pub kind: u32,
}

impl Region {
    pub fn end(&self) -> u64 {
        self.base + self.size
    }

    pub fn is_committed(&self) -> bool {
        self.state == MEM_COMMIT
    }

    pub fn is_image(&self) -> bool {
        self.kind == MEM_IMAGE
    }

    /// Memory the process allocated for itself (heaps), as opposed to a mapped file or module.
    pub fn is_private(&self) -> bool {
        self.kind == MEM_PRIVATE
    }

    /// Whether the editor may write here: committed heap data, writable and not executable.
    pub fn holds_data(&self) -> bool {
        self.is_private() && self.is_writable() && !self.is_executable()
    }

    pub fn is_readable(&self) -> bool {
        self.is_committed() && self.protect != 0 && self.protect & (PAGE_NOACCESS | PAGE_GUARD) == 0
    }

    pub fn is_writable(&self) -> bool {
        const WRITABLE: u32 = PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
        self.is_readable() && self.protect & WRITABLE != 0
    }

    pub fn is_executable(&self) -> bool {
        const EXECUTABLE: u32 = PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY;
        self.is_readable() && self.protect & EXECUTABLE != 0
    }

    /// Protection as a short "RWX" string, e.g. "RW-" or "R-X".
    pub fn protection(&self) -> String {
        if !self.is_readable() {
            return "---".to_owned();
        }
        let w = if self.is_writable() { 'W' } else { '-' };
        let x = if self.is_executable() { 'X' } else { '-' };
        format!("R{w}{x}")
    }
}

/// Whether `region` is in a thread's stack. Most have a guard page; a stack committed whole when its thread started has
/// none, and the game has one, so the stacks of its threads are looked at too. An error when they cannot be.
pub(super) fn is_stack(process: &Process, region: &Region) -> Result<bool> {
    Ok(has_guard_page(process, region) || is_a_threads_stack(process, region)?)
}

/// Windows reserves a stack whole and uses it from the top down, with a guard page under the used part to grow it: from
/// the bottom of its allocation, what is still reserved (if any), then the guard page. `region.base` cannot be walked
/// down from instead, since it is the page asked about, not the first one.
pub(super) fn has_guard_page(process: &Process, region: &Region) -> bool {
    let Some(mut lowest) = region_at(process, region.allocation_base) else {
        return false;
    };
    if lowest.state == MEM_RESERVE {
        match region_at(process, lowest.end()) {
            Some(next) => lowest = next,
            None => return false,
        }
    }
    lowest.allocation_base == region.allocation_base && lowest.is_committed() && lowest.protect & PAGE_GUARD != 0
}

/// Whether a thread of `process` has its stack in the same allocation as `region`.
fn is_a_threads_stack(process: &Process, region: &Region) -> Result<bool> {
    let snapshot = create_snapshot(TH32CS_SNAPTHREAD, 0)?;
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<THREADENTRY32>() as u32;

    // The snapshot holds every process's threads. It always has this one's own, so none at all is a failure.
    if unsafe { Thread32First(snapshot.0, &mut entry) } == 0 {
        return Err(Error::last("Thread32First"));
    }
    loop {
        if entry.th32OwnerProcessID == process.pid()
            && let Some(top) = stack_top(process, entry.th32ThreadID)?
            && region_at(process, top - 1).is_some_and(|stack| stack.allocation_base == region.allocation_base)
        {
            return Ok(true);
        }
        if unsafe { Thread32Next(snapshot.0, &mut entry) } == 0 {
            return match last_error() {
                ERROR_NO_MORE_FILES => Ok(false),
                code => Err(Error::Win32 { op: "Thread32Next", code }),
            };
        }
    }
}

/// The address just above the stack of thread `id`, or `None` once it has ended.
fn stack_top(process: &Process, id: u32) -> Result<Option<u64>> {
    let thread = unsafe { OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, id) };
    if thread.is_null() {
        return match last_error() {
            // What Windows says of a thread that is gone.
            ERROR_INVALID_PARAMETER => Ok(None),
            code => Err(Error::Win32 { op: "OpenThread", code }),
        };
    }
    let thread = OwnedHandle(thread);
    // A THREAD_BASIC_INFORMATION: the exit status, the address of the thread's own block (its TEB), and four more.
    let mut basic = [0u64; 6];
    let status = unsafe {
        NtQueryInformationThread(
            thread.0,
            ThreadBasicInformation,
            basic.as_mut_ptr().cast(),
            size_of_val(&basic) as u32,
            std::ptr::null_mut(),
        )
    };
    if status < 0 {
        return Err(Error::Win32 { op: "NtQueryInformationThread", code: status as u32 });
    }
    if basic[0] as i32 != STATUS_PENDING || basic[1] == 0 {
        return Ok(None);
    }
    // The block starts with an NT_TIB, whose second field is StackBase.
    let top = process.read_u64(basic[1] + 8)?;
    Ok((top != 0).then_some(top))
}

/// Walks the address space of `process` between `start` and `end`.
pub fn regions(process: &Process, start: u64, end: u64) -> Vec<Region> {
    let mut out = Vec::new();
    let mut addr = start;
    while addr < end {
        let Some(region) = region_at(process, addr) else {
            break;
        };
        out.push(region);
        addr = region.end();
    }
    out
}

/// The region that contains `addr`.
pub fn region_at(process: &Process, addr: u64) -> Option<Region> {
    let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    let written = unsafe {
        VirtualQueryEx(process.raw_handle(), addr as *const c_void, &mut mbi, size_of::<MEMORY_BASIC_INFORMATION>())
    };
    if written == 0 || mbi.RegionSize == 0 {
        return None;
    }
    Some(Region {
        base: mbi.BaseAddress as u64,
        size: mbi.RegionSize as u64,
        allocation_base: mbi.AllocationBase as u64,
        state: mbi.State,
        protect: mbi.Protect,
        kind: mbi.Type,
    })
}
