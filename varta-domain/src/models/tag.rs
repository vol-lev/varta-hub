use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use serde::{Deserialize, Serialize};

/// Ordered key-value tag set.
pub type TagSet = BTreeMap<String, String>;

/// Deterministic hash of a [`TagSet`], usable as a cache/lookup key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TagSetId(u64);

impl TagSetId {
    pub fn from_tags(tags: &TagSet) -> Self {
        let mut hasher = DefaultHasher::new();
        for (k, v) in tags {
            k.hash(&mut hasher);
            v.hash(&mut hasher);
        }
        Self(hasher.finish())
    }

    pub fn value(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_hash() {
        let mut tags = TagSet::new();
        tags.insert("room".into(), "kitchen".into());
        tags.insert("floor".into(), "1".into());

        let id1 = TagSetId::from_tags(&tags);
        let id2 = TagSetId::from_tags(&tags);
        assert_eq!(id1, id2);
    }

    #[test]
    fn different_tags_different_id() {
        let mut a = TagSet::new();
        a.insert("room".into(), "kitchen".into());

        let mut b = TagSet::new();
        b.insert("room".into(), "bedroom".into());

        assert_ne!(TagSetId::from_tags(&a), TagSetId::from_tags(&b));
    }
}
