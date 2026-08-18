use crate::aptly::error::AptlyError;
use reqwest::Client;
use serde::Deserialize;
use url::Url;

#[derive(Debug, Clone)]
pub struct AptlyClient {
    client: Client,
    base_url: Url,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Version {
    pub version: String,
}

impl AptlyClient {
    pub fn new(base_url: Url) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn version(&self) -> Result<String, AptlyError> {
        let url = self.url(&["api", "version"]);
        let response = self.client.get(url).send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AptlyError::ApiStatus {
                status: status.as_u16(),
                body,
            });
        }
        let v: Version = response.json().await?;
        Ok(v.version)
    }

    pub async fn healthy(&self) -> Result<(), AptlyError> {
        let url = self.url(&["api", "healthy"]);
        let response = self.client.get(url).send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AptlyError::ApiStatus {
                status: status.as_u16(),
                body,
            });
        }
        Ok(())
    }

    fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.base_url.clone();
        url.path_segments_mut().unwrap().extend(segments);
        url
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn when_version_called_then_returns_version_string() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/version"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Version": "1.6.1"
            })))
            .mount(&server)
            .await;

        let client = AptlyClient::new(Url::parse(&server.uri()).unwrap());
        let version = client.version().await.unwrap();

        assert_eq!(version, "1.6.1");
    }

    #[tokio::test]
    async fn when_aptly_returns_error_then_api_status_returned() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(500).set_body_string("internal error"))
            .mount(&server)
            .await;

        let client = AptlyClient::new(Url::parse(&server.uri()).unwrap());
        let result = client.version().await;

        assert!(result.is_err());
        let err = result.unwrap_err();
        match err {
            AptlyError::ApiStatus { status, body } => {
                assert_eq!(status, 500);
                assert_eq!(body, "internal error");
            }
            _ => panic!("expected ApiStatus error, got {err:?}"),
        }
    }

    #[tokio::test]
    async fn when_healthy_called_then_returns_ok() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/healthy"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;

        let client = AptlyClient::new(Url::parse(&server.uri()).unwrap());
        client.healthy().await.unwrap();
    }

    #[tokio::test]
    async fn when_aptly_unhealthy_then_error_returned() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/healthy"))
            .respond_with(ResponseTemplate::new(503).set_body_string("unavailable"))
            .mount(&server)
            .await;

        let client = AptlyClient::new(Url::parse(&server.uri()).unwrap());
        let result = client.healthy().await;

        assert!(result.is_err());
        match result.unwrap_err() {
            AptlyError::ApiStatus { status, body } => {
                assert_eq!(status, 503);
                assert_eq!(body, "unavailable");
            }
            _ => panic!("expected ApiStatus error"),
        }
    }
}
