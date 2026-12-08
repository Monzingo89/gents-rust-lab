//! Drain owned subprocess pipes to EOF while retaining only a bounded prefix.
//! Limits, deadlines, process groups and sandbox policies belong to each runner.
use anyhow::{Context, Result};
use std::{
    io::{self, Read},
    thread::{self, JoinHandle},
};

pub fn collect(
    reader: JoinHandle<io::Result<(Vec<u8>, bool)>>,
    context: &'static str,
) -> Result<(Vec<u8>, bool)> {
    reader
        .join()
        .map_err(|_| anyhow::anyhow!(context))?
        .context(context)
}

pub fn drain_prefix(
    mut stream: impl Read + Send + 'static,
    cap: usize,
) -> JoinHandle<io::Result<(Vec<u8>, bool)>> {
    thread::spawn(move || {
        let mut saved = Vec::new();
        let mut truncated = false;
        let mut buffer = [0u8; 4096];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => return Ok((saved, truncated)),
                Ok(n) => {
                    let keep = n.min(cap.saturating_sub(saved.len()));
                    saved.extend_from_slice(&buffer[..keep]);
                    truncated |= keep < n;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    struct Source {
        read: Arc<AtomicUsize>,
        interrupted: bool,
        fail: bool,
    }
    impl Read for Source {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            if self.fail {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            let remaining = 10000 - self.read.load(Ordering::SeqCst);
            let n = remaining.min(buffer.len());
            buffer[..n].fill(b'x');
            self.read.fetch_add(n, Ordering::SeqCst);
            Ok(n)
        }
    }
    #[test]
    fn drains_after_cap_retries_interruptions_and_reports_read_errors() {
        let read = Arc::new(AtomicUsize::new(0));
        let (bytes, truncated) = drain_prefix(
            Source {
                read: read.clone(),
                interrupted: false,
                fail: false,
            },
            3,
        )
        .join()
        .unwrap()
        .unwrap();
        assert_eq!(bytes, b"xxx");
        assert!(truncated);
        assert_eq!(read.load(Ordering::SeqCst), 10000);
        let error = collect(
            drain_prefix(
                Source {
                    read,
                    interrupted: false,
                    fail: true,
                },
                3,
            ),
            "fixture stdout reader failed",
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "fixture stdout reader failed");
        assert_eq!(
            error
                .root_cause()
                .downcast_ref::<io::Error>()
                .unwrap()
                .kind(),
            io::ErrorKind::BrokenPipe
        );
    }
}
