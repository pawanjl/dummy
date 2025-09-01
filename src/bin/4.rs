#![allow(unused)]

use std::u32;

fn main() {
    let i0: i8 = 0;
    let i1: i16 = 1;
    let c: char = 'c';
    let i: i32 = 1;
    let u: u32 = i as u32; // type conversion
    let x: u32 = u + i as u32;


    // min and max 
    let min_i = i32::MIN;
    let max_i = i32::MAX;


    let min_char: char = char::MAX;


    // Overflow

    let mut u:u32 = u32::MAX;

u+= 1;

println!("{}",u);
//  to handle overflow 
let u = u32::checked_add(u32::MAX, 1);
println!("{:?}",u);

let u = u32::wrapping_add(u32::MAX, 1);

println!("wrapping ADD{:?}",u)
}
