// using #[path = "path to module"] to access modules from /bin
// dont need to use this when accessing from main.rs or lib.rs
#[path = "../randomizer.rs"]
mod randomizer;
use randomizer::get;

fn main() {
    println!("{}", get())
}
