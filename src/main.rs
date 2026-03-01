use tp12::{is_palindrome, factorial};

fn main() {
    let word = "kayak";
    match is_palindrome(word) {
        Ok(true) => println!("{word} est un palindrome"),
        Ok(false) => println!("{word} n'est pas un palindrome"),
        Err(e) => println!("Erreur : {e}"),
    }

    println!("5! = {}", factorial(5));
}
