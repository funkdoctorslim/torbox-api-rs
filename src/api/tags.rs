use std::collections::BTreeMap;

use crate::error::Result;
use crate::http::HttpClient;
use crate::models::id::TagId;
use crate::models::tags::{ControlTagRequest, EditTagRequest, EditTagResponse, Tag};

/// Namespace for tag management (`/v1/api/tags/*`).
pub struct Tags<'a> {
    pub(crate) http: &'a HttpClient,
}

impl<'a> Tags<'a> {
    pub(crate) fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }

    /// Retrieve every tag on the account, keyed by tag name
    /// (`GET /v1/api/tags/mytags`).
    #[tracing::instrument(skip(self))]
    pub async fn list(&self) -> Result<BTreeMap<String, Tag>> {
        let req = self.http.get("tags/mytags")?;
        self.http.execute_json(req).await
    }

    /// Rename a tag (`PUT /v1/api/tags/edittag`).
    #[tracing::instrument(skip(self))]
    pub async fn edit(&self, req: EditTagRequest) -> Result<EditTagResponse> {
        let http_req = self.http.put("tags/edittag")?.json(&req);
        self.http.execute_json(http_req).await
    }

    /// Rename a tag by ID.
    pub async fn rename(
        &self,
        id: impl Into<TagId>,
        new_name: impl Into<String>,
    ) -> Result<EditTagResponse> {
        self.edit(EditTagRequest::new(id, new_name)).await
    }

    /// Apply a control operation to a tag (`POST /v1/api/tags/controltag`).
    #[tracing::instrument(skip(self))]
    pub async fn control(&self, req: ControlTagRequest) -> Result<()> {
        let http_req = self.http.post("tags/controltag")?.json(&req);
        self.http.execute_empty(http_req).await
    }

    /// Delete a tag and remove it from every download using it.
    pub async fn delete(&self, id: impl Into<TagId>) -> Result<()> {
        self.control(ControlTagRequest::delete(id)).await
    }
}
