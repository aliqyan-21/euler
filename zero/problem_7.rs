fn is_prime(n: u32) -> bool {
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    return true;
}

fn sieve(mut n: u32) -> u32 {
    let mut i = 2;
    loop {
        i += 1;
        if is_prime(i) {
            n -= 1;
            if n == 1 {
                return i;
            }
        }
    }
}

fn main() {
    println!("{}", sieve(10001));
}
