const N: usize = 500_000;
const MODULUS: i64 = 1_000_000_007;

fn main() {
    let mut state: i64 = 42;
    let mut arr = vec![0i64; N];
    for i in 0..N {
        state = (48271 * state) % 2_147_483_647;
        arr[i] = state % 1_000_000;
    }

    arr.sort();

    let mut checksum: i64 = 0;
    for i in 0..N {
        let term = (i as i64 + 1) * arr[i];
        checksum = (checksum + term) % MODULUS;
    }

    println!("{checksum}");
}
