//! Builds one default checker for construction-only instruction profiling.
//! Run `valgrind --tool=callgrind target/release/examples/build_profile` after building it.

use std::hint::black_box;
use zxcvbn_tsrs::{Options, Zxcvbn};

fn main() {
    black_box(Zxcvbn::new(black_box(Options::english())));
}
