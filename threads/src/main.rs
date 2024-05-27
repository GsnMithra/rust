use std::sync::{Arc, Mutex};
use std::thread;

// fn main() {
// let string = Arc::new(Mutex::new(String::from("Hello")));

// let mover = Arc::clone(&string);
// let first = thread::spawn(move || {
//     let mut x = mover.lock().unwrap();
//     x.push_str(", Mithra");
// });

// first.join().unwrap();

// println!("{}", string.lock().unwrap());
// }

fn main() {
    let mutex = Arc::new(Mutex::new(0));

    let producer = thread::spawn(move || {});

    let consumer = thread::spawn(move || {});
}
