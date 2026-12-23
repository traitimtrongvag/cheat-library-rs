use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;
use std::time::Duration;

/// A reusable blocking HTTP client with HTTPS support through Rustls.
pub struct HttpClient {
    agent: ureq::Agent,
}

/// Builder for client-wide request timeouts.
#[derive(Clone, Debug)]
pub struct HttpClientBuilder {
    timeout: Duration,
    connect_timeout: Duration,
}

/// HTTP methods commonly used by application clients.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Patch,
    Delete,
    Head,
    Options,
}

impl HttpMethod {
    fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
            Self::Options => "OPTIONS",
        }
    }
}

/// Errors produced while sending a request, reading a response, or handling JSON.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    #[error("HTTP transport failed: {0}")]
    Transport(#[from] ureq::Error),
    #[error("failed to read HTTP response body: {0}")]
    ReadBody(#[from] std::io::Error),
    #[error("JSON conversion failed: {0}")]
    Json(#[from] serde_json::Error),
}

/// A fully buffered HTTP response.
#[derive(Clone, Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub status_text: String,
    /// Header names are lowercased; repeated response headers have separate entries.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Returns the first value for a case-insensitive header name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    /// Returns every value for a case-insensitive header name.
    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|(header, _)| header.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .collect()
    }

    /// Parses the response body as JSON.
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, HttpError> {
        Ok(serde_json::from_slice(&self.body)?)
    }

    /// Interprets the response body as UTF-8 text.
    pub fn text(&self) -> Result<&str, std::str::Utf8Error> {
        std::str::from_utf8(&self.body)
    }
}

impl Default for HttpClientBuilder {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(10),
        }
    }
}

impl HttpClientBuilder {
    /// Sets the maximum duration for an entire request, including response reads.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Sets the maximum duration for establishing a connection.
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = timeout;
        self
    }

    pub fn build(self) -> HttpClient {
        let agent = ureq::AgentBuilder::new()
            .timeout(self.timeout)
            .timeout_connect(self.connect_timeout)
            .build();
        HttpClient { agent }
    }
}

impl HttpClient {
    /// Creates a client with a 30-second request timeout and 10-second connect timeout.
    pub fn new() -> Self {
        HttpClientBuilder::default().build()
    }

    pub fn builder() -> HttpClientBuilder {
        HttpClientBuilder::default()
    }

    pub fn request(&self, method: HttpMethod, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        HttpRequestBuilder {
            client: self,
            method,
            url: url.into(),
            headers: Vec::new(),
            query: Vec::new(),
            body: None,
        }
    }

    pub fn get(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Get, url)
    }

    pub fn post(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Post, url)
    }

    pub fn put(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Put, url)
    }

    pub fn patch(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Patch, url)
    }

    pub fn delete(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Delete, url)
    }

    pub fn head(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Head, url)
    }

    pub fn options(&self, url: impl Into<String>) -> HttpRequestBuilder<'_> {
        self.request(HttpMethod::Options, url)
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for one request.
pub struct HttpRequestBuilder<'a> {
    client: &'a HttpClient,
    method: HttpMethod,
    url: String,
    headers: Vec<(String, String)>,
    query: Vec<(String, String)>,
    body: Option<Vec<u8>>,
}

impl HttpRequestBuilder<'_> {
    /// Sets or replaces a request header, matching existing names case-insensitively.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        let name = name.into();
        let value = value.into();
        if let Some((_, existing_value)) = self
            .headers
            .iter_mut()
            .find(|(existing_name, _)| existing_name.eq_ignore_ascii_case(&name))
        {
            *existing_value = value;
        } else {
            self.headers.push((name, value));
        }
        self
    }

    /// Appends a query parameter, preserving any query already present in the URL.
    pub fn query_param(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.query.push((name.into(), value.into()));
        self
    }

    /// Sets a raw request body.
    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Serializes a JSON request body and adds its content type unless already set.
    pub fn json<T: Serialize>(mut self, body: &T) -> Result<Self, HttpError> {
        if !self
            .headers
            .iter()
            .any(|(name, _)| name.eq_ignore_ascii_case("content-type"))
        {
            self.headers
                .push(("Content-Type".to_owned(), "application/json".to_owned()));
        }
        self.body = Some(serde_json::to_vec(body)?);
        Ok(self)
    }

    /// Sends the request and fully buffers the response body.
    ///
    /// HTTP error statuses (4xx and 5xx) are returned as responses. Transport
    /// failures and response-body read failures are returned as errors.
    pub fn send(self) -> Result<HttpResponse, HttpError> {
        let mut request = self.client.agent.request(self.method.as_str(), &self.url);
        for (name, value) in &self.headers {
            request = request.set(name, value);
        }
        for (name, value) in &self.query {
            request = request.query(name, value);
        }

        let result = match self.body {
            Some(body) => request.send_bytes(&body),
            None => request.call(),
        };
        let response = match result {
            Ok(response) | Err(ureq::Error::Status(_, response)) => response,
            Err(error) => return Err(HttpError::Transport(error)),
        };

        let status = response.status();
        let status_text = response.status_text().to_owned();
        let mut seen_names = HashSet::new();
        let mut headers = Vec::new();
        for name in response.headers_names() {
            if seen_names.insert(name.clone()) {
                headers.extend(
                    response
                        .all(&name)
                        .into_iter()
                        .map(|value| (name.clone(), value.to_owned())),
                );
            }
        }

        let mut body = Vec::new();
        response.into_reader().read_to_end(&mut body)?;

        Ok(HttpResponse {
            status,
            status_text,
            headers,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    #[test]
    fn crate_root_exports_remain_available() {
        let _root_type = crate::HttpClient::new();
        let _root_module = crate::http::HttpClient::new();
        let _includes_module = crate::includes::http::HttpClient::new();
    }

    #[test]
    fn serializes_json_requests_and_sets_content_type() {
        let client = HttpClient::new();
        let request = client
            .post("http://127.0.0.1/")
            .json(&serde_json::json!({"enabled": true}))
            .unwrap();

        assert_eq!(
            request.body.as_deref(),
            Some(br#"{"enabled":true}"#.as_slice())
        );
        assert_eq!(
            request.headers,
            vec![("Content-Type".to_owned(), "application/json".to_owned())]
        );
    }

    #[test]
    fn preserves_http_error_responses_and_repeated_headers() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request = String::new();
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                request.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }

            stream
                .write_all(
                    b"HTTP/1.1 404 Not Found\r\n\
                      Content-Type: application/json\r\n\
                      Set-Cookie: first=1\r\n\
                      Set-Cookie: second=2\r\n\
                      Content-Length: 19\r\n\
                      Connection: close\r\n\r\n\
                      {\"error\":\"missing\"}",
                )
                .unwrap();
            request
        });

        let client = HttpClient::builder()
            .timeout(Duration::from_secs(2))
            .build();
        let response = client
            .get(format!("http://{address}/items?existing=1"))
            .query_param("search", "two words")
            .header("X-Client", "test")
            .send()
            .unwrap();
        let request = server.join().unwrap();

        assert_eq!(response.status, 404);
        assert_eq!(
            response.header_values("set-cookie"),
            vec!["first=1", "second=2"]
        );
        assert_eq!(
            response.json::<serde_json::Value>().unwrap()["error"],
            "missing"
        );
        assert!(request.starts_with("GET /items?existing=1&search=two+words HTTP/1.1\r\n"));
        assert!(request.to_ascii_lowercase().contains("x-client: test\r\n"));
    }
}
