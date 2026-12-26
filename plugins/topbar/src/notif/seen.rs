//! Which notifications the bar has seen already, so that none pops up twice.
use std::collections::{HashSet, VecDeque};

pub(super) const MAX_SEEN: usize = 1024;

#[derive(Default)]
pub(super) struct Seen {
    pub(super) live: HashSet<u32>,
    pub(super) recent: VecDeque<u32>,
    pub(super) recent_set: HashSet<u32>,
}

impl Seen {
    pub(super) fn remember_recent(&mut self, id: u32) {
        if self.live.contains(&id) || !self.recent_set.insert(id) {
            return;
        }
        self.recent.push_back(id);
        while self.recent.len() > MAX_SEEN {
            if let Some(old) = self.recent.pop_front() {
                self.recent_set.remove(&old);
            }
        }
    }

    pub(super) fn take_recent(&mut self, id: u32) {
        if self.recent_set.remove(&id) {
            self.recent.retain(|&x| x != id);
        }
    }
}
