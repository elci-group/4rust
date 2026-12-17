//! HOST lane: the P0 probe's report, compiled from the probe's own source,
//! must equal the golden file the operator compares the console output to.

#[path = "../../../console/hello/src/report.rs"]
mod report;

const GOLDEN: &str = include_str!("../../../docs/p0/expected-p0-hello.txt");

#[test]
fn report_matches_golden() {
    let mut out = String::new();
    let result = report::write_report(&mut out, 0);
    assert!(result.is_ok(), "write_report failed: {result:?}");
    // The golden file omits the final `argc=` line, which depends on the loader.
    let without_argc: String = out
        .lines()
        .filter(|l| !l.starts_with("argc="))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(without_argc, GOLDEN);
}

#[test]
fn fnv_known_answers() {
    assert_eq!(report::fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(report::fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
}
