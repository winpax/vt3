mod model;
mod response;

pub use model::VtFiles;
use response::Root;

use crate::{utils::http_get, VtClient, VtResult};

impl VtClient {
    pub async fn file_info(&self, id: &str) -> VtResult<Root> {
        //! Retrieve public_api.file scan reports
        //! id: SHA-256, SHA-1 or MD5 identifying the public_api.file
        //!
        //! ## Example Usage
        //! ```rust
        //! use async_vt3::VtClient;
        //!
        //! let vt = VtClient::new("Your API Key");
        //! vt.file_info("44d88612fea8a8f36de82e1278abb02f");
        //! ```
        let url = format!("{}/files/{}", self.endpoint, id);
        http_get(&self.api_key, &self.user_agent, &url).await
    }
}

#[cfg(feature = "uploads")]
mod upload_impl {

    use std::path::Path;
    use tokio::fs::File;

    use reqwest::multipart::{Form, Part};
    use url::Url;

    use super::response::ScanRoot;

    use crate::{
        utils::{http_multipart_post, http_post},
        VtClient, VtResult,
    };

    #[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
    pub struct FileUploadUrl {
        data: Url,
    }

    impl VtClient {
        pub async fn file_scan(&self, path: impl AsRef<Path>) -> VtResult<ScanRoot> {
            //! Upload and scan a public_api.file
            //!
            //! ## Example Usage
            //! ```rust
            //! use async_vt3::VtClient;
            //!
            //! let vt = VtClient::new("Your API Key");
            //! # tokio_test::block_on(async {
            //! println!("{:?}", vt.file_scan("data/eicar.com.txt").await);
            //! # })
            //! ```
            const MAX_UPLOAD: u64 = 32_000_000;
            const MAX_TOTAL_UPLOAD: u64 = 650_000_000;

            use crate::error::VtError;
            let path = path.as_ref();
            let mut f = File::open(path).await?;
            let size = f.metadata().await?.len();
            if size > MAX_TOTAL_UPLOAD {
                return Err(VtError::FileTooLarge);
            }

            let upload_url = if size > MAX_UPLOAD {
                use crate::utils::http_get;
                let url = format!("{}/files/upload_url", self.endpoint);
                let resp: FileUploadUrl = http_get(&self.api_key, &self.user_agent, &url).await?;

                resp.data
            } else {
                self.endpoint.join("/file")?
            };

            let mut buffer = Vec::new();
            {
                use tokio::io::AsyncReadExt;

                f.read_to_end(&mut buffer).await?;
            }
            let form_data = Form::new().part(
                "file",
                Part::stream_with_length(f, size).file_name(
                    path.file_name()
                        .ok_or(VtError::MissingFileName)?
                        .to_string_lossy()
                        .to_string(),
                ),
            );
            http_multipart_post(
                &self.api_key,
                &self.user_agent,
                upload_url.as_str(),
                form_data,
            )
            .await
        }

        pub async fn file_rescan(&self, id: &str) -> VtResult<ScanRoot> {
            //! Re-submit/Re-scan already submitted files
            //! id: SHA-256, SHA-1 or MD5 identifying the public_api.file
            //!
            //! ## Example Usage
            //! ```rust
            //! use async_vt3::VtClient;
            //!
            //! let vt = VtClient::new("Your API Key");
            //! vt.file_rescan("44d88612fea8a8f36de82e1278abb02f");
            //! ```
            let url = format!("{}/files/{}/analyse", self.endpoint, id);
            let form_data = &[("id", id)];
            http_post(&self.api_key, &self.user_agent, &url, form_data).await
        }
    }
}
