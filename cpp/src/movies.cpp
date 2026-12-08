#include "movies.h"
#include <iostream>
#include <thread>
#include <chrono>
#include <random>
#include <algorithm>
#include <limits>
#include <iomanip>

using namespace std;

static vector<Movie> inputMovies(int count){
    vector<Movie> movies;

    for (int i = 0; i < count; i++){
        Movie movie;
        int directorCount;

        cout << "\nMovie " << i + 1 << endl;

        cout << "Title: ";
        getline(cin >> ws, movie.title);

        cout << "Year: ";
        cin >> movie.year;

        cout << "Genre: ";
        getline(cin >> ws, movie.genre);

        cout << "Director count: ";
        cin >> directorCount;

        if (!cin || directorCount <= 0){
            return {};
        }

        for (int j = 0; j < directorCount; j++){
            string director;

            cout << "Director " << j + 1 << ": ";
            getline(cin >> ws, director);

            if (!hasDirector(movie, director)){
                movie.directors.push_back(director);
            }
        }

        movies.push_back(movie);
    }

    return movies;
}

static void printMovies(const vector<Movie>& movies) {
    for (const auto& movie : movies){
        cout << movie.title << " | " << movie.year << " | " << movie.genre << " | ";

        for (size_t i = 0; i < movie.directors.size(); i++){
            cout << movie.directors[i];

            if (i + 1 < movie.directors.size()){
                cout << ", ";
            }
        }

        cout << endl;
    }
}

vector<Movie> generateMovies(int count){
    vector<Movie> movies;
    movies.reserve(count);
    vector<string> genres = {"Drama", "Comedy", "Horror", "Action", "Fantasy"};
    vector<string> directors = {"Nolan", "Tarantino", "Spielberg", "Cameron", "Fincher", "Scott"};

    random_device rd;
    mt19937 gen(rd());

    uniform_int_distribution<int> yearDist(1980, 2026);
    uniform_int_distribution<int> genreDist(0, genres.size() - 1);
    uniform_int_distribution<int> directorDist(0, directors.size() - 1);
    uniform_int_distribution<int> countDist(1, 3);

    for (int i = 0; i < count; i++) {
        Movie movie;

        movie.title = "Movie " + to_string(i + 1);
        movie.year = yearDist(gen);
        movie.genre = genres[genreDist(gen)];

        int directorCount = countDist(gen);

        while (movie.directors.size() <
               static_cast<size_t>(directorCount)) {

            string director = directors[directorDist(gen)];

            if (!hasDirector(movie, director)) {
                movie.directors.push_back(director);
            }
        }

        movies.push_back(movie);
    }

    return movies;
}

bool hasDirector(const Movie& movie, const string& director){
    for (const auto& name : movie.directors){
        if (name == director){
            return true;
        }
    }
    return false;
}

vector<Movie> searchSequential(
    const vector<Movie>& movies,
    const string& director) {

    vector<Movie> result;

    for (const auto& movie : movies) {
        if (hasDirector(movie, director)) {
            result.push_back(movie);
        }
    }

    return result;
}

vector<Movie> searchParallel(const vector<Movie>& movies, const string& director, int threadCount){
    if (movies.empty() || threadCount <= 0) {
        return {};
    }
    threadCount = min(threadCount, static_cast<int>(movies.size()));

    vector<thread> threads;
    vector<vector<Movie>> localResults(threadCount);

    size_t blockSize = movies.size() / threadCount;
    size_t remainder = movies.size() % threadCount;

    size_t start = 0;

    for (int i = 0; i < threadCount; i++){
        size_t end = start + blockSize;

        if (static_cast<size_t>(i) < remainder){
            end++;
        }

        threads.emplace_back([&, i, start, end](){
            for (size_t j = start; j < end; j++){
                if (hasDirector(movies[j], director)){
                    localResults[i].push_back(movies[j]);
                }
            }
        });

        start = end;
    }

    for (auto& t : threads){
        t.join();
    }

    vector<Movie> result;

    for (const auto& local : localResults){
        result.insert(result.end(), local.begin(), local.end());
    }

    return result;
}

void runMovies(){
    int count;
    int threadCount;
    int mode;
    string director;

    cout << "\nMovie search" << endl;

    cout << "Enter movie count: ";
    cin >> count;

    cout << "Enter thread count: ";
    cin >> threadCount;

    if (!cin || count <= 0 || threadCount <= 0){
        cerr << "Invalid input" << endl;
        return;
    }

    cout << "1. Random generation\n";
    cout << "2. Manual input\n";
    cout << "Select mode: ";
    cin >> mode;

    vector<Movie> movies;

    if (mode == 1){
        movies = generateMovies(count);

        cout << "Available directors: Nolan, Tarantino, " << "Spielberg, Cameron, Fincher, Scott\n";
    } else if (mode == 2){
        movies = inputMovies(count);
    } else{
        cerr << "Invalid mode" << endl;
        return;
    }

    if (movies.empty() || !cin){
        cerr << "Invalid movie data" << endl;
        return;
    }

    cout << "Enter director: ";
    getline(cin >> ws, director);

    auto start = chrono::steady_clock::now();

    auto sequential = searchSequential(movies, director);

    auto end = chrono::steady_clock::now();

    double sequentialTime = chrono::duration<double, milli>(end - start).count();

    start = chrono::steady_clock::now();

    auto parallel = searchParallel(movies, director, threadCount);

    end = chrono::steady_clock::now();

    double parallelTime = chrono::duration<double, milli>(end - start).count();

    cout << "\nFound movies:" << endl;

    printMovies(parallel);

    cout << fixed << setprecision(3);

    cout << "\nSequential result: " << sequential.size() << endl;

    cout << "Parallel result: " << parallel.size() << endl;

    cout << "Sequential time: " << sequentialTime << " ms" << endl;

    cout << "Parallel time: " << parallelTime << " ms" << endl;

    if (parallelTime > 0){
        cout << "Speedup: " << sequentialTime / parallelTime << endl;
    }
}