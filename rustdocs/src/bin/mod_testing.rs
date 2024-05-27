// using #[path = "path to module"] to access modules from /bin
// dont need to use this when accessing from main.rs or lib.rs

// #[path = "../randomizer.rs"]
// mod randomizer;
// use randomizer::{get, Randomize};

// fn main() {
//     println!("{}", get());
//     println!("{}", Randomize::get(20))
// }

#[path = "../shopping_cart/mod.rs"]
mod shopping_cart;
use std::iter::zip;

use shopping_cart::{model::Item, ShoppingCart};

fn main() {
    let mut cart = ShoppingCart::new();

    let names: Vec<String> = vec![
        "Nutella".to_string(),
        "Yogurt".to_string(),
        "Ferrero Rocher".to_string(),
    ];
    let prices: Vec<u32> = vec![299, 159, 3999];

    for (name, price) in zip(names, prices) {
        cart.add_item(Item::new(name, Some(price)));
    }

    println!("{:#?}", cart.get_cart());

    cart.delete_item(1);

    println!("{:#?}", cart.get_cart());
}
