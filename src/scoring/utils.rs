//! The arithmetic of the guess estimates, in f64 like zxcvbn-ts.

/// The binomial coefficient, computed the way zxcvbn-ts does so the rounding is the same
pub(crate) fn n_ck(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    if k == 0 {
        return 1.0;
    }
    let mut count = n as f64;
    let mut co_eff = 1.0;
    for i in 1..=k {
        co_eff *= count;
        co_eff /= i as f64;
        count -= 1.0;
    }
    co_eff
}

/// n!, infinite past what an f64 holds
pub(crate) fn factorial(n: usize) -> f64 {
    (1..=n).fold(1.0, |product, i| product * i as f64)
}

/// The base 10 logarithm, 0 for 0 like zxcvbn-ts
pub(crate) fn log10(n: f64) -> f64 {
    if n == 0.0 {
        return 0.0;
    }
    n.ln() / std::f64::consts::LN_10
}

/// The lowercase form zxcvbn-ts compares with dictionary words.
///
/// It doesn't change the number of characters: 'İ' (U+0130), the only character whose lowercase
/// form is longer, becomes 'i' like the dictionaries spell it.
pub(crate) fn to_lower_case(text: &str) -> String {
    text.replace('\u{130}', "i").to_lowercase()
}

/// The JavaScript `toLowerCase`, for the places zxcvbn-ts doesn't map 'İ'
pub(crate) fn js_to_lower_case(text: &str) -> String {
    text.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_n_ck() {
        for &(n, k, result) in &[
            (0, 0, 1.0),
            (1, 0, 1.0),
            (5, 0, 1.0),
            (0, 1, 0.0),
            (0, 5, 0.0),
            (2, 1, 2.0),
            (4, 2, 6.0),
            (33, 7, 4272048.0),
        ] {
            assert_eq!(n_ck(n, k), result);
        }
        // symmetric
        assert_eq!(n_ck(30, 8), n_ck(30, 22));
    }

    #[test]
    fn test_factorial() {
        assert_eq!(factorial(0), 1.0);
        assert_eq!(factorial(1), 1.0);
        assert_eq!(factorial(5), 120.0);
        assert_eq!(factorial(21), 51090942171709440000.0);
        assert!(factorial(200).is_infinite());
    }

    #[test]
    fn test_log10() {
        assert_eq!(log10(0.0), 0.0);
        assert_eq!(log10(1.0), 0.0);
        assert!((log10(1000.0) - 3.0).abs() < 1e-12);
    }

    #[test]
    fn test_to_lower_case_keeps_the_length() {
        let text = "\u{130}STANBUL \u{3a3}\u{38a}\u{3a3}\u{3a5}\u{3a6}\u{39f}\u{3a3}";
        assert_eq!(to_lower_case(text).chars().count(), text.chars().count());
        assert_eq!(to_lower_case("\u{130}stanbul"), "istanbul");
    }
}
