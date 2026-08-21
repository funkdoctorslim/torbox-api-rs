use crate::client::TorBoxClient;
use crate::error::{TorBoxError, Result};
use crate::models::{ApiResponse, torrents::Torrent};
use reqwest::multipart;
use serde::Serialize;
use typed_builder::TypedBuilder;

/// Actions that can be performed on a torrent.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TorrentAction {
    Pause,
    Resume,
    Delete,
    Reannounce,
    #[serde(rename = "stop_seeding")]
    StopSeeding,
}

/// The target of a control action.
#[derive(Debug, Clone)]
pub enum TorrentControlTarget {
    Id(u64),
    All,
}

/// The source for creating a new torrent.
#[derive(Debug, Clone)]
pub enum TorrentSource {
    /// A magnet link.
    Magnet(String),
    /// A raw `.torrent` file. (Filename, File Content)
    File { name: String, content: Vec<u8> },
}

/// Request builder for creating a torrent.
#[derive(TypedBuilder, Debug)]
pub struct CreateTorrentRequest {
    /// The source of the torrent (Magnet or File).
    pub source: TorrentSource,

    /// Optional seeding time.
    #[builder(default, setter(strip_option))]
    pub seed_time: Option<u64>,

    /// Optionally zip the files.
    #[builder(default, setter(strip_option))]
    pub allow_zip: Option<bool>,
}

/// Options for requesting a download link.
#[derive(TypedBuilder, Debug, Default)]
pub struct RequestDlOptions<'a> {
    #[builder(default)]
    pub file_ids: Vec<u64>,

    #[builder(default, setter(strip_option))]
    pub zip_link: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub user_ip: Option<&'a str>,

    #[builder(default, setter(strip_option))]
    pub redirect: Option<bool>,

    #[builder(default, setter(strip_option))]
    pub append_name: Option<bool>,
}

/// Namespace for Torrents operations.
pub struct Torrents<'a> {
    client: &'a TorBoxClient,
}

impl<'a> Torrents<'a> {
    pub(crate) fn new(client: &'a TorBoxClient) -> Self {
        Self { client }
    }

    /// Retrieve all of your torrents.
    #[tracing::instrument(skip(self))]
    pub async fn list(&self, bypass_cache: Option<bool>) -> Result<Vec<Torrent>> {
        let mut url = self.client.base_url().join("torrents/mylist")?;
        
        if let Some(bypass) = bypass_cache {
            url.query_pairs_mut().append_pair("bypass_cache", &bypass.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;
            
        let status = response.status();
        let body: ApiResponse<Vec<Torrent>> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Create a new torrent.
    #[tracing::instrument(skip(self))]
    pub async fn create(&self, req: CreateTorrentRequest) -> Result<crate::models::torrents::CreateTorrentResponse> {
        let url = self.client.base_url().join("torrents/createtorrent")?;
        
        let mut form = multipart::Form::new();
        
        match req.source {
            TorrentSource::Magnet(magnet) => {
                form = form.text("magnet", magnet);
            }
            TorrentSource::File { name, content } => {
                let part = multipart::Part::bytes(content).file_name(name);
                form = form.part("file", part);
            }
        }
        
        if let Some(seed_time) = req.seed_time {
            form = form.text("seed_time", seed_time.to_string());
        }
        
        if let Some(allow_zip) = req.allow_zip {
            form = form.text("allow_zip", allow_zip.to_string());
        }

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<crate::models::torrents::CreateTorrentResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no torrent data".to_string(),
        })
    }

    /// Async create a new torrent.
    #[tracing::instrument(skip(self))]
    pub async fn async_create(&self, req: CreateTorrentRequest) -> Result<crate::models::torrents::CreateTorrentResponse> {
        let url = self.client.base_url().join("torrents/asynccreatetorrent")?;
        
        let mut form = multipart::Form::new();
        
        match req.source {
            TorrentSource::Magnet(magnet) => {
                form = form.text("magnet", magnet);
            }
            TorrentSource::File { name, content } => {
                let part = multipart::Part::bytes(content).file_name(name);
                form = form.part("file", part);
            }
        }
        
        if let Some(seed_time) = req.seed_time {
            form = form.text("seed_time", seed_time.to_string());
        }
        
        if let Some(allow_zip) = req.allow_zip {
            form = form.text("allow_zip", allow_zip.to_string());
        }

        let response = self.client.reqwest_client()
            .post(url)
            .multipart(form)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<crate::models::torrents::CreateTorrentResponse> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        body.data.ok_or_else(|| TorBoxError::Api {
            status: status.as_u16(),
            message: "API reported success but returned no torrent data".to_string(),
        })
    }

    /// Control the state of a torrent.
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, target: TorrentControlTarget, action: TorrentAction) -> Result<()> {
        let url = self.client.base_url().join("torrents/controltorrent")?;
        
        #[derive(Serialize)]
        struct ControlReq {
            #[serde(skip_serializing_if = "Option::is_none")]
            torrent_id: Option<u64>,
            #[serde(rename = "operation")]
            action: TorrentAction,
            #[serde(skip_serializing_if = "Option::is_none")]
            all: Option<bool>,
        }

        let (torrent_id, all) = match target {
            TorrentControlTarget::Id(id) => (Some(id), None),
            TorrentControlTarget::All => (None, Some(true)),
        };

        let response = self.client.reqwest_client()
            .post(url)
            .json(&ControlReq { torrent_id, action, all })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(())
    }

