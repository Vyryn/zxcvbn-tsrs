//! Dictionary words with l33t substitutions, e.g. "p4ssw0rd".

use crate::checker::Context;
use crate::matching::{Match, Password};

/// The l33t table of the options, prepared for matching
#[derive(Debug)]
pub(crate) struct L33tTable {
    #[allow(dead_code)]
    table: Vec<(String, Vec<String>)>,
}

impl L33tTable {
    pub fn new(table: &[(String, Vec<String>)]) -> L33tTable {
        L33tTable {
            table: table.to_vec(),
        }
    }
}

/// Not ported yet: the zxcvbn-ts walk over the word index comes with the word index
pub(crate) fn matches(_password: &Password, _context: &Context) -> Vec<Match> {
    Vec::new()
}
