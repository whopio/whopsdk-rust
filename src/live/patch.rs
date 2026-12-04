//! JSON Patch (RFC 6902) for live reads: a `stream.patch` event's operations applied to the answer
//! the stream holds. Every operation is supported: add, remove, replace, move, copy and test.
//!
//! A patch that cannot be applied (a path that does not exist, a failed `test`, an operation that is
//! not one of the six) is a [`PatchError`], and the answer it was applied to is left as it was.

use std::fmt;

use serde_json::{Map, Number, Value};

/// Why a patch could not be applied: the operation that failed, counted from 0, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatchError(String);

impl fmt::Display for PatchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for PatchError {}

/// `document` with `patch`'s operations applied in order, as a new value.
pub(crate) fn apply_patch(document: &Value, patch: &Value) -> Result<Value, PatchError> {
    let Value::Array(operations) = patch else {
        return Err(PatchError("A patch is an array of operations".to_string()));
    };
    let mut patched = document.clone();
    for (index, operation) in operations.iter().enumerate() {
        apply(&mut patched, operation)
            .map_err(|message| PatchError(format!("Operation {index}: {message}")))?;
    }
    Ok(patched)
}

fn apply(root: &mut Value, operation: &Value) -> Result<(), String> {
    let Value::Object(operation) = operation else {
        return Err("An operation is an object".to_string());
    };
    let target = pointer(operation.get("path"), "path")?;
    let op = operation.get("op");
    match op.and_then(Value::as_str) {
        Some("add") => add(root, &target, required(operation)?.clone()),
        Some("remove") => remove(root, &target).map(drop),
        Some("replace") => replace(root, &target, required(operation)?.clone()),
        Some("move") => {
            let source = pointer(operation.get("from"), "from")?;
            if source.len() < target.len() && target.starts_with(&source) {
                return Err("A value cannot move into one of its own children".to_string());
            }
            if source == target {
                return get(root, &source).map(drop);
            }
            let value = remove(root, &source)?;
            add(root, &target, value)
        }
        Some("copy") => {
            let value = get(root, &pointer(operation.get("from"), "from")?)?.clone();
            add(root, &target, value)
        }
        Some("test") => {
            let actual = get(root, &target)?;
            if equal(actual, required(operation)?) {
                Ok(())
            } else {
                let path = operation
                    .get("path")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                Err(format!(
                    "The value at {path} is not the one the test expects"
                ))
            }
        }
        Some(op) => Err(format!("\"{op}\" is not an operation")),
        None => match op {
            Some(op) => Err(format!("\"{op}\" is not an operation")),
            None => Err("\"undefined\" is not an operation".to_string()),
        },
    }
}

fn get<'a>(root: &'a Value, tokens: &[String]) -> Result<&'a Value, String> {
    let mut node = root;
    for token in tokens {
        node = match node {
            Value::Array(items) => &items[existing_index(items, token)?],
            Value::Object(members) => members.get(token).ok_or_else(|| does_not_exist(tokens))?,
            _ => return Err(does_not_exist(tokens)),
        };
    }
    Ok(node)
}

fn add(root: &mut Value, tokens: &[String], value: Value) -> Result<(), String> {
    let Some(key) = tokens.last() else {
        *root = value;
        return Ok(());
    };
    match parent_of(root, tokens)? {
        Parent::Array(items) => items.insert(insertion_index(items, key)?, value),
        Parent::Object(members) => {
            members.insert(key.clone(), value);
        }
    }
    Ok(())
}

fn remove(root: &mut Value, tokens: &[String]) -> Result<Value, String> {
    let Some(key) = tokens.last() else {
        return Err("The whole document cannot be removed".to_string());
    };
    match parent_of(root, tokens)? {
        Parent::Array(items) => Ok(items.remove(existing_index(items, key)?)),
        Parent::Object(members) => members.remove(key).ok_or_else(|| does_not_exist(tokens)),
    }
}

fn replace(root: &mut Value, tokens: &[String], value: Value) -> Result<(), String> {
    let Some(key) = tokens.last() else {
        *root = value;
        return Ok(());
    };
    let member = match parent_of(root, tokens)? {
        Parent::Array(items) => {
            let index = existing_index(items, key)?;
            &mut items[index]
        }
        Parent::Object(members) => members.get_mut(key).ok_or_else(|| does_not_exist(tokens))?,
    };
    *member = value;
    Ok(())
}

