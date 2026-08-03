#include <algorithm>
#include <cstdint>
#include <iostream>
#include <vector>

constexpr int N = 500000;
constexpr int64_t MODULUS = 1000000007LL;

int main() {
    std::vector<int64_t> arr(N);
    int64_t state = 42;

    for (int i = 0; i < N; i++) {
        state = (48271 * state) % 2147483647LL;
        arr[i] = state % 1000000;
    }

    std::sort(arr.begin(), arr.end());

    int64_t checksum = 0;
    for (int i = 0; i < N; i++) {
        int64_t term = (static_cast<int64_t>(i) + 1) * arr[i];
        checksum = (checksum + term) % MODULUS;
    }

    std::cout << checksum << std::endl;
    return 0;
}
