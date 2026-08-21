use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + serde::Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    let opt = Option::deserialize(deserializer)?;
    Ok(opt.unwrap_or_default())
}

/// Represents the possible download states of a torrent in TorBox.
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub enum DownloadState {
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "uploading")]
    Uploading,
    #[serde(rename = "stalled (no seeds)")]
    Stalled,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "metaDL")]
    MetaDL,
    #[serde(rename = "checkingResumeData")]
    CheckingResumeData,
    #[serde(untagged)]
    Other(String),
}

impl Default for DownloadState {
    fn default() -> Self {
        DownloadState::Other("unknown".to_string())
    }
}

impl fmt::Display for DownloadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadState::Downloading => write!(f, "downloading"),
            DownloadState::Uploading => write!(f, "uploading"),
            DownloadState::Stalled => write!(f, "stalled (no seeds)"),
            DownloadState::Paused => write!(f, "paused"),
            DownloadState::Completed => write!(f, "completed"),
            DownloadState::Cached => write!(f, "cached"),
            DownloadState::MetaDL => write!(f, "metaDL"),
            DownloadState::CheckingResumeData => write!(f, "checkingResumeData"),
            DownloadState::Other(s) => write!(f, "{}", s),
        }
    }
}

impl FromStr for DownloadState {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "downloading" => DownloadState::Downloading,
            "uploading" => DownloadState::Uploading,
            "stalled (no seeds)" => DownloadState::Stalled,
            "paused" => DownloadState::Paused,
            "completed" => DownloadState::Completed,
            "cached" => DownloadState::Cached,
            "metaDL" => DownloadState::MetaDL,
            "checkingResumeData" => DownloadState::CheckingResumeData,
            other => DownloadState::Other(other.to_string()),
        })
    }
}

