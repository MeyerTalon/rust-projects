#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

#define N 500000
#define MODULUS 1000000007LL

int compare(const void *a, const void *b) {
    int64_t x = *(const int64_t *)a;
    int64_t y = *(const int64_t *)b;
    if (x < y) return -1;
    if (x > y) return 1;
    return 0;
}

int main(void) {
    int64_t *arr = malloc(sizeof(int64_t) * N);
    int64_t state = 42;

    for (int i = 0; i < N; i++) {
        state = (48271 * state) % 2147483647LL;
        arr[i] = state % 1000000;
    }

    qsort(arr, N, sizeof(int64_t), compare);

    int64_t checksum = 0;
    for (int i = 0; i < N; i++) {
        int64_t term = ((int64_t)i + 1) * arr[i];
        checksum = (checksum + term) % MODULUS;
    }

    printf("%lld\n", (long long)checksum);
    free(arr);
    return 0;
}
