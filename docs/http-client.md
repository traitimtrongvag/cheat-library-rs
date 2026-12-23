# Rust HTTP client

The `includes::http` module provides a blocking HTTP/HTTPS client. Its types
are also re-exported at the crate root for compatibility. It supports GET,
POST, PUT, PATCH, DELETE, HEAD, and OPTIONS requests, query parameters, custom
headers, raw or JSON bodies, and fully buffered response status, headers, and
body.

```rust,no_run
use cheat_library_rs::includes::http::{HttpClient, HttpMethod};
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct Item {
    name: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HttpClient::builder()
        .timeout(Duration::from_secs(20))
        .connect_timeout(Duration::from_secs(5))
        .build();

    let response = client
        .request(HttpMethod::Get, "https://api.example.com/items")
        .query_param("limit", "10")
        .header("Accept", "application/json")
        .send()?;

    let items: Vec<Item> = response.json()?;
    assert_eq!(response.status, 200);
    Ok(())
}
```

For JSON requests, pass any `serde::Serialize` value to `.json(&value)`. This
sets `Content-Type: application/json` unless the header was specified already.
Use `.body(bytes)` for other request payloads. HTTP 4xx and 5xx responses are
normal responses, not transport errors; inspect `status` and parse or read the
body as appropriate. `HttpResponse::header_values` returns every value for a
header name, including repeated headers.

```rust,no_run
use cheat_library_rs::includes::http::HttpClient;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = HttpClient::new();
    let payload = serde_json::json!({"name": "example"});
    let response = client
        .post("https://api.example.com/items")
        .json(&payload)?
        .send()?;
    Ok(())
}
```

The client uses `ureq` with Rustls and the bundled WebPKI root set. It does not
link libcurl, OpenSSL, or C++ networking code. HTTPS certificate roots are
packaged with the Rust dependency rather than read from Android's system trust
store, so updates to the root set follow dependency updates. Android apps still
need the `INTERNET` permission. Plain HTTP may additionally be restricted by
the app's Android cleartext-traffic policy.

Requests are synchronous and buffer the complete response body in memory.
Make calls from a worker thread rather than the Android UI or render thread,
and choose timeouts and expected response sizes accordingly. No C ABI is
provided because the request builder and variable-sized response are more
safely and naturally represented by the Rust API.

The Rustls `ring` backend and `ureq`'s Rust dependencies are used for Android
targets; the crate does not require the reference project's prebuilt curl or
OpenSSL libraries.
