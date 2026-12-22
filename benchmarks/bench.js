function fib(n) {
    if (n <= 1) return n;
    return fib(n - 1) + fib(n - 2);
}

console.log(fib(24));
let sum = 0;
for (let i = 1; i <= 10000; i++) {
    sum += i;
}
console.log(sum);
