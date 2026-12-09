//! Checks the results zxcvbn-ts streams on stdin (parity/stream.ts) against this crate.
//!
//! ```text
//! parity-check [--failures <file>] [--report <file>]
//! ```
//!
//! The first line names the config. Every failing case is appended to the failures file as
//! zxcvbn-ts gave it, after that first line, so the file can be checked again
//! (`parity-check < file`) or added to the fixtures. The report goes to
//! stdout and, as JSON, to the report file, with PARITY_EXAMPLES examples of each kind of
//! mismatch (5 by default). The exit code is 1 if a case differs.

use serde_json::Value;
use std::fs::OpenOptions;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use zxcvbn_tsrs::Zxcvbn;
use zxcvbn_tsrs_parity::{check_case, options, translations, Report};

fn flag(args: &[String], name: &str) -> Option<String> {
    let index = args.iter().position(|a| a == name)?;
    args.get(index + 1).cloned()
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut failures = flag(&args, "--failures").map(|path| {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("can't open the failures file")
    });
    let report_path = flag(&args, "--report");

    let stdin = io::stdin().lock();
    let mut lines = stdin.lines();
    let meta_line = lines.next().expect("no meta line").unwrap();
    let meta: Value = serde_json::from_str(&meta_line).unwrap();
    // a failures file starts with the meta line, so it can be checked again on its own
    if let Some(file) = failures.as_mut() {
        if file.metadata().unwrap().len() == 0 {
            writeln!(file, "{meta_line}").unwrap();
        }
    }
    let meta = &meta["meta"];
    let config = meta["config"].as_str().unwrap();
    let year = meta["referenceYear"].as_i64().unwrap() as i32;
    let zxcvbn = Zxcvbn::new(options(config, year));
    let translations = translations(config);

    let mut report = Report::default();
    for line in lines {
        let line = line.unwrap();
        let case: Value = serde_json::from_str(&line).unwrap();
        if !check_case(&mut report, &zxcvbn, &translations, &case) {
            if let Some(file) = failures.as_mut() {
                writeln!(file, "{line}").unwrap();
            }
        }
    }
    let name = format!("{config} {}", meta["corpus"].as_str().unwrap_or(""));
    report.print(&name);
    if let Some(path) = report_path {
        std::fs::write(path, report.to_json(&name).to_string()).unwrap();
    }
    if report.is_clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
