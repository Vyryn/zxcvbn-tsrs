# Contributing

Questions, bug reports and ideas: [open an issue](https://github.com/Vyryn/zxcvbn-tsrs/issues).
Pull requests are welcome too, an issue first helps for larger changes.

Please don't put a real password in an issue. A made-up one with the same pattern shows the
problem just as well.

## Results

zxcvbn-tsrs gives the same results as zxcvbn-ts, at the commit pinned in
[parity/README.md](parity/README.md). A result that differs from zxcvbn-ts is a bug here; a change
to how passwords are scored belongs in [zxcvbn-ts](https://github.com/zxcvbn-ts/zxcvbn) first, and
is ported once it is there.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace             # includes the parity test against the zxcvbn-ts fixtures
```

A change to matching or scoring should also pass the deep parity check, about a minute (it needs the
zxcvbn-ts checkout, see [parity/README.md](parity/README.md)):

```sh
parity/deep.sh quick
```

The language data is generated from zxcvbn-ts with `scripts/generate-language-data.sh`, don't edit
the generated files by hand.

## Releases

Bumping the version of a crate on master releases it: after CI passes, the publish workflow
publishes the crates whose version isn't on crates.io yet, the core first and at most 3 per run.
Run the workflow by hand on master (Actions, publish, `max`) to publish the rest. Bump the core and
the language crates together, and add the changes to CHANGELOG.md.
