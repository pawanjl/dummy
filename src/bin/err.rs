#![allow(unused)]

#[derive(Debug)]
enum MathError {
  DivByZero,
  Other
}
// result -> first value is the success value, second value is the error value that is the data type of the return value
fn div (x:u32, y:u32) -> Result<u32,MathError> {
  if y == 0 {
    return Err(MathError::DivByZero);
  }
  Ok(x/y)
}
fn main() -> Result<(),String> {
let arr = [1,2,3,4,5];
let x: Option<&i32> = arr.get(1);

match x {
  Some(x) => println!("x: {}", x),
  None => println!("x is none"),
}

let x = 1;
let y = 0;
let x : Result<u32,MathError> = div(x,y);
// this is pattern matching give 
match x {
  Ok(x) => println!("x: {}", x),
  Err(e) => println!("error: {:?}", e),
}

fn f1() -> Result<u32,String> {
print!("f1");
Ok(10)
}
let f1Value = f1()?;
println!("f1Value: {}", f1Value);


Ok(())
}