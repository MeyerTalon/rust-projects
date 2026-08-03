#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

#define N 150

int main(void) {
    int64_t (*a)[N] = malloc(sizeof(int64_t[N][N]));
    int64_t (*b)[N] = malloc(sizeof(int64_t[N][N]));

    for (int i = 0; i < N; i++) {
        for (int j = 0; j < N; j++) {
            a[i][j] = (int64_t)(i * N + j + 1);
            b[i][j] = (int64_t)(j * N + i + 1);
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

    printf("%lld\n", (long long)checksum);
    free(a);
    free(b);
    return 0;
}
