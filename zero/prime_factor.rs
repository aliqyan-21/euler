fn prime_fc(mut n: u64) -> Vec<u64> {
    let mut res: Vec<u64> = Vec::new();
    let mut d = 2;
    loop {
        if (d * d) <= n {
            if n % d == 0 {
                res.push(d);
                n /= d;
            } else {
                d += 1;
                continue;
            }
        } else {
            res.push(n);
            break;
        }
    }
    res
}

fn main() {
    println!("{}", prime_fc(600851475143).iter().max().unwrap());
}
