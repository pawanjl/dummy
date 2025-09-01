#![allow(unused)]
// This attribute tells the compiler to not warn about unused variables or functions.
// Useful during learning or prototyping.

fn main() {
    // Declare an immutable variable `x` with type i32 (signed 32-bit integer)
    let x: i32 = -123;

    // Declare a mutable variable `y` with inferred type i32
    let mut y = -123;

    // Since `y` is mutable, we can change its value
    y += 1; // now y = -122

    // Declare another immutable variable `z`, also inferred to be i32
    let z = -123;

    // Declare a constant named NUM with type u32 (unsigned 32-bit integer)
    // Constants must have a type explicitly declared and are always immutable
    const NUM: u32 = 123;

    // Shadow the previous `x` with a new variable `x` having value -1 (still i32)
    let x = -1;

    // Shadow `x` again, this time with a completely different type: bool (boolean)
    let x: bool = true;

    // Declare a vector `v` using type inference for its elements
    // Vec<_> means the compiler will infer the type of the elements (in this case, i32)
    let v: Vec<_> = vec![1, 2, 3];
}
