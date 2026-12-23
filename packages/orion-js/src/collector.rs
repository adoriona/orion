use std::cell::Cell;

use rquickjs::Runtime;

const ROOM_BYTES: usize = 8 * 1024 * 1024;
// They leave about 600 KB, far from the room.
const CHANGES_BEFORE_COLLECT: u32 = 256;

/// Runs the garbage collector on updates where nothing happens, so a pass does not add to the time
/// of an update that changes something. The engine still collects by itself when the script fills
/// the room left for it.
#[derive(Default)]
pub(crate) struct Collector {
    changes: Cell<u32>,
    memory_limit: Cell<Option<usize>>,
}

impl Collector {
    pub fn set_memory_limit(&self, runtime: &Runtime, bytes: usize) {
        self.memory_limit.set(Some(bytes));
        self.leave_room(runtime);
    }

    /// A few objects of a render are left in cycles, so they are counted, not measured.
    pub fn changed(&self) {
        self.changes.set(self.changes.get().saturating_add(1));
    }

    pub fn loaded(&self) {
        self.changes.set(CHANGES_BEFORE_COLLECT);
    }

    pub fn idle(&self, runtime: &Runtime) {
        if self.changes.get() < CHANGES_BEFORE_COLLECT {
            return;
        }
        self.changes.set(0);
        runtime.run_gc();
        self.leave_room(runtime);
    }

    pub fn leave_room(&self, runtime: &Runtime) {
        let used = usize::try_from(runtime.memory_usage().malloc_size).unwrap_or(0);
        let free = self
            .memory_limit
            .get()
            .map_or(usize::MAX, |limit| limit.saturating_sub(used));
        runtime.set_gc_threshold(used + ROOM_BYTES.min(free / 2));
    }
}
