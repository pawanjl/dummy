#![allow(unused)]

fn main() {
  // String 
  let msg : String = String::from("hello world");
  let len: usize = msg.len();
  println!("msg - {}", msg);
  println!("len - {}", len);
  // &str - string slice
  // creating a string slice from a string
  let s: &str = &msg[0..5];
  let len: usize = s.len();
  println!("s - {}", s);
  println!("len - {}", len);
  // string slice is a reference to a part of a string
  // string slice is a reference to a part of a string

  // string literals 
  // - stored in the binary of the program
  // - immutable
  // - stored in the read-only memory
  let hello: &str = "hello RUST"; 
  println!("hello - {}", hello);
  // string literals are stored in the read-only memory
  // string literals are stored in the read-only memory

  // multi-line strings
  // - stored in the binary of the program
  // - immutable
  // - stored in the read-only memory
  let multi_line_string: &str = r#"
  line 1
  line 2
  line 3
  "#;
  println!("multi_line_string - {}", multi_line_string);

// other way to create a string
let mut msg: String = "hello stirng".to_string();
msg += "!";
println!("msg - {}", msg);

// string methods
// - len() - returns the length of the string
// - is_empty() - returns true if the string is empty
// - clear() - clears the string
// - push() - adds a character to the end of the string
// - pop() - removes the last character from the string


// string interpolation
// - using the format! macro
// - using the println! macro
// - using the write! macro
// - using the writeln! macro
// - using the write_fmt! macro
// - using the writeln_fmt! macro
// - using the write_fmt! macro

// make string literalas with variables
let lang = "rust";
let emoji = "🦀";
let msg = format!("{} is {}", lang, emoji);
println!("msg - {}", msg);
}