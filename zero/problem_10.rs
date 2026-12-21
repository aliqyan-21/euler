fn is_prime(n: u64) -> bool {
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

fn sieve(n: u64) -> u64 {
    let mut sum: u64 = 0;
    for i in 2..n {
        if is_prime(i) {
            sum += i;
        }
    }
    sum
}

fn main() {
    println!("{}", sieve(20_00_000));
}