enum Parent<'a> {
    Array(&'a mut Vec<Value>),
    Object(&'a mut Map<String, Value>),
}

// The array or object that holds `tokens`' last token.
fn parent_of<'a>(root: &'a mut Value, tokens: &[String]) -> Result<Parent<'a>, String> {
    let depth = tokens.len().saturating_sub(1);
    let mut node = root;
    for (walked, token) in tokens[..depth].iter().enumerate() {
        node = match node {
            Value::Array(items) => {
                let index = existing_index(items, token)?;
                &mut items[index]
            }
            Value::Object(members) => members
                .get_mut(token)
                .ok_or_else(|| does_not_exist(&tokens[..=walked]))?,
            _ => return Err(not_a_container(&tokens[..walked])),
        };
    }
    match node {
        Value::Array(items) => Ok(Parent::Array(items)),
        Value::Object(members) => Ok(Parent::Object(members)),
        _ => Err(not_a_container(&tokens[..depth])),
    }
}

fn required(operation: &Map<String, Value>) -> Result<&Value, String> {
    operation
        .get("value")
        .ok_or_else(|| "The operation has no value".to_string())
}

// A JSON Pointer (RFC 6901) as its reference tokens: "" is the whole document.
fn pointer(value: Option<&Value>, member: &str) -> Result<Vec<String>, String> {
    let Some(Value::String(pointer)) = value else {
        return Err(format!("The operation's {member} is not a JSON Pointer"));
    };
    if pointer.is_empty() {
        return Ok(Vec::new());
    }
    let Some(tokens) = pointer.strip_prefix('/') else {
        return Err(format!("{pointer} is not a JSON Pointer"));
    };
    tokens
        .split('/')
        .map(|token| {
            unescape(token)
                .ok_or_else(|| format!("{pointer} has an escape that is neither ~0 nor ~1"))
        })
        .collect()
}

fn unescape(token: &str) -> Option<String> {
    let mut unescaped = String::with_capacity(token.len());
    let mut characters = token.chars();
    while let Some(character) = characters.next() {
        unescaped.push(match character {
            '~' => match characters.next()? {
                '0' => '~',
                '1' => '/',
                _ => return None,
            },
            other => other,
        });
    }
    Some(unescaped)
}

fn spelled(tokens: &[String]) -> String {
    if tokens.is_empty() {
        return "\"\"".to_string();
    }
    tokens
        .iter()
        .map(|token| format!("/{}", token.replace('~', "~0").replace('/', "~1")))
        .collect()
}

fn does_not_exist(tokens: &[String]) -> String {
    format!("{} does not exist", spelled(tokens))
}

fn not_a_container(tokens: &[String]) -> String {
    format!("{} is not an object or an array", spelled(tokens))
}

fn existing_index(items: &[Value], token: &str) -> Result<usize, String> {
    match array_index(token)? {
        Some(index) if index < items.len() => Ok(index),
        _ => Err(format!("Index {token} is past the array's end")),
    }
}

fn insertion_index(items: &[Value], token: &str) -> Result<usize, String> {
    if token == "-" {
        return Ok(items.len());
    }
    match array_index(token)? {
        Some(index) if index <= items.len() => Ok(index),
        _ => Err(format!("Index {token} is past the array's end")),
    }
}

// The index `token` spells, which has no leading zero; `None` for one too large for any array.
fn array_index(token: &str) -> Result<Option<usize>, String> {
    let digits = !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_digit());
    if !digits || (token.len() > 1 && token.starts_with('0')) {
        return Err(format!("\"{token}\" is not an array index"));
    }
    Ok(token.parse().ok())
}

// Structural equality, with numbers equal when their values are: 1 and 1.0 are the same number.
fn equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => same_number(left, right),
        (Value::Array(left), Value::Array(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right)
                    .all(|(left, right)| equal(left, right))
        }
        (Value::Object(left), Value::Object(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .all(|(key, left)| right.get(key).is_some_and(|right| equal(left, right)))
        }
        _ => left == right,
    }
}

