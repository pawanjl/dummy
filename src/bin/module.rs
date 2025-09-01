#![allow(unused)]

mod my {
    pub fn print() {
        print!("my module");
        f();
    }
    fn f() {}

   pub  mod a {
      pub fn print() {
        println!("a");
      }

      pub struct S {
        pub id: u32,
        pub name: String,
      }
    }
}


mod foo {
  pub fn print() {
    println!("foo");
  }
}

mod preintF {
  use super::foo;
  fn printFoo() {
foo::print();
  }
}
fn main () {
    my::a::print();
let s = my::a::S{
  id:1,
  name: "pawan".to_string()
};


}


