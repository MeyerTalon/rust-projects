const N = 150;

function main() {
    const a = [];
    const b = [];
    for (let i = 0; i < N; i++) {
        const rowA = new Array(N);
        const rowB = new Array(N);
        for (let j = 0; j < N; j++) {
            rowA[j] = i * N + j + 1;
            rowB[j] = j * N + i + 1;
        }
        a.push(rowA);
        b.push(rowB);
    }

    let checksum = 0;
    for (let i = 0; i < N; i++) {
        for (let j = 0; j < N; j++) {
            let sum = 0;
            for (let k = 0; k < N; k++) {
                sum += a[i][k] * b[k][j];
            }
            checksum += sum;
        }
    }

    console.log(checksum);
}

main();
