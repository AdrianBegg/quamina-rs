//! A [`Quamina`] that only matches.

use crate::shared::Snapshot;
use crate::{Quamina, QuaminaError};
use std::hash::Hash;

/// A [`Quamina`] without the memory that only pattern changes need.
pub struct FrozenQuamina<X: Clone + Eq + Hash + Send + Sync = String>(Snapshot<X>);

impl<X: Clone + Eq + Hash + Send + Sync> FrozenQuamina<X> {
    /// Find the patterns that match `event`, as [`Quamina::matches_for_event`] does.
    ///
    /// # Errors
    ///
    /// The same as [`Quamina::matches_for_event`].
    pub fn matches_for_event(&self, event: &[u8]) -> Result<Vec<X>, QuaminaError> {
        self.0.matches_for_event(event)
    }
}

impl<X: Clone + Eq + Hash + Send + Sync> Quamina<X> {
    /// Free the memory that only pattern changes need.
    #[must_use]
    pub fn into_frozen(mut self) -> FrozenQuamina<X> {
        self.rebuild();
        FrozenQuamina(Snapshot::of(&self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MatcherBuildMode;
    use std::sync::Arc;

    #[test]
    fn a_frozen_matcher_matches_as_its_quamina_does() {
        for mode in [
            MatcherBuildMode::BuiltForComfort,
            MatcherBuildMode::BuiltForSpeed,
        ] {
            let mut q = Quamina::new();
            q.set_matcher_build_mode(mode);
            for (id, pattern) in [
                ("exact", r#"{"a": ["x"]}"#),
                ("suffix", r#"{"a": [{"suffix": "x"}]}"#),
                ("wildcard", r#"{"b": [{"wildcard": "*y*"}]}"#),
                ("numeric", r#"{"a": ["x"], "n": [{"numeric": [">", 5]}]}"#),
                ("absent", r#"{"c": [{"exists": false}]}"#),
            ] {
                q.add_pattern(id, pattern).unwrap();
            }
            let events: [&[u8]; 3] = [
                br#"{"a": "x", "b": "xyz", "n": 7}"#,
                br#"{"a": "xx", "c": 1}"#,
                b"not json",
            ];
            let expected = events.map(|event| format!("{:?}", q.matches_for_event(event)));
            let frozen = q.into_frozen();
            let actual = events.map(|event| format!("{:?}", frozen.matches_for_event(event)));
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn a_frozen_matcher_holds_each_live_pattern_once() {
        let live: Arc<str> = "live".into();
        let deleted: Arc<str> = "deleted".into();
        let mut q = Quamina::new();
        for id in [&live, &deleted] {
            q.add_pattern(Arc::clone(id), r#"{"a": ["x"]}"#).unwrap();
        }
        q.delete_patterns(&deleted).unwrap();

        let frozen = q.into_frozen();

        assert_eq!(Arc::strong_count(&deleted), 1);
        assert_eq!(Arc::strong_count(&live), 2);
        assert_eq!(frozen.matches_for_event(br#"{"a": "x"}"#).unwrap(), [live]);
    }

    #[test]
    fn a_frozen_matcher_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<FrozenQuamina>();
    }
}
