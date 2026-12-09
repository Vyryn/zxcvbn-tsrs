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
