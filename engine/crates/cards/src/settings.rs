use std::collections::BTreeSet;

use serde_json::Value;

/// `GrantEffect.rid` is -2 when no effect is granted.
const NO_GRANT: i64 = -2;

/// Display text, never behaviour. Names are only text in the section that owns them.
fn is_text(section: &str, name: &str) -> bool {
    matches!(
        (section, name),
        ("action", "InternalDesc" | "StatusText")
            | ("step", "InternalDescription")
            | ("proc", "Description")
            | ("effect.Choices", "ButtonText")
    )
}

/// Every non-default setting one raw V3 action uses, as `"<section>.<Field>"`.
///
/// Every key of the action and of each step is walked, so a key this code has
/// never heard of is reported too. Scalars directly on the action are
/// `action.<key>` and on a step `step.<key>`. Any other object or list is a
/// section named by its key. `proc`, `details`, `target`, `targetOverrides`
/// and `effect` are the sections the sim defines. A non-empty `effect.Choices`
/// is also listed as `effect.Choices`, so a choice whose fields are all
/// default still counts.
pub fn settings_of(raw_action: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(action) = raw_action.as_object() else {
        return out;
    };
    for (key, value) in action {
        match key.as_str() {
            "steps" => {
                for step in array(Some(value)) {
                    collect_step(&mut out, step);
                }
            }
            _ => collect_key(&mut out, "action", key, value),
        }
    }
    out
}

fn collect_step(out: &mut BTreeSet<String>, step: &Value) {
    let Some(step) = step.as_object() else {
        if !is_default(step) {
            out.insert("steps".to_owned());
        }
        return;
    };
    for (key, value) in step {
        collect_key(out, "step", key, value);
    }
}

/// One key of an action or step: a scalar is `<owner>.<key>`, an object or list is its own section.
fn collect_key(out: &mut BTreeSet<String>, owner: &str, key: &str, value: &Value) {
    if is_text(owner, key) {
        return;
    }
    match value {
        Value::Object(_) => collect(out, key, value),
        Value::Array(items) => {
            for item in items {
                if item.is_object() {
                    collect(out, key, item);
                } else if !is_default(item) {
                    out.insert(format!("{owner}.{key}"));
                }
            }
        }
        _ if !is_default(value) => {
            out.insert(format!("{owner}.{key}"));
        }
        _ => {}
    }
}

fn array(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn collect(out: &mut BTreeSet<String>, section: &str, fields: &Value) {
    let Some(fields) = fields.as_object() else {
        return;
    };
    for (name, value) in fields {
        if is_text(section, name) {
            continue;
        }
        let is_set = match (section, name.as_str()) {
            ("effect", "GrantEffect") => value.get("rid").and_then(Value::as_i64).unwrap_or(NO_GRANT) != NO_GRANT,
            ("effect", "Choices") => {
                for choice in value.as_array().into_iter().flatten() {
                    collect(out, "effect.Choices", choice);
                }
                !is_default(value)
            }
            _ => !is_default(value),
        };
        if is_set {
            out.insert(format!("{section}.{name}"));
        }
    }
}

/// The C# default of a value: false, 0, "", null, an empty list, or a struct of defaults.
/// -1 is not a default: here it means "cost -1" and similar real values.
fn is_default(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.values().all(is_default),
    }
}
