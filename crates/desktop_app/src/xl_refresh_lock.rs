//! One refresh loop, shared between Termy XL and Termy X Unified.
//!
//! Both apps can be open at once, but only one may drive OpenCLI. The first
//! app to start takes an exclusive lock on `refresh.lock` under the Termy XL
//! data root; the other app reads the shared reports instead. The lock is
//! released when the owning app exits (its file handle drops).

use std::fs::{File, OpenOptions};
use std::path::Path;

use fs4::fs_std::FileExt;

pub struct RefreshLock {
    _file: File,
}

impl RefreshLock {
    /// Take the desk refresh lock, or `None` if another app already holds it.
    pub fn try_acquire(root: &Path) -> Option<RefreshLock> {
        std::fs::create_dir_all(root).ok()?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("refresh.lock"))
            .ok()?;
        match file.try_lock_exclusive() {
            Ok(true) => Some(RefreshLock { _file: file }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_refresh_lock_on_the_same_root_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let first = RefreshLock::try_acquire(dir.path());
        assert!(first.is_some(), "the first claim should win");
        let second = RefreshLock::try_acquire(dir.path());
        assert!(second.is_none(), "the second claim must be refused");
        drop(first);
        let third = RefreshLock::try_acquire(dir.path());
        assert!(third.is_some(), "the lock frees when the owner exits");
    }
}
