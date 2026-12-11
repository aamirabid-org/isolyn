use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::MutexGuard;
use std::time::{Duration, Instant};

use crate::CancellationToken;

use super::{Capacity, Engine, EngineError, Runtime, Worker};

const CANCELLATION_POLL: Duration = Duration::from_millis(2);

pub(super) struct Admission {
    pub(super) workers: [Vec<Worker>; 2],
    pub(super) healthy: [usize; 2],
    max_in_flight: usize,
    max_queued: usize,
    /// Includes executions whose cleanup could not be confirmed.
    in_flight: usize,
    quarantined: usize,
    queue: VecDeque<(u64, Runtime)>,
    next_ticket: u64,
}

impl Admission {
    pub(super) fn new(
        workers: Vec<Worker>,
        max_in_flight: NonZeroUsize,
        max_queued: usize,
    ) -> Self {
        let mut state = Self {
            workers: [Vec::new(), Vec::new()],
            healthy: [0; 2],
            max_in_flight: max_in_flight.get(),
            max_queued,
            in_flight: 0,
            quarantined: 0,
            queue: VecDeque::new(),
            next_ticket: 0,
        };
        for worker in workers {
            if worker.is_quarantined() {
                state.quarantined += 1;
                state.in_flight += 1;
            } else {
                let index = worker.runtime().index();
                state.workers[index].push(worker);
                state.healthy[index] += 1;
            }
        }
        state
    }

    #[cfg(test)]
    pub(super) fn queued(&self) -> usize {
        self.queue.len()
    }

    pub(super) fn capacity(&self) -> Capacity {
        Capacity {
            idle: [self.workers[0].len(), self.workers[1].len()],
            healthy: self.healthy,
            in_flight: self.in_flight,
            queued: self.queue.len(),
            quarantined: self.quarantined,
            max_in_flight: self.max_in_flight,
            max_queued: self.max_queued,
        }
    }

    fn first_ready(&self) -> Option<u64> {
        self.queue
            .iter()
            .find(|(_, runtime)| !self.workers[runtime.index()].is_empty())
            .map(|(ticket, _)| *ticket)
    }

    fn remove(&mut self, ticket: u64) {
        if let Some(index) = self.queue.iter().position(|(id, _)| *id == ticket) {
            self.queue.remove(index);
        }
    }
}

impl Engine {
    pub(super) fn lock_admission(&self) -> MutexGuard<'_, Admission> {
        self.admission
            .lock()
            .expect("execution admission state is poisoned")
    }

    pub(super) fn acquire(
        &self,
        runtime: Runtime,
        deadline: Instant,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Lease<'_>, EngineError> {
        let mut state = self.lock_admission();
        let mut ticket = None;
        let result = loop {
            let now = Instant::now();
            if now >= deadline {
                break Err(EngineError::TimedOut);
            }
            if cancellation.is_some_and(CancellationToken::is_cancelled) {
                break Err(EngineError::Cancelled);
            }
            let index = runtime.index();
            if state.healthy[index] == 0 {
                break Err(EngineError::Unavailable(runtime));
            }
            if state.quarantined >= state.max_in_flight {
                break Err(EngineError::CapacityQuarantined);
            }
            // A waiting job for a busy runtime does not block a ready peer.
            if state.in_flight < state.max_in_flight
                && state.first_ready() == ticket
                && let Some(worker) = state.workers[index].pop()
            {
                state.in_flight += 1;
                break Ok(Lease {
                    engine: self,
                    runtime,
                    worker: Some(worker),
                });
            }
            if ticket.is_none() {
                if state.queue.len() >= state.max_queued {
                    break Err(EngineError::QueueFull);
                }
                let id = state.next_ticket;
                let Some(next) = id.checked_add(1) else {
                    break Err(EngineError::QueueFull);
                };
                state.next_ticket = next;
                state.queue.push_back((id, runtime));
                ticket = Some(id);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            let wait = if cancellation.is_some() {
                remaining.min(CANCELLATION_POLL)
            } else {
                remaining
            };
            (state, _) = self
                .changed
                .wait_timeout(state, wait)
                .expect("execution admission state is poisoned");
        };
        if let Some(ticket) = ticket {
            state.remove(ticket);
            self.changed.notify_all();
        }
        result
    }
}

pub(super) struct Lease<'a> {
    engine: &'a Engine,
    runtime: Runtime,
    worker: Option<Worker>,
}

impl Lease<'_> {
    pub(super) fn worker(&mut self) -> &mut Worker {
        self.worker.as_mut().expect("admitted worker")
    }

    pub(super) fn recycle(mut self) {
        let mut state = self.engine.lock_admission();
        state.workers[self.runtime.index()].push(self.worker.take().expect("admitted worker"));
        state.in_flight -= 1;
        self.engine.changed.notify_all();
    }
}

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        // A cleanup error or an unwind leaves this capacity charged.
        if self.worker.is_some()
            && let Ok(mut state) = self.engine.admission.lock()
        {
            state.healthy[self.runtime.index()] -= 1;
            state.quarantined += 1;
            self.engine.changed.notify_all();
        }
    }
}
