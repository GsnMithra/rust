fn find_largest<T>(a: &Vec<T>) -> Option<&T> {
    if a.is_empty() {
        return None;
    }

    let mut largest = &a[0];
    for e in a {
        if e > largest {
            largest = e;
        }
    }

    Some(&largest)
}

fn main() {
    let a = vec![1, 2, 3, 4, 5];
    let result = find_largest(&a);

    match result {
        Some(v) => println!("the largest value {}", v),
        None => println!("given list is empty."),
    }
}
