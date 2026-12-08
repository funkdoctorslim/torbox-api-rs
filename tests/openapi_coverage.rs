//! Checks that every TorBox OpenAPI path is represented in `src/api/*.rs`.
//!
//! This test needs network access, so it is ignored by default:
//!
//! ```bash
//! cargo test --test openapi_coverage -- --ignored --nocapture
//! ```
//!
//! The `OpenAPI Coverage` workflow runs it on pushes, pull requests and a
//! weekly schedule so new API routes show up as a failing test.

use std::collections::BTreeSet;
use std::fs;

const SPEC_URL: &str = "https://api.torbox.app/openapi.json";

/// Paths that the SDK intentionally does not call.
const IGNORED_PATHS: &[(&str, &str)] = &[
    (
        "integration/oauth/{}",
        "browser redirect endpoint; the SDK registers and unregisters links instead",
    ),
    (
        "integration/oauth/{}/callback",
        "browser OAuth callback handled by TorBox",
    ),
    (
        "integration/oauth/{}/success",
        "browser OAuth success page handled by TorBox",
    ),
    (
        "torrents/controlqueued",
        "deprecated; use queued/controlqueued",
    ),
    ("torrents/getqueued", "deprecated; use queued/getqueued"),
];

const ROUTE_PREFIXES: &[&str] = &[
    "assistant/",
    "changelogs/",
    "downloads/",
    "integration/",
    "notifications/",
    "queued/",
    "rss/",
    "speedtest",
    "stats",
    "stream/",
    "tags/",
    "torrents/",
    "usenet/",
    "user/",
    "vendors/",
    "webdl/",
];

#[tokio::test]
#[ignore = "requires network access to https://api.torbox.app/openapi.json"]
async fn openapi_paths_have_sdk_coverage() {
    let spec: serde_json::Value = reqwest::get(SPEC_URL)
        .await
        .expect("fetch TorBox OpenAPI spec")
        .json()
        .await
        .expect("parse TorBox OpenAPI spec");

    let spec_paths: BTreeSet<String> = spec["paths"]
        .as_object()
        .expect("OpenAPI spec has a paths object")
        .keys()
        .map(|path| normalize_spec_path(path))
        .collect();
    let sdk_paths = sdk_paths();

    let ignored: BTreeSet<String> = IGNORED_PATHS
        .iter()
        .map(|(path, _)| (*path).to_string())
        .collect();

    for (path, reason) in IGNORED_PATHS {
        assert!(
            spec_paths.contains(*path),
            "ignored path '{path}' ({reason}) is not in the OpenAPI spec; remove it from IGNORED_PATHS"
        );
    }

    let missing: Vec<&String> = spec_paths
        .difference(&sdk_paths)
        .filter(|path| !ignored.contains(*path))
        .collect();
    assert!(
        missing.is_empty(),
        "SDK is missing {} TorBox OpenAPI path(s):\n{}",
        missing.len(),
        missing
            .iter()
            .map(|path| format!("  - {path}"))
            .collect::<Vec<_>>()
            .join("\n")
    );

    let extra: Vec<&String> = sdk_paths.difference(&spec_paths).collect();
    assert!(
        extra.is_empty(),
        "SDK contains {} path(s) that are not in the TorBox OpenAPI spec:\n{}",
        extra.len(),
        extra
            .iter()
            .map(|path| format!("  - {path}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

fn normalize_spec_path(path: &str) -> String {
    let path = path
        .strip_prefix("/v1/api/")
        .unwrap_or_else(|| path.strip_prefix("/v1/api").unwrap_or(path));
    normalize_template(path)
}

fn normalize_template(path: &str) -> String {
    let mut normalized = String::with_capacity(path.len());
    let mut in_parameter = false;
    for character in path.chars() {
        match character {
            '{' => {
                in_parameter = true;
                normalized.push('{');
            }
            '}' => {
                in_parameter = false;
                normalized.push('}');
            }
            _ if in_parameter => {}
            _ => normalized.push(character),
        }
    }
    normalized
}

fn sdk_paths() -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    let entries = fs::read_dir("src/api").expect("read src/api");
    for entry in entries {
        let path = entry.expect("read src/api entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("rs") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("read API source");
        for line in source.lines() {
            for marker in [
                ".url(",
                ".get(",
                ".post(",
                ".post_sse(",
                ".put(",
                ".delete(",
                ".patch(",
                "format!(",
            ] {
                let Some(position) = line.find(marker) else {
                    continue;
                };
                let rest = &line[position + marker.len()..];
                let Some(start) = rest.find('"') else {
                    continue;
                };
                let rest = &rest[start + 1..];
                let Some(end) = rest.find('"') else {
                    continue;
                };
                let candidate = &rest[..end];
                if candidate == "/"
                    || ROUTE_PREFIXES
                        .iter()
                        .any(|prefix| candidate.starts_with(prefix))
                {
                    paths.insert(normalize_template(candidate));
                }
            }
        }
    }
    paths
}
