# Parity with zxcvbn-ts

zxcvbn-tsrs aims to give the same results as zxcvbn-ts. The reference is pinned to one commit of
https://github.com/zxcvbn-ts/zxcvbn:

```
c3a1dd882769516aa60b578636b93d05af878e00
```

The fixtures in `fixtures/` hold the output of that commit for a corpus of passwords. The parity test
(`tests/parity.rs`) checks this crate against them.

## Regenerating the fixtures

1. Check out the reference commit into `zxcvbn/` at the root of this repository (it is ignored by git),
   or point `ZXCVBN_TS_DIR` at a checkout elsewhere.
2. Install its dependencies inside the checkout:
   `COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack yarn install --frozen-lockfile --ignore-engines`
   (`--ignore-engines` because newer Node versions fail the engine check of some dependencies).
3. Run `parity/generate.sh`, and `scripts/generate-language-data.sh` for the language data.

Moving to a newer zxcvbn-ts commit means updating the hash above, regenerating the fixtures and
porting the changes until the parity test passes again.

## Layout

The checks are the `zxcvbn-tsrs-parity` crate of the workspace (not published):

- `src/lib.rs`: the options of each config and the comparison of a zxcvbn-ts result with this crate:
  guesses, score, the checked password, the feedback and crack time texts, the match sequence and, for
  some cases, every match of the matching step, field by field.
- `tests/fixtures.rs`: the test against `fixtures/`, it runs with `cargo test`.
- `src/bin/parity-check.rs` and `src/bin/parity-merge.rs`: the deep check, below.

On the zxcvbn-ts side, `configs.ts` holds the same options, `run-case.ts` writes one result,
`corpus.ts` builds the corpus of the fixtures and `stream.ts` the large corpora.

## The deep check

The fixtures are a few thousand cases. The deep check runs far more without storing them:
`stream.ts` writes the results of zxcvbn-ts to a pipe and `parity-check` checks each one as it
arrives, in parallel shards.

```sh
parity/deep.sh quick   # about a minute: English with every option set, samples of other languages
parity/deep.sh full    # every word of every language, with and without Levenshtein, and more
```

A plan (`plans/*.txt`) lists a config and a corpus per line, and how often to also compare every
match of the matching step. The configs are those of the fixtures, plus `lang:<code>` (the common data
with one language and its translations, so the feedback and crack time texts are compared in that
language) and `lang-lev:<code>` (the same with Levenshtein). The corpora:

| Corpus | Cases |
| --- | --- |
| `fixtures` | the corpus of the fixtures |
| `words:<code>` | every word of every dictionary of the language, each once |
| `mutations:<code>:<k>` | `k` mutations of every word: capitalization, l33t, reversal, years, typos, repeats, ... |
| `combos:<code>:<count>` | passphrases of words of the language, with separators or camelCase |
| `user-inputs:<code>:<count>` | passwords made from user inputs (names, email addresses), with the inputs |
| `fuzz:<count>` | random strings over many scripts, emoji, combining marks and whitespace |

Each corpus is deterministic. The results go to `parity/deep-out/` (ignored by git): `summary.txt`,
a report per shard, and in `failures/` every failing case as zxcvbn-ts gave it, to check again
(`target/release/parity-check < file`) or to add to the fixtures. `JOBS`, `SHARDS`,
`OUT` and `ZXCVBN_TS_DIR` change where and how it runs.
