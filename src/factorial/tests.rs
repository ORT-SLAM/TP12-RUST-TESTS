use super::*;

#[test]
fn factorial_zero() {
    assert_eq!(factorial(0), 1);
}

#[test]
fn factorial_cinq() {
    assert_eq!(factorial(5), 120);
}

#[test]
fn factorial_vingt() {
    assert_eq!(factorial(20), 2432902008176640000);
}

#[test]
#[should_panic]
fn factorial_overflow() {
    factorial(21);
}
