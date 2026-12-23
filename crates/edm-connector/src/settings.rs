// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

use crate::manifest::Field;
use serde_json::{Map, Value as Json};
use std::fmt;

/// A text a person keeps to themselves. It has no `Display`, and `Debug` does not write it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// The text itself, to send to the connector it belongs to and nowhere else.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(…)")
    }
}

/// A setting's value, checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// On or off.
    Bool(bool),
    /// A text, or the chosen option of a list.
    Text(String),
    /// A whole number.
    Int(i64),
    /// A secret.
    Secret(Secret),
}

/// One setting with its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Set {
    /// The setting's name.
    pub key: String,
    /// What kind it is.
    pub tag: Tag,
    /// What it is now.
    pub value: Value,
}

/// A connector's settings, in the order its manifest lists them.
pub type Values = Vec<Set>;

/// What a person gave for each setting, with the default where they gave nothing. An error names
/// the setting; a key the connector does not know is left out.
pub fn validate_settings(
    fields: &[Field],
    given: &Map<String, Json>,
) -> Result<Values, (String, Wrong)> {
    fields
        .iter()
        .map(|field| {
            let fault = |wrong| (field.key.clone(), wrong);
            let value = given
                .get(&field.key)
                .filter(|value| !value.is_null())
                .or(field.default.as_ref())
                .unwrap_or(&Json::Null);
            field.check(value).map_err(fault)?;
            let value = match value {
                Json::Bool(on) => Value::Bool(*on),
                Json::String(text) if field.tag == Tag::Secret => {
                    Value::Secret(Secret(text.clone()))
                }
                Json::String(text) => Value::Text(text.clone()),
                other => Value::Int(other.as_i64().ok_or_else(|| fault(Wrong::Kind))?),
            };
            Ok(Set {
                key: field.key.clone(),
                tag: field.tag,
                value,
            })
        })
        .collect()
}

/// The settings as a log may have them.
pub fn log_line(values: &Values) -> String {
    let shown: Vec<String> = values
        .iter()
        .map(|set| match (redact_for_log(set.tag), &set.value) {
            (Shown::Value, Value::Bool(on)) => format!("{}={on}", set.key),
            (Shown::Value, Value::Int(number)) => format!("{}={number}", set.key),
            (Shown::Value, Value::Text(text)) => format!("{}={text}", set.key),
            (Shown::Hidden, _) | (_, Value::Secret(_)) => format!("{}=•••", set.key),
        })
        .collect();
    shown.join(", ")
}

/// What a setting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Tag {
    /// On or off.
    Bool,
    /// A text.
    String,
    /// A text that is never shown or written in a log.
    Secret,
    /// A whole number.
    Int,
    /// One of a list of options.
    Select,
}

/// What was given for it, as JSON has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Given {
    /// `true` or `false`.
    Bool,
    /// A string.
    Text,
    /// A whole number.
    Int,
    /// `null`, or left out.
    Nothing,
    /// Anything else: a list, an object, a fraction.
    Other,
}

/// Why a value cannot be the setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrong {
    /// Nothing was given.
    Missing,
    /// It is another kind of value.
    Kind,
    /// It is outside its range or its options.
    Range,
}

/// Whether what was given can be the setting: `fits` is whether it is in its range, its length or
/// its options.
#[cfg_attr(kani, kani::ensures(|got: &Result<Tag, Wrong>| match got {
    Ok(tag) => *tag == want && fits && matches!((want, given),
        (Tag::Bool, Given::Bool) | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text)),
    Err(Wrong::Missing) => given == Given::Nothing,
    Err(Wrong::Range) => !fits,
    Err(Wrong::Kind) => given != Given::Nothing,
}))]
pub fn check(want: Tag, given: Given, fits: bool) -> Result<Tag, Wrong> {
    match (want, given) {
        (_, Given::Nothing) => Err(Wrong::Missing),
        (Tag::Bool, Given::Bool)
        | (Tag::Int, Given::Int)
        | (Tag::String | Tag::Secret | Tag::Select, Given::Text) => {
            if fits {
                Ok(want)
            } else {
                Err(Wrong::Range)
            }
        }
        _ => Err(Wrong::Kind),
    }
}

