//! Data for the conflict screen (Keep A / Keep B / Merge field by field, line diff
//! for long text). A = this device's version, B = the other device's.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use selfkit_core::conflict::{self, DiffLine, Side};
use selfkit_core::store::Resolution;
use selfkit_core::{Error, Result, Store};

/// Strings with a newline or longer than this get a line diff.
const LONG_TEXT: usize = 80;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Version {
    pub device_id: String,
    pub updated_at: i64,
    pub tz_offset: i32,
    pub deleted: bool,
    pub data: Value,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FieldView {
    pub key: String,
    pub a: Option<Value>,
    pub b: Option<Value>,
    /// Present for long text on both sides: tick lines to keep.
    pub lines: Option<Vec<DiffLine>>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ConflictView {
    /// Which DB: the app's own name or "settings".
    pub store: String,
    pub id: String,
    pub collection: String,
    /// "server" or "peer".
    pub source: String,
    pub a: Version,
    pub b: Version,
    /// Only fields that differ.
    pub fields: Vec<FieldView>,
    /// Field names that are equal on both sides.
    pub same: Vec<String>,
    /// One side deleted the item (edit vs delete).
    pub delete_vs_edit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "choice", rename_all = "snake_case")]
pub enum Choice {
    KeepA,
    KeepB,
    /// `fields`: field -> "a" | "b" (unlisted fields keep A).
    /// `lines`: field -> indices into that field's `lines` to keep (Same lines always stay).
    Merge {
        #[serde(default)]
        fields: HashMap<String, String>,
        #[serde(default)]
        lines: HashMap<String, BTreeSet<usize>>,
    },
}

/// Bookkeeping fields the user never picks between (bugs.md QA-U2): they follow the
/// chosen version (Merge keeps A's, which the store restamps anyway).
fn hidden(key: &str) -> bool {
    matches!(key, "id" | "created_at" | "updated_at" | "tz_offset" | selfkit_core::settings::LEGACY_CLOCK)
}

fn is_long(v: &Option<Value>) -> bool {
    matches!(v, Some(Value::String(s)) if s.contains('\n') || s.chars().count() > LONG_TEXT)
}

pub fn view(store_name: &str, store: &Store) -> Result<Vec<ConflictView>> {
    let mut out = vec![];
    for c in store.conflicts()? {
        let diffs = conflict::field_diffs(&c.local.data, &c.remote.data);
        let fields = diffs
            .into_iter()
            .filter(|d| !hidden(&d.key))
            .map(|d| {
                let lines = (is_long(&d.local) && is_long(&d.remote)).then(|| {
                    conflict::line_diff(d.local.as_ref().and_then(Value::as_str).unwrap_or(""), d.remote.as_ref().and_then(Value::as_str).unwrap_or(""))
                });
                FieldView { key: d.key, a: d.local, b: d.remote, lines }
            })
            .collect::<Vec<_>>();
        let same = c
            .local
            .data
            .as_object()
            .map(|o| o.keys().filter(|k| !hidden(k) && !fields.iter().any(|f| &f.key == *k)).cloned().collect())
            .unwrap_or_default();
        let v = |r: &selfkit_core::Record| Version {
            device_id: r.device_id.clone(),
            updated_at: r.updated_at,
            tz_offset: r.tz_offset,
            deleted: r.deleted,
            data: r.data.clone(),
        };
        out.push(ConflictView {
            store: store_name.into(),
            id: c.local.id.clone(),
            collection: c.local.collection.clone(),
            source: c.source.clone(),
            delete_vs_edit: c.local.deleted != c.remote.deleted,
            a: v(&c.local),
            b: v(&c.remote),
            fields,
            same,
        });
    }
    Ok(out)
}

pub fn resolve(store: &Store, id: &str, choice: &Choice) -> Result<()> {
    let how = match choice {
        // Keeping our edit over the other side's delete brings the item back everywhere.
        Choice::KeepA => Resolution::KeepLocal,
        Choice::KeepB => Resolution::KeepRemote,
        Choice::Merge { fields, lines } => {
            let c = store.conflicts()?.into_iter().find(|c| c.local.id == id).ok_or_else(|| Error::NotFound(id.into()))?;
            let picks: HashMap<String, Side> = fields
                .iter()
                .map(|(k, s)| (k.clone(), if s.eq_ignore_ascii_case("b") { Side::Remote } else { Side::Local }))
                .collect();
            let mut merged = conflict::merge_fields(&c.local.data, &c.remote.data, &picks);
            for (k, keep) in lines {
                let (a, b) = (c.local.data.get(k).and_then(Value::as_str), c.remote.data.get(k).and_then(Value::as_str));
                if let (Some(a), Some(b)) = (a, b) {
                    let text = conflict::apply_line_picks(&conflict::line_diff(a, b), keep);
                    if let Some(o) = merged.as_object_mut() {
                        o.insert(k.clone(), Value::String(text));
                    }
                }
            }
            Resolution::Merged(merged)
        }
    };
    store.resolve_conflict(id, how)

}

#[cfg(test)]
mod tests {
    use super::*;
    use selfkit_core::conflict::LineTag;
    use selfkit_core::store::Applied;
    use serde_json::json;

    const ID: &str = "n-2026-10-23";

    /// Same Chrono day note edited on A and B: short `text` and long `notes` changed on
    /// both (the long text keeps it a conflict instead of an automatic field merge).
    fn pair() -> (Store, Store) {
        let a = Store::open_in_memory("chrono", "A", &[]).unwrap();
        let b = Store::open_in_memory("chrono", "B", &[]).unwrap();
        let r0 = a.put("day_notes", Some(ID), &json!({"day": "2026-10-23", "text": "base", "notes": "one\ntwo"})).unwrap();
        b.apply_peer(&r0).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        let xa = a.put("day_notes", Some(ID), &json!({"day": "2026-10-23", "text": "from A", "notes": "one\ntwo A"})).unwrap();
        let xb = b.put("day_notes", Some(ID), &json!({"day": "2026-10-23", "text": "from B", "notes": "one\ntwo B"})).unwrap();
        assert_eq!(a.apply_peer(&xb).unwrap(), Applied::Conflict);
        assert_eq!(b.apply_peer(&xa).unwrap(), Applied::Conflict);
        (a, b)
    }

    /// Merge exactly like the conflict screen: every field "a" unless picked, long text
    /// with this device's lines ticked.
    fn merge(s: &Store, pick_b: &[&str]) -> Choice {
        let v = view("chrono", s).unwrap().pop().unwrap();
        let mut fields: HashMap<String, String> = HashMap::new();
        let mut lines: HashMap<String, BTreeSet<usize>> = HashMap::new();
        for f in &v.fields {
            fields.insert(f.key.clone(), if pick_b.contains(&f.key.as_str()) { "b" } else { "a" }.to_string());
            if let Some(ls) = &f.lines {
                lines.insert(f.key.clone(), ls.iter().enumerate().filter(|(_, l)| l.tag == LineTag::Local).map(|(i, _)| i).collect());
            }
        }
        Choice::Merge { fields, lines }
    }

    #[test]
    fn merge_take_b_text_on_either_device() {
        // R-7 (long-run sim): "Merge, take B's text" must give the other device's text, on
        // whichever device resolves (A/B are relative to the resolving device).
        let (a, b) = pair();
        resolve(&a, ID, &merge(&a, &["text"])).unwrap();
        let ra = a.get(ID).unwrap().unwrap();
        assert_eq!((ra.data["text"].as_str(), ra.data["notes"].as_str()), (Some("from B"), Some("one\ntwo A")));
        let (a2, b2) = pair();
        resolve(&b2, ID, &merge(&b2, &["text"])).unwrap();
        let rb = b2.get(ID).unwrap().unwrap();
        assert_eq!((rb.data["text"].as_str(), rb.data["notes"].as_str()), (Some("from A"), Some("one\ntwo B")));
        // The other device takes the merged version and its own conflict clears (S-10 path).
        assert_eq!(a2.apply_peer(&rb).unwrap(), Applied::Updated);
        assert!(a2.conflicts().unwrap().is_empty());
        assert_eq!(a2.get(ID).unwrap().unwrap().data, rb.data);
        // And on the first pair: B receives A's merge.
        assert_eq!(b.apply_peer(&ra).unwrap(), Applied::Updated);
        assert!(b.conflicts().unwrap().is_empty());
        assert_eq!(b.get(ID).unwrap().unwrap().data["text"], "from B");
    }

    #[test]
    fn merge_with_b_lines_ticked() {
        let (a, _b) = pair();
        let v = view("chrono", &a).unwrap().pop().unwrap();
        let notes = v.fields.iter().find(|f| f.key == "notes").unwrap();
        let only_b: BTreeSet<usize> =
            notes.lines.as_ref().unwrap().iter().enumerate().filter(|(_, l)| l.tag == LineTag::Remote).map(|(i, _)| i).collect();
        let choice = Choice::Merge {
            fields: HashMap::from([("text".to_string(), "b".to_string())]),
            lines: HashMap::from([("notes".to_string(), only_b)]),
        };
        resolve(&a, ID, &choice).unwrap();
        let r = a.get(ID).unwrap().unwrap();
        assert_eq!((r.data["text"].as_str(), r.data["notes"].as_str()), (Some("from B"), Some("one\ntwo B")));
    }
}
