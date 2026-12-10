use passbolt::utils::sync::RwLock;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn rwlock_allows_multiple_concurrent_readers() {
    let lock = Arc::new(RwLock::new(42i32));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let lock_clone = Arc::clone(&lock);
        handles.push(thread::spawn(move || {
            let guard = lock_clone.read();
            thread::sleep(Duration::from_millis(20));
            *guard
        }));
    }
    for handle in handles {
        assert_eq!(handle.join().unwrap(), 42);
    }
}

#[test]
fn rwlock_writer_excludes_readers() {
    let lock = Arc::new(RwLock::new(0i32));
    let writer_lock = Arc::clone(&lock);
    let writer = thread::spawn(move || {
        let mut guard = writer_lock.write();
        thread::sleep(Duration::from_millis(50));
        *guard = 7;
    });
    thread::sleep(Duration::from_millis(10));
    let reader = thread::spawn(move || {
        let guard = lock.read();
        *guard
    });
    writer.join().unwrap();
    assert_eq!(reader.join().unwrap(), 7);
}

#[test]
fn rwlock_recovers_from_poison_on_write() {
    let lock = Arc::new(RwLock::new(0i32));
    let poison_lock = Arc::clone(&lock);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let mut guard = poison_lock.write();
        *guard = 99;
        panic!("poisoning the lock");
    }));
    let recovered = lock.read();
    assert_eq!(*recovered, 99);
}

#[test]
fn rwlock_recovers_from_poison_on_read() {
    let lock = Arc::new(RwLock::new(123i32));
    let poison_lock = Arc::clone(&lock);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _guard = poison_lock.read();
        panic!("poisoning the lock");
    }));
    let mut writer = lock.write();
    *writer = 456;
    drop(writer);
    assert_eq!(*lock.read(), 456);
}
