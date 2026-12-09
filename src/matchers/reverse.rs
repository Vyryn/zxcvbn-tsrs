//! Reversed dictionary words, e.g. "drowssap".

use crate::checker::Context;
use crate::matchers::dictionary;
use crate::matching::{Match, MatchPattern, Password};

pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let reversed_text: String = password.chars.iter().rev().collect();
    let reversed = Password::new(&reversed_text);
    let last = password.len().saturating_sub(1);
    dictionary::matches(&reversed, context)
        .into_iter()
        .map(|mut m| {
            // map the indices and the token back to the password
            let (i, j) = (last - m.j, last - m.i);
            m.i = i;
            m.j = j;
            m.token = m.token.chars().rev().collect();
            if let MatchPattern::Dictionary(pattern) = &mut m.pattern {
                pattern.reversed = true;
            }
            m
        })
        .collect()
}
