// https://projecteuler.net/problem=2

fn fib() -> i32 {
    let mut a = 1;
    let mut b = 2;
    let mut sum = 0;
    while b <= 4000000 {
        if b % 2 == 0 {
            sum+=b;
        }
        let tmp = a + b;
        a = b;
        b = tmp;
    }
    sum
}

fn main() {
    println!("{}", fib());
}
