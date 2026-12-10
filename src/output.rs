use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Instant;

use tokio::io::AsyncWrite;
use wasmtime_wasi::cli::{IsTerminal, StdoutStream};

use crate::{CancellationToken, CapturedStream};

pub(crate) struct Output {
    pub stdout: CapturedStream,
    pub stderr: CapturedStream,
    remaining: usize,
}

impl Output {
    pub fn new(limit: usize) -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self {
            stdout: CapturedStream::default(),
            stderr: CapturedStream::default(),
            remaining: limit,
        }))
    }
}

#[derive(Clone)]
pub(crate) struct Writer {
    pub output: Arc<Mutex<Output>>,
    pub stderr: bool,
    pub deadline: Instant,
    pub cancellation: Option<CancellationToken>,
}

impl IsTerminal for Writer {
    fn is_terminal(&self) -> bool {
        false
    }
}

impl StdoutStream for Writer {
    fn async_stream(&self) -> Box<dyn AsyncWrite + Send + Sync> {
        Box::new(self.clone())
    }
}

impl AsyncWrite for Writer {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        if Instant::now() >= self.deadline {
            return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
        }
        if self
            .cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Poll::Ready(Err(io::ErrorKind::ConnectionAborted.into()));
        }
        let Ok(mut output) = self.output.lock() else {
            return Poll::Ready(Err(io::Error::other("output capture is poisoned")));
        };
        let kept = output.remaining.min(bytes.len());
        output.remaining -= kept;
        let stream = if self.stderr {
            &mut output.stderr
        } else {
            &mut output.stdout
        };
        stream.bytes.extend_from_slice(&bytes[..kept]);
        stream.truncated |= kept < bytes.len();
        Poll::Ready(Ok(bytes.len()))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}
