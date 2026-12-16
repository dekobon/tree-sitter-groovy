//! Consistency tests for assumptions the scanner makes about the parse
//! table (`SPECIFICATION.md` §6.11, §6.17, §6.18, §6.28).
//!
//! Where no expression ends, the scanner reads the `(` of a line as far as
//! `STATEMENT_PAREN` does after an expression only in its `LAMBDA_START`
//! branch: a statement may start wherever `STATEMENT_PAREN` is valid, and so
//! may a lambda. The first test fails when the generated parser has an
//! external scanner state with the first token and not the second, where
//! that `(` would no longer be read. The second checks that
//! `NAME_STATEMENT_START` is valid exactly where `COMMAND_STATEMENT_START`
//! is, but right after a jump keyword. The third checks that
//! `CLOSURE_CAST_DOT` is valid only after the first name of a cast's type,
//! where `CLOSURE_CAST_CLOSE` is valid as well. The fourth checks that
//! `CONTEXTUAL_TYPE_NAME` is valid wherever `record`, `trait` or `sealed`
//! may open a header and also be a declaration's type (§6.21).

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

/// §6.11 — the scanner reads a dotted name to its `)` and the `{` where
/// `_closure_cast_dot` is valid, which keeps a line of such names linear
/// only while that is after the first name alone: there the `)` of a cast
/// of a closure may follow as well, so `_closure_cast_close` is valid. In a
/// state with the first token and not the second the read would run again
/// at a later `.` of the name. The implication alone does not show that:
/// `a_dotted_closure_cast_type_is_read_a_bounded_number_of_times`
/// (`dotted_cast_type_cost.rs`) measures the read.
#[test]
fn closure_cast_dot_is_valid_only_where_closure_cast_close_is() {
    let parser = read_repo_file("src/parser.c");
    let states = external_scanner_states(&parser);
    assert!(
        !states_where(&states, |entry| is_valid(entry, "closure_cast_dot")).is_empty(),
        "no state with _closure_cast_dot",
    );
    let missing = states_where(&states, |entry| {
        is_valid(entry, "closure_cast_dot") && !is_valid(entry, "closure_cast_close")
    });
    assert!(
        missing.is_empty(),
        "external scanner states with _closure_cast_dot and no \
         _closure_cast_close: {missing:?}",
    );
}

/// §6.21 — where `record`, `trait` or `sealed` may open a header and a
/// declaration's type may start with no call (`_declaration_start` valid and
/// `_command_statement_start` not: after annotations, `final`, modifiers, or
/// `def` in a type body), the scanner reads the word past its end to tell
/// the two apart, and the type is `_contextual_type_name`, as an empty
/// token before the word cannot be emitted once it is read. A state with the
/// keyword's token and not that one would make the word the declared name
/// again (`@A record x` an `ERROR`, `class C { private def record x }` a
/// field named `record`, #141). The scanner decides the token only where it
/// decides `_declaration_start`, so a state with the first and not the
/// second would never emit it.
#[test]
fn contextual_type_name_is_valid_where_a_header_keyword_may_be_a_declarations_type() {
    let parser = read_repo_file("src/parser.c");
    let states = external_scanner_states(&parser);
    let header_keyword = |entry: &str| {
        is_valid(entry, "record_keyword")
            || is_valid(entry, "trait_keyword")
            || is_valid(entry, "sealed_keyword")
    };
    let declaration_type = |entry: &str| {
        is_valid(entry, "declaration_start") && !is_valid(entry, "command_statement_start")
    };
    assert!(
        !states_where(&states, |entry| header_keyword(entry)
            && declaration_type(entry))
        .is_empty(),
        "no state where a header keyword and a declaration's type may both start",
    );
    let missing = states_where(&states, |entry| {
        header_keyword(entry) && declaration_type(entry) && !is_valid(entry, "contextual_type_name")
    });
    assert!(
        missing.is_empty(),
        "external scanner states with a header keyword and _declaration_start, no \
         _command_statement_start and no _contextual_type_name: {missing:?}",
    );
    let without_declaration = states_where(&states, |entry| {
        is_valid(entry, "contextual_type_name") && !is_valid(entry, "declaration_start")
    });
    assert!(
        without_declaration.is_empty(),
        "external scanner states with _contextual_type_name and no _declaration_start: \
         {without_declaration:?}",
    );
}

/// §6.21 — `after_final_modifier` tells the state after `final` (where
/// `for (final` and `{ final` are decided) from the state after annotations
/// alone by `!valid_symbols[VAR_NAMES_KEYWORD]`, as annotations alone leave
/// `_var_names_keyword` valid (`@A var (a, b) = l`). Were `_var_names_keyword`
/// valid after `final` too, no state with `_closure_parameters_start` would
/// satisfy `after_final_modifier`, and `{ final String a = 1 -> a }` would
/// emit `_declaration_start`.
#[test]
fn after_final_modifier_matches_states_where_closure_parameters_may_start() {
    let parser = read_repo_file("src/parser.c");
    let states = external_scanner_states(&parser);
    let after_final = |entry: &str| {
        is_valid(entry, "type_start")
            && !is_valid(entry, "command_statement_start")
            && !is_valid(entry, "var_names_keyword")
    };
    assert!(
        !states_where(&states, |entry| {
            after_final(entry) && is_valid(entry, "closure_parameters_start")
        })
        .is_empty(),
        "no external scanner state satisfies after_final_modifier with _closure_parameters_start",
    );
}
