#![allow(unused)]

fn main() {
    // array - fixed length , know at the comple time

    let arr: [u32; 3] = [1, 2, 3];
    println!("aray [2] = {}", arr[2]);
    let mut arr: [u32; 3] = [1, 2, 3];
    arr[1] = 9;

    // declare and fill with some value
    // this will create a array of size 10 with all elements filled  with 10
    let arr: [u32; 10] = [0; 10];

    println!("{:?}", arr);

    // slice - length not known at the comple time
    let nums : [i32;10] = [-12,12,2,2,12,32,123,2,12,2];

//  first 3 element
let s = &nums[0..3];

println!("first 3 element - {:?}", s);


// midle 4 element
let s = &nums[3..7];

println!("middle 3 element - {:?}", s);


}