/// How a setting's value may be written in a log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    /// As it is.
    Value,
    /// As dots.
    Hidden,
}

/// A secret is never written; nor is a text, which a person may have pasted one into.
#[cfg_attr(kani, kani::ensures(|got: &Shown|
    !matches!(tag, Tag::Secret | Tag::String) || *got == Shown::Hidden))]
pub fn redact_for_log(tag: Tag) -> Shown {
    match tag {
        Tag::Bool | Tag::Int | Tag::Select => Shown::Value,
        Tag::Secret | Tag::String => Shown::Hidden,
    }
}

#[cfg(kani)]
mod verification {
    use super::*;

    #[kani::proof_for_contract(check)]
    fn verify_check() {
        let got = check(kani::any(), kani::any(), kani::any());
        kani::cover!(got == Ok(Tag::Secret), "a secret passes");
        kani::cover!(got == Err(Wrong::Kind), "a wrong kind is refused");
        kani::cover!(got == Err(Wrong::Range), "one out of range is refused");
    }

    #[kani::proof_for_contract(redact_for_log)]
    fn verify_redact_for_log() {
        let shown = redact_for_log(kani::any());
        kani::cover!(shown == Shown::Hidden, "hidden");
        kani::cover!(shown == Shown::Value, "shown");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields() -> Vec<Field> {
        serde_json::from_value(json!([
            {"key": "wait", "type": "bool", "label": "Wait", "default": true},
            {"key": "name", "type": "string", "label": "Name", "default": ""},
            {"key": "many", "type": "int", "label": "Many", "min": 1, "max": 9, "default": 2},
            {"key": "size", "type": "select", "label": "Size", "default": "s",
             "options": [{"value": "s", "label": "Small"}, {"value": "l", "label": "Large"}]},
            {"key": "api_key", "type": "secret", "label": "Key"}
        ]))
        .unwrap()
    }

    fn given(more: Json) -> Result<Values, (String, Wrong)> {
        let mut all = json!({"api_key": "hunter2"});
        for (key, value) in more.as_object().unwrap() {
            all[key] = value.clone();
        }
        validate_settings(&fields(), all.as_object().unwrap())
    }

    #[test]
    fn each_kind_is_checked() {
        let values = given(json!({"many": 9, "size": "l", "unknown": 1, "wait": null})).unwrap();
        let values: Vec<Value> = values.into_iter().map(|set| set.value).collect();
        assert_eq!(
            values,
            [
                Value::Bool(true),
                Value::Text(String::new()),
                Value::Int(9),
                Value::Text("l".to_owned()),
                Value::Secret(Secret("hunter2".to_owned())),
            ]
        );
        for (key, value, wrong) in [
            ("wait", json!(1), Wrong::Kind),
            ("name", json!(["a"]), Wrong::Kind),
            ("many", json!("3"), Wrong::Kind),
            ("many", json!(1.5), Wrong::Kind),
            ("many", json!(0), Wrong::Range),
            ("many", json!(10), Wrong::Range),
            ("size", json!("m"), Wrong::Range),
            ("api_key", json!(null), Wrong::Missing),
        ] {
            assert_eq!(
                given(json!({key: value})),
                Err((key.to_owned(), wrong)),
                "{key}"
            );
        }
    }

    #[test]
    fn a_secret_is_never_written() {
        let values = given(json!({"name": "pasted-key"})).unwrap();
        let line = log_line(&values);
        assert_eq!(line, "wait=true, name=•••, many=2, size=s, api_key=•••");
        assert!(!format!("{values:?}").contains("hunter2"));
        assert!(matches!(&values[4].value, Value::Secret(key) if key.reveal() == "hunter2"));
    }
}
