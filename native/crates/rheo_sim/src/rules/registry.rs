//! Registered bodies by stable id, with the body cap (spec §8.2, §8.1 "Caps").
//!
//! Entries stay sorted by id, so every rule sees bodies in the same order whatever order they
//! were registered in. Over the cap, the highest ids are dropped and counted.

use crate::rules::body::Proxy;
use crate::units::{BodyId, OwnerId};

/// One registered body. `payload` is the adapter's handle (a physics server RID); `rheo_sim`
/// never reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<P> {
    /// The stable id.
    pub id: BodyId,
    /// The opaque owner id.
    pub owner: OwnerId,
    /// Sample points.
    pub proxy: Proxy,
    /// The adapter's handle.
    pub payload: P,
}

/// What [`Registry::register`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registered {
    /// A new body.
    Added,
    /// The id was registered already; its owner, proxy and payload are replaced.
    Replaced,
    /// Over the cap: the body with this id (the highest) was dropped and counted. It may be the
    /// new one.
    Dropped(BodyId),
}

/// The bodies, sorted by id.
#[derive(Clone, Debug)]
pub struct Registry<P> {
    entries: Vec<Entry<P>>,
    cap: usize,
    dropped: u64,
}

impl<P> Registry<P> {
    /// An empty registry holding at most `cap` bodies.
    #[must_use]
    pub fn new(cap: usize) -> Self {
        Self {
            entries: Vec::new(),
            cap,
            dropped: 0,
        }
    }

    /// Adds or replaces `entry`; over the cap, drops the highest id.
    pub fn register(&mut self, entry: Entry<P>) -> Registered {
        match self.entries.binary_search_by_key(&entry.id, |e| e.id) {
            Ok(i) => {
                if let Some(slot) = self.entries.get_mut(i) {
                    *slot = entry;
                }
                Registered::Replaced
            }
            Err(i) => {
                self.entries.insert(i, entry);
                if self.entries.len() > self.cap {
                    self.dropped = self.dropped.saturating_add(1);
                    if let Some(last) = self.entries.pop() {
                        return Registered::Dropped(last.id);
                    }
                }
                Registered::Added
            }
        }
    }

    /// Removes the body `id`; returns whether it was registered.
    pub fn unregister(&mut self, id: BodyId) -> bool {
        match self.entries.binary_search_by_key(&id, |e| e.id) {
            Ok(i) => {
                self.entries.remove(i);
                true
            }
            Err(_) => false,
        }
    }

    /// The body `id`.
    #[must_use]
    pub fn get(&self, id: BodyId) -> Option<&Entry<P>> {
        self.entries
            .binary_search_by_key(&id, |e| e.id)
            .ok()
            .and_then(|i| self.entries.get(i))
    }

    /// Every body, by id.
    #[must_use]
    pub fn entries(&self) -> &[Entry<P>] {
        &self.entries
    }

    /// Bodies the cap dropped so far.
    #[must_use]
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Changes the cap; bodies over it are dropped, highest ids first, and counted.
    pub fn set_cap(&mut self, cap: usize) {
        self.cap = cap;
        while self.entries.len() > self.cap {
            if self.entries.pop().is_some() {
                self.dropped = self.dropped.saturating_add(1);
            }
        }
    }

    /// Removes every body; the dropped count stays.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{Entry, Registered, Registry};
    use crate::rules::body::Proxy;
    use crate::units::{BodyId, OwnerId};

    fn entry(id: u32) -> Entry<u32> {
        Entry {
            id: BodyId(id),
            owner: OwnerId(id * 10),
            proxy: Proxy::default(),
            payload: id,
        }
    }

    fn ids(r: &Registry<u32>) -> Vec<u32> {
        r.entries().iter().map(|e| e.id.0).collect()
    }

    #[test]
    fn keeps_the_lowest_ids_in_any_order() {
        let mut a = Registry::new(2);
        let mut b = Registry::new(2);
        for id in [5, 1, 9] {
            a.register(entry(id));
        }
        for id in [9, 5, 1] {
            b.register(entry(id));
        }
        assert_eq!(ids(&a), vec![1, 5]);
        assert_eq!(ids(&b), vec![1, 5]);
        assert_eq!(a.dropped(), 1);
        assert_eq!(b.dropped(), 1);
    }

    #[test]
    fn replaces_and_unregisters() {
        let mut r = Registry::new(4);
        assert_eq!(r.register(entry(3)), Registered::Added);
        assert_eq!(r.register(entry(3)), Registered::Replaced);
        assert_eq!(r.register(entry(1)), Registered::Added);
        assert!(r.unregister(BodyId(3)));
        assert!(!r.unregister(BodyId(3)));
        assert_eq!(ids(&r), vec![1]);
        assert_eq!(r.get(BodyId(1)).map(|e| e.payload), Some(1));
    }

    #[test]
    fn lowering_the_cap_drops_the_highest_ids() {
        let mut r = Registry::new(4);
        for id in [4, 2, 3, 1] {
            r.register(entry(id));
        }
        r.set_cap(2);
        assert_eq!(ids(&r), vec![1, 2]);
        assert_eq!(r.dropped(), 2);
    }

    #[test]
    fn reports_which_body_the_cap_dropped() {
        let mut r = Registry::new(1);
        r.register(entry(2));
        assert_eq!(r.register(entry(7)), Registered::Dropped(BodyId(7)));
        assert_eq!(r.register(entry(1)), Registered::Dropped(BodyId(2)));
    }
}
