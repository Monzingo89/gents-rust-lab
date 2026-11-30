//! The existing media inference file lease; no additional runtime pool.
use anyhow::{ensure, Result};
use std::{fs::File, path::Path};
#[cfg(unix)]
pub fn acquire(root: &Path) -> Result<File> {
    use std::os::{fd::AsRawFd, unix::fs::OpenOptionsExt};
    std::fs::create_dir_all(root.join("data"))?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(root.join("data/media-inference.lock"))?;
    ensure!(
        unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0,
        "local media inference is busy; no automatic retry"
    );
    Ok(file)
}
