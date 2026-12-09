//! A password checker built from [`Options`], the `ZxcvbnFactory` of zxcvbn-ts.

use std::time::Duration;

use crate::entropy::Entropy;
use crate::feedback;
use crate::matchers::dictionary::{Dictionaries, UserInputs};
use crate::matchers::l33t::{L33tTable, Trie};
use crate::matchers::spatial::Graph;
use crate::matching::{omnimatch, Password};
use crate::options::Options;
use crate::scoring;
use crate::time_estimates::{guesses_to_score, CrackTimes};

/// Checks passwords with a set of [`Options`].
///
/// Building one prepares the dictionaries, which takes a moment for large ones: build it once
/// and reuse it.
#[derive(Debug)]
pub struct Zxcvbn {
    pub(crate) options: Options,
    pub(crate) dictionaries: Dictionaries,
    pub(crate) graphs: Vec<Graph>,
    pub(crate) l33t_table: L33tTable,
    // the l33t table as a trie, only for the Levenshtein option
    pub(crate) l33t_trie: Trie,
    pub(crate) reference_year: i32,
}

/// What the matchers of one check use
pub(crate) struct Context<'a> {
    pub zxcvbn: &'a Zxcvbn,
    pub user_inputs: &'a UserInputs,
}

impl Zxcvbn {
    /// A checker with the given options
    pub fn new(options: Options) -> Zxcvbn {
        Zxcvbn {
            dictionaries: Dictionaries::new(&options.dictionaries),
            graphs: options
                .graphs
                .iter()
                .map(|(name, graph)| Graph::new(name, graph))
                .collect(),
            l33t_table: L33tTable::new(&options.l33t_table),
            l33t_trie: if options.use_levenshtein_distance {
                Trie::new(&options.l33t_table)
            } else {
                Trie::default()
            },
            reference_year: options.reference_year.unwrap_or_else(current_year),
            options,
        }
    }

    /// The options of the checker
    pub fn options(&self) -> &Options {
        &self.options
    }

    /// Estimates the strength of a password.
    ///
    /// `user_inputs` are words the password shouldn't contain, e.g. the user name, email address
    /// or the name of the site.
    pub fn check(&self, password: &str, user_inputs: &[&str]) -> Entropy {
        let (result, calc_time) = time_scoped(|| {
            let checked = truncate(password, self.options.max_length);
            let password = Password::new(&checked);
            let user_inputs = UserInputs::new(user_inputs);
            let context = Context {
                zxcvbn: self,
                user_inputs: &user_inputs,
            };
            let matches = omnimatch(&password, &context);
            let result = scoring::most_guessable_match_sequence(self, &password, matches, false);
            (checked, result)
        });
        let (checked, result) = result;
        let values = &self.options.time_estimation_values;
        let score = guesses_to_score(result.guesses, values);
        Entropy {
            feedback: feedback::get_feedback(&self.options.matchers, score, &result.sequence),
            password: checked,
            guesses: result.guesses,
            guesses_log10: result.guesses_log10,
            crack_times: CrackTimes::with_values(result.guesses, values),
            score,
            sequence: result.sequence,
            calc_time,
        }
    }
}

/// The first `max_length` UTF-16 code units of the password, like zxcvbn-ts. A character that
/// doesn't fit whole, e.g. an emoji, is dropped.
fn truncate(password: &str, max_length: usize) -> String {
    let mut units = 0;
    password
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= max_length
        })
        .collect()
}

impl Zxcvbn {
    /// The matches of the matching step, before the search. For the parity tests.
    #[doc(hidden)]
    pub fn omnimatch(&self, password: &str, user_inputs: &[&str]) -> Vec<crate::Match> {
        let checked = truncate(password, self.options.max_length);
        let password = Password::new(&checked);
        let user_inputs = UserInputs::new(user_inputs);
        let context = Context {
            zxcvbn: self,
            user_inputs: &user_inputs,
        };
        omnimatch(&password, &context)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn current_year() -> i32 {
    time::OffsetDateTime::now_utc().year()
}

#[cfg(all(target_arch = "wasm32", not(feature = "custom_wasm_env")))]
fn current_year() -> i32 {
    web_sys::js_sys::Date::new_0()
        .get_full_year()
        .try_into()
        .unwrap()
}

#[cfg(all(target_arch = "wasm32", feature = "custom_wasm_env"))]
fn current_year() -> i32 {
    #[link(wasm_import_module = "zxcvbn")]
    extern "C" {
        fn unix_time_milliseconds_imported() -> u64;
    }
    let unix_millis = unsafe { unix_time_milliseconds_imported() };
    (time::OffsetDateTime::UNIX_EPOCH + Duration::from_millis(unix_millis)).year()
}

#[cfg(not(target_arch = "wasm32"))]
fn time_scoped<F, R>(f: F) -> (R, Duration)
where
    F: FnOnce() -> R,
{
    let start_time = std::time::Instant::now();
    let result = f();
    (result, start_time.elapsed())
}

#[cfg(all(target_arch = "wasm32", not(feature = "custom_wasm_env")))]
fn time_scoped<F, R>(f: F) -> (R, Duration)
where
    F: FnOnce() -> R,
{
    use wasm_bindgen::prelude::wasm_bindgen;

    #[wasm_bindgen]
    extern "C" {
        // the global performance, of a window or a worker
        #[wasm_bindgen(thread_local_v2, js_name = performance)]
        static PERFORMANCE: web_sys::Performance;
    }

    let now = || PERFORMANCE.with(web_sys::Performance::now);
    let start_time = now();
    let result = f();
    let calc_time = Duration::from_secs_f64((now() - start_time) / 1000.0);
    (result, calc_time)
}

#[cfg(all(target_arch = "wasm32", feature = "custom_wasm_env"))]
fn time_scoped<F, R>(f: F) -> (R, Duration)
where
    F: FnOnce() -> R,
{
    #[link(wasm_import_module = "zxcvbn")]
    extern "C" {
        fn unix_time_milliseconds_imported() -> u64;
    }
    let start_time = unsafe { unix_time_milliseconds_imported() };
    let result = f();
    let end_time = unsafe { unix_time_milliseconds_imported() };
    (result, Duration::from_millis(end_time - start_time))
}
