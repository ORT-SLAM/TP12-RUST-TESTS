pub fn is_palindrome(s: &str) -> Result<bool, String> {
    if s.is_empty() {
        Err(String::from("Chaîne vide"))
    } else {
        Ok(s.chars().rev().eq(s.chars()))
    }
}

#[cfg(test)]
mod tests;
