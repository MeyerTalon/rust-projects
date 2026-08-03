const WIDTH = 300;
const HEIGHT = 300;
const MAX_ITER = 500;

function main() {
    let checksum = 0;

    for (let py = 0; py < HEIGHT; py++) {
        for (let px = 0; px < WIDTH; px++) {
            const x0 = -2.0 + (px / (WIDTH - 1)) * 3.0;
            const y0 = -1.5 + (py / (HEIGHT - 1)) * 3.0;

            let x = 0.0;
            let y = 0.0;
            let iter = 0;

            while (x * x + y * y <= 4.0 && iter < MAX_ITER) {
                const xtemp = x * x - y * y + x0;
                y = 2.0 * x * y + y0;
                x = xtemp;
                iter++;
            }

            checksum += iter;
        }
    }

    console.log(checksum);
}

main();
