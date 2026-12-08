use std::io::{self, Write};

use lab4::race::run_race;
use lab4::synchronization::*;
use lab4::movies::run_movies;
use lab4::philosophers::run_philosophers;

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn run_task1() {
    println!("\nThread race");

    let thread_count = match read_line("Enter thread count: ")
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid thread count");
            return;
        }
    };

    let symbol_count = match read_line("Enter symbol count: ")
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid symbol count");
            return;
        }
    };

    run_race(thread_count, symbol_count);

    println!("\nSynchronization primitives");

    let iterations = match read_line("Enter iteration count: ")
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid iteration count");
            return;
        }
    };

    test_mutex(thread_count, iterations, true);
    test_semaphore(thread_count, iterations, true);
    test_barrier(thread_count, iterations, true);
    test_spin_lock(thread_count, iterations, true);
    test_spin_wait(thread_count, iterations, true);
    test_monitor(thread_count, iterations, true);
}

fn print_menu() {
    println!("\nLaboratory work 4");
    println!("1. Thread race and synchronization");
    println!("2. Multithreaded movie search");
    println!("3. Dining philosophers");
    println!("0. Exit");
}

fn main() {
    loop {
        print_menu();

        let choice = read_line("Select task: ");

        match choice.as_str() {
            "1" => run_task1(),
            "2" => run_movies(),
            "3" => run_philosophers(),

            "0" | "" => {
                println!("Goodbye!");
                break;
            }

            _ => println!("Invalid choice"),
        }
    }
}