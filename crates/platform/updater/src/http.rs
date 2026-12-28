/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:37:01.439848
+ Revised: 	2026/12/28 00:49:52.189597
*/

//! A small HTTP client for callers that need headers, size caps, streaming and named failures.

use std::io::Read;
use std::time::Duration;

use thiserror::Error;
use ureq::Agent;
use ureq::http::Response;

/// Why a request failed, in terms short enough to show a user; never a URL or a header.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum HttpError {
    #[error("the request timed out")]
    Timeout,
    #[error("the server couldn't be found")]
    HostNotFound,
    #[error("the connection failed")]
    ConnectionFailed,
    #[error("the answer was too large")]
    TooLarge,
    #[error("the server didn't use HTTPS")]
    NotHttps,
    #[error("the secure connection failed")]
    Tls,
    #[error("the server answered {0}")]
    Status(u16),
}

impl HttpError {
    pub fn from_ureq(error: &ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(code) => HttpError::Status(*code),
            ureq::Error::Timeout(_) | ureq::Error::BodyStalled => HttpError::Timeout,
            ureq::Error::HostNotFound => HttpError::HostNotFound,
            ureq::Error::BodyExceedsLimit(_) | ureq::Error::LargeResponseHeader(..) => {
                HttpError::TooLarge
            }
            ureq::Error::RequireHttpsOnly(_) | ureq::Error::TlsRequired => HttpError::NotHttps,
            ureq::Error::Tls(_) | ureq::Error::Rustls(_) | ureq::Error::Pem(_) => HttpError::Tls,
            ureq::Error::Io(io) if io.kind() == std::io::ErrorKind::TimedOut => HttpError::Timeout,
            _ => HttpError::ConnectionFailed,
        }
    }
}

/// A response body to read in pieces, with its declared length when the server gave one.
pub struct HttpBody {
    pub length: Option<u64>,
    pub reader: Box<dyn Read + Send>,
}

/// GET requests, the only kind the updater makes.
pub trait HttpClient: Send + Sync {
    /// The whole body, refused once it passes `limit` bytes. Only `accept` and the client's name
    /// are sent.
    fn fetch(&self, url: &str, accept: &str, limit: u64) -> Result<Vec<u8>, HttpError>;

    /// The body as a stream, for large downloads read chunk by chunk.
    fn open(&self, url: &str, accept: &str) -> Result<HttpBody, HttpError>;
}

/// How an [`UreqHttp`] behaves.
#[derive(Debug, Clone)]
pub struct HttpOptions {
    pub user_agent: String,
    pub connect_timeout: Duration,
    /// For a whole request, body included; `None` for no overall limit (the connect timeout and the
    /// caller's own checks then bound it).
    pub total_timeout: Option<Duration>,
    pub https_only: bool,
}

/// An [`HttpClient`] over `ureq`, straight out; follows redirects.
pub struct UreqHttp {
    agent: Agent,
}

/// Redirects followed before giving up.
const MAX_REDIRECTS: u32 = 10;

impl UreqHttp {
    pub fn new(options: &HttpOptions) -> Self {
        // ureq 3 reads HTTPS_PROXY / ALL_PROXY from the environment by default; Bromar
        // connects directly, so the proxy is switched off explicitly (`None`).
        let config = Agent::config_builder()
            .proxy(None)
            .user_agent(options.user_agent.as_str())
            .timeout_connect(Some(options.connect_timeout))
            .timeout_global(options.total_timeout)
            .https_only(options.https_only)
            .max_redirects(MAX_REDIRECTS)
            .http_status_as_error(true)
            .build();
        Self { agent: Agent::new_with_config(config) }
    }

    fn send(&self, url: &str, accept: &str) -> Result<Response<ureq::Body>, HttpError> {
        self.agent.get(url).header("Accept", accept).call().map_err(|error| {
            tracing::debug!(target: "bromar::update", %error, "request failed");
            HttpError::from_ureq(&error)
        })
    }
}

impl HttpClient for UreqHttp {
    fn fetch(&self, url: &str, accept: &str, limit: u64) -> Result<Vec<u8>, HttpError> {
        let mut response = self.send(url, accept)?;
        response
            .body_mut()
            .with_config()
            .limit(limit)
            .read_to_vec()
            .map_err(|error| HttpError::from_ureq(&error))
    }

    fn open(&self, url: &str, accept: &str) -> Result<HttpBody, HttpError> {
        let body = self.send(url, accept)?.into_body();
        let length = body.content_length();
        Ok(HttpBody { length, reader: Box::new(body.into_reader()) })
    }
}

#[cfg(test)]
mod tests;
