use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use url::Url;

/// How several `tag` filters combine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TagMatch {
    /// Keep items that have at least one of the requested tags.
    #[default]
    Any,
    /// Keep items that have every requested tag.
    All,
}

impl TagMatch {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Any => "any",
            Self::All => "all",
        }
    }
}

impl fmt::Display for TagMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Comparison operator used by the numeric download filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterOp {
    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
}

impl FilterOp {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::Eq => "eq",
        }
    }
}

impl fmt::Display for FilterOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A whole-number comparison, encoded as `op:number` in the query string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberFilter {
    pub op: FilterOp,
    pub value: i64,
}

impl NumberFilter {
    pub const fn new(op: FilterOp, value: i64) -> Self {
        Self { op, value }
    }

    pub const fn gt(value: i64) -> Self {
        Self::new(FilterOp::Gt, value)
    }

    pub const fn gte(value: i64) -> Self {
        Self::new(FilterOp::Gte, value)
    }

    pub const fn lt(value: i64) -> Self {
        Self::new(FilterOp::Lt, value)
    }

    pub const fn lte(value: i64) -> Self {
        Self::new(FilterOp::Lte, value)
    }

    pub const fn eq(value: i64) -> Self {
        Self::new(FilterOp::Eq, value)
    }
}

impl fmt::Display for NumberFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.op, self.value)
    }
}

impl FromStr for NumberFilter {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (op, value) = s
            .split_once(':')
            .ok_or_else(|| format!("expected 'op:number', got '{s}'"))?;
        let op = parse_op(op)?;
        let value = value
            .parse::<i64>()
            .map_err(|_| format!("invalid whole number in '{s}'"))?;
        Ok(Self { op, value })
    }
}

/// A decimal comparison (0..=1), used for torrent progress.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProgressFilter {
    pub op: FilterOp,
    pub value: f64,
}

impl ProgressFilter {
    pub const fn new(op: FilterOp, value: f64) -> Self {
        Self { op, value }
    }

    pub const fn gt(value: f64) -> Self {
        Self::new(FilterOp::Gt, value)
    }

    pub const fn gte(value: f64) -> Self {
        Self::new(FilterOp::Gte, value)
    }

    pub const fn lt(value: f64) -> Self {
        Self::new(FilterOp::Lt, value)
    }

    pub const fn lte(value: f64) -> Self {
        Self::new(FilterOp::Lte, value)
    }

    pub const fn eq(value: f64) -> Self {
        Self::new(FilterOp::Eq, value)
    }
}

impl fmt::Display for ProgressFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.op, self.value)
    }
}

impl FromStr for ProgressFilter {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (op, value) = s
            .split_once(':')
            .ok_or_else(|| format!("expected 'op:number', got '{s}'"))?;
        let op = parse_op(op)?;
        let value = value
            .parse::<f64>()
            .map_err(|_| format!("invalid decimal in '{s}'"))?;
        Ok(Self { op, value })
    }
}

fn parse_op(op: &str) -> Result<FilterOp, String> {
    match op {
        "gt" => Ok(FilterOp::Gt),
        "gte" => Ok(FilterOp::Gte),
        "lt" => Ok(FilterOp::Lt),
        "lte" => Ok(FilterOp::Lte),
        "eq" => Ok(FilterOp::Eq),
        other => Err(format!(
            "unknown comparison '{other}', expected gt, gte, lt, lte or eq"
        )),
    }
}

/// Filters shared by the torrent, Usenet, web download and unified download lists.
///
/// Every field is optional. TorBox combines the filters with AND, and repeated
/// values are sent as repeated query parameters.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DownloadFilters {
    pub active: Option<bool>,
    pub cached: Option<bool>,
    pub airlocked: Option<bool>,
    pub has_tags: Option<bool>,
    pub tags: Vec<String>,
    pub tag_match: Option<TagMatch>,
    pub download_states: Vec<String>,
    pub progress: Vec<ProgressFilter>,
    pub download_speed: Vec<NumberFilter>,
    pub eta: Vec<NumberFilter>,
    pub size: Vec<NumberFilter>,
    /// Include each item's files (and, on the unified list, `expires_at`).
    pub files: Option<bool>,
}

