use std::cmp;

fn is_palindrome(n: u32) -> bool {
    let mut x = n;
    let mut r = 0;
    while x != 0 {
        r = (r * 10) + (x % 10);
        x /= 10;
    }
    n == r
}

fn main() {
    let mut mx = 0;
    for i in (100..=999).rev() {
        for j in (100..=999).rev() {
            let ij = i * j;
            if is_palindrome(ij) {
                mx = cmp::max(mx, ij);
            }
        }
    }
    println!("max: {mx}");
}
