use std::sync::Mutex;
use std::thread;

fn main() {
    let string = Mutex::new(String::from("Mithra"));

    let first = thread::spawn(move || {
        let count = string.lock().unwrap();
        println!("{}", count);
    });

    println!("{}", string.lock().unwrap());
    first.join().unwrap();
}
