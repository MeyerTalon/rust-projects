#include <stdio.h>
#include <stdint.h>

#define WIDTH 300
#define HEIGHT 300
#define MAX_ITER 500

int main(void) {
    int64_t checksum = 0;

    for (int py = 0; py < HEIGHT; py++) {
        for (int px = 0; px < WIDTH; px++) {
            double x0 = -2.0 + ((double)px / (WIDTH - 1)) * 3.0;
            double y0 = -1.5 + ((double)py / (HEIGHT - 1)) * 3.0;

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

    printf("%lld\n", (long long)checksum);
    return 0;
}
