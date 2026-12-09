//! The matchers: for each pattern, how it is found, how many guesses it takes and the feedback
//! for it. Ported from the matchers of zxcvbn-ts.

pub(crate) mod date;
pub(crate) mod dictionary;
pub(crate) mod l33t;
pub(crate) mod regex;
pub(crate) mod repeat;
pub(crate) mod reverse;
pub(crate) mod separator;
pub(crate) mod sequence;
pub(crate) mod spatial;
pub(crate) mod word_sequence;
