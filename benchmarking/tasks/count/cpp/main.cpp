#include <cstdint>
#include <iostream>

int main() {
    int64_t n = 100000000;
    int64_t sum = 0;
    for (int64_t i = 1; i <= n; i++) {
        sum += i;
    }
    std::cout << sum << std::endl;
    return 0;
}
