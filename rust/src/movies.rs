use rand::Rng;
use std::thread;
use std::time::Instant;
use std::io::{self, Write};

#[derive(Clone, PartialEq, Eq)]
pub struct Movie {
    pub title: String,
    pub year: i32,
    pub genre: String,
    pub directors: Vec<String>,
}

pub fn has_director(movie: &Movie, director: &str) -> bool {
    movie.directors.iter().any(|name| name == director)
}

pub fn generate_movies(count: usize) -> Vec<Movie> {
    let genres = [
        "Drama", "Comedy", "Horror",
        "Action", "Fantasy",
    ];

    let directors = [
        "Nolan", "Tarantino", "Spielberg",
        "Cameron", "Fincher", "Scott",
    ];

    let mut rng = rand::thread_rng();
    let mut movies = Vec::with_capacity(count);

    for i in 0..count {
        let mut movie = Movie {
            title: format!("Movie {}", i + 1),
            year: rng.gen_range(1980..=2026),
            genre: genres[rng.gen_range(0..genres.len())]
                .to_string(),
            directors: Vec::new(),
        };

        let director_count = rng.gen_range(1..=3);

        while movie.directors.len() < director_count {
            let director =
                directors[rng.gen_range(0..directors.len())];

            if !has_director(&movie, director) {
                movie.directors.push(director.to_string());
            }
        }

        movies.push(movie);
    }

    movies
}
pub fn search_sequential(
    movies: &[Movie],
    director: &str,
) -> Vec<Movie> {
    let mut result = Vec::new();

    for movie in movies {
        if has_director(movie, director) {
            result.push(movie.clone());
        }
    }

    result
}

pub fn search_parallel(
    movies: &[Movie],
    director: &str,
    thread_count: usize,
) -> Vec<Movie> {
    if movies.is_empty() || thread_count == 0 {
        return Vec::new();
    }

    let thread_count = thread_count.min(movies.len());

    let block_size = movies.len() / thread_count;
    let remainder = movies.len() % thread_count;

    thread::scope(|scope| {
        let mut handles = Vec::new();
        let mut start = 0;

        for i in 0..thread_count {
            let mut end = start + block_size;

            if i < remainder {
                end += 1;
            }

            let part = &movies[start..end];

            handles.push(scope.spawn(move || {
                search_sequential(part, director)
            }));

            start = end;
        }

        let mut result = Vec::new();

        for handle in handles {
            result.extend(handle.join().unwrap());
        }

        result
    })
}

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();

    input.trim().to_string()
}

fn input_movies(count: usize) -> Vec<Movie> {
    let mut movies = Vec::with_capacity(count);

    for i in 0..count {
        println!("\nMovie {}", i + 1);

        let title = read_line("Title: ");

        let year = match read_line("Year: ").parse::<i32>() {
            Ok(value) => value,
            Err(_) => return Vec::new(),
        };

        let genre = read_line("Genre: ");

        let director_count =
            match read_line("Director count: ").parse::<usize>() {
                Ok(value) if value > 0 => value,
                _ => return Vec::new(),
            };

        let mut directors = Vec::new();

        for j in 0..director_count {
            let director =
                read_line(&format!("Director {}: ", j + 1));

            if director.is_empty() {
                return Vec::new();
            }

            if !directors.contains(&director) {
                directors.push(director);
            }
        }

        movies.push(Movie {
            title,
            year,
            genre,
            directors,
        });
    }

    movies
}

fn print_movies(movies: &[Movie]) {
    for movie in movies {
        println!(
            "{} | {} | {} | {}",
            movie.title,
            movie.year,
            movie.genre,
            movie.directors.join(", ")
        );
    }
}

pub fn run_movies() {
    println!("\nMovie search");

    let count = match read_line("Enter movie count: ")
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid movie count");
            return;
        }
    };

    let thread_count = match read_line("Enter thread count: ")
        .parse::<usize>()
    {
        Ok(value) if value > 0 => value,
        _ => {
            println!("Invalid thread count");
            return;
        }
    };

    println!("1. Random generation");
    println!("2. Manual input");

    let mode = read_line("Select mode: ");

    let movies = match mode.as_str() {
        "1" => {
            println!(
                "Available directors: Nolan, Tarantino, \
                 Spielberg, Cameron, Fincher, Scott"
            );

            generate_movies(count)
        }

        "2" => input_movies(count),

        _ => {
            println!("Invalid mode");
            return;
        }
    };

    if movies.is_empty() {
        println!("Invalid movie data");
        return;
    }

    let director = read_line("Enter director: ");

    let start = Instant::now();

    let sequential = search_sequential(&movies, &director);

    let sequential_time = start.elapsed().as_secs_f64();

    let start = Instant::now();

    let parallel = search_parallel(
        &movies,
        &director,
        thread_count,
    );

    let parallel_time = start.elapsed().as_secs_f64();

    println!("\nSequential result: {}", sequential.len());
    println!("Parallel result: {}", parallel.len());

    println!(
        "Sequential time: {:.3} ms",
        sequential_time * 1000.0
    );

    println!(
        "Parallel time: {:.3} ms",
        parallel_time * 1000.0
    );

    println!("Results equal: {}", sequential == parallel);

    if parallel_time > 0.0 {
        println!(
            "Speedup: {:.3}",
            sequential_time / parallel_time
        );
    }

    if read_line("Print found movies? (y/n): ") == "y" {
        print_movies(&parallel);
    }
}