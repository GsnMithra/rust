#[path = "../summary.rs"]
mod summary;
use summary::{Summary, Tweet};

impl<T: summary::Summary> Summary for Vec<T> {
    fn summarize(&self) -> String {
        let mut summary = String::new();
        for v in self {
            summary.push_str(&v.summarize());
            summary.push_str("\n");
        }
        summary[0..summary.len() - 1].to_string()
    }
}

fn main() {
    let tweet = Tweet {
        username: "Gsn Mithra".to_string(),
        content: "Hello, this is my first news article.".to_string(),
    };

    let tweets = vec![
        Tweet {
            username: "Gsn".to_string(),
            content: "Hellowww!".to_string(),
        },
        Tweet {
            username: "Mithra".to_string(),
            content: "How is it going?".to_string(),
        },
    ];

    println!("{}", tweet.summarize());
    println!("{}", tweets.summarize());
}
