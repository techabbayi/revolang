#include <stdio.h>
#include <stdint.h>

int64_t fib(int64_t n) {
    if (n <= 1) return n;
    return fib(n - 1) + fib(n - 2);
}

int main(void) {
    printf("%lld\n", (long long)fib(24));
    int64_t sum = 0;
    for (int64_t i = 1; i <= 10000; i++) {
        sum += i;
    }
    printf("%lld\n", (long long)sum);
    return 0;
}