    /// Get a list of queued torrents.
    #[tracing::instrument(skip(self))]
    pub async fn get_queued(&self) -> Result<Vec<Torrent>> {
        let url = self.client.base_url().join("torrents/getqueued")?;
        
        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;
            
        let status = response.status();
        let body: ApiResponse<Vec<Torrent>> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Control a queued torrent.
    #[tracing::instrument(skip(self))]
    pub async fn control_queued(&self, torrent_id: u64, operation: TorrentAction) -> Result<()> {
        let url = self.client.base_url().join("torrents/controlqueued")?;
        
        #[derive(Serialize)]
        struct ControlQueuedReq {
            torrent_id: u64,
            operation: TorrentAction,
        }

        let response = self.client.reqwest_client()
            .post(url)
            .json(&ControlQueuedReq { torrent_id, operation })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(())
    }

    /// Request a download link for a torrent or file.
    #[tracing::instrument(skip(self))]
    pub async fn request_dl(
        &self,
        torrent_id: u64,
        file_ids: Vec<u64>,
        zip_link: Option<bool>,
        user_ip: Option<&str>,
        redirect: Option<bool>,
        append_name: Option<bool>,
    ) -> Result<String> {
        let mut url = self.client.base_url().join("torrents/requestdl")?;
        url.query_pairs_mut().append_pair("token", self.client.token());
        url.query_pairs_mut().append_pair("torrent_id", &torrent_id.to_string());
        
        for fid in file_ids {
            url.query_pairs_mut().append_pair("file_id", &fid.to_string());
        }
        if let Some(zip) = zip_link {
            url.query_pairs_mut().append_pair("zip_link", &zip.to_string());
        }
        if let Some(ip) = user_ip {
            url.query_pairs_mut().append_pair("user_ip", ip);
        }
        if let Some(r) = redirect {
            url.query_pairs_mut().append_pair("redirect", &r.to_string());
        }
        if let Some(a) = append_name {
            url.query_pairs_mut().append_pair("append_name", &a.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();

        if status.is_redirection() {
            if let Some(loc) = response.headers().get(reqwest::header::LOCATION) {
                if let Ok(loc_str) = loc.to_str() {
                    return Ok(loc_str.to_string());
                }
            }
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: "Redirected without a valid Location header".to_string(),
            });
        }

        // Sometimes the data is just the URL string
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        if let Some(data) = body.data {
            if let Some(s) = data.as_str() {
                return Ok(s.to_string());
            } else {
                return Ok(data.to_string());
            }
        }

        Err(TorBoxError::Api {
            status: status.as_u16(),
            message: "No data in response".to_string(),
        })
    }

    /// Request a download link using an options builder.
    #[tracing::instrument(skip(self))]
    pub async fn request_download(&self, torrent_id: u64, opts: RequestDlOptions<'_>) -> Result<String> {
        self.request_dl(torrent_id, opts.file_ids, opts.zip_link, opts.user_ip, opts.redirect, opts.append_name).await
    }

    /// Request a download link directly for a `Torrent`.
    #[tracing::instrument(skip(self, torrent))]
    pub async fn request_download_for(&self, torrent: &Torrent, opts: RequestDlOptions<'_>) -> Result<String> {
        self.request_download(torrent.id, opts).await
    }

    /// Check cached availability of torrents by hash.
    #[tracing::instrument(skip(self))]
    pub async fn check_cached(
        &self,
        hashes: Vec<String>,
        format: &str,
        list_files: bool,
    ) -> Result<serde_json::Value> {
        let mut url = self.client.base_url().join("torrents/checkcached")?;
        url.query_pairs_mut()
            .append_pair("format", format)
            .append_pair("list_files", &list_files.to_string());

        #[derive(Serialize)]
        struct CheckReq {
            hashes: Vec<String>,
        }

        let response = self.client.reqwest_client()
            .post(url)
            .json(&CheckReq { hashes })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }

    /// Export torrent data (magnet or file).
    #[tracing::instrument(skip(self))]
    pub async fn export_data(&self, torrent_id: u64, export_type: &str) -> Result<String> {
        let mut url = self.client.base_url().join("torrents/exportdata")?;
        url.query_pairs_mut()
            .append_pair("torrent_id", &torrent_id.to_string())
            .append_pair("type", export_type);

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        
        if let Some(data) = body.data {
            if let Some(s) = data.as_str() {
                return Ok(s.to_string());
            } else {
                return Ok(data.to_string());
            }
        }
        
        Ok("".to_string())
    }

    /// Convert magnet link to torrent file content.
    #[tracing::instrument(skip(self))]
    pub async fn magnet_to_file(&self, magnet: &str) -> Result<String> {
        let url = self.client.base_url().join("torrents/magnettofile")?;
        
        #[derive(Serialize)]
        struct MagnetReq<'a> {
            magnet: &'a str,
        }

        let response = self.client.reqwest_client()
            .post(url)
            .json(&MagnetReq { magnet })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }
        
