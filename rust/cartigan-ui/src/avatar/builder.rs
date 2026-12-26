//! Builds characters on a thread of their own, because one takes longer than a frame may.

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use super::{Look, Model};

/// A look, and whether it fills much of the screen.
pub type Key = (Look, bool);

pub struct Builder {
    wanted: Sender<Key>,
    done: Receiver<(Key, Arc<Model>)>,
    asked: HashSet<Key>,
}

impl Builder {
    /// Its thread ends with it. None if there can't be another thread.
    pub fn new() -> Option<Self> {
        let (wanted, tasks) = channel::<Key>();
        let (finished, done) = channel();
        let work = move || {
            // Whoever draws the first one needs these at once.
            super::grain::pictures();
            let mut waiting = Vec::new();
            loop {
                if waiting.is_empty() {
                    let Ok(key) = tasks.recv() else { return };
                    waiting.push(key);
                }
                // The newest first, because the others may belong to a page that is gone.
                waiting.extend(tasks.try_iter());
                let Some((look, large)) = waiting.pop() else { continue };
                let model = Arc::new(Model::new(&look, large));
                if finished.send(((look, large), model)).is_err() {
                    return;
                }
            }
        };
        thread::Builder::new().name("characters".into()).spawn(work).ok()?;
        Some(Self { wanted, done, asked: HashSet::new() })
    }

    /// Asks for a character once. Returns false if nothing will ever come.
    pub fn ask(&mut self, key: Key) -> bool {
        !self.asked.insert(key) || self.wanted.send(key).is_ok()
    }

    /// The next finished one, without waiting. An error if nothing will ever come.
    pub fn take(&mut self) -> Result<Option<(Key, Arc<Model>)>, ()> {
        match self.done.try_recv() {
            Ok((key, model)) => {
                self.asked.remove(&key);
                Ok(Some((key, model)))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }
}
