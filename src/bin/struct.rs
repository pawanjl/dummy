#![allow(unused)]

#[derive(Debug)]
struct Point {
  x: f32,
  y: f32,
}

#[derive(Debug)]
struct Point3d(f32,f32,f32);

#[derive(Debug)]
struct Circle {
  center: Point3d,
  radius: f32,
}


impl Point {
  fn zero()-> Self {
    Self { x:0.0, y: 0.0}
  }

  // methods
  fn move_to(&mut self, x:f32,y:f32){
    self.x = x;
    self.y = y;
  }
}

fn main(){
  let p1 = Point {x: 1.0, y: 2.0};
  let p2 = Point {x: 1.0, y: 2.0};
  println!("p1 - {:?}", p1);

  let p = Point3d(1.0,2.0,3.0);
  println!("p - {:?}", p);

  let c = Circle {
    center: Point3d(1.0,2.0,3.0),
    radius: 1.0,
  };
  println!("c - {:?}", c);


  // struct methods 
  // associated functions  - static methods
let mut p = Point::zero();

p.move_to(2.0, 1.0);
}
