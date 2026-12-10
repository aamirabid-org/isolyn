use std::io;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use wasmtime::Engine;

use crate::CancellationToken;

pub(crate) struct DeadlineWorker {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl DeadlineWorker {
    pub fn start(
        engine: &Engine,
        deadline: Instant,
        cancellation: Option<&CancellationToken>,
    ) -> io::Result<Self> {
        let (stop, wait) = mpsc::channel();
        let engine = engine.clone();
        let cancellation = cancellation.cloned();
        let thread = thread::Builder::new()
            .name("isolyn-deadline".into())
            .spawn(move || {
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero()
                        || cancellation
                            .as_ref()
                            .is_some_and(CancellationToken::is_cancelled)
                    {
                        engine.increment_epoch();
                        return;
                    }
                    let delay = if cancellation.is_some() {
                        remaining.min(Duration::from_millis(2))
                    } else {
                        remaining
                    };
                    if wait.recv_timeout(delay) != Err(RecvTimeoutError::Timeout) {
                        return;
                    }
                }
            })?;
        Ok(Self {
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    pub fn finish(mut self) -> thread::Result<()> {
        self.join()
    }

    fn join(&mut self) -> thread::Result<()> {
        drop(self.stop.take());
        self.thread.take().map_or(Ok(()), JoinHandle::join)
    }
}

impl Drop for DeadlineWorker {
    fn drop(&mut self) {
        let _ = self.join();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cancellation_advances_epoch_and_a_fresh_store_uses_the_new_epoch() {
        use super::*;
        use wasmtime::{Instance, Module, Store, Trap};

        let engine = crate::profile::engine().unwrap();
        let binary = wat::parse_str(r#"(module (func (export "ok")))"#).unwrap();
        let module = Module::from_binary(&engine, &binary).unwrap();
        let mut store = Store::new(&engine, ());
        store.set_epoch_deadline(1);
        let instance = Instance::new(&mut store, &module, &[]).unwrap();
        let function = instance.get_typed_func::<(), ()>(&mut store, "ok").unwrap();

        let signal = CancellationToken::default();
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut worker = DeadlineWorker::start(&engine, deadline, Some(&signal)).unwrap();
        thread::spawn(move || signal.cancel()).join().unwrap();
        worker.thread.take().unwrap().join().unwrap();
        assert!(Instant::now() < deadline);
        let error = function.call(&mut store, ()).unwrap_err();
        assert_eq!(error.downcast_ref::<Trap>(), Some(&Trap::Interrupt));

        let mut fresh = Store::new(&engine, ());
        fresh.set_epoch_deadline(1);
        let instance = Instance::new(&mut fresh, &module, &[]).unwrap();
        instance
            .get_typed_func::<(), ()>(&mut fresh, "ok")
            .unwrap()
            .call(&mut fresh, ())
            .unwrap();
    }
}
