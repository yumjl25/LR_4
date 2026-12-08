#pragma once

#include <string>
#include <vector>

struct Movie{
    std::string title;
    int year;
    std::string genre;
    std::vector<std::string> directors;
};

std::vector<Movie> generateMovies(int count);

bool hasDirector(const Movie& movie, const std::string& director);

std::vector<Movie> searchSequential(const std::vector<Movie>& movies, const std::string& director);
std::vector<Movie> searchParallel(const std::vector<Movie>& movies, const std::string& director, int threadCount);

void runMovies();