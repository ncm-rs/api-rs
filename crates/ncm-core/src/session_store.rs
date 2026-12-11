use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock, RwLockWriteGuard};

use async_lock::Mutex as AsyncMutex;

use crate::{Error, Session};

/// Shared owner of a mutable [`Session`].
///
/// Requests take a snapshot for I/O and apply response headers to the current
/// state under a write lock. Replacing the session invalidates its snapshots.
#[derive(Clone)]
pub struct SessionStore {
    inner: Arc<StoreInner>,
}

struct StoreInner {
    state: RwLock<Session>,
    // Replacements change the epoch under the state write lock. Standalone
    // epoch reads are also available inside a locked update callback.
    epoch: AtomicU64,
    xeapi: AsyncMutex<()>,
}

/// A consistent session read plus the epoch it belongs to.
#[derive(Clone)]
pub struct SessionSnapshot {
    pub state: Session,
    pub epoch: u64,
}

impl SessionStore {
    pub fn new(state: Session) -> Self {
        Self {
            inner: Arc::new(StoreInner {
                state: RwLock::new(state),
                epoch: AtomicU64::new(1),
                xeapi: AsyncMutex::new(()),
            }),
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let current = self.inner.state.read().expect("session lock");
        SessionSnapshot {
            state: current.clone(),
            epoch: self.epoch(),
        }
    }

    pub fn epoch(&self) -> u64 {
        self.inner.epoch.load(Ordering::SeqCst)
    }

    /// Replace the whole session and invalidate in-flight responses.
    pub fn replace(&self, state: Session) {
        let mut current = self.inner.state.write().expect("session lock");
        *current = state;
        self.inner.epoch.fetch_add(1, Ordering::SeqCst);
    }

    /// Apply only the fields changed between `base` and `updated`.
    ///
    /// Returns the current state. An outdated epoch or a different request
    /// identity causes the store to discard the update.
    pub fn commit(&self, base: &Session, updated: &Session, epoch: u64) -> Session {
        let mut current = self.inner.state.write().expect("session lock");
        if self.matches(&current, epoch, base) {
            current.merge_changes(base, updated);
        }
        current.clone()
    }

    /// Run `f` under the write lock if `epoch` is still current.
    ///
    /// The callback must not acquire another lock on the same store.
    pub fn update(&self, epoch: u64, f: impl FnOnce(&mut Session)) -> Option<Session> {
        let mut current = self.inner.state.write().expect("session lock");
        if self.epoch() != epoch {
            return None;
        }
        f(&mut current);
        Some(current.clone())
    }

    fn matches(&self, current: &Session, epoch: u64, origin: &Session) -> bool {
        self.epoch() == epoch && current.same_identity(origin)
    }

    pub(crate) fn read_current<T>(
        &self,
        epoch: u64,
        origin: &Session,
        read: impl FnOnce(&Session) -> T,
    ) -> Result<T, Error> {
        let current = self.inner.state.read().expect("session lock");
        if !self.matches(&current, epoch, origin) {
            return Err(Error::SessionChanged);
        }
        Ok(read(&current))
    }

    pub(crate) fn write_current(
        &self,
        epoch: u64,
        origin: &Session,
    ) -> Result<RwLockWriteGuard<'_, Session>, Error> {
        let current = self.inner.state.write().expect("session lock");
        if !self.matches(&current, epoch, origin) {
            return Err(Error::SessionChanged);
        }
        Ok(current)
    }

    pub(crate) async fn lock_xeapi(&self) -> async_lock::MutexGuard<'_, ()> {
        self.inner.xeapi.lock().await
    }
}
