CXX = g++
CXXFLAGS = -std=c++20 -Wall -Wextra -pthread -O2 -Iinclude

SRC = src/main.cpp src/race.cpp src/synchronization.cpp \
      src/movies.cpp src/philosophers.cpp

TARGET = lab4
BENCH_TARGET = bench_lab4

all:
	$(CXX) $(CXXFLAGS) $(SRC) -o $(TARGET)

run: all
	./$(TARGET)

benchmark:
	$(CXX) $(CXXFLAGS) benchmarks/benchmark.cpp \
	src/synchronization.cpp -o $(BENCH_TARGET) -lbenchmark

bench: benchmark
	./$(BENCH_TARGET) --benchmark_repetitions=5

clean:
	rm -f $(TARGET) $(BENCH_TARGET)

.PHONY: all run benchmark bench clean