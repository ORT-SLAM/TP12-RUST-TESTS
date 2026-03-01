use super::*;

#[test]
fn palindrome_simple() {
    assert_eq!(is_palindrome("kayak"), Ok(true));
}

#[test]
fn palindrome_un_caractere() {
    assert_eq!(is_palindrome("a"), Ok(true));
}

#[test]
fn pas_palindrome() {
    assert_eq!(is_palindrome("hello"), Ok(false));
}

#[test]
fn palindrome_vide_retourne_erreur() {
    assert!(is_palindrome("").is_err());
}

#[test]
fn palindrome_avec_accents() {
    assert_eq!(is_palindrome("été"), Ok(true));
}
