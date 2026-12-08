#include <iostream>
#include <limits>

#include "race.h"
#include "synchronization.h"
#include "movies.h"
#include "philosophers.h"

using namespace std;

static void runTask1() {
    int threadCount;
    int symbolCount;
    int iterations;

    cout << "\nThread race" << endl;

    cout << "Enter thread count: ";
    cin >> threadCount;

    cout << "Enter symbol count: ";
    cin >> symbolCount;

    if (!cin || threadCount <= 0 || symbolCount <= 0){
        cerr << "Invalid input" << endl;
        return;
    }

    runRace(threadCount, symbolCount);

    cout << "\nSynchronization primitives" << endl;

    cout << "Enter iteration count: ";
    cin >> iterations;

    if (!cin || iterations <= 0){
        cerr << "Invalid input" << endl;
        return;
    }

    testMutex(threadCount, iterations);
    testSemaphore(threadCount, iterations);
    testBarrier(threadCount, iterations);
    testSpinLock(threadCount, iterations);
    testSpinWait(threadCount, iterations);
    testMonitor(threadCount, iterations);
}

static void printMenu() {
    cout << "\nLaboratory work 4\n";
    cout << "1. Thread race and synchronization\n";
    cout << "2. Multithreaded movie search\n";
    cout << "3. Dining philosophers\n";
    cout << "0. Exit\n";
    cout << "Select task: ";
}

int main() {
    int choice;

    while (true) {
        printMenu();

        if (!(cin >> choice)) {
            if (cin.eof()) {
                return 0;
            }

            cin.clear();
            cin.ignore(numeric_limits<streamsize>::max(), '\n');

            cerr << "Invalid input" << endl;
            continue;
        }

        switch (choice) {
            case 1:
                runTask1();
                break;

            case 2:
                runMovies();
                break;

            case 3:
                runPhilosophers();
                break;

            case 0:
                cout << "Goodbye!" << endl;
                return 0;

            default:
                cerr << "Invalid choice" << endl;
        }

        if (cin.eof()) {
            return 0;
        }

        if (cin.fail()) {
            cin.clear();
            cin.ignore(numeric_limits<streamsize>::max(), '\n');
        }
    }
}