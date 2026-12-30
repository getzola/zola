use std::sync::LazyLock;

use errors::{Result, anyhow};
use reqwest::blocking::Client;

pub mod anchors;
pub mod de;
pub mod fs;
pub mod globs;
pub mod net;
pub mod site;
pub mod slugs;
pub mod table_of_contents;
pub mod types;

static HTTP_CLIENT: LazyLock<std::result::Result<Client, String>> = LazyLock::new(|| {
    Client::builder()
        .user_agent(concat!("zola/", env!("CARGO_PKG_VERSION")))
        .build()
        // `{:#}` prints the whole error chain, reqwest doesn't display the source by itself
        .map_err(|e| format!("{:#}", anyhow!(e)))
});


pub fn http_client() -> Result<&'static Client> {
    HTTP_CLIENT.as_ref().map_err(|e| anyhow!("Failed to initialize HTTP client: {e}"))
}
