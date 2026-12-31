use std::collections::HashMap;

fn lcg(x: u64) -> u64 {
    (x * 1103515245 + 12345) % 2147483648
}

fn mandel(n: u64) -> u64 {
    let mut inside = 0;
    let size = n as f64;
    for py in 0..n {
        let ci = 2.0 * py as f64 / size - 1.0;
        for px in 0..n {
            let cr = 3.0 * px as f64 / size - 2.0;
            let (mut zr, mut zi) = (0.0, 0.0);
            let mut i = 0;
            while i < 100 && zr * zr + zi * zi <= 4.0 {
                (zr, zi) = (zr * zr - zi * zi + cr, 2.0 * zr * zi + ci);
                i += 1;
            }
            if i == 100 {
                inside += 1;
            }
        }
    }
    inside
}

fn sieve(n: usize) -> u64 {
    let mut composite = vec![false; n + 1];
    let mut count = 0;
    for i in 2..=n {
        if !composite[i] {
            count += 1;
            let mut j = i * i;
            while j <= n {
                composite[j] = true;
                j += i;
            }
        }
    }
    count
}

fn hashmap(n: u64) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    let mut x = 42;
    for _ in 0..n {
        x = lcg(x);
        *counts.entry(x % 1000003).or_insert(0) += 1;
    }
    counts.len() as u64 * 1000 + counts.values().max().unwrap()
}

fn sort(n: usize) -> u64 {
    let mut v: Vec<u64> = Vec::new();
    let mut x = 42;
    for _ in 0..n {
        x = lcg(x);
        v.push(x);
    }
    v.sort();
    v.iter().step_by(1000).fold(0, |acc, k| (acc * 31 + k) % 1000000007)
}

fn sort_special(n: usize) -> u64 {
    let mut v: Vec<u64> = Vec::new();
    let mut x = 42;
    for _ in 0..n {
        x = lcg(x);
        v.push(x);
    }
    v.sort_unstable();
    v.iter().step_by(1000).fold(0, |acc, k| (acc * 31 + k) % 1000000007)
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("mandel") => println!("{}", mandel(1000)),
        Some("sieve") => println!("{}", sieve(20000000)),
        Some("map") => println!("{}", hashmap(5000000)),
        Some("sort") => println!("{}", sort(3000000)),
        Some("sortu") => println!("{}", sort_special(3000000)),
        _ => {}
    }
}
