const WIDTH: usize = 300;
const HEIGHT: usize = 300;
const MAX_ITER: i64 = 500;

fn main() {
    let mut checksum: i64 = 0;

    for py in 0..HEIGHT {
        for px in 0..WIDTH {
            let x0 = -2.0 + (px as f64 / (WIDTH - 1) as f64) * 3.0;
            let y0 = -1.5 + (py as f64 / (HEIGHT - 1) as f64) * 3.0;

            let mut x = 0.0f64;
            let mut y = 0.0f64;
            let mut iter: i64 = 0;

            while x * x + y * y <= 4.0 && iter < MAX_ITER {
                let xtemp = x * x - y * y + x0;
                y = 2.0 * x * y + y0;
                x = xtemp;
                iter += 1;
            }

            checksum += iter;
        }
    }

    println!("{checksum}");
}