fn same_number(left: &Number, right: &Number) -> bool {
    if let (Some(left), Some(right)) = (left.as_i64(), right.as_i64()) {
        return left == right;
    }
    if let (Some(left), Some(right)) = (left.as_u64(), right.as_u64()) {
        return left == right;
    }
    left.as_f64() == right.as_f64()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn patched(document: Value, patch: Value) -> Result<Value, PatchError> {
        apply_patch(&document, &patch)
    }

    // RFC 6902, Appendix A.
    #[test]
    fn applies_the_rfcs_examples() {
        let examples = [
            (
                "A.1 adds an object member",
                json!({ "foo": "bar" }),
                json!([{ "op": "add", "path": "/baz", "value": "qux" }]),
                json!({ "baz": "qux", "foo": "bar" }),
            ),
            (
                "A.2 adds an array element",
                json!({ "foo": ["bar", "baz"] }),
                json!([{ "op": "add", "path": "/foo/1", "value": "qux" }]),
                json!({ "foo": ["bar", "qux", "baz"] }),
            ),
            (
                "A.3 removes an object member",
                json!({ "baz": "qux", "foo": "bar" }),
                json!([{ "op": "remove", "path": "/baz" }]),
                json!({ "foo": "bar" }),
            ),
            (
                "A.4 removes an array element",
                json!({ "foo": ["bar", "qux", "baz"] }),
                json!([{ "op": "remove", "path": "/foo/1" }]),
                json!({ "foo": ["bar", "baz"] }),
            ),
            (
                "A.5 replaces a value",
                json!({ "baz": "qux", "foo": "bar" }),
                json!([{ "op": "replace", "path": "/baz", "value": "boo" }]),
                json!({ "baz": "boo", "foo": "bar" }),
            ),
            (
                "A.6 moves a value",
                json!({ "foo": { "bar": "baz", "waldo": "fred" }, "qux": { "corge": "grault" } }),
                json!([{ "op": "move", "from": "/foo/waldo", "path": "/qux/thud" }]),
                json!({ "foo": { "bar": "baz" }, "qux": { "corge": "grault", "thud": "fred" } }),
            ),
            (
                "A.7 moves an array element",
                json!({ "foo": ["all", "grass", "cows", "eat"] }),
                json!([{ "op": "move", "from": "/foo/1", "path": "/foo/3" }]),
                json!({ "foo": ["all", "cows", "eat", "grass"] }),
            ),
            (
                "A.8 passes a test",
                json!({ "baz": "qux", "foo": ["a", 2, "c"] }),
                json!([
                    { "op": "test", "path": "/baz", "value": "qux" },
                    { "op": "test", "path": "/foo/1", "value": 2 },
                ]),
                json!({ "baz": "qux", "foo": ["a", 2, "c"] }),
            ),
            (
                "A.10 adds a nested member object",
                json!({ "foo": "bar" }),
                json!([{ "op": "add", "path": "/child", "value": { "grandchild": {} } }]),
                json!({ "foo": "bar", "child": { "grandchild": {} } }),
            ),
            (
                "A.11 ignores unrecognized members of an operation",
                json!({ "foo": "bar" }),
                json!([{ "op": "add", "path": "/baz", "value": "qux", "xyz": 123 }]),
                json!({ "foo": "bar", "baz": "qux" }),
            ),
            (
                "A.14 unescapes ~01 as ~1",
                json!({ "/": 9, "~1": 10 }),
                json!([{ "op": "test", "path": "/~01", "value": 10 }]),
                json!({ "/": 9, "~1": 10 }),
            ),
            (
                "A.16 appends an array value",
                json!({ "foo": ["bar"] }),
                json!([{ "op": "add", "path": "/foo/-", "value": ["abc", "def"] }]),
                json!({ "foo": ["bar", ["abc", "def"]] }),
            ),
        ];
        for (name, document, patch, expected) in examples {
            assert_eq!(patched(document, patch), Ok(expected), "{name}");
        }
    }

    #[test]
    fn fails_the_rfcs_failing_examples() {
        let examples = [
            (
                "A.9 fails a test",
                json!({ "baz": "qux" }),
                json!([{ "op": "test", "path": "/baz", "value": "bar" }]),
            ),
            (
                "A.12 adds to a member that does not exist",
                json!({ "foo": "bar" }),
                json!([{ "op": "add", "path": "/baz/bat", "value": "qux" }]),
            ),
            (
                "A.15 compares a string with a number",
                json!({ "/": 9, "~1": 10 }),
                json!([{ "op": "test", "path": "/~01", "value": "10" }]),
            ),
        ];
        for (name, document, patch) in examples {
            assert!(patched(document, patch).is_err(), "{name}");
        }
    }

    #[test]
    fn copies_a_value_so_changing_the_copy_leaves_the_original() {
        let copied = patched(
            json!({ "a": { "b": [1] } }),
            json!([
                { "op": "copy", "from": "/a", "path": "/c" },
                { "op": "add", "path": "/c/b/-", "value": 2 },
            ]),
        );

        assert_eq!(
            copied,
            Ok(json!({ "a": { "b": [1] }, "c": { "b": [1, 2] } }))
        );
    }

    #[test]
    fn moves_a_value_onto_itself_without_changing_it() {
        let moved = patched(
            json!({ "a": 1 }),
            json!([{ "op": "move", "from": "/a", "path": "/a" }]),
        );

        assert_eq!(moved, Ok(json!({ "a": 1 })));
    }

    #[test]
    fn replaces_and_adds_at_the_whole_document() {
        let replaced = patched(
            json!({ "a": 1 }),
            json!([{ "op": "replace", "path": "", "value": { "b": 2 } }]),
        );
        let added = patched(
            json!({ "a": 1 }),
            json!([{ "op": "add", "path": "", "value": [1] }]),
        );

        assert_eq!(replaced, Ok(json!({ "b": 2 })));
        assert_eq!(added, Ok(json!([1])));
    }

    #[test]
    fn rolls_a_window_removing_the_first_point_changing_one_and_appending_another_as_one_patch() {
        let document = json!({
            "data": {
                "points": [
                    { "day": 1, "value": 10 },
                    { "day": 2, "value": 20 },
                    { "day": 3, "value": 30 },
                    { "day": 4, "value": 40 },
                ],
                "total": 100,
            },
            "meta": { "currency": "usd" },
        });

        let rolled = apply_patch(
            &document,
            &json!([
                { "op": "remove", "path": "/data/points/0" },
                { "op": "replace", "path": "/data/points/2/value", "value": 45 },
                { "op": "add", "path": "/data/points/-", "value": { "day": 5, "value": 50 } },
                { "op": "replace", "path": "/data/total", "value": 145 },
            ]),
        )
        .unwrap();

        assert_eq!(
            rolled["data"]["points"],
            json!([
                { "day": 2, "value": 20 },
                { "day": 3, "value": 30 },
                { "day": 4, "value": 45 },
                { "day": 5, "value": 50 },
            ])
        );
        assert_eq!(rolled["data"]["total"], json!(145));
        assert_eq!(document["data"]["points"].as_array().map(Vec::len), Some(4));
    }

    #[test]
    fn leaves_the_document_as_it_was_when_an_operation_fails_partway() {
        let document = json!({ "a": [1, 2] });

        let failed = apply_patch(
            &document,
            &json!([
                { "op": "add", "path": "/a/-", "value": 3 },
                { "op": "remove", "path": "/missing" },
            ]),
        );

        assert_eq!(
            failed,
            Err(PatchError(
                "Operation 1: /missing does not exist".to_string()
            ))
        );
        assert_eq!(document, json!({ "a": [1, 2] }));
    }

    #[test]
    fn names_the_value_that_is_not_a_container_when_a_path_goes_through_one() {
        let through_a_number = patched(
            json!({ "a": { "b": 1 } }),
            json!([{ "op": "add", "path": "/a/b/c", "value": 2 }]),
        );
        let into_a_number = patched(json!(1), json!([{ "op": "add", "path": "/a", "value": 2 }]));

        assert_eq!(
            through_a_number.unwrap_err().to_string(),
            "Operation 0: /a/b is not an object or an array"
        );
        assert_eq!(
            into_a_number.unwrap_err().to_string(),
            "Operation 0: \"\" is not an object or an array"
        );
    }

    #[test]
    fn tests_numbers_by_value() {
        let document = json!({ "a": 1, "b": [2.0] });

        let tested = patched(
            document.clone(),
            json!([
                { "op": "test", "path": "/a", "value": 1.0 },
                { "op": "test", "path": "", "value": { "b": [2], "a": 1 } },
            ]),
        );

        assert_eq!(tested, Ok(document));
    }

    #[test]
    fn refuses_what_is_not_a_patch_that_applies() {
        let refused = [
            (
                "a patch that is not an array",
                json!({ "op": "add", "path": "/a", "value": 1 }),
            ),
            ("an operation that is not an object", json!(["add"])),
            (
                "an unknown operation",
                json!([{ "op": "merge", "path": "/a", "value": 1 }]),
            ),
            (
                "an add without a value",
                json!([{ "op": "add", "path": "/a" }]),
            ),
            (
                "a path that is not a JSON Pointer",
                json!([{ "op": "add", "path": "a", "value": 1 }]),
            ),
            (
                "an index with a leading zero",
                json!([{ "op": "replace", "path": "/list/01", "value": 1 }]),
            ),
            (
                "an index past the end",
                json!([{ "op": "add", "path": "/list/3", "value": 1 }]),
            ),
            (
                "a replace of a member that does not exist",
                json!([{ "op": "replace", "path": "/missing", "value": 1 }]),
            ),
            (
                "removing the whole document",
                json!([{ "op": "remove", "path": "" }]),
            ),
            (
                "moving a value into its own child",
                json!([{ "op": "move", "from": "/list", "path": "/list/0" }]),
            ),
            (
                "a bad escape",
                json!([{ "op": "add", "path": "/a~2", "value": 1 }]),
            ),
            (
                "moving a member that does not exist onto itself",
                json!([{ "op": "move", "from": "/missing", "path": "/missing" }]),
            ),
            (
                "moving an index past the end onto itself",
                json!([{ "op": "move", "from": "/list/2", "path": "/list/2" }]),
            ),
        ];
        for (name, patch) in refused {
            assert!(patched(json!({ "list": [1, 2] }), patch).is_err(), "{name}");
        }
    }
}
