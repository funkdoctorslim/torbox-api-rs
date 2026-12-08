use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// Maps `null` to `T::default()` while still accepting the normal JSON shape.
pub(crate) fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

/// Accepts an integer, a float, a numeric string, a bool or null.
pub(crate) fn flex_i64<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => 0,
        Some(Value::Number(number)) => number_to_i64(&number),
        Some(Value::String(text)) => text
            .trim()
            .parse::<i64>()
            .or_else(|_| text.trim().parse::<f64>().map(|value| value as i64))
            .unwrap_or_default(),
        Some(Value::Bool(value)) => i64::from(value),
        _ => 0,
    })
}

/// Accepts an unsigned integer, a float, a numeric string, a bool or null.
pub(crate) fn flex_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => 0,
        Some(Value::Number(number)) => number_to_u64(&number),
        Some(Value::String(text)) => text
            .trim()
            .parse::<u64>()
            .or_else(|_| {
                text.trim()
                    .parse::<f64>()
                    .map(|value| value.max(0.0) as u64)
            })
            .unwrap_or_default(),
        Some(Value::Bool(value)) => u64::from(value),
        _ => 0,
    })
}

/// Accepts a float, an integer, a numeric string, a bool or null.
pub(crate) fn flex_f64<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => 0.0,
        Some(Value::Number(number)) => number.as_f64().unwrap_or_default(),
        Some(Value::String(text)) => text.trim().parse::<f64>().unwrap_or_default(),
        Some(Value::Bool(value)) => f64::from(value),
        _ => 0.0,
    })
}

/// Optional variant of [`flex_i64`].
pub(crate) fn flex_opt_i64<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => None,
        Some(Value::Number(number)) => Some(number_to_i64(&number)),
        Some(Value::String(text)) => text
            .trim()
            .parse::<i64>()
            .or_else(|_| text.trim().parse::<f64>().map(|value| value as i64))
            .ok(),
        Some(Value::Bool(value)) => Some(i64::from(value)),
        _ => None,
    })
}

/// Optional variant of [`flex_u64`].
pub(crate) fn flex_opt_u64<'de, D>(deserializer: D) -> Result<Option<u64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => None,
        Some(Value::Number(number)) => Some(number_to_u64(&number)),
        Some(Value::String(text)) => text
            .trim()
            .parse::<u64>()
            .or_else(|_| {
                text.trim()
                    .parse::<f64>()
                    .map(|value| value.max(0.0) as u64)
            })
            .ok(),
        Some(Value::Bool(value)) => Some(u64::from(value)),
        _ => None,
    })
}

/// Optional variant of [`flex_u64`] for `u32` fields.
pub(crate) fn flex_opt_u32<'de, D>(deserializer: D) -> Result<Option<u32>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(flex_opt_u64(deserializer)?.map(|value| value as u32))
}

/// Optional variant of [`flex_f64`].
pub(crate) fn flex_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => None,
        Some(Value::Number(number)) => number.as_f64(),
        Some(Value::String(text)) => text.trim().parse::<f64>().ok(),
        Some(Value::Bool(value)) => Some(f64::from(value)),
        _ => None,
    })
}

fn number_to_i64(number: &serde_json::Number) -> i64 {
    number
        .as_i64()
        .or_else(|| number.as_u64().map(|value| value as i64))
        .or_else(|| number.as_f64().map(|value| value as i64))
        .unwrap_or_default()
}

fn number_to_u64(number: &serde_json::Number) -> u64 {
    number
        .as_u64()
        .or_else(|| number.as_i64().map(|value| value.max(0) as u64))
        .or_else(|| number.as_f64().map(|value| value.max(0.0) as u64))
        .unwrap_or_default()
}
