#![doc = include_str!("../README.md")]

pub mod api;
pub mod auth;
pub mod client;
pub mod convenience;
pub mod error;
pub(crate) mod http;
pub mod models;

pub use auth::{ApiKey, SessionToken};
pub use client::{IntoUrl, TorBoxClient, TorBoxClientBuilder};
pub use convenience::{CleanupStatus, OneShotDownload, OneShotOptions};
pub use error::{Result, TorBoxApiError, TorBoxError};
pub use models::id::*;
