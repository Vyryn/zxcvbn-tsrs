# zxcvbn-tsrs

A Rust port of [zxcvbn-ts](https://github.com/zxcvbn-ts/zxcvbn), the maintained TypeScript rewrite of
Dropbox's zxcvbn password strength estimator. It started as a fork of
[zxcvbn-rs](https://github.com/shssoichiro/zxcvbn-rs) and gives the same results as zxcvbn-ts: the same
guesses, score, feedback and crack times for every password of the parity corpus (see
[parity/README.md](https://github.com/Vyryn/zxcvbn-tsrs/blob/master/parity/README.md)).

zxcvbn estimates how many guesses an attacker needs for a password by finding the patterns in it:
common passwords, words, names, l33t speak, keyboard patterns (`qwertyuiop`), repeats (`aaa`),
sequences (`abcd`), dates, years and word sequences (`oneTwoThree`). It is an alternative to password
composition rules: it accepts strong passwords of any style, rejects weak ones that rules let through
(`P@ssword1`), and gives feedback on how to improve them.

## Installing

```toml
[dependencies]
zxcvbn-tsrs = "0.1"
```

The `ser` feature adds `serde` serialization and deserialization of the results. The language data
other than English is in separate crates, see [Languages](#languages).

## Usage

```rust
use zxcvbn_tsrs::zxcvbn;

let entropy = zxcvbn("correcthorsebatterystaple", &["user@example.com"]);
println!("score {} of 4, 10^{:.1} guesses", entropy.score(), entropy.guesses_log10());
println!("{}", entropy.crack_times().offline_slow_hashing_x_per_second());
if let Some(warning) = entropy.feedback().warning() {
    println!("{warning}");
}
for suggestion in entropy.feedback().suggestions() {
    println!("{suggestion}");
}
```

`zxcvbn()` uses the common and English data. The second argument are user inputs, words the password
shouldn't contain such as the user name or the name of the site.

For other options, build a `Zxcvbn` once and check passwords with it. Building it indexes the
dictionaries, which takes a moment:

```rust
use zxcvbn_tsrs::{Options, Zxcvbn};

let zxcvbn = Zxcvbn::new(
    Options::english()
        .with_dictionary("company", ["acme", "widgets"])
        .use_levenshtein_distance(true)
        .max_length(128),
);
let entropy = zxcvbn.check("4cme-widg3ts", &[]);
```

The options are those of zxcvbn-ts:

| zxcvbn-ts | zxcvbn-tsrs |
| --- | --- |
| `dictionary` | `with_dictionary`, `with_dictionaries`, `without_dictionaries` |
| `graphs` | `with_graph`, `without_graphs` |
| `l33tTable` | `with_l33t_table` |
| `useLevenshteinDistance`, `levenshteinThreshold` | `use_levenshtein_distance`, `levenshtein_threshold` |
| `l33tMaxSubstitutions` | `l33t_max_substitutions` |
| `maxLength` | `max_length` (in UTF-16 code units, like zxcvbn-ts) |
| `timeEstimationValues` | `time_estimation_values` |
| `translations` | a `Translations`, see below |
| `matchers` | `with_matcher`, see [Custom matchers](#custom-matchers) |

`Options::new()` has no dictionaries and no keyboard layouts, like the options of zxcvbn-ts.
`Options::common()` adds the data every language shares (common passwords, diceware words and the
keyboard layouts), `Options::english()` adds English to it.

## Languages

The English feedback is the `Display` of warnings, suggestions and crack times. The other languages of
zxcvbn-ts are crates of their own, `zxcvbn-tsrs-lang-<code>`: `ar`, `cs`, `da-dk`, `de`, `es-es`,
`fa`, `fi`, `fr`, `hr`, `id`, `it`, `ja`, `ko`, `ku`, `nl-be`, `pl`, `pt-br`, `ro`, `ru`, `th`, `tr`
and `zh`. Each has the dictionaries and the translations of its language:

```rust,ignore
use zxcvbn_tsrs::{Options, Zxcvbn};

let zxcvbn = Zxcvbn::new(Options::common().with_dictionaries(zxcvbn_tsrs_lang_de::dictionaries()));
let translations = zxcvbn_tsrs_lang_de::translations();
let entropy = zxcvbn.check("Passwort123", &[]);
if let Some(warning) = entropy.feedback().warning() {
    println!("{}", translations.warning(warning));
}
let time = entropy.crack_times().online_no_throttling_x_per_second();
println!("{}", time.display_with(&translations));
```

Several languages can be combined by adding the dictionaries of each.

## Custom matchers

A `custom::Matcher` finds a pattern of your own and estimates its guesses, like the custom matchers
of zxcvbn-ts. See the documentation of the
[`custom`](https://docs.rs/zxcvbn-tsrs/*/zxcvbn_tsrs/custom/index.html) module.

## Differences from zxcvbn-ts

- The indices of matches (`i`, `j`) count characters (Unicode scalar values), zxcvbn-ts counts UTF-16
  code units. They differ for characters outside the Basic Multilingual Plane, e.g. emoji.
- The `pwned` matcher and asynchronous matchers aren't ported yet.
- A custom matcher can't replace a built-in one by taking its name.
- The guesses are `f64`, like the numbers of JavaScript.

Migrating from the `zxcvbn` crate 3.x: see [MIGRATION.md](https://github.com/Vyryn/zxcvbn-tsrs/blob/master/MIGRATION.md).

## WebAssembly

The crate builds for `wasm32-unknown-unknown`. In a browser or a worker it reads the time from
JavaScript. For another runtime, the `custom_wasm_env` feature imports the time from the host
instead: a function `unix_time_milliseconds_imported() -> u64` in the module `zxcvbn`.

## Contributing

Questions, bugs (security ones too) and ideas go in the
[issues](https://github.com/Vyryn/zxcvbn-tsrs/issues), see
[CONTRIBUTING.md](https://github.com/Vyryn/zxcvbn-tsrs/blob/master/CONTRIBUTING.md).

## License

MIT. The word lists come from zxcvbn-ts: the `NOTICE.md` and `THIRD_PARTY_LICENSES.md` next to them
(in `data/`) name their sources and licenses.
