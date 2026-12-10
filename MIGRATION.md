# Migrating from zxcvbn 3.x

zxcvbn-tsrs follows zxcvbn-ts instead of the original zxcvbn, so the same password can get different
guesses, scores and feedback: there are new matchers (separators, word sequences, Levenshtein), new
dictionaries (diceware words, word sequence lists) and a different search for the best matches. The
API changed with it.

## Cargo.toml

```toml
[dependencies]
zxcvbn-tsrs = "0.2"
```

```rust,ignore
use zxcvbn_tsrs::zxcvbn;
```

The `ser` feature is the same. The Rust version needed is 1.88.

## Checking a password

`zxcvbn(password, user_inputs)` works as before. To check many passwords with other options, build a
`Zxcvbn` with `Options` once and call `check` on it.

## Entropy

| 3.x | zxcvbn-tsrs |
| --- | --- |
| `guesses() -> u64`, saturating at `u64::MAX` | `guesses() -> f64` |
| `feedback() -> Option<&Feedback>`, `None` for a strong password | `feedback() -> &Feedback`, with no warning or suggestion for a strong password |
| `calculation_time()` | `calc_time()` |
| `crack_times() -> CrackTimes` | `crack_times() -> &CrackTimes` |
| | `password()`: the password that was checked, cut at `max_length` |

An empty password used to have no feedback, it now gets the suggestions `UseWords` and `NoNeed`, like
zxcvbn-ts.

## Crack times

| 3.x | zxcvbn-tsrs |
| --- | --- |
| `online_throttling_100_per_hour()` | `online_throttling_x_per_hour()` |
| `online_no_throttling_10_per_second()` | `online_no_throttling_x_per_second()` |
| `offline_slow_hashing_1e4_per_second()` | `offline_slow_hashing_x_per_second()` |
| `offline_fast_hashing_1e10_per_second()` | `offline_fast_hashing_x_per_second()` |
| `CrackTimeSeconds` (`Integer` or `Float`) | `CrackTime`: `seconds() -> f64`, plus `base()` and `display()` for the text |

The rates are options now (`Options::time_estimation_values`), the defaults are those of 3.x. A
`CrackTime` displays as English text ("3 hours"), `display_with` gives it in another language.

## Feedback

The warnings and suggestions are named after their keys in zxcvbn-ts:

| 3.x warning | zxcvbn-tsrs |
| --- | --- |
| `StraightRowsOfKeysAreEasyToGuess` | `StraightRow` |
| `ShortKeyboardPatternsAreEasyToGuess` | `KeyPattern` |
| `RepeatsLikeAaaAreEasyToGuess` | `SimpleRepeat` |
| `RepeatsLikeAbcAbcAreOnlySlightlyHarderToGuess` | `ExtendedRepeat` |
| `SequencesLikeAbcAreEasyToGuess` | `Sequences` |
| `RecentYearsAreEasyToGuess` | `RecentYears` |
| `DatesAreOftenEasyToGuess` | `Dates` |
| `ThisIsATop10Password` | `TopTen` |
| `ThisIsATop100Password` | `TopHundred` |
| `ThisIsACommonPassword` | `Common` |
| `ThisIsSimilarToACommonlyUsedPassword` | `SimilarToCommon` |
| `AWordByItselfIsEasyToGuess` | `WordByItself` |
| `NamesAndSurnamesByThemselvesAreEasyToGuess` | `NamesByThemselves` |
| `CommonNamesAndSurnamesAreEasyToGuess` | `CommonNames` |
| | `UserInputs`, `Pwned` |

| 3.x suggestion | zxcvbn-tsrs |
| --- | --- |
| `UseAFewWordsAvoidCommonPhrases` | `UseWords` |
| `NoNeedForSymbolsDigitsOrUppercaseLetters` | `NoNeed` |
| `AddAnotherWordOrTwo` | `AnotherWord` |
| `CapitalizationDoesntHelpVeryMuch` | `Capitalization` |
| `AllUppercaseIsAlmostAsEasyToGuessAsAllLowercase` | `AllUppercase` |
| `ReversedWordsArentMuchHarderToGuess` | `ReverseWords` |
| `PredictableSubstitutionsDontHelpVeryMuch` | `L33t` |
| `UseALongerKeyboardPatternWithMoreTurns` | `LongerKeyboardPattern` |
| `AvoidRepeatedWordsAndCharacters` | `Repeated` |
| `AvoidSequences` | `Sequences` |
| `AvoidRecentYears` | `RecentYears` |
| `AvoidYearsThatAreAssociatedWithYou` | `AssociatedYears` |
| `AvoidDatesAndYearsThatAreAssociatedWithYou` | `Dates` |
| | `Pwned` |

They still display as English text, which is now the text of zxcvbn-ts. For other languages see the
README.

## Matches

`Match` keeps `i`, `j`, `token` and `pattern`. `guesses` was an `Option<u64>`, it is an `f64` now (0
until the match is estimated), next to `guesses_log10`. The patterns gained `Separator`,
`WordSequence` and `Custom`, and the details of the others follow zxcvbn-ts:

- `DictionaryPattern`: `dictionary_name` is a `String` (e.g. "passwords-common") instead of a
  `DictionaryType`. The l33t substitutions are `l33t` and `subs`, a list of `L33tSubstitution` (one
  can be several characters, e.g. "|_|" for "u"), instead of a map of characters. The guesses and
  variations are `f64`, and there are Levenshtein fields.
- `RepeatPattern`: `base_matches` is gone, `base_guesses` is `f64`.
- `SequencePattern`: `sequence_space` is `u32`.
- `DatePattern`: `month` and `day` are `u8`.

Serialized with `ser`, a match has the field names of zxcvbn-ts (`camelCase`, `pattern` holding the
name of the pattern).
