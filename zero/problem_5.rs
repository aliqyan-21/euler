fn is_divisible(n: u64) -> bool {
    for i in 11..=20 { /* 11-20 already have all multiples of 1-10 so...*/
        if n % i != 0 {
            return false;
        }
    }
    return true;
}

fn main() {
    for i in (20..10000000000).step_by(20) {
        if is_divisible(i) {
            println!("{i}");
            break;
        }
    }
}
