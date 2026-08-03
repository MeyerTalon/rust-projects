const N = 500000;
const MODULUS = 1000000007;

function main() {
    let state = 42;
    const arr = new Array(N);
    for (let i = 0; i < N; i++) {
        state = (48271 * state) % 2147483647;
        arr[i] = state % 1000000;
    }

    arr.sort((a, b) => a - b);

    let checksum = 0;
    for (let i = 0; i < N; i++) {
        const term = (i + 1) * arr[i];
        checksum = (checksum + term) % MODULUS;
    }

    console.log(checksum);
}

main();
