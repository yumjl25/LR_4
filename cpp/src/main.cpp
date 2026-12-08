#include <iostream>
#include "race.h"
#include "synchronization.h"


using namespace std;

int main() {
    int threadCount;
    int symbolCount;

    cout << "Enter thread count: ";
    cin >> threadCount;

    cout << "Enter symbol count: ";
    cin >> symbolCount;

    if (!cin || threadCount <= 0 || symbolCount <= 0) {
        cerr << "Invalid input" << endl;
        return 1;
    }

    runRace(threadCount, symbolCount);

    int iterations;

    cout << "Enter iterations per thread: ";
    cin >> iterations;

    if (!cin || iterations <= 0) {
        cerr << "Invalid input" << endl;
        return 1;
    }

    testMutex(threadCount, iterations);
    testSemaphore(threadCount, iterations);
    testBarrier(threadCount, iterations);
    testSpinLock(threadCount, iterations);
    testSpinWait(threadCount, iterations);
    testMonitor(threadCount, iterations);

    return 0;
}