//! Regular expressions: recent years.

use crate::checker::{Context, Zxcvbn};
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matchers::date::MIN_YEAR_SPACE;
use crate::matching::patterns::RegexPattern;
use crate::matching::{Match, MatchPattern, Password};

/// `/19\d\d|20\d\d/g`: the years from 1900 to 2099, without overlaps
pub(crate) fn matches(password: &Password, _context: &Context) -> Vec<Match> {
    let chars = &password.chars;
    let mut matches = Vec::new();
    let mut i = 0;
    while i + 4 <= chars.len() {
        let year = &chars[i..i + 4];
        let century = matches!((year[0], year[1]), ('1', '9') | ('2', '0'));
        if century && year[2].is_ascii_digit() && year[3].is_ascii_digit() {
            let token: String = year.iter().collect();
            let pattern = RegexPattern {
                regex_name: "recentYear".to_string(),
                regex_match: vec![token],
            };
            matches.push(Match::new(password, i, i + 3, MatchPattern::Regex(pattern)));
            i += 4;
        } else {
            i += 1;
        }
    }
    matches
}

pub(crate) fn guesses(zxcvbn: &Zxcvbn, pattern: &RegexPattern) -> f64 {
    match pattern.regex_name.as_str() {
        "recentYear" => {
            // the distance of the year from the reference year, at least MIN_YEAR_SPACE
            let year: i32 = pattern.regex_match[0].parse().unwrap_or(0);
            (year - zxcvbn.reference_year).abs().max(MIN_YEAR_SPACE) as f64
        }
        _ => 0.0,
    }
}

pub(crate) fn feedback(pattern: &RegexPattern) -> Feedback {
    if pattern.regex_name == "recentYear" {
        Feedback::new(
            Some(Warning::RecentYears),
            vec![Suggestion::RecentYears, Suggestion::AssociatedYears],
        )
    } else {
        Feedback::default()
    }
}
