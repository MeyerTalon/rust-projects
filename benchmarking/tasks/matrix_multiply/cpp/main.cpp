#include <cstdint>
#include <iostream>
#include <vector>

constexpr int N = 150;

int main() {
    std::vector<std::vector<int64_t>> a(N, std::vector<int64_t>(N));
    std::vector<std::vector<int64_t>> b(N, std::vector<int64_t>(N));

    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            a[i][j] = static_cast<int64_t>(i * N + j + 1);
            b[i][j] = static_cast<int64_t>(j * N + i + 1);
        }
    }

    int64_t checksum = 0;
    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            int64_t sum = 0;
            for (int k = 0; k < N; k++) {
                sum += a[i][k] * b[k][j];
            }
            checksum += sum;
        }
    }

    std::cout << checksum << std::endl;
    return 0;
}
