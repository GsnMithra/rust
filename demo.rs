fn main() {
    let str: String = String::from("Mithra");

    println!("{}", get_length(&str));
    println!("{}", str)
}

fn get_length(s: &String) -> usize {
    s.len()
}