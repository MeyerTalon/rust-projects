#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

int main(void) {
    int64_t limit = 10000000;
    char *is_composite = calloc((size_t)limit + 1, 1);
    int64_t count = 0;

    for (int64_t i = 2; i <= limit; i++) {
        if (!is_composite[i]) {
            count++;
            for (int64_t j = i * i; j <= limit; j += i) {
                is_composite[j] = 1;
            }
        }
    }

    printf("%lld\n", (long long)count);
    free(is_composite);
    return 0;
}
