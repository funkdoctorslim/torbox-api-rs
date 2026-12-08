use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! define_id {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            Serialize,
            Deserialize,
            Default,
        )]
        #[serde(transparent)]
        pub struct $name(pub u64);

        impl $name {
            /// Create a new ID.
            pub const fn new(id: u64) -> Self {
                Self(id)
            }

            /// Get the inner integer ID.
            pub const fn get(self) -> u64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<u64> for $name {
            fn from(id: u64) -> Self {
                Self(id)
            }
        }

        impl From<$name> for u64 {
            fn from(id: $name) -> Self {
                id.0
            }
        }
    };
}

define_id!(
    TorrentId,
    "A unique identifier for an active or completed torrent."
);
define_id!(
    WebDownloadId,
    "A unique identifier for a web download (debrid download)."
);
define_id!(UsenetId, "A unique identifier for a usenet download.");
define_id!(QueuedId, "A unique identifier for a queued download item.");
define_id!(RssFeedId, "A unique identifier for an RSS feed.");
define_id!(
    FileId,
    "A unique identifier for an individual file inside a torrent, usenet, or web download."
);
define_id!(
    JobId,
    "A unique identifier for an asynchronous integration job (e.g. cloud upload)."
);
define_id!(TagId, "A unique identifier for a user tag.");
