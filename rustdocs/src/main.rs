#[derive(Debug)]
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
    ChangeColor(i32, i32, i32),
}

fn main() {
    let data = Message::Write(String::from("Mithra"));

    println!("{:#?}", data);
}
