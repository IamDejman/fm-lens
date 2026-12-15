//! Steam 27154886 ARM64 signing policies only. These values describe an existing
//! confidence snapshot. The game can rebuild it from different transfer history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SigningReport {
    pub days: u32,
    pub matches: u32,
    pub total: u32,
    /// Primary score before any adjustment by the caller. None when judgement is deferred.
    pub base_score: Option<i16>,
}

pub(crate) fn signing_report(b: &[u8], mode: u8) -> Option<SigningReport> {
    let word = |at| Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    if !matches!(b.get(0x48), Some(0x68 | 0x69)) || b.get(0x49..0x4b)? != [1, 0] {
        return None;
    }
    let priority = *b.get(0x4b)?;
    let flags = *b.get(0x50)?;
    let days = word(0x34)?;
    let matches = word(0x38)?;
    let total = word(0x40)?;
    if !(1..=10).contains(&priority) || days > i32::MAX as u32 || matches > total || total > i32::MAX as u32 {
        return None;
    }

    // 0x1f41edc. A large enough sample takes precedence over the time fallback.
    let ready = !(1..=3).contains(&mode)
        && flags & 4 == 0
        && (total >= 5 || (total >= 3 && matches >= 2 && days >= 30) || (flags & 0x18 == 0 && days >= 60));
    let base_score = ready.then(|| {
        // 0x1f481bc and 0x1f482fc. Preserve both truncations and single-precision arithmetic.
        let raw = if total < 3 && matches == 0 {
            560 - days as i32
        } else {
            let percent = matches as f32 / total as f32 * 100.0;
            (((percent - 10.0) / 30.0).clamp(0.01, 1.0) * 1000.0) as i32
        };
        let weight = f32::from(priority).mul_add(0.05, 0.5);
        (500 + ((raw - 500) as f32 * weight) as i32) as i16
    });
    Some(SigningReport { days, matches, total, base_score })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(days: u32, matches: u32, total: u32, flags: u8) -> Option<i16> {
        let mut b = [0; 0x51];
        b[0x34..0x38].copy_from_slice(&days.to_le_bytes());
        b[0x38..0x3c].copy_from_slice(&matches.to_le_bytes());
        b[0x40..0x44].copy_from_slice(&total.to_le_bytes());
        b[0x48..0x4c].copy_from_slice(&[0x69, 1, 0, 7]);
        b[0x50] = flags;
        signing_report(&b, 0)?.base_score
    }

    #[test]
    fn only_open_board_signing_policies_are_scored() {
        let mut b = [0; 0x51];
        b[0x48..0x4c].copy_from_slice(&[0x68, 1, 0, 1]);
        b[0x38] = 1;
        b[0x40] = 5;
        assert_eq!(signing_report(&b, 0).unwrap().base_score, Some(409));
        assert_eq!(signing_report(&b, 1).unwrap().base_score, None);
        assert!(signing_report(&b[..0x50], 0).is_none());
        for header in [[0x68, 2, 0, 1], [0x68, 1, 1, 1], [0x51, 1, 0, 1], [0x69, 1, 0, 11]] {
            b[0x48..0x4c].copy_from_slice(&header);
            assert!(signing_report(&b, 0).is_none());
        }
    }

    #[test]
    fn small_samples_have_separate_time_and_count_boundaries() {
        assert_eq!(score(29, 2, 3, 0), None);
        assert_eq!(score(30, 2, 3, 0), Some(925));
        assert_eq!(score(59, 0, 2, 0), None);
        assert_eq!(score(60, 0, 2, 0), Some(500));
        assert_eq!(score(60, 0, 2, 8), None);
        assert_eq!(score(356, 1, 5, 32), Some(359));
        assert_eq!(score(356, 1, 5, 4), None);
        assert_eq!(score(356, 6, 5, 0), None);
    }
}
