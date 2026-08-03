#include <cstdint>
#include <iostream>

int64_t fib(int64_t n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main() {
    int64_t result = fib(32);
    std::cout << result << std::endl;
    return 0;
}
