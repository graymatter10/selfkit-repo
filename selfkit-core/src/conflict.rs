//! Helpers for the conflict screen: field-by-field diff/merge and line diffs
//! for long text. Storage of conflicts lives in `store`.

use std::collections::{BTreeSet, HashMap};

use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Side {
    Local,
    Remote,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FieldDiff {
    pub key: String,
    pub local: Option<Value>,
    pub remote: Option<Value>,
}

/// JSON equality where numbers compare by value: `5000` (JS/integer) equals `5000.0`
/// (Rust f64). Plain `==` on `Value` treats them as different, which made every whole
/// number written by the other side show up as a change (bugs.md QA-U3).
pub fn json_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_i64(), y.as_i64()) {
            (Some(i), Some(j)) => i == j,
            _ => match (x.as_u64(), y.as_u64()) {
                (Some(i), Some(j)) => i == j,
                _ => x.as_f64() == y.as_f64(),
            },
        },
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| json_eq(a, b)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| json_eq(v, w)))
        }
        _ => a == b,
    }
}

pub(crate) fn opt_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => json_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// `opt_eq` where a missing field and `null` count as the same (editors send `null`
/// for "no value").
fn null_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    fn non_null(v: Option<&Value>) -> Option<&Value> {
        v.filter(|v| !v.is_null())
    }
    opt_eq(non_null(a), non_null(b))
}

