//! Dates, e.g. "1.1.1991" or "19910101".

use crate::checker::{Context, Zxcvbn};
use crate::feedback::{Feedback, Suggestion, Warning};
use crate::matching::patterns::DatePattern;
use crate::matching::{Match, MatchPattern, Password};

pub(crate) const DATE_MIN_YEAR: u32 = 1000;
pub(crate) const DATE_MAX_YEAR: u32 = 2099;
pub(crate) const MIN_YEAR_SPACE: i32 = 21;

/// The ways to split a date without separators of each length into three numbers: the start
/// of the second and of the third
fn date_splits(length: usize) -> &'static [(usize, usize)] {
    match length {
        // 1 1 91, 91 1 1
        4 => &[(1, 2), (2, 3)],
        // 1 11 91, 11 1 91, 91 11 1
        5 => &[(1, 3), (2, 3), (2, 4)],
        // 1 1 1991, 11 11 91, 1991 1 1
        6 => &[(1, 2), (2, 4), (4, 5)],
        // 1 11 1991, 11 1 1991, 1991 1 11, 1991 11 1
        7 => &[(1, 3), (2, 3), (4, 5), (4, 6)],
        // 11 11 1991, 1991 11 11
        8 => &[(2, 4), (4, 6)],
        _ => &[],
    }
}

struct Dmy {
    year: u32,
    month: u32,
    day: u32,
}

/// A "date" is any 3-tuple that starts or ends with a 2- or 4-digit year, with 2 or 0
/// separator characters (1.1.91 or 1191), maybe zero-padded (01-01-91 vs 1-1-91), a month
/// between 1 and 12 and a day between 1 and 31.
///
/// This isn't true date parsing: "feb 31st" is allowed and leap years aren't checked.
/// Every substring of the password is tried, which finds every possible date. Then the dates
/// inside other dates are dropped to reduce noise.
pub(crate) fn matches(password: &Password, context: &Context) -> Vec<Match> {
    let mut matches = without_separator(password, context.zxcvbn.reference_year);
    matches.extend(with_separator(password));
    filter_noise(matches)
}

fn is_digits(chars: &[char]) -> bool {
    chars.iter().all(|c| c.is_ascii_digit())
}

fn parse(chars: &[char]) -> u32 {
    chars
        .iter()
        .fold(0, |n, c| n * 10 + c.to_digit(10).unwrap())
}

/// Like `Math.abs(password.length - n)` of zxcvbn-ts, the last start it tries
fn last_start(length: usize, n: usize) -> usize {
    length.abs_diff(n)
}

fn without_separator(password: &Password, reference_year: i32) -> Vec<Match> {
    let mut matches = Vec::new();
    let chars = &password.chars;
    let length = chars.len();
    let metric = |dmy: &Dmy| (dmy.year as i32 - reference_year).abs();
    // dates without separators are between length 4 '1191' and 8 '11111991'
    for i in 0..=last_start(length, 4) {
        for j in i + 3..=i + 7 {
            if j >= length {
                break;
            }
            let token = &chars[i..=j];
            if !is_digits(token) {
                continue;
            }
            let candidates: Vec<Dmy> = date_splits(token.len())
                .iter()
                .filter_map(|&(k, l)| {
                    map_integers_to_dmy([
                        parse(&token[..k]),
                        parse(&token[k..l]),
                        parse(&token[l..]),
                    ])
                })
                .collect();
            // of the ways to read the same digits, take the one with the year closest to the
            // reference year, it takes the fewest guesses: '111504' is 11-15-04, not 1-1-1504
            let mut best: Option<&Dmy> = None;
            for candidate in &candidates {
                if best.is_none_or(|b| metric(candidate) < metric(b)) {
                    best = Some(candidate);
                }
            }
            if let Some(best) = best {
                matches.push(date_match(password, i, j, String::new(), best));
            }
        }
    }
    matches
}

fn is_separator(c: char) -> bool {
    // the \s of JavaScript, and /\_.-
    matches!(c, '/' | '\\' | '_' | '.' | '-') || is_js_whitespace(c)
}

/// The `\s` of JavaScript: White_Space without U+0085, plus U+FEFF
pub(crate) fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `^(\d{1,4})([\s/\\_.-])(\d{1,2})\2(\d{1,4})$`: the three numbers and the separator
fn split_with_separator(token: &[char]) -> Option<(u32, char, u32, u32)> {
    let first = token.iter().take_while(|c| c.is_ascii_digit()).count();
    // the first number can't be followed by a digit, so its length is fixed
    if !(1..=4).contains(&first) {
        return None;
    }
    let separator = *token.get(first)?;
    if !is_separator(separator) {
        return None;
    }
    let rest = &token[first + 1..];
    let second = rest.iter().take_while(|c| c.is_ascii_digit()).count();
    if !(1..=2).contains(&second) || rest.get(second) != Some(&separator) {
        return None;
    }
    let third = &rest[second + 1..];
    if !(1..=4).contains(&third.len()) || !is_digits(third) {
        return None;
    }
    Some((
        parse(&token[..first]),
        separator,
        parse(&rest[..second]),
        parse(third),
    ))
}

