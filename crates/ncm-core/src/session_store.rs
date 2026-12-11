use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use async_lock::Mutex as AsyncMutex;

use crate::session::Session;

/// Shared owner of a mutable [`Session`].
///
/// Reads take a snapshot; response state is committed as a diff, so requests
/// sharing one store can be in flight concurrently.
#[derive(Clone)]
pub struct SessionStore {
    inner: Arc<StoreInner>,
}

struct StoreInner {
    state: RwLock<Session>,
    commit: Mutex<()>,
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
                commit: Mutex::new(()),
                epoch: AtomicU64::new(1),
                xeapi: AsyncMutex::new(()),
            }),
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            state: self.inner.state.read().expect("session lock").clone(),
            epoch: self.epoch(),
        }
    }

    pub fn epoch(&self) -> u64 {
        self.inner.epoch.load(Ordering::SeqCst)
    }

    /// Replace the whole session and invalidate in-flight responses.
    pub fn replace(&self, state: Session) {
        let _commit = self.inner.commit.lock().expect("session lock");
        self.inner.epoch.fetch_add(1, Ordering::SeqCst);
        *self.inner.state.write().expect("session lock") = state;
    }

    /// Apply only the fields changed between `base` and `updated`.
    ///
    /// Returns the committed state; when the epoch changed, the update is
    /// discarded and the current state is returned.
    pub fn commit(&self, base: &Session, updated: &Session, epoch: u64) -> Session {
        let _commit = self.inner.commit.lock().expect("session lock");
        let mut state = self.inner.state.write().expect("session lock");
        if self.epoch() == epoch {
            state.merge_changes(base, updated);
        }
        state.clone()
    }

    /// Run `f` under the commit lock if `epoch` is still current.
    pub fn update(&self, epoch: u64, f: impl FnOnce(&mut Session)) -> Option<Session> {
        let _commit = self.inner.commit.lock().expect("session lock");
        if self.epoch() != epoch {
            return None;
        }
        let mut state = self.inner.state.write().expect("session lock");
        f(&mut state);
        Some(state.clone())
    }

    pub(crate) async fn lock_xeapi(&self) -> async_lock::MutexGuard<'_, ()> {
        self.inner.xeapi.lock().await
    }
}
