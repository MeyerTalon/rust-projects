fn main() {
    let limit: usize = 10_000_000;
    let mut is_composite = vec![false; limit + 1];
    let mut count: i64 = 0;

    for i in 2..=limit {
        if !is_composite[i] {
            count += 1;
            let mut j = i * i;
            while j <= limit {
                is_composite[j] = true;
                j += i;
            }
        }
    }

    println!("{count}");
}
