#![no_std]
#![no_main]
#[macro_use]
extern crate user_lib;
const N: usize = 100;
#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut sum = 0usize;
    for i in 1..=N {sum += i;}
    println!("Sum from 1 to {} = {}", N, sum);
    0
}