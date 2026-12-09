/// Deja solo los dígitos ASCII de un texto.
pub fn only_digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

/// Quita los ceros a la izquierda, conservando al menos un dígito.
pub fn without_leading_zeros(digits: &str) -> String {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() && !digits.is_empty() {
        return "0".to_owned();
    }
    trimmed.to_owned()
}
