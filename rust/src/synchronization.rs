use std::sync::{
    Arc, Mutex, Barrier, Condvar,
    atomic::{AtomicBool, AtomicU64, Ordering},
};
use std::thread;
use std::time::{Instant, Duration};

fn print_result(
    name: &str,
    expected: u64,
    result: u64,
    duration: Duration,
    print: bool,
) {
    if print {
        println!("\n{}", name);
        println!("Expected: {}", expected);
        println!("Result: {}", result);
        println!("Execution time: {} us", duration.as_micros());
    }
}

pub fn test_mutex(thread_count: usize, iterations: usize, print: bool,) {
    let counter = Arc::new(Mutex::new(0u64));
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let counter = Arc::clone(&counter);

        threads.push(thread::spawn(move || {
            for _ in 0..iterations {
                let mut value = counter.lock().unwrap();
                *value += 1;
            }
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    let duration = start.elapsed();
    let result = *counter.lock().unwrap();

    print_result(
        "Mutex",
        thread_count as u64 * iterations as u64,
        result,
        duration,
        print,
    );
}
struct Semaphore {
    permits: Mutex<usize>,
    condvar: Condvar,
}

impl Semaphore {
    fn new(permits: usize) -> Self {
        Self {
            permits: Mutex::new(permits),
            condvar: Condvar::new(),
        }
    }

    fn acquire(&self) {
        let mut permits = self.permits.lock().unwrap();

        while *permits == 0 {
            permits = self.condvar.wait(permits).unwrap();
        }

        *permits -= 1;
    }

    fn release(&self) {
        let mut permits = self.permits.lock().unwrap();

        *permits += 1;

        self.condvar.notify_one();
    }
}

pub fn test_semaphore(thread_count: usize, iterations: usize, print: bool,) {
    let semaphore = Arc::new(Semaphore::new(1));
    let counter = Arc::new(AtomicU64::new(0));
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let semaphore = Arc::clone(&semaphore);
        let counter = Arc::clone(&counter);

        threads.push(thread::spawn(move || {
            for _ in 0..iterations {
                semaphore.acquire();

                counter.fetch_add(1, Ordering::Relaxed);

                semaphore.release();
            }
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    print_result(
        "Semaphore",
        thread_count as u64 * iterations as u64,
        counter.load(Ordering::Relaxed),
        start.elapsed(),
        print,
    );
}

pub fn test_barrier(thread_count: usize, iterations: usize, print: bool,) {
    let barrier = Arc::new(Barrier::new(thread_count));
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let barrier = Arc::clone(&barrier);

        threads.push(thread::spawn(move || {
            let mut counter = 0u64;

            for _ in 0..iterations {
                counter += 1;

                barrier.wait();
            }

            counter
        }));
    }

    let mut result = 0u64;

    for handle in threads {
        result += handle.join().unwrap();
    }

    print_result(
        "Barrier",
        thread_count as u64 * iterations as u64,
        result,
        start.elapsed(),
        print,
    );
}

pub fn test_spin_lock(thread_count: usize, iterations: usize, print: bool,) {
    let flag = Arc::new(AtomicBool::new(false));
    let counter = Arc::new(AtomicU64::new(0));
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let flag = Arc::clone(&flag);
        let counter = Arc::clone(&counter);

        threads.push(thread::spawn(move || {
            for _ in 0..iterations {
                while flag.swap(true, Ordering::Acquire) {}

                counter.fetch_add(1, Ordering::Relaxed);

                flag.store(false, Ordering::Release);
            }
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    print_result(
        "SpinLock",
        thread_count as u64 * iterations as u64,
        counter.load(Ordering::Relaxed),
        start.elapsed(),
        print,
    );
}

pub fn test_spin_wait(thread_count: usize, iterations: usize, print: bool,) {
    let flag = Arc::new(AtomicBool::new(false));
    let counter = Arc::new(AtomicU64::new(0));
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let flag = Arc::clone(&flag);
        let counter = Arc::clone(&counter);

        threads.push(thread::spawn(move || {
            for _ in 0..iterations {
                loop {
                    while flag.load(Ordering::Relaxed) {
                        thread::yield_now();
                    }

                    if flag.compare_exchange_weak(
                        false,
                        true,
                        Ordering::Acquire,
                        Ordering::Relaxed,
                    ).is_ok() {
                        break;
                    }
                }

                counter.fetch_add(1, Ordering::Relaxed);

                flag.store(false, Ordering::Release);
            }
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    print_result(
        "SpinWait",
        thread_count as u64 * iterations as u64,
        counter.load(Ordering::Relaxed),
        start.elapsed(),
        print,
    );
}

struct Monitor {
    busy: Mutex<bool>,
    condvar: Condvar,
    counter: AtomicU64,
}

impl Monitor {
    fn new() -> Self {
        Self {
            busy: Mutex::new(false),
            condvar: Condvar::new(),
            counter: AtomicU64::new(0),
        }
    }

    fn increment(&self) {
        let mut busy = self.busy.lock().unwrap();

        while *busy {
            busy = self.condvar.wait(busy).unwrap();
        }

        *busy = true;

        drop(busy);

        self.counter.fetch_add(1, Ordering::Relaxed);

        let mut busy = self.busy.lock().unwrap();

        *busy = false;

        drop(busy);

        self.condvar.notify_one();
    }

    fn get_counter(&self) -> u64 {
        self.counter.load(Ordering::Relaxed)
    }
}

pub fn test_monitor(
    thread_count: usize,
    iterations: usize,
    print: bool,
) {
    let monitor = Arc::new(Monitor::new());
    let mut threads = Vec::new();

    let start = Instant::now();

    for _ in 0..thread_count {
        let monitor = Arc::clone(&monitor);

        threads.push(thread::spawn(move || {
            for _ in 0..iterations {
                monitor.increment();
            }
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    print_result(
        "Monitor",
        thread_count as u64 * iterations as u64,
        monitor.get_counter(),
        start.elapsed(),
        print,
    );
}