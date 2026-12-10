//! The parity checks against zxcvbn-ts: the options of each config and the comparison of a
//! case of zxcvbn-ts with the result of this crate. See parity/README.md.

use serde_json::{Map, Value};
use std::collections::BTreeMap;
use zxcvbn_tsrs::options::{AttackTimes, TimeEstimationValues};
use zxcvbn_tsrs::translations::Translations;
use zxcvbn_tsrs::{languages, Options, Zxcvbn};

type Dictionaries = fn() -> Vec<(String, Vec<&'static str>)>;

/// The data of a language crate
pub fn language(code: &str) -> (Dictionaries, fn() -> Translations) {
    match code {
        "ar" => (
            zxcvbn_tsrs_lang_ar::dictionaries,
            zxcvbn_tsrs_lang_ar::translations,
        ),
        "cs" => (
            zxcvbn_tsrs_lang_cs::dictionaries,
            zxcvbn_tsrs_lang_cs::translations,
        ),
        "da-dk" => (
            zxcvbn_tsrs_lang_da_dk::dictionaries,
            zxcvbn_tsrs_lang_da_dk::translations,
        ),
        "de" => (
            zxcvbn_tsrs_lang_de::dictionaries,
            zxcvbn_tsrs_lang_de::translations,
        ),
        "es-es" => (
            zxcvbn_tsrs_lang_es_es::dictionaries,
            zxcvbn_tsrs_lang_es_es::translations,
        ),
        "fa" => (
            zxcvbn_tsrs_lang_fa::dictionaries,
            zxcvbn_tsrs_lang_fa::translations,
        ),
        "fi" => (
            zxcvbn_tsrs_lang_fi::dictionaries,
            zxcvbn_tsrs_lang_fi::translations,
        ),
        "fr" => (
            zxcvbn_tsrs_lang_fr::dictionaries,
            zxcvbn_tsrs_lang_fr::translations,
        ),
        "hr" => (
            zxcvbn_tsrs_lang_hr::dictionaries,
            zxcvbn_tsrs_lang_hr::translations,
        ),
        "id" => (
            zxcvbn_tsrs_lang_id::dictionaries,
            zxcvbn_tsrs_lang_id::translations,
        ),
        "it" => (
            zxcvbn_tsrs_lang_it::dictionaries,
            zxcvbn_tsrs_lang_it::translations,
        ),
        "ja" => (
            zxcvbn_tsrs_lang_ja::dictionaries,
            zxcvbn_tsrs_lang_ja::translations,
        ),
        "ko" => (
            zxcvbn_tsrs_lang_ko::dictionaries,
            zxcvbn_tsrs_lang_ko::translations,
        ),
        "ku" => (
            zxcvbn_tsrs_lang_ku::dictionaries,
            zxcvbn_tsrs_lang_ku::translations,
        ),
        "nl-be" => (
            zxcvbn_tsrs_lang_nl_be::dictionaries,
            zxcvbn_tsrs_lang_nl_be::translations,
        ),
        "pl" => (
            zxcvbn_tsrs_lang_pl::dictionaries,
            zxcvbn_tsrs_lang_pl::translations,
        ),
        "pt-br" => (
            zxcvbn_tsrs_lang_pt_br::dictionaries,
            zxcvbn_tsrs_lang_pt_br::translations,
        ),
        "ro" => (
            zxcvbn_tsrs_lang_ro::dictionaries,
            zxcvbn_tsrs_lang_ro::translations,
        ),
        "ru" => (
            zxcvbn_tsrs_lang_ru::dictionaries,
            zxcvbn_tsrs_lang_ru::translations,
        ),
        "th" => (
            zxcvbn_tsrs_lang_th::dictionaries,
            zxcvbn_tsrs_lang_th::translations,
        ),
        "tr" => (
            zxcvbn_tsrs_lang_tr::dictionaries,
            zxcvbn_tsrs_lang_tr::translations,
        ),
        "zh" => (
            zxcvbn_tsrs_lang_zh::dictionaries,
            zxcvbn_tsrs_lang_zh::translations,
        ),
        other => panic!("unknown language {other}"),
    }
}

/// The language configs: "lang:<code>" and, with the Levenshtein option, "lang-lev:<code>"
fn language_config(config: &str) -> Option<(bool, &str)> {
    if let Some(code) = config.strip_prefix("lang:") {
        Some((false, code))
    } else {
        config.strip_prefix("lang-lev:").map(|code| (true, code))
    }
}

/// The translations the texts of a config are in: the keys, or those of its language
pub fn translations(config: &str) -> Translations {
    match language_config(config) {
        Some((_, code)) => (language(code).1)(),
        None => Translations::keys().clone(),
    }
}

/// The options of a config, the same as in parity/configs.ts
pub fn options(config: &str, reference_year: i32) -> Options {
    if let Some((levenshtein, code)) = language_config(config) {
        let (dictionaries, _) = language(code);
        return Options::common()
            .with_dictionaries(dictionaries())
            .use_levenshtein_distance(levenshtein)
            .reference_year(reference_year);
    }
    let english = Options::english().reference_year(reference_year);
    match config {
        "default" => english,
        "levenshtein" => english.use_levenshtein_distance(true),
        "custom" => {
            let graphs = languages::common::adjacency_graphs();
            let graph = |name: &str| graphs.iter().find(|(n, _)| n == name).unwrap().1.clone();
            english
                .with_dictionary("userInputs", ["acme", "widgets", "brian"])
                .without_graphs()
                .with_graph("qwerty", graph("qwerty"))
                .with_graph("keypad", graph("keypad"))
                .with_l33t_table([
                    ("a", vec!["4", "@"]),
                    ("e", vec!["3"]),
                    ("o", vec!["0", "()"]),
                    ("s", vec!["$", "5", "z"]),
                    ("u", vec!["|_|", "v"]),
                ])
                .use_levenshtein_distance(true)
                .levenshtein_threshold(1)
                .l33t_max_substitutions(8)
                .max_length(24)
                .time_estimation_values(TimeEstimationValues {
                    scoring: [1e4, 1e7, 1e9, 1e11],
                    attack_time: AttackTimes {
                        online_throttling_x_per_hour: 200.0,
                        online_no_throttling_x_per_second: 50.0,
                        offline_slow_hashing_x_per_second: 1e5,
                        offline_fast_hashing_x_per_second: 1e11,
                    },
                })
        }
        "empty" => Options::new().reference_year(reference_year),
        other => panic!("unknown config {other}"),
    }
}

/// The mismatches of a run: how many of each kind, with the first examples
#[derive(Default)]
pub struct Report {
    pub cases: usize,
    /// The cases with at least one mismatch
    pub failed_cases: usize,
    pub mismatches: BTreeMap<String, (usize, Vec<String>)>,
}

/// The examples kept of each kind of mismatch
const KEPT_EXAMPLES: usize = 50;

impl Report {
    fn add(&mut self, kind: impl Into<String>, example: String) {
        let entry = self.mismatches.entry(kind.into()).or_default();
        entry.0 += 1;
        if entry.1.len() < KEPT_EXAMPLES {
            entry.1.push(example);
        }
    }

    /// The report as JSON, to merge the reports of shards
    pub fn to_json(&self, name: &str) -> Value {
        serde_json::json!({
            "name": name,
            "cases": self.cases,
            "failedCases": self.failed_cases,
            "mismatches": self.mismatches,
        })
    }

    /// A report written by `to_json`
    pub fn from_json(value: &Value) -> Report {
        Report {
            cases: value["cases"].as_u64().unwrap() as usize,
            failed_cases: value["failedCases"].as_u64().unwrap() as usize,
            mismatches: serde_json::from_value(value["mismatches"].clone()).unwrap(),
        }
    }

    pub fn is_clean(&self) -> bool {
        self.mismatches.is_empty()
    }

    /// Adds the mismatches of another run, e.g. of another shard
    pub fn merge(&mut self, other: Report) {
        self.cases += other.cases;
        self.failed_cases += other.failed_cases;
        for (kind, (count, examples)) in other.mismatches {
            let entry = self.mismatches.entry(kind).or_default();
            entry.0 += count;
            let room = KEPT_EXAMPLES.saturating_sub(entry.1.len());
            entry.1.extend(examples.into_iter().take(room));
        }
    }

    pub fn print(&self, config: &str) {
        let examples: usize = std::env::var("PARITY_EXAMPLES")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(5);
        println!(
            "== {config}: {} cases, {} with mismatches",
            self.cases, self.failed_cases
        );
        for (kind, (count, list)) in &self.mismatches {
            println!("  {kind}: {count} mismatches");
            for example in list.iter().take(examples) {
                println!("    {example}");
            }
        }
    }
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) if s == "Infinity" => Some(f64::INFINITY),
        _ => None,
    }
}

