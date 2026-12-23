use std::collections::{HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};

use crate::messages;

/// Width, height and premultiplied RGBA8 rows of a picture, or why there is none.
pub(crate) type Decoded = Result<(u32, u32, Vec<u8>), String>;
pub(crate) type Job = Box<dyn FnOnce() -> Decoded + Send>;

const THREADS: usize = 2;
const THREAD_NAME: &str = "orion-pictures";

#[derive(Default)]
struct Work {
    queue: VecDeque<(String, Job)>,
    done: Vec<(String, Decoded)>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    work: Mutex<Work>,
    changed: Condvar,
}

/// Reads pictures on threads of its own. The threads start with the first picture.
#[derive(Default)]
pub(crate) struct Decoder {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Work> {
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, work: MutexGuard<'a, Work>) -> MutexGuard<'a, Work> {
        self.changed
            .wait(work)
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn run(&self, src: String, job: Job) {
        let decoded = catch_unwind(AssertUnwindSafe(job))
            .unwrap_or_else(|_| Err(messages::PICTURE_GAVE_UP.into()));
        self.lock().done.push((src, decoded));
        self.changed.notify_all();
    }

    fn work_on(&self) {
        let mut work = self.lock();
        while !work.closed {
            let Some((src, job)) = work.queue.pop_front() else {
                work = self.wait(work);
                continue;
            };
            drop(work);
            self.run(src, job);
            work = self.lock();
        }
    }
}

impl Decoder {
    pub fn ask(&mut self, src: String, job: Job) {
        if self.threads.is_empty() {
            self.start();
        }
        self.shared.lock().queue.push_back((src, job));
        self.shared.changed.notify_one();
    }

    /// The pictures that are ready, all of `needed` among them: the caller reads those that no
    /// thread has started, and waits for the rest. Only for pictures asked for and not yet taken.
    pub fn take(&self, needed: &HashSet<String>) -> Vec<(String, Decoded)> {
        let mut work = self.shared.lock();
        loop {
            if let Some(at) = work.queue.iter().position(|(src, _)| needed.contains(src))
                && let Some((src, job)) = work.queue.remove(at)
            {
                drop(work);
                self.shared.run(src, job);
                work = self.shared.lock();
                continue;
            }
            let ready = work.done.iter().filter(|(src, _)| needed.contains(src));
            if ready.count() == needed.len() {
                return std::mem::take(&mut work.done);
            }
            work = self.shared.wait(work);
        }
    }

    /// Without threads the pictures are read by the frame that draws them.
    fn start(&mut self) {
        self.threads = (0..THREADS)
            .filter_map(|_| {
                let shared = Arc::clone(&self.shared);
                let builder = Builder::new().name(THREAD_NAME.into());
                builder.spawn(move || shared.work_on()).ok()
            })
            .collect();
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.changed.notify_all();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::mpsc::{Sender, channel};

    use super::{Decoder, Job, THREADS};

    const DOT: (u32, u32, Vec<u8>) = (1, 1, Vec::new());

    /// Keeps every thread busy until the senders are gone.
    fn block(decoder: &mut Decoder) -> Vec<Sender<()>> {
        let (started, starts) = channel();
        let held = (0..THREADS)
            .map(|at| {
                let (hold, held) = channel::<()>();
                let started = started.clone();
                let job: Job = Box::new(move || {
                    started.send(()).unwrap();
                    let _ = held.recv();
                    Ok(DOT)
                });
                decoder.ask(format!("slow {at}"), job);
                hold
            })
            .collect();
        for _ in 0..THREADS {
            starts.recv().unwrap();
        }
        held
    }

    fn names(taken: Vec<(String, super::Decoded)>) -> Vec<String> {
        taken.into_iter().map(|(src, _)| src).collect()
    }

    #[test]
    fn what_nobody_needs_yet_holds_nobody() {
        let mut decoder = Decoder::default();
        let held = block(&mut decoder);
        assert!(decoder.take(&HashSet::new()).is_empty());
        drop(held);
    }

    #[test]
    fn a_needed_picture_does_not_wait_for_the_ones_before_it() {
        let mut decoder = Decoder::default();
        let held = block(&mut decoder);
        decoder.ask("later".into(), Box::new(|| Ok(DOT)));
        decoder.ask("now".into(), Box::new(|| Ok(DOT)));
        assert_eq!(names(decoder.take(&["now".into()].into())), ["now"]);
        drop(held);
        let rest = ["later", "slow 0", "slow 1"].map(str::to_owned);
        let mut taken = names(decoder.take(&rest.clone().into()));
        taken.sort();
        assert_eq!(taken, rest);
    }

    #[test]
    fn a_reader_that_panics_is_a_picture_that_failed() {
        let mut decoder = Decoder::default();
        decoder.ask("bad".into(), Box::new(|| panic!("broken reader")));
        let taken = decoder.take(&["bad".into()].into());
        assert!(taken[0].1.is_err());
    }
}
