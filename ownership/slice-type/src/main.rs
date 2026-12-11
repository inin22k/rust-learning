// fn main() {
//     let s = String::from("h  ello");

//     let len = first_word(&s);

//     println!("{s} - {len}");
// }

// fn first_word(s: &String) -> usize {
//     let bytes = s.as_bytes();

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return i;
//         }
//     }

//     s.len()
// }

/*String Slices  字符串切片 */
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);

    // s.clear();

    println!("the first word is: {word}");
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}