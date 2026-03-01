use tp12::{is_palindrome, factorial};

#[test]
fn palindrome_et_factorial_ensemble() {
    // Vérifie que les deux fonctions publiques marchent ensemble
    assert_eq!(is_palindrome("radar"), Ok(true));
    assert_eq!(is_palindrome("rust"), Ok(false));
    assert!(is_palindrome("").is_err());

    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
    assert_eq!(factorial(10), 3628800);
}