/// Fields of an editor's patch the user actually changed: drops every entry whose value
/// equals what the editor loaded (`base`), so a form opened before another device's
/// edit arrived doesn't write its stale copies of untouched fields back with a fresh
/// clock (S-7/C114).
pub fn edited_fields(patch: &Map<String, Value>, base: &Map<String, Value>) -> Map<String, Value> {
    patch.iter().filter(|(k, v)| !null_eq(Some(v), base.get(*k))).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Three-way rebase of a whole-record save onto the stored copy (S-7/C114): start from
/// `current` (what the database holds now, maybe newer than what the editor showed) and
/// apply only the fields where `edited` differs from `base` (the copy the editor loaded);
/// a field the editor removed is removed. Fields the user left alone keep the stored
/// value, so another device's newer edit that arrived meanwhile survives. Non-objects:
/// `edited` as is.
pub fn rebase_edit(current: &Value, base: &Value, edited: &Value) -> Value {
    let (Some(cur), Some(b), Some(e)) = (current.as_object(), base.as_object(), edited.as_object()) else {
        return edited.clone();
    };
    let mut out = cur.clone();
    let keys: BTreeSet<&String> = b.keys().chain(e.keys()).collect();
    for k in keys {
        if null_eq(e.get(k), b.get(k)) {
            continue;
        }
        match e.get(k) {
            Some(v) => out.insert(k.clone(), v.clone()),
            None => out.remove(k),
        };
    }
    Value::Object(out)
}

/// Top-level fields that differ between two JSON objects.
pub fn field_diffs(local: &Value, remote: &Value) -> Vec<FieldDiff> {
    let empty = Map::new();
    let (l, r) = (local.as_object().unwrap_or(&empty), remote.as_object().unwrap_or(&empty));
    let keys: BTreeSet<&String> = l.keys().chain(r.keys()).collect();
    keys.into_iter()
        .filter(|k| !opt_eq(l.get(*k), r.get(*k)))
        .map(|k| FieldDiff { key: k.clone(), local: l.get(k).cloned(), remote: r.get(k).cloned() })
        .collect()
}

/// Build a merged object: start from `local`, take each field listed in
/// `choices` from the chosen side (a missing value on that side removes the field).
pub fn merge_fields(local: &Value, remote: &Value, choices: &HashMap<String, Side>) -> Value {
    let mut out = local.as_object().cloned().unwrap_or_default();
    let empty = Map::new();
    let r = remote.as_object().unwrap_or(&empty);
    for (k, side) in choices {
        if *side == Side::Remote {
            match r.get(k) {
                Some(v) => {
                    out.insert(k.clone(), v.clone());
                }
                None => {
                    out.remove(k);
                }
            }
        }
    }
    Value::Object(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum LineTag {
    Same,
    Local,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiffLine {
    pub tag: LineTag,
    pub text: String,
}

/// Line-by-line diff of long text (e.g. task descriptions).
pub fn line_diff(local: &str, remote: &str) -> Vec<DiffLine> {
    // A last line without '\n' must still equal the same line elsewhere.
    let nl = |s: &str| if s.is_empty() || s.ends_with('\n') { s.to_string() } else { format!("{s}\n") };
    let (local, remote) = (nl(local), nl(remote));
    similar::TextDiff::from_lines(&local, &remote)
        .iter_all_changes()
        .map(|c| DiffLine {
            tag: match c.tag() {
                similar::ChangeTag::Equal => LineTag::Same,
                similar::ChangeTag::Delete => LineTag::Local,
                similar::ChangeTag::Insert => LineTag::Remote,
            },
            text: c.value().trim_end_matches('\n').to_string(),
        })
        .collect()
}

/// Rebuild text from a diff, keeping `Same` lines plus the lines whose index
/// is in `keep` (the user's ticks in the merge view).
pub fn apply_line_picks(diff: &[DiffLine], keep: &BTreeSet<usize>) -> String {
    diff.iter()
        .enumerate()
        .filter(|(i, l)| l.tag == LineTag::Same || keep.contains(i))
        .map(|(_, l)| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn stale_editor_save_keeps_the_other_devices_fields() {
        // S-7/C114: editor opened on v0; the phone's title + severity arrived; the user
        // changed only the notes.
        let base = json!({"title": "old", "severity": 3, "notes": "a", "tags": []});
        let current = json!({"title": "phone", "severity": 4, "notes": "a", "tags": [], "new": 1});
        let edited = json!({"title": "old", "severity": 3, "notes": "b", "tags": []});
        assert_eq!(rebase_edit(&current, &base, &edited), json!({"title": "phone", "severity": 4, "notes": "b", "tags": [], "new": 1}));
        // A field the user cleared is removed; one they set to the same as base stays.
        let edited = json!({"title": "old", "severity": 3, "tags": []});
        assert_eq!(rebase_edit(&current, &base, &edited), json!({"title": "phone", "severity": 4, "tags": [], "new": 1}));
        // Both changed the same field: the user's save wins (it is the newest edit).
        let edited = json!({"title": "mine", "severity": 3, "notes": "a", "tags": []});
        assert_eq!(rebase_edit(&current, &base, &edited)["title"], "mine");
    }

    #[test]
    fn edited_fields_drops_untouched_entries() {
        let base: Map<String, Value> = serde_json::from_value(json!({"title": "t", "severity": 3, "steps": [{"id": "1"}]})).unwrap();
        let patch: Map<String, Value> =
            serde_json::from_value(json!({"title": "t", "severity": 3.0, "steps": [{"id": "1"}], "notes": null, "start": null, "list": "x"})).unwrap();
        let out = edited_fields(&patch, &base);
        assert_eq!(Value::Object(out), json!({"list": "x"}));
    }

    #[test]
    fn fields() {
        let l = json!({"title": "a", "done": false, "tag": "x"});
        let r = json!({"title": "b", "done": false, "prio": 1});
        let d = field_diffs(&l, &r);
        assert_eq!(d.iter().map(|f| f.key.as_str()).collect::<Vec<_>>(), ["prio", "tag", "title"]);
        let m = merge_fields(&l, &r, &HashMap::from([("title".into(), Side::Remote), ("prio".into(), Side::Remote)]));
        assert_eq!(m, json!({"title": "b", "done": false, "tag": "x", "prio": 1}));
    }

    #[test]
    fn numbers_compare_by_value() {
        let l = json!({"amount": 5000.0, "list": [{"a": 1.0}], "x": 1});
        let r = json!({"amount": 5000, "list": [{"a": 1}], "x": 1.5});
        let d = field_diffs(&l, &r);
        assert_eq!(d.iter().map(|f| f.key.as_str()).collect::<Vec<_>>(), ["x"]);
        assert!(!json_eq(&json!(-1), &json!(u64::MAX)));
    }

    #[test]
    fn lines() {
        let d = line_diff("a\nb\nc\n", "a\nB\nc\n");
        assert_eq!(d.len(), 4);
        let keep: BTreeSet<usize> = d.iter().enumerate().filter(|(_, l)| l.tag == LineTag::Remote).map(|(i, _)| i).collect();
        assert_eq!(apply_line_picks(&d, &keep), "a\nB\nc");
    }
}
