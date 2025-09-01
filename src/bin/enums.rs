#![allow(unused)]

#[derive(Debug, PartialEq)]
enum Color {
  Red, 
  Green,
  Rgba(u8,u8,u8,u8),
  Hex(String),
  Hsl {
    h: u8,
    s: u8,
    l: u8,
  }
}

fn main(){
  // enum
  // - a way to define a set of named values
  // - each value is a variant of the enum
  // - each variant is a value of the enum
  // - each variant is a value of the enum 
let color: Color = Color::Red;
println!("color - {:?}", color);

let color = Color::Green;
let color = Color::Rgba(255,0,0,255);
let color = Color::Hex(String::from("#FF0000"));
let color = Color::Hsl {
  h: 0,
  s: 100,
  l: 50,
};

println!("color - {:?}", color);

// partial equal

println!("color == color - {}", Color::Green == Color::Green);



// option => some() | None;
let x: Option<i32> =None;
let x: Option<i32> = Some(10);

println!("option - {:?}", x);

// Result => Ok(T) | Err(E);
// first datatype is for ok and second is for err
let x: Result<i32,String> = Ok(10);
let x: Result<i32,String> = Err(String::from("error"));

println!("result - {:?}", x);




}