#![allow(unused)]

fn main(){
  // TYuple 
  let t:(bool,u32,char) = (true,1,'c');

  // destructure of tuple
  let (a,b,c)= t;

  println!("a - {}",a);

  // ignore with _ 
  let (_,b,_) = t;

  // empty tuple  - uint type
  // return something without any data;
  let t = ();

  // Nested Typle 
  let nested = ((1.23,'c'),(true,1u32,'b'),());

  // how to access a nested tple
  let t:(bool,u32,char) = (true,1,'c');

  println!("t= {} , {}", t.0,t.1);

  println!("nested  - {}", nested.0.0);


// array 




}