fn with_separator(password: &Password) -> Vec<Match> {
    let mut matches = Vec::new();
    let chars = &password.chars;
    let length = chars.len();
    // dates with separators are between length 6 '1/1/91' and 10 '11/11/1991'
    for i in 0..=last_start(length, 6) {
        for j in i + 5..=i + 9 {
            if j >= length {
                break;
            }
            if let Some((first, separator, second, third)) = split_with_separator(&chars[i..=j]) {
                if let Some(dmy) = map_integers_to_dmy([first, second, third]) {
                    matches.push(date_match(password, i, j, separator.to_string(), &dmy));
                }
            }
        }
    }
    matches
}

fn date_match(password: &Password, i: usize, j: usize, separator: String, dmy: &Dmy) -> Match {
    let pattern = DatePattern {
        separator,
        year: dmy.year as i32,
        month: dmy.month as u8,
        day: dmy.day as u8,
    };
    Match::new(password, i, j, MatchPattern::Date(pattern))
}

/// '2015_06_04' also contains 15_06_04, 5_06_04 and more: keep the matches that aren't inside
/// an earlier, longer one
fn filter_noise(mut matches: Vec<Match>) -> Vec<Match> {
    crate::sort::sort_by(&mut matches, |a, b| a.i.cmp(&b.i).then(b.j.cmp(&a.j)));
    let mut result = Vec::new();
    let mut max_j: Option<usize> = None;
    for m in matches {
        if max_j.is_none_or(|max_j| m.j > max_j) {
            max_j = Some(m.j);
            result.push(m);
        }
    }
    result
}

/// Given a 3-tuple, discard it if:
///   the middle is over 31 (years are never in the middle) or zero
///   any is over the max year, or over two digits but under the min year
///   two are over 31, the max day
///   two are zero
///   all are over 12, the max month
fn map_integers_to_dmy(integers: [u32; 3]) -> Option<Dmy> {
    if integers[1] > 31 || integers[1] == 0 {
        return None;
    }
    let mut over_12 = 0;
    let mut over_31 = 0;
    let mut under_1 = 0;
    for &int in &integers {
        if (int > 99 && int < DATE_MIN_YEAR) || int > DATE_MAX_YEAR {
            return None;
        }
        if int > 31 {
            over_31 += 1;
        }
        if int > 12 {
            over_12 += 1;
        }
        if int == 0 {
            under_1 += 1;
        }
    }
    if over_31 >= 2 || over_12 == 3 || under_1 >= 2 {
        return None;
    }
    day_month(integers)
}

fn day_month(integers: [u32; 3]) -> Option<Dmy> {
    // year last, then year first
    let splits = [
        (integers[2], [integers[0], integers[1]]),
        (integers[0], [integers[1], integers[2]]),
    ];
    // a four digit year first: yyyy + daymonth or daymonth + yyyy
    for &(year, rest) in &splits {
        if (DATE_MIN_YEAR..=DATE_MAX_YEAR).contains(&year) {
            // with a four-digit year, the rest must be a day and month
            return map_integers_to_day_month(rest).map(|(day, month)| Dmy { year, month, day });
        }
    }
    // a two digit year is the most flexible, try a day and month in the rest
    for &(year, rest) in &splits {
        if let Some((day, month)) = map_integers_to_day_month(rest) {
            return Some(Dmy {
                year: two_to_four_digit_year(year),
                month,
                day,
            });
        }
    }
    None
}

fn map_integers_to_day_month(integers: [u32; 2]) -> Option<(u32, u32)> {
    for (day, month) in [(integers[0], integers[1]), (integers[1], integers[0])] {
        if (1..=31).contains(&day) && (1..=12).contains(&month) {
            return Some((day, month));
        }
    }
    None
}

fn two_to_four_digit_year(year: u32) -> u32 {
    if year > 50 {
        // 87 -> 1987
        year + 1900
    } else {
        // 15 -> 2015
        year + 2000
    }
}

pub(crate) fn guesses(zxcvbn: &Zxcvbn, pattern: &DatePattern) -> f64 {
    // the distance of the year from the reference year, times the days of a year
    let year_space = (pattern.year - zxcvbn.reference_year)
        .abs()
        .max(MIN_YEAR_SPACE);
    let mut guesses = year_space as f64 * 365.0;
    // a factor of 4 for the separator, one of about 4 choices
    if !pattern.separator.is_empty() {
        guesses *= 4.0;
    }
    guesses
}

pub(crate) fn feedback() -> Feedback {
    Feedback::new(Some(Warning::Dates), vec![Suggestion::Dates])
}
