use futures::future::BoxFuture;
use futures::FutureExt;
use gpui::http_client::{self, AsyncBody, HttpClient, RedirectPolicy, Response, Url};
use std::any::type_name;

/// GPUI `HttpClient` backed by `reqwest` executing on the backend Tokio runtime,
/// enabling `gpui::img("https://...")` for user avatars and remote mod imagery.
pub struct ReqwestHttpClient {
    runtime: tokio::runtime::Handle,
    client_follow: reqwest::Client,
    client_no_redirect: reqwest::Client,
}

impl ReqwestHttpClient {
    pub fn new(runtime: tokio::runtime::Handle) -> Self {
        let client_follow = reqwest::Client::builder()
            .user_agent("YoRHa-Continuum/3.0")
            .build()
            .expect("Failed to build reqwest client");
        let client_no_redirect = reqwest::Client::builder()
            .user_agent("YoRHa-Continuum/3.0")
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("Failed to build reqwest no-redirect client");

        Self {
            runtime,
            client_follow,
            client_no_redirect,
        }
    }
}

impl HttpClient for ReqwestHttpClient {
    fn type_name(&self) -> &'static str {
        type_name::<Self>()
    }

    fn user_agent(&self) -> Option<&http_client::http::HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&Url> {
        None
    }

    fn send(
        &self,
        req: http_client::Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        let follow = req
            .extensions()
            .get::<RedirectPolicy>()
            .map(|p| !matches!(p, RedirectPolicy::NoFollow))
            .unwrap_or(true);
        let client = if follow {
            self.client_follow.clone()
        } else {
            self.client_no_redirect.clone()
        };
        let runtime = self.runtime.clone();
        let raw_uri = req.uri().to_string();
        let uri = if let Some(rest) = raw_uri.strip_prefix("http://releases.yasupa.de/") {
            format!("https://releases.yasupa.de/{rest}")
        } else if let Some(rest) = raw_uri.strip_prefix("http://launcher-updates.yasupa.de/") {
            format!("https://launcher-updates.yasupa.de/{rest}")
        } else {
            raw_uri
        };
        let method = reqwest::Method::from_bytes(req.method().as_str().as_bytes())
            .unwrap_or(reqwest::Method::GET);

        let headers: Vec<(String, Vec<u8>)> = req
            .headers()
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), v.as_bytes().to_vec()))
            .collect();

        async move {
            let handle = runtime.spawn(async move {
                let is_get = method == reqwest::Method::GET;
                if is_get {
                    if let Some(cached) = crate::image_cache::read_cached(&uri) {
                        return Ok::<Response<AsyncBody>, anyhow::Error>(
                            Response::builder()
                                .status(200)
                                .body(AsyncBody::from(cached))?,
                        );
                    }
                }

                let mut builder = client.request(method, &uri);
                for (name, val) in headers {
                    if let (Ok(hn), Ok(hv)) = (
                        reqwest::header::HeaderName::from_bytes(name.as_bytes()),
                        reqwest::header::HeaderValue::from_bytes(&val),
                    ) {
                        builder = builder.header(hn, hv);
                    }
                }

                let resp = builder.send().await?;
                let status = resp.status().as_u16();
                let resp_headers: Vec<(String, Vec<u8>)> = resp
                    .headers()
                    .iter()
                    .map(|(k, v)| (k.as_str().to_string(), v.as_bytes().to_vec()))
                    .collect();
                let is_image_ct = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .map(|ct| ct.to_ascii_lowercase().starts_with("image/"))
                    .unwrap_or(false);
                let bytes = resp.bytes().await?;

                if is_get
                    && (200..300).contains(&status)
                    && (is_image_ct || image::guess_format(&bytes).is_ok())
                {
                    crate::image_cache::write_cached(&uri, &bytes);
                }

                let mut out = Response::builder().status(status);
                for (k, v) in resp_headers {
                    out = out.header(k, v);
                }
                Ok::<Response<AsyncBody>, anyhow::Error>(out.body(AsyncBody::from(bytes.to_vec()))?)
            });

            handle.await.map_err(|e| anyhow::anyhow!("HTTP task join error: {e}"))?
        }
        .boxed()
    }
}
