//! Threads, channels, Arc<Mutex>, scoped threads, atomics.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::thread;

/// Spawn threads and join them to collect results.
pub fn parallel_squares(nums: Vec<u64>) -> Vec<u64> {
    let handles: Vec<_> = nums.into_iter().map(|n| thread::spawn(move || n * n)).collect();
    handles.into_iter().map(|h| h.join().expect("thread panicked")).collect()
}

/// Shared mutable state: Arc for shared ownership, Mutex for exclusive access.
pub fn count_with_mutex(threads: usize, per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..threads {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                *c.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *counter.lock().unwrap()
}

/// Atomics for simple counters: no lock.
pub fn count_with_atomic(threads: usize, per_thread: usize) -> usize {
    let counter = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                for _ in 0..per_thread {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    }); // scoped threads are joined here and may borrow locals
    counter.load(Ordering::Relaxed)
}

/// Channels: many producers, one consumer.
pub fn producer_consumer(producers: usize, items: usize) -> usize {
    let (tx, rx) = mpsc::channel();
    for id in 0..producers {
        let tx = tx.clone();
        thread::spawn(move || {
            for i in 0..items {
                tx.send((id, i)).unwrap();
            }
        });
    }
    drop(tx); // close the original sender so the loop below can end
    rx.iter().count()
}

/// Scoped threads can borrow data without Arc.
pub fn parallel_sum(data: &[u64], chunks: usize) -> u64 {
    let size = data.len().div_ceil(chunks.max(1)).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = data.chunks(size).map(|c| s.spawn(move || c.iter().sum::<u64>())).collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

/// RwLock: many readers or one writer.
pub fn rwlock_demo() -> Vec<String> {
    let config = RwLock::new(vec!["a".to_string()]);
    {
        let r1 = config.read().unwrap();
        let r2 = config.read().unwrap(); // two readers at once is fine
        assert_eq!(r1.len(), r2.len());
    }
    config.write().unwrap().push("b".into());
    config.into_inner().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads() {
        assert_eq!(parallel_squares(vec![1, 2, 3]), vec![1, 4, 9]);
        assert_eq!(count_with_mutex(4, 1000), 4000);
        assert_eq!(count_with_atomic(4, 1000), 4000);
        assert_eq!(producer_consumer(3, 10), 30);
        let data: Vec<u64> = (1..=100).collect();
        assert_eq!(parallel_sum(&data, 4), 5050);
        assert_eq!(rwlock_demo(), vec!["a".to_string(), "b".to_string()]);
    }
}