        if let Some(data) = body.data {
            if let Some(s) = data.as_str() {
                return Ok(s.to_string());
            } else {
                return Ok(data.to_string());
            }
        }
        
        Ok("".to_string())
    }

    /// Edit a torrent.
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, torrent_id: u64, name: Option<&str>, tags: Option<Vec<String>>, alternative_hashes: Option<Vec<String>>) -> Result<()> {
        let url = self.client.base_url().join("torrents/edittorrent")?;
        
        #[derive(Serialize)]
        struct EditReq<'a> {
            torrent_id: u64,
            #[serde(skip_serializing_if = "Option::is_none")]
            name: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            tags: Option<Vec<String>>,
            #[serde(skip_serializing_if = "Option::is_none")]
            alternative_hashes: Option<Vec<String>>,
        }

        let response = self.client.reqwest_client()
            .put(url)
            .json(&EditReq { torrent_id, name, tags, alternative_hashes })
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(())
    }

    /// Get torrent info.
    #[tracing::instrument(skip(self))]
    pub async fn info(&self, hash: &str, timeout: Option<u64>, use_cache_lookup: Option<bool>) -> Result<serde_json::Value> {
        let mut url = self.client.base_url().join("torrents/torrentinfo")?;
        url.query_pairs_mut().append_pair("hash", hash);
        if let Some(t) = timeout {
            url.query_pairs_mut().append_pair("timeout", &t.to_string());
        }
        if let Some(u) = use_cache_lookup {
            url.query_pairs_mut().append_pair("use_cache_lookup", &u.to_string());
        }

        let response = self.client.reqwest_client()
            .get(url)
            .send()
            .await?;

        let status = response.status();
        let body: ApiResponse<serde_json::Value> = response.json().await?;

        if !body.success {
            return Err(TorBoxError::Api {
                status: status.as_u16(),
                message: body.error_message(),
            });
        }

        Ok(body.data.unwrap_or_default())
    }
}
