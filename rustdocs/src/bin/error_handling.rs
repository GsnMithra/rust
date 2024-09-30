use std::{fs::File, io::Read};

fn main() {
    let file_name = "sample.txt";
    match File::open(file_name) {
        Ok(mut f) => {
            let mut contents = String::new();
            match f.read_to_string(&mut contents) {
                Ok(_) => println!("{}", contents),
                Err(e) => println!("{}", e),
            }
        }
        Err(e) => match e.kind() {
            std::io::ErrorKind::NotFound => match File::create(file_name) {
                Ok(_) => (),
                Err(_) => panic!("failed to create file!"),
            },
            _ => panic!("error: {}", e),
        },
    }
}
