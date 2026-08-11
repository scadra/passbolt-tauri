// Passbolt ~ Open source password manager for teams
// Copyright (c) Passbolt SA (https://www.passbolt.com)
//
// Licensed under GNU Affero General Public License version 3 of the or any later version.
// For full copyright and license information, please see the LICENSE.txt
// Redistributions of files must retain the above copyright notice.
//
// @copyright     Copyright (c) Passbolt SA (https://www.passbolt.com)
// @license       https://opensource.org/licenses/AGPL-3.0 AGPL License
// @link          https://www.passbolt.com Passbolt(tm)
// @since         0.1.0

//! Poison-free `Mutex` and `RwLock` wrappers around `std::sync` primitives.
//!
//! `std::sync::Mutex` and `std::sync::RwLock` "poison" themselves when a thread
//! panics while holding the lock. Every subsequent acquisition then returns
//! `Err(PoisonError)`, cascading a single panic into app-wide failure. In a
//! desktop app this is undesirable — we prefer to keep running in a degraded
//! state rather than crash entirely.
//!
//! These wrappers call `.unwrap_or_else(|poisoned| poisoned.into_inner())` so
//! that acquisition always succeeds, recovering the data even after a panic.
//!
//! Prefer `RwLock<T>` over `Mutex<T>` when the field is read-heavy — multiple
//! readers can proceed in parallel. If a single function needs both read and
//! write access on the same `RwLock`, the read guard MUST be dropped before
//! acquiring the write guard (no upgrade path exists, and holding both
//! deadlocks).

use std::sync::{
    Mutex as StdMutex, MutexGuard, RwLock as StdRwLock, RwLockReadGuard, RwLockWriteGuard,
};

/// A `Mutex` that never panics on a poisoned lock.
///
/// Drop-in replacement for `std::sync::Mutex` with a simpler API:
/// `.lock()` returns `MutexGuard<T>` directly instead of `Result`.
pub struct Mutex<T>(StdMutex<T>);

impl<T> Mutex<T> {
    pub fn new(value: T) -> Self {
        Self(StdMutex::new(value))
    }

    /// Acquire the lock, recovering transparently from poison.
    pub fn lock(&self) -> MutexGuard<'_, T> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// An `RwLock` that never panics on a poisoned lock.
///
/// Drop-in replacement for `std::sync::RwLock` with a simpler API:
/// `.read()` / `.write()` return guards directly instead of `Result`.
pub struct RwLock<T>(StdRwLock<T>);

impl<T> RwLock<T> {
    pub fn new(value: T) -> Self {
        Self(StdRwLock::new(value))
    }

    /// Acquire a shared read lock, recovering transparently from poison.
    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        self.0.read().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Acquire an exclusive write lock, recovering transparently from poison.
    pub fn write(&self) -> RwLockWriteGuard<'_, T> {
        self.0.write().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
