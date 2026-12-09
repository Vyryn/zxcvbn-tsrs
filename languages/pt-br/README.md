# zxcvbn-tsrs-lang-pt-br

The Brazilian portuguese dictionaries and translations of [zxcvbn-ts](https://github.com/zxcvbn-ts/zxcvbn) for
[zxcvbn-tsrs](https://crates.io/crates/zxcvbn-tsrs).

```rust
use zxcvbn_tsrs::{Options, Zxcvbn};

let zxcvbn = Zxcvbn::new(Options::common().with_dictionaries(zxcvbn_tsrs_lang_pt_br::dictionaries()));
let entropy = zxcvbn.check("password", &[]);
let translations = zxcvbn_tsrs_lang_pt_br::translations();
if let Some(warning) = entropy.feedback().warning() {
    println!("{}", translations.warning(warning));
}
```

The data is generated from the `@zxcvbn-ts/language-pt-br` package (MIT), see
`data/NOTICE.md` for the sources of the word lists where it has one.
