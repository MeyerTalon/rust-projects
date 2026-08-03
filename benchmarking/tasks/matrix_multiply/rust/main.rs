const N: usize = 150;

fn main() {
    let mut a = vec![vec![0i64; N]; N];
    let mut b = vec![vec![0i64; N]; N];

    for i in 0..N {
        for j in 0..N {
            a[i][j] = (i * N + j + 1) as i64;
            b[i][j] = (j * N + i + 1) as i64;
        }
    }

    let mut checksum: i64 = 0;
    for i in 0..N {
        for j in 0..N {
            let mut sum: i64 = 0;
            for k in 0..N {
                sum += a[i][k] * b[k][j];
            }
            checksum += sum;
        }
    }

    println!("{checksum}");
}
