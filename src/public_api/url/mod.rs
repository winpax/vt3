mod response;
use response::{Root, ScanRoot};

use crate::{utils::http_get, VtClient, VtResult};
use base64::{engine::general_purpose::STANDARD, Engine as _};

impl VtClient {
    #[cfg(feature = "uploads")]
    pub async fn url_scan(&self, resource_url: &str) -> VtResult<ScanRoot> {
        //! Scan an URL
        //!
        //! ## Example Usage
        //! ```rust
        //! use async_vt3::VtClient;
        //!
        //! let vt = VtClient::new("Your API Key");
        //! let url = "https://example.com";
        //! # tokio_test::block_on(async {
        //! println!("{:?}", vt.url_scan(url).await);
        //! # })
        //! ```
        let url = format!("{}/urls", self.endpoint);
        let form_data = &[("public_api.url", resource_url)];
        crate::utils::http_post(&self.api_key, &self.user_agent, &url, form_data).await
    }

    #[cfg(feature = "uploads")]
    pub async fn url_rescan(&self, resource_id: &str) -> VtResult<ScanRoot> {
        //! Re-analyse/Re-Scan an URL
        //!
        //! ## Example Usage
        //!
        //! ```rust
        //! use async_vt3::VtClient;
        //!
        //! let vt = VtClient::new("Your API Key");
        //! let url = "https://example.com";
        //! # tokio_test::block_on(async {
        //! println!("{:?}", vt.url_scan(url).await);
        //! # })
        //! ```
        let url_id = resource_id.split('-').nth(1).unwrap_or(resource_id);
        let url = format!("{}/urls/{}/analyse", self.endpoint, url_id);
        let form_data = &[("public_api.url", resource_id)];
        crate::utils::http_post(&self.api_key, &self.user_agent, &url, form_data).await
    }

    pub async fn url_info(&self, resource_url: &str) -> VtResult<Root> {
        //! Get the report of a given Url
        //!
        //! ## Example Usage
        //!
        //! ```rust
        //! use async_vt3::VtClient;
        //!
        //! let vt = VtClient::new("Your API Key");
        //! let resource = "https://www.example.com";
        //! # tokio_test::block_on(async {
        //! println!("{:?}", vt.url_info(resource).await);
        //! # })
        //! ```
        let url = format!(
            "{}/urls/{}",
            self.endpoint,
            STANDARD.encode(resource_url).replace('=', "")
        );
        http_get(&self.api_key, &self.user_agent, &url).await
    }

    pub async fn url_info_by_id(&self, resource_id: &str) -> VtResult<Root> {
        //! Get the report of a given Url by its resource id. Generally you can first
        //! submit a public_api.url for scanning, and then, get the resource_id (`data.id`)
        //! and then url_info_by_id(data.id)
        //!
        //! ## Example Usage
        //!
        //! ```ignore
        //! use async_vt3::VtClient;
        //!
        //! let vt = VtClient::new("Your API Key");
        //! let resource = "https://www.example.com";
        //! let resource_id = vt.url_scan(resource).unwrap();
        //! # tokio_test::block_on(async {
        //! println!("{:?}", vt.url_info_by_id(&resource_id.data.id).await)
        //! # })
        //! ```
        let url_id = resource_id.split('-').nth(1).unwrap_or(resource_id);
        let url = format!("{}/urls/{}", self.endpoint, url_id);
        http_get(&self.api_key, &self.user_agent, &url).await
    }
}
