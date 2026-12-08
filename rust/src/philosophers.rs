use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::io::{self, Write};

const N: usize = 5;

fn philosopher(
    id: usize,
    iterations: usize,
    forks: Arc<Vec<Mutex<()>>>,
) {
    let left = id;
    let right = (id + 1) % N;

    let first = left.min(right);
    let second = left.max(right);

    for _ in 0..iterations {
        println!("Philosopher {}: Thinking", id);

        thread::sleep(Duration::from_millis(100));

        println!("Philosopher {}: Waiting for forks", id);

        {
            let _first_lock = forks[first].lock().unwrap();
            let _second_lock = forks[second].lock().unwrap();

            println!("Philosopher {}: Eating", id);

            thread::sleep(Duration::from_millis(100));
        }

        println!("Philosopher {}: Finished eating", id);
    }

    println!("Philosopher {}: Done", id);
}

pub fn run_philosophers() {
    println!("\nDining philosophers");

    print!("Enter iteration count: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    let iterations = match input.trim().parse::<usize>() {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid input");
            return;
        }
    };

    let forks = Arc::new(
        (0..N)
            .map(|_| Mutex::new(()))
            .collect::<Vec<_>>()
    );

    let mut threads = Vec::new();

    for i in 0..N {
        let forks = Arc::clone(&forks);

        threads.push(thread::spawn(move || {
            philosopher(i, iterations, forks);
        }));
    }

    for handle in threads {
        handle.join().unwrap();
    }

    println!("\nAll philosophers finished");
}