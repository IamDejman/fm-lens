//! Memory of a process kept as it was read, for a while: a long list is then read a piece at a time and not a field
//! at a time, which is most of what reading one costs.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{PoisonError, RwLock};

/// How much is read and kept at once. The pages of every system divide it, and it starts where one does.
const PIECE: u64 = 0x4000;
/// The most pieces kept (256 MB). Past it, what is not kept is read as if nothing were.
const MOST_PIECES: usize = 0x4000;
/// A longer read is one read already, and is not kept.
const LONGEST_KEPT: usize = 4 * PIECE as usize;

/// The pieces kept, by where each starts; nothing is kept until [`Pages::keep`].
#[derive(Default)]
pub(crate) struct Pages {
    keeping: AtomicBool,
    pieces: RwLock<HashMap<u64, Box<[u8]>>>,
}

impl Pages {
    /// Starts keeping what is read.
    pub(crate) fn keep(&self) {
        self.keeping.store(true, Ordering::Release);
    }

    /// Stops keeping, and drops what was kept: the next read is of the process.
    pub(crate) fn forget(&self) {
        // Only where something may be kept, as every write comes through here.
        if self.keeping.swap(false, Ordering::AcqRel) {
            self.pieces.write().unwrap_or_else(PoisonError::into_inner).clear();
        }
    }

    /// Fills `buf` with the memory at `addr` from the pieces kept, reading with `read` those not kept yet. False
    /// when nothing is kept or a piece cannot be read whole: `buf` is then to be read from the process itself.
    pub(crate) fn fill(&self, addr: u64, buf: &mut [u8], read: impl Fn(u64, &mut [u8]) -> bool) -> bool {
        if !self.keeping.load(Ordering::Acquire) || buf.len() > LONGEST_KEPT {
            return false;
        }
        let Some(end) = addr.checked_add(buf.len() as u64) else {
            return false;
        };
        let mut at = addr;
        while at < end {
            let piece = at & !(PIECE - 1);
            let from = (at - piece) as usize;
            let len = ((end - at) as usize).min(PIECE as usize - from);
            let to = &mut buf[(at - addr) as usize..][..len];
            let kept = self.pieces.read().unwrap_or_else(PoisonError::into_inner);
            if let Some(bytes) = kept.get(&piece) {
                to.copy_from_slice(&bytes[from..from + len]);
            } else {
                drop(kept);
                let mut bytes = vec![0u8; PIECE as usize].into_boxed_slice();
                if !read(piece, &mut bytes) {
                    return false;
                }
                to.copy_from_slice(&bytes[from..from + len]);
                let mut kept = self.pieces.write().unwrap_or_else(PoisonError::into_inner);
                // Not once a write has ended the keeping: this piece may be from before it.
                if self.keeping.load(Ordering::Acquire) && kept.len() < MOST_PIECES {
                    kept.insert(piece, bytes);
                }
            }
            at += len as u64;
        }
        true
    }
}

/// What [`crate::Process::keep_reads`] answers: the process's memory is kept as it is read until this is dropped.
pub struct KeptReads<'a>(pub(crate) &'a Pages);

impl Drop for KeptReads<'_> {
    fn drop(&mut self) {
        self.0.forget();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{PIECE, Pages};

    /// A process whose every byte is the low byte of its address, and which counts the reads made of it.
    fn memory(reads: &Cell<u32>) -> impl Fn(u64, &mut [u8]) -> bool + '_ {
        |addr, buf| {
            reads.set(reads.get() + 1);
            buf.iter_mut().enumerate().for_each(|(i, byte)| *byte = (addr + i as u64) as u8);
            true
        }
    }

    #[test]
    fn nothing_is_kept_until_asked_and_nothing_after_it_is_forgotten() {
        let (pages, reads) = (Pages::default(), Cell::new(0));
        let mut buf = [0u8; 8];
        assert!(!pages.fill(0x1_0000, &mut buf, memory(&reads)));
        pages.keep();
        assert!(pages.fill(0x1_0000, &mut buf, memory(&reads)));
        pages.forget();
        assert!(!pages.fill(0x1_0000, &mut buf, memory(&reads)));
        assert_eq!(reads.get(), 1);
    }

    #[test]
    fn a_piece_is_read_once_and_a_read_across_two_takes_both() {
        let (pages, reads) = (Pages::default(), Cell::new(0));
        pages.keep();
        let mut buf = [0u8; 16];
        let addr = 0x1_0000 + PIECE - 8;
        assert!(pages.fill(addr, &mut buf, memory(&reads)));
        assert_eq!(buf, std::array::from_fn(|i| (addr + i as u64) as u8));
        assert_eq!(reads.get(), 2);
        let mut again = [0u8; 4];
        assert!(pages.fill(0x1_0000 + 100, &mut again, memory(&reads)));
        assert_eq!(again, [100, 101, 102, 103]);
        assert_eq!(reads.get(), 2);
    }

    #[test]
    fn a_piece_that_cannot_be_read_and_a_long_read_are_left_to_the_process() {
        let pages = Pages::default();
        pages.keep();
        let mut buf = [0u8; 8];
        assert!(!pages.fill(0x1_0000, &mut buf, |_, _| false));
        let mut long = vec![0u8; 4 * PIECE as usize + 1];
        assert!(!pages.fill(0x1_0000, &mut long, |_, _| true));
        assert!(!pages.fill(u64::MAX - 4, &mut buf, |_, _| true));
    }
}
