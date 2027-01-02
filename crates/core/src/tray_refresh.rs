//! Requests to resend missing tray icons after Explorer had precedence.

/// Keep recovery requests already due and ask missing owners without repeating requests.
/// Existing icons must be left alone: some programs delete their icon when asked to re-register.
pub fn after_raise(mut pending: Vec<isize>, missing: impl IntoIterator<Item = isize>) -> Vec<isize> {
    for w in missing {
        if !pending.contains(&w) {
            pending.push(w);
        }
    }
    pending
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_recovery_only_requests_missing_icons() {
        // Window 42 has an icon. Window 50 has none. A restart already requested window 50.
        assert_eq!(after_raise(vec![50], [50]), [50]);
        assert_eq!(after_raise(vec![], [50]), [50]);
        assert!(after_raise(vec![], []).is_empty());
    }
}
