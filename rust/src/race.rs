use rand::Rng;
use std::thread;
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};

fn race_worker(
    id: usize,
    symbol_count: usize,
    output_mutex: Arc<Mutex<()>>,
) {
    let mut rng = rand::thread_rng();

    for _ in 0..symbol_count {
        let symbol = rng.gen_range(33u8..=126u8) as char;

        {
            let _guard = output_mutex.lock().unwrap();

            println!("Thread {}: {}", id, symbol);
        }

        thread::sleep(Duration::from_millis(10));
    }
}

pub fn run_race(thread_count: usize, symbol_count: usize) {
    let output_mutex = Arc::new(Mutex::new(()));
    let mut threads = Vec::new();

    let start = Instant::now();

    for i in 0..thread_count {
        let mutex = Arc::clone(&output_mutex);

        threads.push(thread::spawn(move || {
            race_worker(i, symbol_count, mutex);
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    let duration = start.elapsed();

    println!("Execution time: {} us", duration.as_micros());
}