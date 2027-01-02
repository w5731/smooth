//! Requests to resend missing tray icons after Explorer had precedence.

/// Keep recovery requests already due and ask missing owners without repeating requests.
/// Leave visible icons alone: some programs delete their icon when asked to re-register.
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
        // A restart already requested 42 and 50, and the missing-icon scan also found 50.
        assert_eq!(after_raise(vec![42, 50], [50, 51]), [42, 50, 51]);
        assert_eq!(after_raise(vec![], [50]), [50]);
        assert!(after_raise(vec![], []).is_empty());
    }
}
