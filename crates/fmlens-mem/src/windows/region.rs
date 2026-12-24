use std::ffi::c_void;

use windows_sys::Wdk::System::SystemInformation::{NtQuerySystemInformation, SYSTEM_INFORMATION_CLASS};
use windows_sys::Win32::Foundation::{ERROR_INVALID_DATA, STATUS_INFO_LENGTH_MISMATCH};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_IMAGE, MEM_PRIVATE, MEM_RESERVE, MEMORY_BASIC_INFORMATION, PAGE_EXECUTE, PAGE_EXECUTE_READ,
    PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY, PAGE_GUARD, PAGE_NOACCESS, PAGE_READWRITE, PAGE_WRITECOPY,
    VirtualQueryEx,
};

use super::process::Process;
use crate::error::{Error, Result};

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
    let look = || {
        for block in thread_blocks(process.pid())? {
            // The block starts with an NT_TIB, whose second field is StackBase, the address just above the stack.
            let top = process.read_u64(block + 8)?;
            let stack = region_at(process, top.wrapping_sub(1));
            if stack.is_some_and(|stack| stack.allocation_base == region.allocation_base) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    // A thread that ends once it is listed takes its block with it, so a look that fails is taken once more.
    look().or_else(|_: Error| look())
}

/// The address of the own block (the TEB) of each thread of process `pid`. Every write asks, so this is one call to the
/// system, which opens no thread: a snapshot of the threads takes many times as long, and a thread that may not be
/// opened is still in this list.
pub(super) fn thread_blocks(pid: u32) -> Result<Vec<u64>> {
    // SystemExtendedProcessInformation, which windows-sys does not name.
    const PROCESSES_AND_THREADS: SYSTEM_INFORMATION_CLASS = 57;
    let failed = |code| Error::Win32 { op: "NtQuerySystemInformation", code };

    let mut list = vec![0u64; 64 * 1024];
    loop {
        let (len, mut needed) = (size_of_val(list.as_slice()) as u32, 0);
        let status =
            unsafe { NtQuerySystemInformation(PROCESSES_AND_THREADS, list.as_mut_ptr().cast(), len, &mut needed) };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            // With room to spare, as more threads may start before it is asked again.
            list.resize(list.len().max(needed as usize / 8) + 4096, 0);
            continue;
        }
        if status < 0 {
            return Err(failed(status as u32));
        }
        break;
    }

    // A process: how far on the next one is and how many threads it has (4 bytes each), its id at 0x50, its threads
    // from 0x100. A thread: 0x88 bytes, with its process's id at 0x28 and its block's address at 0x68.
    let pid = u64::from(pid);
    let word = |at: usize| list.get(at / 8).copied().ok_or(failed(ERROR_INVALID_DATA));
    let mut at = 0;
    while word(at + 0x50)? != pid {
        match word(at)? as u32 {
            0 => return Err(failed(ERROR_INVALID_DATA)),
            next => at += next as usize,
        }
    }
    let threads = (word(at)? >> 32) as usize;
    let mut blocks = Vec::new();
    for thread in (0..threads).map(|i| at + 0x100 + i * 0x88) {
        let block = word(thread + 0x68)?;
        if word(thread + 0x28)? != pid || block == 0 {
            return Err(failed(ERROR_INVALID_DATA));
        }
        blocks.push(block);
    }
    if blocks.is_empty() { Err(failed(ERROR_INVALID_DATA)) } else { Ok(blocks) }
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