/// Represents a file within a torrent.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TorrentFile {
    pub id: u64,
    pub md5: Option<String>,
    pub hash: Option<String>,
    pub name: String,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub zipped: bool,
    pub s3_path: Option<String>,
    #[serde(default)]
    pub infected: bool,
    #[serde(default)]
    pub mimetype: String,
    #[serde(default)]
    pub short_name: String,
    pub absolute_path: Option<String>,
    pub opensubtitles_hash: Option<String>,
    
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Represents a torrent returned by the TorBox API.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Torrent {
    pub id: u64,
    pub auth_id: Option<String>,
    #[serde(default)]
    pub server: Option<i64>,
    pub hash: Option<String>,
    #[serde(default)]
    pub name: String,
    pub magnet: Option<String>,
    #[serde(default)]
    pub size: i64,
    #[serde(default)]
    pub active: bool,
    
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    
    #[serde(default)]
    pub download_state: DownloadState,
    
    #[serde(default)]
    pub seeds: i64,
    #[serde(default)]
    pub peers: i64,
    #[serde(default)]
    pub ratio: f64,
    #[serde(default)]
    pub progress: f64,
    #[serde(default)]
    pub download_speed: i64,
    #[serde(default)]
    pub upload_speed: i64,
    #[serde(default)]
    pub eta: i64,
    #[serde(default)]
    pub torrent_file: bool,
    pub expires_at: Option<String>,
    #[serde(default)]
    pub download_present: bool,
    
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub files: Vec<TorrentFile>,
    
    pub download_path: Option<String>,
    #[serde(default)]
    pub availability: f64,
    #[serde(default)]
    pub download_finished: bool,
    pub tracker: Option<String>,
    #[serde(default)]
    pub total_uploaded: i64,
    #[serde(default)]
    pub total_downloaded: i64,
    #[serde(default)]
    pub cached: bool,
    pub owner: Option<String>,
    #[serde(default)]
    pub seed_torrent: bool,
    #[serde(default)]
    pub allow_zipped: bool,
    #[serde(default)]
    pub long_term_seeding: bool,
    pub tracker_message: Option<String>,
    pub cached_at: Option<String>,
    #[serde(default)]
    pub private: bool,
    
    #[serde(default)]
    pub alternative_hashes: Option<Vec<String>>,
    
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    
    /// Any additional fields returned by the API that are not explicitly modeled.
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// The response returned when a new torrent is created/added.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CreateTorrentResponse {
    #[serde(alias = "id")]
    pub torrent_id: Option<u64>,
    pub queued_id: Option<u64>,
    pub hash: String,
    pub name: Option<String>,
    pub auth_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ApiResponse;

    #[test]
    fn test_deserialize_torrent_list() {
        let json_data = r#"{
          "success": true,
          "error": null,
          "detail": "Torrent list retrieved successfully.",
          "data": [
            {
              "id": 0,
              "auth_id": "string",
              "server": 0,
              "hash": "string",
              "name": "string",
              "magnet": "string",
              "size": 0,
              "active": false,
              "created_at": "2026-03-08T21:21:28Z",
              "updated_at": "2026-03-08T21:21:41Z",
              "download_state": "stalled (no seeds)",
              "seeds": 0,
              "peers": 0,
              "ratio": 0.0,
              "progress": 0.0,
              "download_speed": 0,
              "upload_speed": 0,
              "eta": 0,
              "torrent_file": true,
              "expires_at": "2026-04-07T21:21:41Z",
              "download_present": true,
              "files": [
                {
                  "id": 0,
                  "md5": "string",
                  "hash": "string",
                  "name": "string",
                  "size": 0,
                  "zipped": false,
                  "s3_path": "string",
                  "infected": false,
                  "mimetype": "string",
                  "short_name": "string",
                  "absolute_path": "string",
                  "opensubtitles_hash": "string"
                }
              ],
              "download_path": "string",
              "availability": 0.0,
              "download_finished": true,
              "tracker": "string",
              "total_uploaded": 0,
              "total_downloaded": 0,
              "cached": true,
              "owner": "string",
              "seed_torrent": false,
              "allow_zipped": true,
              "long_term_seeding": false,
              "tracker_message": "string",
              "cached_at": "2026-04-07T21:21:41Z",
              "private": false,
              "alternative_hashes": [
                "string",
                "string"
              ],
              "tags": [
                "string",
                "string"
              ]
            }
          ]
        }"#;

        let response: ApiResponse<Vec<Torrent>> = serde_json::from_str(json_data).unwrap();
        
        assert!(response.success);
        assert_eq!(response.error_message(), "Torrent list retrieved successfully.");
        
        let torrents = response.data.expect("data should exist");
        assert_eq!(torrents.len(), 1);
        
        let torrent = &torrents[0];
        assert_eq!(torrent.id, 0);
        assert_eq!(torrent.name, "string");
        assert_eq!(torrent.download_state, DownloadState::Stalled);
        assert_eq!(torrent.cached, true);
        
        assert_eq!(torrent.files.len(), 1);
        let file = &torrent.files[0];
        assert_eq!(file.mimetype, "string");
        assert_eq!(file.zipped, false);
    }
    
    #[test]
    fn test_download_state_variants() {
        assert_eq!(serde_json::from_str::<DownloadState>(r#""downloading""#).unwrap(), DownloadState::Downloading);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""uploading""#).unwrap(), DownloadState::Uploading);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""stalled (no seeds)""#).unwrap(), DownloadState::Stalled);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""paused""#).unwrap(), DownloadState::Paused);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""completed""#).unwrap(), DownloadState::Completed);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""cached""#).unwrap(), DownloadState::Cached);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""metaDL""#).unwrap(), DownloadState::MetaDL);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""checkingResumeData""#).unwrap(), DownloadState::CheckingResumeData);
        assert_eq!(serde_json::from_str::<DownloadState>(r#""unknown_state""#).unwrap(), DownloadState::Other("unknown_state".to_string()));
    }

    #[test]
    fn test_negative_values() {
        let json_data = r#"{
          "success": true,
          "error": null,
          "detail": "Retrieved successfully.",
          "data": [
            {
              "id": 1,
              "name": "Initializing Torrent",
              "size": -1,
              "active": true,
              "seeds": -1,
              "peers": -1,
              "download_speed": -1,
              "upload_speed": -1,
              "eta": -1,
              "ratio": 0.0,
              "progress": 0.0,
              "torrent_file": false,
              "download_present": true,
              "files": [],
              "download_finished": false,
              "total_uploaded": -1,
              "total_downloaded": -1,
              "cached": false,
              "seed_torrent": false,
              "allow_zipped": true,
              "long_term_seeding": false,
              "private": false
            }
          ]
        }"#;

        let response: ApiResponse<Vec<Torrent>> = serde_json::from_str(json_data).unwrap();
        assert!(response.success);
        let t = &response.data.unwrap()[0];
        assert_eq!(t.size, -1);
        assert_eq!(t.seeds, -1);
        assert_eq!(t.peers, -1);
        assert_eq!(t.eta, -1);
    }
}
