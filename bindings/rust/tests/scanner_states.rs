//! Consistency tests for assumptions the scanner makes about the parse
//! table (`SPECIFICATION.md` §6.17, §6.18, §6.28).
//!
//! Where no expression ends, the scanner reads the `(` of a line as far as
//! `STATEMENT_PAREN` does after an expression only in its `LAMBDA_START`
//! branch: a statement may start wherever `STATEMENT_PAREN` is valid, and so
//! may a lambda. The first test fails when the generated parser has an
//! external scanner state with the first token and not the second, where
//! that `(` would no longer be read. The second checks that
//! `NAME_STATEMENT_START` is valid exactly where `COMMAND_STATEMENT_START`
//! is, but right after a jump keyword.

use std::path::PathBuf;

/// The declaration of the table of valid external tokens in `parser.c`.
const STATES_TABLE: &str = "static const bool ts_external_scanner_states[";

/// Reads `<repo-root>/<path>`.
fn read_repo_file(path: &str) -> String {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("read {}: {error}", file.display()))
}

/// The entries of the table, each its index and the text between its `{`
/// and `}`.
fn external_scanner_states(parser: &str) -> Vec<(&str, &str)> {
    let start = parser
        .find(STATES_TABLE)
        .expect("the external scanner states in src/parser.c");
    let table = &parser[start..];
    let end = table.find("\n};\n").expect("the end of the table");
    table[..end]
        .split("\n  [")
        .skip(1)
        .map(|entry| {
            let (index, body) = entry
                .split_once("] = {")
                .expect("an entry's index and opening brace");
            (
                index,
                body.split_once("\n  }").map_or(body, |(inner, _)| inner),
            )
        })
        .collect()
}

/// Whether `entry` marks the external token `name` valid.
fn is_valid(entry: &str, name: &str) -> bool {
    entry.contains(&format!("[ts_external_token__{name}] = true"))
}

/// The indices of the entries for which `holds` is true.
fn states_where<'a>(states: &[(&'a str, &str)], holds: impl Fn(&str) -> bool) -> Vec<&'a str> {
    states
        .iter()
        .filter(|(_, entry)| holds(entry))
        .map(|(index, _)| *index)
        .collect()
}

#[test]
fn every_state_with_a_statement_paren_takes_a_lambda_start() {
    let parser = read_repo_file("src/parser.c");
    let states = external_scanner_states(&parser);
    assert!(
        !states_where(&states, |entry| is_valid(entry, "statement_paren")).is_empty(),
        "no state with _statement_paren",
    );
    let missing = states_where(&states, |entry| {
        is_valid(entry, "statement_paren") && !is_valid(entry, "lambda_start")
    });
    assert!(
        missing.is_empty(),
        "external scanner states with _statement_paren and no _lambda_start: {missing:?}",
    );
}

/// §6.28 — the empty token that makes a statement's first name the whole
/// statement is valid wherever the one that opens a call before that name
/// is (§6.14): where a statement may start, and before the name of a blank
/// `final Type name`, whose rule takes both. The one exception is right
/// after `return`, `break` or `continue` where no statement may follow
/// them, as in an arrow case's body: there the jump statement takes
/// `_command_statement_start` before its value or label, and the scanner
/// turns the other token down wherever `_jump_statement_end` is valid. A
/// rule that took the one and not the other would end its construct at the
/// name before a literal line.
#[test]
fn name_statement_start_is_valid_where_command_statement_start_is() {
    let parser = read_repo_file("src/parser.c");
    let states = external_scanner_states(&parser);
    assert!(
        !states_where(&states, |entry| is_valid(entry, "name_statement_start")).is_empty(),
        "no state with _name_statement_start",
    );
    let without_command = states_where(&states, |entry| {
        is_valid(entry, "name_statement_start") && !is_valid(entry, "command_statement_start")
    });
    assert!(
        without_command.is_empty(),
        "external scanner states with _name_statement_start and no \
         _command_statement_start: {without_command:?}",
    );
    let without_name = states_where(&states, |entry| {
        is_valid(entry, "command_statement_start")
            && !is_valid(entry, "jump_statement_end")
            && !is_valid(entry, "name_statement_start")
    });
    assert!(
        without_name.is_empty(),
        "external scanner states with _command_statement_start, no \
         _jump_statement_end and no _name_statement_start: {without_name:?}",
    );
}
