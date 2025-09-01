#![allow(unused)]

fn add(x:u32,y:u32) -> u32 {
  let z = x +y;
  return z;
}

fn print() {
  println!("NO OUT Put");
}

fn forever() -> ! {
  loop {

  }
}

fn crash() {
  panic!("crash");
}
fn main() {
let x= 1;
let y = 2;
let z = add(x, y);
print();
}