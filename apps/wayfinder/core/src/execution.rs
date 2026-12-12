use super::{Core, Result};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const MAX_WORKERS: usize = 4;

pub(super) struct Capacity {
    active: AtomicUsize,
    limit: usize,
}

struct Permit(Arc<Capacity>);

impl Drop for Permit {
    fn drop(&mut self) {
        self.0.active.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Capacity {
    pub(super) fn configured() -> Self {
        let limit = std::env::var("WAYFINDER_MAX_WORKERS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(MAX_WORKERS)
            .clamp(1, MAX_WORKERS);
        Self {
            active: AtomicUsize::new(0),
            limit,
        }
    }

    fn reserve(self: &Arc<Self>) -> Result<Permit> {
        self.active
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |active| {
                (active < self.limit).then_some(active + 1)
            })
            .map_err(|_| "Wayfinder is busy. Wait for a task to finish and try again.")?;
        Ok(Permit(self.clone()))
    }
}

impl Core {
    /// Reserve before submitting work so the runtime cannot accumulate a backlog.
    pub fn prepare_worker<T: Send + 'static>(
        self: Arc<Self>,
        work: impl FnOnce(&Core) -> Result<T> + Send + 'static,
    ) -> Result<impl FnOnce() -> Result<T> + Send + 'static> {
        let permit = self.workers.reserve()?;
        Ok(move || {
            let _permit = permit;
            work(&self)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_and_unwind_release_capacity() {
        let capacity = Arc::new(Capacity::configured());
        let mut permits: Vec<_> = (0..capacity.limit)
            .map(|_| capacity.reserve().unwrap())
            .collect();
        assert!(capacity.reserve().is_err());
        permits.pop();
        let worker = capacity.clone();
        assert!(
            std::thread::spawn(move || {
                let _permit = worker.reserve().unwrap();
                panic!("interrupted worker");
            })
            .join()
            .is_err()
        );
        assert!(capacity.reserve().is_ok());
    }
}
