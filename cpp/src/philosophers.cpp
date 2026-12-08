#include "philosophers.h"
#include <iostream>
#include <thread>
#include <mutex>
#include <chrono>
#include <algorithm>
#include <string>

using namespace std;

static constexpr int N = 5;

static mutex forks[N];
static mutex printMutex;

static void printState(int id, const string& state){
    lock_guard<mutex> lock(printMutex);
    cout << "Philosopher " << id << ": " << state << endl; 
}

static void philosopher(int id, int iterations){
    int left = id;
    int right = (id + 1) % N;

    int first = min(left, right);
    int second = max(left, right);

    for (int i = 0; i < iterations; i++){
        printState(id, "Thinking");
        this_thread::sleep_for(chrono::milliseconds(100));
        printState(id, "Waiting for forks");
        {
            lock_guard<mutex> firstLock(forks[first]);
            lock_guard<mutex> secondLock(forks[second]);

            printState(id, "Eating");

            this_thread::sleep_for(chrono::milliseconds(500));
        }
        printState(id, "Finished eating");
    }
    printState(id, "Done");
}

void runPhilosophers() {
    int iterations;

    cout << "\nDining philosophers" << endl;
    cout << "Enter iteration count: ";
    cin >> iterations;

    if (!cin || iterations <= 0){
        cerr << "Invalid input" << endl;
        return;
    }

    thread philosophers[N];

    for (int i = 0; i < N; i++){
        philosophers[i] =
            thread(philosopher, i, iterations);
    }

    for (int i = 0; i < N; i++){
        philosophers[i].join();
    }

    cout << "\nAll philosophers finished" << endl;
}