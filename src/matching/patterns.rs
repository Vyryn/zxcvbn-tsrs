//! The patterns a match can be, with the details each matcher found.

/// The pattern of a match and the details of what was matched
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(tag = "pattern", rename_all = "camelCase"))]
#[non_exhaustive]
pub enum MatchPattern {
    /// A word of a dictionary, maybe reversed or with l33t substitutions
    Dictionary(DictionaryPattern),
    /// Keys next to each other on a keyboard
    Spatial(SpatialPattern),
    /// A repeated string, e.g. "abcabc"
    Repeat(RepeatPattern),
    /// Characters with the same distance between them, e.g. "abcd" or "9753"
    Sequence(SequencePattern),
    /// One of the regular expressions, e.g. a recent year
    Regex(RegexPattern),
    /// A date, e.g. "1.1.1991"
    Date(DatePattern),
    /// A separator character used several times, e.g. the "-" of "one-two-three"
    Separator,
    /// Words of the same word list, e.g. "oneTwoThree"
    WordSequence(WordSequencePattern),
    /// Characters no other pattern explains
    #[default]
    #[cfg_attr(feature = "ser", serde(rename = "bruteforce"))]
    BruteForce,
}

impl MatchPattern {
    /// The name of the pattern, as zxcvbn-ts calls it
    pub fn name(&self) -> &'static str {
        match self {
            MatchPattern::Dictionary(_) => "dictionary",
            MatchPattern::Spatial(_) => "spatial",
            MatchPattern::Repeat(_) => "repeat",
            MatchPattern::Sequence(_) => "sequence",
            MatchPattern::Regex(_) => "regex",
            MatchPattern::Date(_) => "date",
            MatchPattern::Separator => "separator",
            MatchPattern::WordSequence(_) => "wordSequence",
            MatchPattern::BruteForce => "bruteforce",
        }
    }
}

/// A l33t substitution: `substitution` was used for `letter`, e.g. "4" for "a"
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
pub struct L33tSubstitution {
    /// The letter of the dictionary word
    pub letter: String,
    /// What the password has instead of it
    pub substitution: String,
}

/// A word of a dictionary
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct DictionaryPattern {
    /// The word of the dictionary
    pub matched_word: String,
    /// The rank of the word in the dictionary, from 1 for the most common word
    pub rank: usize,
    /// The name of the dictionary, e.g. "passwords-common" or "userInputs"
    pub dictionary_name: String,
    /// The word is reversed in the password
    pub reversed: bool,
    /// The word is in the password with l33t substitutions
    pub l33t: bool,
    /// The l33t substitutions, each once
    pub subs: Vec<L33tSubstitution>,
    /// The l33t substitutions for display, e.g. "4 -> a, 3 -> e"
    pub sub_display: Option<String>,
    /// The guesses for the word itself, its rank
    pub base_guesses: f64,
    /// How many ways the word can be capitalized like it is
    pub uppercase_variations: f64,
    /// How many ways the word can have l33t substitutions like it has
    pub l33t_variations: f64,
    /// With the Levenshtein option: how many edits the password is from the word
    pub levenshtein_distance: Option<usize>,
    /// With the Levenshtein option: the word the password is close to
    pub levenshtein_distance_entry: Option<String>,
}

/// Keys next to each other on a keyboard
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct SpatialPattern {
    /// The name of the keyboard layout, e.g. "qwerty"
    pub graph: String,
    /// How many times the direction changes
    pub turns: usize,
    /// How many keys are typed with shift
    pub shifted_count: usize,
}

/// A repeated string
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct RepeatPattern {
    /// The string that is repeated
    pub base_token: String,
    /// The guesses for the repeated string
    pub base_guesses: f64,
    /// How many times it is repeated
    pub repeat_count: usize,
}

/// Characters with the same distance between them
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct SequencePattern {
    /// "lower", "upper", "digits" or "unicode"
    pub sequence_name: String,
    /// The size of the alphabet of the sequence
    pub sequence_space: u32,
    /// The characters go up, e.g. "abc" and not "cba"
    pub ascending: bool,
}

/// One of the regular expressions
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct RegexPattern {
    /// The name of the regular expression, e.g. "recentYear"
    pub regex_name: String,
    /// The match and its capture groups
    pub regex_match: Vec<String>,
}

/// A date
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct DatePattern {
    /// The character between the numbers, empty for none
    pub separator: String,
    /// The year
    pub year: i32,
    /// The month
    pub month: u8,
    /// The day
    pub day: u8,
}

/// Words of the same word list
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ser", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "ser", serde(rename_all = "camelCase"))]
pub struct WordSequencePattern {
    /// The words, as in the word list
    pub words: Vec<String>,
    /// How many words there are
    pub word_count: usize,
    /// The word list most of the words are from
    pub dictionary_name: String,
    /// The words come in the order of the list
    pub ascending: bool,
    /// The text between each pair of words: separators, an uppercase letter or nothing
    pub separators: Vec<String>,
}
