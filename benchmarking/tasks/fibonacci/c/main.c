#include <stdio.h>
#include <stdint.h>

int64_t fib(int64_t n) {
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int main(void) {
    int64_t result = fib(32);
    printf("%lld\n", (long long)result);
    return 0;
}
