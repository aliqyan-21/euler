fn main() {
    let x: u32 = (100_u32 * 101 * 201) / 6;
    let y: u32 = ((100_u32 * 101) / 2).pow(2);
    println!("{}", y - x);
}
