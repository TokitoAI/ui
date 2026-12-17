//! Loading of sparse theme documents into [`Tokens`].
//!
//! A saved theme names a `base` [`Preset`] and lists only the fields that
//! differ. The `Deserialize` impl for [`Tokens`] starts from that preset and
//! overlays each group, one key at a time, so omitted groups and fields keep
//! the preset's values. Colours, palettes and other arrays replace the whole
//! value. The module has no public items of its own: use `serde_json` (or any
//! serde format) on [`Tokens`] directly. See [`Tokens`] for an example.
use super::{Preset, Tokens};
use serde::{de::DeserializeOwned, de::Error, Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

/// Only objects inherit individual keys. Colours, palettes and other arrays
/// replace the whole value, and malformed overrides still reach the type checker.
fn overlay(defaults: &mut Value, overrides: Value) {
    match (defaults, overrides) {
        (Value::Object(base), Value::Object(fields)) => {
            for (key, value) in fields {
                overlay(base.entry(key).or_insert(Value::Null), value);
            }
        }
        (base, value) => *base = value,
    }
}

fn apply<T: Serialize + DeserializeOwned>(
    fields: &mut Map<String, Value>,
    key: &str,
    group: &mut T,
) -> serde_json::Result<()> {
    if let Some(overrides) = fields.remove(key) {
        let mut resolved = serde_json::to_value(&*group)?;
        overlay(&mut resolved, overrides);
        *group = serde_json::from_value(resolved)?;
    }
    Ok(())
}

impl<'de> Deserialize<'de> for Tokens {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut fields = Map::deserialize(deserializer)?;
        let base: Preset = match fields.remove("base") {
            Some(value) => serde_json::from_value(value).map_err(D::Error::custom)?,
            // Earlier documents recorded only the dark/light flag.
            None if fields.get("colors").and_then(|c| c["dark"].as_bool()) == Some(false) => {
                Preset::Light
            }
            None => Preset::Dark,
        };
        let mut theme = base.tokens();
        apply(&mut fields, "colors", &mut theme.colors).map_err(D::Error::custom)?;
        apply(&mut fields, "opacity", &mut theme.opacity).map_err(D::Error::custom)?;
        apply(&mut fields, "sizes", &mut theme.sizes).map_err(D::Error::custom)?;
        apply(&mut fields, "spacing", &mut theme.spacing).map_err(D::Error::custom)?;
        apply(&mut fields, "radius", &mut theme.radius).map_err(D::Error::custom)?;
        apply(&mut fields, "typography", &mut theme.typography).map_err(D::Error::custom)?;
        apply(&mut fields, "motion", &mut theme.motion).map_err(D::Error::custom)?;
        apply(&mut fields, "elevation", &mut theme.elevation).map_err(D::Error::custom)?;
        apply(&mut fields, "feedback", &mut theme.feedback).map_err(D::Error::custom)?;
        apply(&mut fields, "keyboard", &mut theme.keyboard).map_err(D::Error::custom)?;
        #[cfg(feature = "studio")]
        apply(&mut fields, "studio", &mut theme.studio).map_err(D::Error::custom)?;
        Ok(theme)
    }
}