fn close(expected: f64, actual: f64) -> bool {
    expected == actual || (expected - actual).abs() <= 1e-9 * expected.abs().max(1.0)
}

/// Equal JSON values, numbers within a relative 1e-9
fn same(expected: &Value, actual: &Value) -> bool {
    match (number(expected), number(actual)) {
        (Some(e), Some(a)) => return close(e, a),
        (Some(_), None) | (None, Some(_)) => return false,
        _ => {}
    }
    match (expected, actual) {
        (Value::Array(e), Value::Array(a)) => {
            e.len() == a.len() && e.iter().zip(a).all(|(e, a)| same(e, a))
        }
        (Value::Object(e), Value::Object(a)) => e
            .iter()
            .all(|(key, e)| same(e, a.get(key).unwrap_or(&Value::Null))),
        _ => expected == actual,
    }
}

/// The fields of a match that differ, the fields zxcvbn-ts doesn't have are left out
fn match_differences(expected: &Value, actual: &Map<String, Value>) -> Vec<String> {
    let mut differences = Vec::new();
    for (key, value) in expected.as_object().unwrap() {
        let actual_value = actual.get(key).unwrap_or(&Value::Null);
        if !same(value, actual_value) {
            differences.push(format!("{key}: {value} != {actual_value}"));
        }
    }
    differences
}

