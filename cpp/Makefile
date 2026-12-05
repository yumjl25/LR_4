CXX = g++
CXXFLAGS = -std=c++20 -Wall -Wextra -pthread -O2 -Iinclude

SRC = src/main.cpp src/race.cpp src/synchronization.cpp \
      src/movies.cpp src/philosophers.cpp

TARGET = lab4

all:
	$(CXX) $(CXXFLAGS) $(SRC) -o $(TARGET)

run: all
	./$(TARGET)

clean:
	rm -f $(TARGET)

.PHONY: all run clean