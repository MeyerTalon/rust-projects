#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    int64_t limit = 10000000;
    std::vector<bool> is_composite(limit + 1, false);
    int64_t count = 0;

    for (int64_t i = 2; i <= limit; i++) {
        if (!is_composite[i]) {
            count++;
            for (int64_t j = i * i; j <= limit; j += i) {
                is_composite[j] = true;
            }
        }
    }

    std::cout << count << std::endl;
    return 0;
}