fn short(m: &Value) -> String {
    format!(
        "{}[{}..{}]{}",
        m["pattern"].as_str().unwrap_or("?"),
        m["i"],
        m["j"],
        m["token"]
    )
}

fn compare_matches(
    report: &mut Report,
    kind: &str,
    password: &str,
    expected: &[Value],
    actual: &[Value],
) {
    if expected.len() != actual.len() {
        let e: Vec<String> = expected.iter().map(short).collect();
        let a: Vec<String> = actual.iter().map(short).collect();
        report.add(
            format!("{kind} (shape)"),
            format!("{password:?}: expected {e:?}, got {a:?}"),
        );
        return;
    }
    for (index, (e, a)) in expected.iter().zip(actual).enumerate() {
        if e["pattern"] != a["pattern"] || e["i"] != a["i"] || e["j"] != a["j"] {
            report.add(
                format!("{kind} (shape)"),
                format!(
                    "{password:?} #{index}: expected {}, got {}",
                    short(e),
                    short(a)
                ),
            );
            return;
        }
        let differences = match_differences(e, a.as_object().unwrap());
        if !differences.is_empty() {
            let pattern = e["pattern"].as_str().unwrap_or("?");
            report.add(
                format!("{kind} ({pattern} fields)"),
                format!(
                    "{password:?} #{index} {}: {}",
                    short(e),
                    differences.join(", ")
                ),
            );
            return;
        }
    }
}

/// Checks one case of zxcvbn-ts, with the translations its texts are in. True if it matches.
pub fn check_case(
    report: &mut Report,
    zxcvbn: &Zxcvbn,
    translations: &Translations,
    case: &Value,
) -> bool {
    let before: usize = report.mismatches.values().map(|(count, _)| count).sum();
    let password = case["password"].as_str().unwrap();
    let user_inputs: Vec<&str> = case["userInputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let entropy = zxcvbn.check(password, &user_inputs);
    report.cases += 1;

    let expected_log10 = number(&case["guessesLog10"]).unwrap();
    if !close(expected_log10, entropy.guesses_log10()) {
        report.add(
            "guessesLog10",
            format!(
                "{password:?}: expected {expected_log10}, got {}",
                entropy.guesses_log10()
            ),
        );
    }
    let expected_score = case["score"].as_u64().unwrap();
    if expected_score != u8::from(entropy.score()) as u64 {
        report.add(
            "score",
            format!(
                "{password:?}: expected {expected_score}, got {}",
                entropy.score()
            ),
        );
    }
    if case["checkedPassword"].as_str().unwrap() != entropy.password() {
        report.add(
            "checkedPassword",
            format!("{password:?}: {:?}", entropy.password()),
        );
    }

    let keys = translations;
    let feedback = entropy.feedback();
    let actual_feedback = serde_json::json!({
        "warning": feedback.warning().map(|w| keys.warning(w)),
        "suggestions": feedback.suggestions().iter().map(|s| keys.suggestion(*s)).collect::<Vec<_>>(),
    });
    if !same(&case["feedback"], &actual_feedback) {
        report.add(
            "feedback",
            format!(
                "{password:?}: expected {}, got {actual_feedback}",
                case["feedback"]
            ),
        );
    }

    let crack_times = entropy.crack_times();
    let times = [
        (
            "onlineThrottlingXPerHour",
            crack_times.online_throttling_x_per_hour(),
        ),
        (
            "onlineNoThrottlingXPerSecond",
            crack_times.online_no_throttling_x_per_second(),
        ),
        (
            "offlineSlowHashingXPerSecond",
            crack_times.offline_slow_hashing_x_per_second(),
        ),
        (
            "offlineFastHashingXPerSecond",
            crack_times.offline_fast_hashing_x_per_second(),
        ),
    ];
    for (name, time) in times {
        let actual = serde_json::json!({
            "base": time.base(),
            "seconds": time.seconds(),
            "display": time.display_with(keys),
        });
        if !same(&case["crackTimes"][name], &actual) {
            report.add(
                "crackTimes",
                format!(
                    "{password:?} {name}: expected {}, got {actual}",
                    case["crackTimes"][name]
                ),
            );
        }
    }

    let to_values = |matches: &[zxcvbn_tsrs::Match]| -> Vec<Value> {
        matches
            .iter()
            .map(|m| serde_json::to_value(m).unwrap())
            .collect()
    };
    let expected_sequence = case["sequence"].as_array().unwrap();
    compare_matches(
        report,
        "sequence",
        password,
        expected_sequence,
        &to_values(entropy.sequence()),
    );
    if let Some(expected_matches) = case.get("matches").and_then(Value::as_array) {
        let actual = to_values(&zxcvbn.omnimatch(password, &user_inputs));
        compare_matches(report, "matches", password, expected_matches, &actual);
    }
    let after: usize = report.mismatches.values().map(|(count, _)| count).sum();
    if after > before {
        report.failed_cases += 1;
    }
    after == before
}
