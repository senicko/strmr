CXX ?= g++
CXXFLAGS ?= -std=c++17 -Wall -Wextra -Werror

.PHONY: test clean

test: threadsafe_lookup_table
	./threadsafe_lookup_table

threadsafe_lookup_table: threadsafe_lookup_table.cpp
	$(CXX) $(CXXFLAGS) $< -o $@

clean:
	rm -f threadsafe_lookup_table
