//! Bounded profile workers for the disk interoperability matrix.

use std::sync::mpsc;
use std::thread;

pub(super) fn run<T, F>(tasks: &[T], work: F) -> Vec<String>
where
    T: Sync,
    F: Fn(&T) -> Result<(), String> + Sync,
{
    if tasks.is_empty() {
        return Vec::new();
    }
    let workers = tasks.len().min(3);
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for worker in 0..workers {
            let sender = sender.clone();
            let work = &work;
            scope.spawn(move || {
                for (index, task) in tasks.iter().enumerate().skip(worker).step_by(workers) {
                    let result = work(task);
                    if let Err(message) = result {
                        if sender.send((index, message)).is_err() {
                            return;
                        }
                    }
                }
            });
        }
        drop(sender);
        let mut failures: Vec<_> = receiver.into_iter().collect();
        failures.sort_by_key(|(index, _)| *index);
        failures.into_iter().map(|(_, message)| message).collect()
    })
}