impl DownloadFilters {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    pub fn cached(mut self, value: bool) -> Self {
        self.cached = Some(value);
        self
    }

    pub fn airlocked(mut self, value: bool) -> Self {
        self.airlocked = Some(value);
        self
    }

    pub fn has_tags(mut self, value: bool) -> Self {
        self.has_tags = Some(value);
        self
    }

    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tags.push(tag.into());
        self
    }

    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags.extend(tags.into_iter().map(Into::into));
        self
    }

    pub fn tag_match(mut self, value: TagMatch) -> Self {
        self.tag_match = Some(value);
        self
    }

    pub fn download_state(mut self, state: impl Into<String>) -> Self {
        self.download_states.push(state.into());
        self
    }

    pub fn progress(mut self, filter: ProgressFilter) -> Self {
        self.progress.push(filter);
        self
    }

    pub fn download_speed(mut self, filter: NumberFilter) -> Self {
        self.download_speed.push(filter);
        self
    }

    pub fn eta(mut self, filter: NumberFilter) -> Self {
        self.eta.push(filter);
        self
    }

    pub fn size(mut self, filter: NumberFilter) -> Self {
        self.size.push(filter);
        self
    }

    pub fn files(mut self, value: bool) -> Self {
        self.files = Some(value);
        self
    }

    /// Appends every configured filter to `url` as query parameters.
    pub fn append_to(&self, url: &mut Url) {
        if self.active.is_none()
            && self.cached.is_none()
            && self.airlocked.is_none()
            && self.has_tags.is_none()
            && self.tags.is_empty()
            && self.tag_match.is_none()
            && self.download_states.is_empty()
            && self.progress.is_empty()
            && self.download_speed.is_empty()
            && self.eta.is_empty()
            && self.size.is_empty()
            && self.files.is_none()
        {
            return;
        }
        let mut pairs = url.query_pairs_mut();
        for (name, value) in [
            ("active", self.active),
            ("cached", self.cached),
            ("airlocked", self.airlocked),
            ("has_tags", self.has_tags),
            ("files", self.files),
        ] {
            if let Some(value) = value {
                pairs.append_pair(name, if value { "true" } else { "false" });
            }
        }
        for tag in &self.tags {
            pairs.append_pair("tag", tag);
        }
        if let Some(tag_match) = self.tag_match {
            pairs.append_pair("tag_match", tag_match.as_str());
        }
        for state in &self.download_states {
            pairs.append_pair("download_state", state);
        }
        for filter in &self.progress {
            pairs.append_pair("progress", &filter.to_string());
        }
        for (name, filters) in [
            ("download_speed", &self.download_speed),
            ("eta", &self.eta),
            ("size", &self.size),
        ] {
            for filter in filters {
                pairs.append_pair(name, &filter.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_number_filters() {
        assert_eq!(
            "gte:1024".parse::<NumberFilter>().unwrap(),
            NumberFilter::gte(1024)
        );
        assert_eq!(
            "0.5:gte".parse::<ProgressFilter>().unwrap_err(),
            "unknown comparison '0.5', expected gt, gte, lt, lte or eq"
        );
        assert_eq!(
            "gte:0.5".parse::<ProgressFilter>().unwrap(),
            ProgressFilter::gte(0.5)
        );
    }

    #[test]
    fn appends_filters() {
        let mut url = Url::parse("https://example.test/downloads").unwrap();
        DownloadFilters::new()
            .cached(true)
            .tag("models")
            .tag("favorites")
            .tag_match(TagMatch::All)
            .download_state("completed")
            .progress(ProgressFilter::gte(0.5))
            .size(NumberFilter::gt(1024))
            .append_to(&mut url);

        let query = url.query().unwrap();
        assert!(query.contains("cached=true"));
        assert!(query.contains("tag=models"));
        assert!(query.contains("tag=favorites"));
        assert!(query.contains("tag_match=all"));
        assert!(query.contains("download_state=completed"));
        assert!(query.contains("progress=gte%3A0.5"));
        assert!(query.contains("size=gt%3A1024"));
    }
}
