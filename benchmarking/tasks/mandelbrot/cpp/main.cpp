#include <cstdint>
#include <iostream>

constexpr int WIDTH = 300;
constexpr int HEIGHT = 300;
constexpr int64_t MAX_ITER = 500;

int main() {
    int64_t checksum = 0;

    for (int py = 0; py < HEIGHT; py++) {
        for (int px = 0; px < WIDTH; px++) {
            double x0 = -2.0 + (static_cast<double>(px) / (WIDTH - 1)) * 3.0;
            double y0 = -1.5 + (static_cast<double>(py) / (HEIGHT - 1)) * 3.0;

            double x = 0.0, y = 0.0;
            int64_t iter = 0;

            while (x * x + y * y <= 4.0 && iter < MAX_ITER) {
                double xtemp = x * x - y * y + x0;
                y = 2.0 * x * y + y0;
                x = xtemp;
                iter++;
            }

            checksum += iter;
        }
    }

    std::cout << checksum << std::endl;
    return 0;
}
