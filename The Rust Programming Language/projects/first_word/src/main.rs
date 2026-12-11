use std::io;

fn main() {
    println!("Input");

    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line!");
    let s = s.trim().to_string();
    let word = first_word(&s);
    println!("The first word of {s} is {word}");
}

fn first_word(s: &String) -> String {
    let mut in_word = false;
    let mut result = String::new();
    for c in s.chars() {
        if c == ' ' {
            if in_word {
                break;
            }
        } else {
            in_word = true;
            result.push(c);
        }
    }
    result
}
