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

## Performance

Under default settings (common + English data), compared with Dropbox's original zxcvbn (npm
4.4.2, its `dist/zxcvbn.js`), zxcvbn-ts (pinned commit, bundled with esbuild) and the original Rust
crate, `zxcvbn` 3.1.2. The JavaScript runs on Node 24. Medians on an Intel i5-12400, Linux, Rust
1.94:

| | zxcvbn (Dropbox) | zxcvbn-ts | `zxcvbn` 3.1.2 | zxcvbn-tsrs |
|---|---:|---:|---:|---:|
| Check the 1,902 passwords of the parity corpus | 2,494 ms | 201 ms | 211 ms | **45.1 ms** |
| One typical password (`r0sebudmaelstrom11/20/91aaaa`) | 2,004 µs | 201 µs | 349 µs | **36 µs** |
| Worst case: 256 x `!` (a l33t substitution for several letters each) | 154 ms | 8.9 ms | 5.3 ms | **2.3 ms** |
| First result: load the data, build the checker, one check | 43 ms | 119 ms | **10 ms** | 32 ms |

- zxcvbn-tsrs checks passwords 55 to 66 times faster than Dropbox's zxcvbn, 3.8 to 5.6 times faster
  than zxcvbn-ts and 2.3 to 9.7 times faster than `zxcvbn` 3.1.2, depending on the measure.
- Its first result comes about 1.3 times sooner than with Dropbox's zxcvbn and 3.7 times sooner
  than with zxcvbn-ts. `zxcvbn` 3.1.2 starts faster because it loads the word lists of Dropbox's
  zxcvbn, about 94,000 words, against about 237,000 for zxcvbn-ts and zxcvbn-tsrs. The checker is
  built once, then reused for every check.
- The JavaScript implementations run their timed checks after a JIT warm-up. Their first-result
  time includes parsing the bundle, and excludes starting Node.

To reproduce, run `compare/run.sh`. It needs a zxcvbn-ts checkout, see
[parity/README.md](https://github.com/Vyryn/zxcvbn-tsrs/blob/master/parity/README.md), and fetches
Dropbox's zxcvbn with npm.

## Scores compared with Dropbox's zxcvbn and the `zxcvbn` crate

zxcvbn-tsrs gives the same score as zxcvbn-ts for all 1,902 passwords of the parity corpus.
Dropbox's zxcvbn gives the same score for 1,521 of them, a higher one for 350 and a lower one for 31.
`zxcvbn` 3.1.2 gives the same score for 1,518, a higher one for 347 and a lower one for 37. A higher
score than zxcvbn-ts means a weak password can pass as strong. Most of the difference comes from
what zxcvbn-ts added: word sequences (days, months, planets, the NATO alphabet, numbers),
multi-character l33t (`|-|` for h, `|_|` for u, `><` for x), and newer, larger word lists.

| Password | zxcvbn-ts | zxcvbn-tsrs | zxcvbn (Dropbox) | `zxcvbn` 3.1.2 |
|---|---|---|---|---|
| `mondaytuesdaywednesdaythursdayfriday` | 0 (10^2.98) | 0 (10^2.98) | 4 (10^17.31) | 4 (10^17.31) |
| `alpha-bravo-charlie-delta` | 0 (10^2.59) | 0 (10^2.59) | 4 (10^17.73) | 4 (10^17.73) |
| `spring summer autumn winter` | 0 (10^2.59) | 0 (10^2.59) | 4 (10^18.06) | 4 (10^18.06) |
| `jupiter-saturn-uranus-neptune-pluto` | 1 (10^3.58) | 1 (10^3.58) | 4 (10^25.75) | 4 (10^25.75) |
| `fr1day-t\|-\|ur$day` | 0 (10^0.95) | 0 (10^0.95) | 4 (10^13.85) | 4 (10^13.85) |
| `h0t3l-g0\|f-f0><7r0t-ec\|-\|o-d3\|ta` | 1 (10^3.58) | 1 (10^3.58) | 4 (10^29.87) | 4 (10^29.87) |
| `MAXIM1` | 1 (10^4.57) | 1 (10^4.57) | 1 (10^4.36) | 0 (10^0.30) |
| `correcthorsebatterystaple` | 4 (10^13.17) | 4 (10^13.17) | 4 (10^14.44) | 4 (10^14.44) |

Each cell is the score (0 to 4) and the estimated guesses. `compare/run.sh` prints these counts;
`compare/rust/target/release/zxcvbn-compare scores all` and
`node compare/ts/bench.js dropbox compare/dropbox/node_modules/zxcvbn/dist/zxcvbn.js scores` list
every password.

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
