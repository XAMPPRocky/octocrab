//! # Octocrab: A modern, extensible GitHub API client.
//! Octocrab is an third party GitHub API client, allowing you to easily build
//! your own GitHub integrations or bots. `octocrab` comes with two primary
//! set of APIs for communicating with GitHub, a high level strongly typed
//! semantic API, and a lower level HTTP API for extending behaviour.
//!
//! ## Semantic API
//! The semantic API provides strong typing around GitHub's API, as well as a
//! set of [`models`] that maps to GitHub's types. Currently the following
//! modules are available.
//!
//! - [`actions`] GitHub Actions
//! - [`activity`] GitHub Activity
//! - [`agents`] GitHub Agents
//! - [`apps`] GitHub Apps
//! - [`billing`] Billing
//! - [`campaigns`] Campaigns
//! - [`checks`] GitHub Checks
//! - [`classroom`] GitHub Classroom
//! - [`code_quality`] Code Quality
//! - [`code_scannings`] Code Scanning
//! - [`codes_of_conduct`] GitHub Codes of Conduct
//! - [`codespaces`] GitHub Codespaces
//! - [`commits`] GitHub Commits
//! - [`copilot`] GitHub Copilot
//! - [`copilot_spaces`] Copilot Spaces
//! - [`credentials`] Credentials Revocation
//! - [`current`] Information about the current user
//! - [`dependency_graph`] Dependency Graph
//! - [`emojis`] Emojis
//! - [`enterprises`] GitHub Enterprises
//! - [`events`] GitHub Events
//! - [`gist_comments`] Gist Comments
//! - [`gists`] Gists
//! - [`git`] GitHub Git Database API
//! - [`gitignore`] Gitignore templates
//! - [`Octocrab::graphql`] GraphQL
//! - [`hooks`] Webhooks
//! - [`issues`] Issues and related items, e.g. comments, labels, etc.
//! - [`licenses`] License Metadata
//! - [`markdown`] Rendering Markdown with GitHub
//! - [`marketplace`] GitHub Marketplace
//! - [`meta`] GitHub Metadata
//! - [`migrations`] Migrations
//! - [`orgs`] GitHub Organisations
//! - [`packages`] GitHub Packages
//! - [`projects`] GitHub Projects
//! - [`projects_v2`] GitHub Projects V2
//! - [`pulls`] Pull Requests
//! - [`ratelimit`] Rate Limiting
//! - [`repos`] Repositories
//! - [`search`] Using GitHub's search
//! - [`security_advisories`] Security Advisories
//! - [`teams`] Teams
//! - [`users`] Users
//! - [`workflows`] GitHub Workflows
//!
//! #### Working with Repositories
//! ```no_run
//! # async fn run() -> octocrab::Result<()> {
//! let octocrab = octocrab::instance();
//! let repo = octocrab.repos("octocrab", "repo");
//!
//! // Fetch repository metadata
//! let info = repo.get().await?;
//!
//! // Check if vulnerability alerts are enabled
//! let alerts_enabled = repo.vulnerability_alerts().check().await?;
//!
//! // List active rules that apply to a branch
//! let rules = repo.rules_for_branch("main").send().await?;
//! # Ok(())
//! # }
//! ```
//!
//! #### Getting a Pull Request
//! ```no_run
//! # async fn run() -> octocrab::Result<()> {
//! // Get pull request #404 from `octocrab/repo`.
//! let pr = octocrab::instance().pulls("octocrab", "repo").get(404).await?;
//! # Ok(())
//! # }
//! ```
//!
//! All methods with multiple optional parameters are built as `Builder`
//! structs, allowing you to easily specify parameters.
//!
//! #### Listing issues
//! ```no_run
//! # async fn run() -> octocrab::Result<()> {
//! use octocrab::{models, params};
//!
//! let octocrab = octocrab::instance();
//! // Returns the first page of all issues.
//! let mut page = octocrab.issues("octocrab", "repo")
//!     .list()
//!     // Optional Parameters
//!     .creator("octocrab")
//!     .state(params::State::All)
//!     .per_page(50)
//!     .send()
//!     .await?;
//!
//! // Go through every page of issues. Warning: There's no rate limiting so
//! // be careful.
//! let results = octocrab.all_pages::<models::issues::Issue>(page).await?;
//!
//! # Ok(())
//! # }
//! ```
//!
//! ## HTTP API
//! The typed API currently doesn't cover all of GitHub's API at this time, and
//! even if it did GitHub is in active development and this library will
//! likely always be somewhat behind GitHub at some points in time. However that
//! shouldn't mean that in order to use those features that you have to now fork
//! or replace `octocrab` with your own solution.
//!
//! Instead `octocrab` exposes a suite of HTTP methods allowing you to easily
//! extend `Octocrab`'s existing behaviour. Using these HTTP methods allows you
//! to keep using the same authentication and configuration, while having
//! control over the request and response. There is a method for each HTTP
//! method `get`, `post`, `patch`, `put`, `delete`, all of which accept a
//! relative route and a optional body.
//!
//! ```no_run
//! # async fn run() -> octocrab::Result<()> {
//! let user: octocrab::models::Author = octocrab::instance()
//!     .get("/user", None::<&()>)
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! Each of the HTTP methods expects a body, formats the URL with the base
//! URL, and errors if GitHub doesn't return a successful status, but this isn't
//! always desired when working with GitHub's API, sometimes you need to check
//! the response status or headers. As such there are companion methods `_get`,
//! `_post`, etc. that perform no additional pre or post-processing to
//! the request.
//!
//! ```no_run
//! # use http::Uri;
//! # async fn run() -> octocrab::Result<()> {
//! let octocrab = octocrab::instance();
//! let response = octocrab
//!     ._get("https://api.github.com/organizations")
//!     .await?;
//!
//! // You can also use `Uri::builder().authority("<my custom base>").path_and_query("<my custom path>")` if you want to customize the base uri and path.
//! let response =  octocrab
//!     ._get(Uri::builder().path_and_query("/organizations").build().expect("valid uri"))
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! You can use the those HTTP methods to easily create your own extensions to
//! `Octocrab`'s typed API.
//! ```
//! use octocrab::{Octocrab, Page, Result, models};
//!
//! trait OrganisationExt {
//!   async fn list_every_organisation(&self) -> Result<Page<models::orgs::Organization>>;
//! }
//!
//! impl OrganisationExt for Octocrab {
//!   async fn list_every_organisation(&self) -> Result<Page<models::orgs::Organization>> {
//!     self.get("organizations", None::<&()>).await
//!   }
//! }
//! ```
//!
//! You can also easily access new properties that aren't available in the
//! current models using `serde`.
//!
//! ```no_run
//! use serde::Deserialize;
//!
//! #[derive(Deserialize)]
//! struct RepositoryWithVisibility {
//!     #[serde(flatten)]
//!     inner: octocrab::models::Repository,
//!     visibility: String,
//! }
//!
//!
//! # async fn run() -> octocrab::Result<()> {
//! let my_repo = octocrab::instance()
//!     .get::<RepositoryWithVisibility, _, _>("https://api.github.com/repos/XAMPPRocky/octocrab", None::<&()>)
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//!
//!
//! ## Static API
//! `octocrab` also provides a statically reference count version of its API,
//! allowing you to easily plug it into existing systems without worrying
//! about having to integrate and pass around the client.
//!
//! ```
//! // Initialises the static instance with your configuration and returns an
//! // instance of the client.
//! # use octocrab::Octocrab;
//! tokio_test::block_on(async {
//! octocrab::initialise(Octocrab::default());
//! // Gets a instance of `Octocrab` from the static API. If you call this
//! // without first calling `octocrab::initialise` a default client will be
//! // initialised and returned instead.
//! octocrab::instance();
//! # })
//! ```
//!
//! ## GitHub webhook application support
//!
//! `octocrab` provides [deserializable datatypes](crate::models::webhook_events)
//! for the payloads received by a GitHub application [responding to
//! webhooks](https://docs.github.com/en/apps/creating-github-apps/writing-code-for-a-github-app/building-a-github-app-that-responds-to-webhook-events).
//! This allows you to write a typesafe application using Rust with
//! pattern-matching/enum-dispatch to respond to events.
//!
//! ### Verifying Webhook Signatures
//! GitHub signs webhook deliveries using an HMAC secret token configured in your
//! repository or GitHub App settings. The signature is sent in the `X-Hub-Signature-256` HTTP header.
//!
//! **Note**: Legacy SHA-1 signatures (`X-Hub-Signature`) are deprecated by GitHub in favor
//! of HMAC-SHA256 (`X-Hub-Signature-256`). `octocrab` strictly enforces SHA-256 signature
//! verification.
//!
//! You can verify the payload signature before parsing using [`verify_signature`](crate::models::webhook_events::verify_signature)
//! or [`WebhookVerifier`](crate::models::webhook_events::WebhookVerifier), or perform verification and parsing in one step
//! with [`WebhookEvent::try_from_header_signature_and_body`](crate::models::webhook_events::WebhookEvent::try_from_header_signature_and_body):
//!
//! ```no_run
//! # use http::request::Request;
//! # use tracing::{warn, info};
//! # use octocrab::models::webhook_events::*;
//! # let request_from_github = Request::post("https://my-webhook-url.com")
//! #     .header("X-GitHub-Event", "ping")
//! #     .header("X-Hub-Signature-256", "sha256=...")
//! #     .body(vec![0_u8]).unwrap();
//! let webhook_secret = "your-configured-webhook-secret";
//!
//! // request_from_github is the HTTP request your webhook handler received
//! let (parts, body) = request_from_github.into_parts();
//! let event_header = parts.headers.get("X-GitHub-Event").unwrap().to_str().unwrap();
//! let signature_header = parts.headers.get("X-Hub-Signature-256").unwrap().to_str().unwrap();
//!
//! // Verify HMAC-SHA256 signature and deserialize the event
//! let event = WebhookEvent::try_from_header_signature_and_body(
//!     event_header,
//!     signature_header,
//!     webhook_secret,
//!     &body,
//! ).unwrap();
//!
//! // Now you can match on event type and call any specific handling logic
//! match event.kind {
//!     WebhookEventType::Ping => info!("Received a ping"),
//!     WebhookEventType::PullRequest => info!("Received a pull request event"),
//!     // ...
//!     _ => warn!("Ignored event"),
//! };
//! ```
//!
//! **Note**: Webhook support in `octocrab` is still beta, not all known webhook events are
//! strongly typed.
#![cfg_attr(test, recursion_limit = "512")]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod api;
mod body;
mod error;
mod from_response;
mod page;

pub mod auth;
pub mod etag;
pub mod meta;
pub mod models;
pub mod params;
pub mod service;

use api::repos::RepoRef;
use api::users::UserRef;
pub use body::OctoBody;
use http::{HeaderMap, HeaderValue, Method, Uri};
use http_body_util::combinators::BoxBody;
use http_body_util::BodyExt;
use jiff::{SignedDuration, Timestamp};
use service::middleware::auth_header::AuthHeaderLayer;
use service::middleware::cache::{CacheStorage, HttpCacheLayer};
use std::convert::{Infallible, TryInto};
use std::fmt;
use std::future::Future;
use std::io::Write;
use std::marker::PhantomData;
use std::pin::Pin;
use std::str::FromStr;
use std::sync::{Arc, RwLock};
use web_time::Duration;

use http::{header::HeaderName, StatusCode};
use hyper::{Request, Response};

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use snafu::{Backtrace, IntoError, ResultExt};
use tower::{buffer::Buffer, util::BoxService, BoxError, Layer, Service, ServiceExt};

use bytes::Bytes;
use http::header::USER_AGENT;
use http::request::Builder;
#[cfg(feature = "opentls")]
use hyper_tls::HttpsConnector;

#[cfg(feature = "rustls")]
use hyper_rustls::HttpsConnectorBuilder;

#[cfg(feature = "retry")]
use tower::retry::{Retry, RetryLayer};

#[cfg(feature = "timeout")]
use hyper_timeout::TimeoutConnector;

use tower_http::{classify::ServerErrorsFailureClass, map_response_body::MapResponseBodyLayer};

#[cfg(feature = "tracing")]
use {tower_http::trace::TraceLayer, tracing::Span};

use crate::error::{
    HttpSnafu, HyperSnafu, InvalidUtf8Snafu, SerdeSnafu, SerdeUrlEncodedSnafu, ServiceSnafu,
    UriParseError, UriParseSnafu, UriSnafu,
};

use crate::service::middleware::base_uri::BaseUriLayer;
use crate::service::middleware::extra_headers::ExtraHeadersLayer;

#[cfg(feature = "retry")]
use crate::service::middleware::retry::RetryConfig;

#[cfg(feature = "jwt")]
use auth::AppAuth;
#[cfg(feature = "jwt")]
use auth::AppSigner;
use auth::Auth;
#[cfg(feature = "jwt")]
use models::{AppId, InstallationId, InstallationToken};
use models::{RepositoryId, UserId};

pub use secrecy;

#[cfg(feature = "jwt")]
#[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
pub use jsonwebtoken::{self, EncodingKey};

pub use self::{
    api::{
        actions, activity, agents, apps, billing, campaigns, checks, classroom, code_quality,
        code_scannings, codes_of_conduct, codespaces, commits, copilot, copilot_spaces,
        credentials, current, dependency_graph, emojis, enterprises, events, gist_comments, gists,
        git, gitignore, hooks, issues, licenses, markdown, marketplace, migrations, orgs, packages,
        projects, projects_v2, pulls, ratelimit, repos, search, security_advisories, teams, users,
        workflows,
    },
    error::{Error, GitHubError},
    from_response::FromResponse,
    page::Page,
};

#[cfg(all(feature = "jwt-rust-crypto", feature = "jwt-aws-lc-rs"))]
compile_error!(
    "feature \"jwt-rust-crypto\" and feature \"jwt-aws-lc-rs\" cannot be enabled at the same time"
);

#[cfg(all(
    feature = "jwt",
    not(any(feature = "jwt-rust-crypto", feature = "jwt-aws-lc-rs"))
))]
compile_error!(
    "feature \"jwt\" requires either \"jwt-aws-lc-rs\" or \"jwt-rust-crypto\" to be enabled"
);

/// A convenience type with a default error type of [`Error`].
pub type Result<T, E = error::Error> = std::result::Result<T, E>;

const GITHUB_BASE_URI: &str = "https://api.github.com";
const GITHUB_BASE_UPLOAD_URI: &str = "https://uploads.github.com";

// This `include!` gives us pub const _SET_HEADERS_MAP: [(&str, &str)]
// generated from Cargo.toml `[package.metadata.github-api].request-headers` array, like
// ```
// [package.metadata.github-api]
//
// request-headers = ["X-GitHub-Api-Version: 2022-11-28", ]
// ```
include!(concat!(env!("OUT_DIR"), "/headers_metadata.rs"));

#[cfg(feature = "default-client")]
static STATIC_INSTANCE: std::sync::LazyLock<arc_swap::ArcSwap<Octocrab>> =
    std::sync::LazyLock::new(|| arc_swap::ArcSwap::from_pointee(Octocrab::default()));

/// Formats a GitHub preview from it's name into the full value for the
/// `Accept` header.
/// ```
/// assert_eq!(octocrab::format_preview("machine-man"), "application/vnd.github.machine-man-preview");
/// ```
pub fn format_preview(preview: impl AsRef<str>) -> String {
    format!("application/vnd.github.{}-preview", preview.as_ref())
}

/// Formats a media type from it's name into the full value for the
/// `Accept` header.
/// ```
/// assert_eq!(octocrab::format_media_type("html"), "application/vnd.github.v3.html+json");
/// assert_eq!(octocrab::format_media_type("json"), "application/vnd.github.v3.json");
/// assert_eq!(octocrab::format_media_type("patch"), "application/vnd.github.v3.patch");
/// ```
pub fn format_media_type(media_type: impl AsRef<str>) -> String {
    let media_type = media_type.as_ref();
    let json_suffix = match media_type {
        "raw" | "text" | "html" | "full" => "+json",
        _ => "",
    };

    format!("application/vnd.github.v3.{media_type}{json_suffix}")
}

#[derive(Debug, Deserialize)]
struct GitHubErrorBody {
    pub documentation_url: Option<String>,
    pub errors: Option<Vec<serde_json::Value>>,
    pub message: Option<String>,
}

/// Maps a GitHub error response into and `Err()` variant if the status is
/// not a success.
pub async fn map_github_error(
    response: http::Response<BoxBody<Bytes, crate::Error>>,
) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
    if response.status().is_success() {
        Ok(response)
    } else {
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await?.to_bytes();

        let (documentation_url, errors, message) =
            match serde_json::from_slice::<GitHubErrorBody>(&bytes) {
                Ok(body) => {
                    let message = body.message.unwrap_or_else(|| {
                        let body_str = String::from_utf8_lossy(&bytes).trim().to_string();
                        if body_str.is_empty() {
                            parts
                                .status
                                .canonical_reason()
                                .unwrap_or("Unknown HTTP Error")
                                .to_string()
                        } else {
                            body_str
                        }
                    });
                    (body.documentation_url, body.errors, message)
                }
                Err(_) => {
                    let body_str = String::from_utf8_lossy(&bytes).trim().to_string();
                    let message = if body_str.is_empty() {
                        parts
                            .status
                            .canonical_reason()
                            .unwrap_or("Unknown HTTP Error")
                            .to_string()
                    } else {
                        body_str
                    };
                    (None, None, message)
                }
            };

        let rate_limit_reset = parts
            .headers
            .get("x-ratelimit-reset")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());

        Err(error::Error::GitHub {
            source: Box::new(GitHubError {
                status_code: parts.status,
                documentation_url,
                errors,
                message,
                rate_limit_reset,
                headers: Some(parts.headers),
            }),
            backtrace: Backtrace::capture(),
        })
    }
}

/// Initialises the static instance using the configuration set by
/// `builder`.
/// ```
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let octocrab = octocrab::initialise(octocrab::Octocrab::default());
/// # Ok(())
/// # }
/// ```
#[cfg(feature = "default-client")]
#[cfg_attr(docsrs, doc(cfg(feature = "default-client")))]
pub fn initialise(crab: Octocrab) -> Arc<Octocrab> {
    STATIC_INSTANCE.swap(Arc::from(crab))
}

/// Returns a new instance of [`Octocrab`]. If it hasn't been previously
/// initialised it returns a default instance with no authentication set.
/// ```
/// #[tokio::main]
/// async fn main() -> () {
/// let octocrab = octocrab::instance();
/// }
/// ```
#[cfg(feature = "default-client")]
#[cfg_attr(docsrs, doc(cfg(feature = "default-client")))]
pub fn instance() -> Arc<Octocrab> {
    STATIC_INSTANCE.load().clone()
}

type Executor = Box<dyn Fn(Pin<Box<dyn Future<Output = ()>>>)>;

/// A builder struct for `Octocrab`, allowing you to configure the client, such
/// as using GitHub previews, the github instance, authentication, etc.
///
/// ```
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let octocrab = octocrab::OctocrabBuilder::default()
///     .add_preview("machine-man")
///     .base_uri("https://github.example.com")?
///     .build()?;
/// # Ok(())
/// # }
/// ```
///
/// OctocrabBuilder can be extended with a custom config, see [DefaultOctocrabBuilderConfig] for an example
pub struct OctocrabBuilder<Svc, Config, Auth, LayerReady> {
    service: Svc,
    auth: Auth,
    config: Config,
    _layer_ready: PhantomData<LayerReady>,
    executor: Option<Executor>,
}

//Indicates weather the builder supports config
pub struct NoConfig {}

//Indicates weather the builder supports service that is already inside builder
pub struct NoSvc {}

//Indicates weather builder supports with_layer(This is somewhat redundant given NoSvc exists, but we have to use this until specialization is stable)
pub struct NotLayerReady {}
pub struct LayerReady {}

//Indicates weather the builder supports auth
pub struct NoAuth {}

impl OctocrabBuilder<NoSvc, NoConfig, NoAuth, NotLayerReady> {
    pub fn new_empty() -> Self {
        OctocrabBuilder {
            service: NoSvc {},
            auth: NoAuth {},
            config: NoConfig {},
            _layer_ready: PhantomData,
            executor: None,
        }
    }
}

impl OctocrabBuilder<NoSvc, DefaultOctocrabBuilderConfig, NoAuth, NotLayerReady> {
    pub fn new() -> Self {
        OctocrabBuilder::default()
    }
}

impl<Config, Auth> OctocrabBuilder<NoSvc, Config, Auth, NotLayerReady> {
    /// Attach a custom [`Service`] to the builder.
    ///
    /// Services attached via [`OctocrabBuilder::new_empty`] and `with_service`
    /// do not automatically include octocrab's default middleware or default
    /// headers (such as [`BaseUriLayer`], `User-Agent`, and
    /// `X-GitHub-Api-Version`); attach them with [`Self::with_layer`] (for
    /// example using [`ExtraHeadersLayer`]).
    pub fn with_service<Svc>(self, service: Svc) -> OctocrabBuilder<Svc, Config, Auth, LayerReady> {
        OctocrabBuilder {
            service,
            auth: self.auth,
            config: self.config,
            _layer_ready: PhantomData,
            executor: None,
        }
    }
}

impl<Svc, Config, Auth, B> OctocrabBuilder<Svc, Config, Auth, LayerReady>
where
    Svc: Service<Request<OctoBody>, Response = Response<B>> + Send + 'static,
    Svc::Future: Send + 'static,
    Svc::Error: Into<BoxError>,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: Into<BoxError>,
{
    pub fn with_executor(
        self,
        executor: Executor,
    ) -> OctocrabBuilder<Svc, Config, Auth, LayerReady> {
        OctocrabBuilder {
            service: self.service,
            auth: self.auth,
            config: self.config,
            _layer_ready: PhantomData,
            executor: Some(executor),
        }
    }
}

impl<Svc, Config, Auth, B> OctocrabBuilder<Svc, Config, Auth, LayerReady>
where
    Svc: Service<Request<OctoBody>, Response = Response<B>> + Send + 'static,
    Svc::Future: Send + 'static,
    Svc::Error: Into<BoxError>,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: Into<BoxError>,
{
    /// Add a [`Layer`] to the current [`Service`] stack.
    pub fn with_layer<L: Layer<Svc>>(
        self,
        layer: &L,
    ) -> OctocrabBuilder<L::Service, Config, Auth, LayerReady> {
        let Self {
            service: stack,
            auth,
            config,
            executor,
            ..
        } = self;
        OctocrabBuilder {
            service: layer.layer(stack),
            auth,
            config,
            executor,
            _layer_ready: PhantomData,
        }
    }
}

impl Default for OctocrabBuilder<NoSvc, DefaultOctocrabBuilderConfig, NoAuth, NotLayerReady> {
    fn default() -> OctocrabBuilder<NoSvc, DefaultOctocrabBuilderConfig, NoAuth, NotLayerReady> {
        OctocrabBuilder::new_empty().with_config(DefaultOctocrabBuilderConfig::default())
    }
}

impl<Svc, Auth, LayerState> OctocrabBuilder<Svc, NoConfig, Auth, LayerState> {
    fn with_config<Config>(self, config: Config) -> OctocrabBuilder<Svc, Config, Auth, LayerState> {
        OctocrabBuilder {
            service: self.service,
            auth: self.auth,
            executor: self.executor,
            config,
            _layer_ready: PhantomData,
        }
    }
}

impl<Svc, B, LayerState> OctocrabBuilder<Svc, NoConfig, AuthState, LayerState>
where
    Svc: Service<Request<OctoBody>, Response = Response<B>> + Send + 'static,
    Svc::Future: Send + 'static,
    Svc::Error: Into<BoxError>,
    B: http_body::Body<Data = bytes::Bytes> + Send + Sync + 'static,
    B::Error: Into<BoxError>,
{
    /// Build a [`Client`](OctocrabService) instance with the current [`Service`] stack.
    pub fn build(self) -> Result<Octocrab, Infallible> {
        // Transform response body to `BoxBody<Bytes, crate::Error>` and use type erased error to avoid type parameters.
        let service = MapResponseBodyLayer::new(|b: B| {
            b.map_err(|e| ServiceSnafu.into_error(e.into())).boxed()
        })
        .layer(self.service)
        .map_err(|e| e.into());

        let base_uri = Uri::from_static(GITHUB_BASE_URI);
        let upload_uri = Uri::from_static(GITHUB_BASE_UPLOAD_URI);

        if let Some(executor) = self.executor {
            return Ok(Octocrab::new_with_executor(
                service,
                self.auth.into(),
                base_uri,
                upload_uri,
                executor,
            ));
        }

        Ok(Octocrab::new(
            service,
            self.auth.into(),
            base_uri,
            upload_uri,
        ))
    }
}

impl<Svc, Config, LayerState> OctocrabBuilder<Svc, Config, NoAuth, LayerState> {
    pub fn with_auth<Auth>(self, auth: Auth) -> OctocrabBuilder<Svc, Config, Auth, LayerState> {
        OctocrabBuilder {
            service: self.service,
            auth,
            config: self.config,
            executor: self.executor,
            _layer_ready: PhantomData,
        }
    }
}

#[cfg(all(feature = "rustls", not(feature = "opentls")))]
fn default_rustls_crypto_provider() -> Arc<rustls::crypto::CryptoProvider> {
    #[cfg(feature = "rustls-aws-lc-rs")]
    {
        Arc::new(rustls::crypto::aws_lc_rs::default_provider())
    }
    #[cfg(all(feature = "rustls-ring", not(feature = "rustls-aws-lc-rs")))]
    {
        Arc::new(rustls::crypto::ring::default_provider())
    }
    #[cfg(not(any(feature = "rustls-aws-lc-rs", feature = "rustls-ring")))]
    {
        compile_error!(
            "the `rustls` feature requires one of the `rustls-ring` or `rustls-aws-lc-rs` features to be enabled"
        )
    }
}

/// Which [`reqwest::Client`] [`OctocrabBuilder::build_with_reqwest`] should
/// use.
#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
pub enum ReqwestClientConfig {
    /// Build a fresh [`reqwest::Client`], honoring this builder's
    /// `set_connect_timeout`/`set_read_timeout` settings (see
    /// [`OctocrabBuilder::set_connect_timeout`] and
    /// [`OctocrabBuilder::set_read_timeout`]). Note that `reqwest` has no
    /// separate write timeout, so `set_write_timeout` is not applied here.
    Default,
    /// Use this caller-provided, already-configured [`reqwest::Client`].
    Custom(reqwest::Client),
}

#[cfg(feature = "reqwest")]
impl From<reqwest::Client> for ReqwestClientConfig {
    fn from(client: reqwest::Client) -> Self {
        Self::Custom(client)
    }
}

impl OctocrabBuilder<NoSvc, DefaultOctocrabBuilderConfig, NoAuth, NotLayerReady> {
    /// Set the retry configuration
    #[cfg(feature = "retry")]
    #[cfg_attr(docsrs, doc(cfg(feature = "retry")))]
    pub fn add_retry_config(mut self, retry_config: RetryConfig) -> Self {
        self.config.retry_config = retry_config;
        self
    }

    /// Set the connect timeout.
    #[cfg(feature = "timeout")]
    #[cfg_attr(docsrs, doc(cfg(feature = "timeout")))]
    pub fn set_connect_timeout(mut self, timeout: Option<Duration>) -> Self {
        self.config.connect_timeout = timeout;
        self
    }

    /// Set the read timeout.
    #[cfg(feature = "timeout")]
    #[cfg_attr(docsrs, doc(cfg(feature = "timeout")))]
    pub fn set_read_timeout(mut self, timeout: Option<Duration>) -> Self {
        self.config.read_timeout = timeout;
        self
    }

    /// Set the write timeout.
    #[cfg(feature = "timeout")]
    #[cfg_attr(docsrs, doc(cfg(feature = "timeout")))]
    pub fn set_write_timeout(mut self, timeout: Option<Duration>) -> Self {
        self.config.write_timeout = timeout;
        self
    }

    /// Enable a GitHub preview.
    pub fn add_preview(mut self, preview: &'static str) -> Self {
        self.config.previews.push(preview);
        self
    }

    /// Add an additional header to include with every request.
    ///
    /// Overrides built-in defaults (such as `User-Agent` and `X-GitHub-Api-Version`)
    /// and any earlier `add_header` call for the same header name, while headers
    /// set on an individual request still take precedence.
    pub fn add_header(mut self, key: HeaderName, value: String) -> Self {
        self.config.extra_headers.push((key, value));
        self
    }

    /// Add a personal token to use for authentication.
    pub fn personal_token<S: Into<SecretString>>(mut self, token: S) -> Self {
        self.config.auth = BuilderAuth::Auth(Auth::PersonalToken(token.into()));
        self
    }

    /// Authenticate as a Github App.
    /// `key`: RSA private key in DER or PEM formats.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub fn app(mut self, app_id: AppId, key: jsonwebtoken::EncodingKey) -> Self {
        self.config.auth = BuilderAuth::Auth(Auth::App(AppAuth { app_id, key }));
        self
    }

    /// Authenticate as a Github App using an RSA private key in PEM format.
    ///
    /// # Errors
    ///
    /// Returns [`Error::JWT`] if the key cannot be decoded from PEM format.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub fn app_from_rsa_pem(self, app_id: AppId, pem_bytes: impl AsRef<[u8]>) -> Result<Self> {
        let key = jsonwebtoken::EncodingKey::from_rsa_pem(pem_bytes.as_ref())
            .context(crate::error::JWTSnafu)?;
        Ok(self.app(app_id, key))
    }

    /// Authenticate as a GitHub App whose private key is held outside the process,
    /// e.g. in a cloud KMS or an HSM, and used through `signer`.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub fn app_with_signer(mut self, app_id: AppId, signer: impl AppSigner + 'static) -> Self {
        self.config.auth = BuilderAuth::AppSigner {
            app_id,
            signer: Arc::new(signer),
        };
        self
    }

    /// Authenticate as a Basic Auth
    /// username and password
    pub fn basic_auth(mut self, username: String, password: String) -> Self {
        self.config.auth = BuilderAuth::Auth(Auth::Basic { username, password });
        self
    }

    /// Authenticate with an OAuth token.
    pub fn oauth(mut self, oauth: auth::OAuth) -> Self {
        self.config.auth = BuilderAuth::Auth(Auth::OAuth(oauth));
        self
    }

    /// Authenticate with a user access token.
    pub fn user_access_token<S: Into<SecretString>>(mut self, token: S) -> Self {
        self.config.auth = BuilderAuth::Auth(Auth::UserAccessToken(token.into()));
        self
    }

    /// Set the base url for `Octocrab`.
    pub fn base_uri(mut self, base_uri: impl TryInto<Uri>) -> Result<Self> {
        self.config.base_uri = Some(
            base_uri
                .try_into()
                .map_err(|_| UriParseError {})
                .context(UriParseSnafu)?,
        );
        Ok(self)
    }

    /// Set the base upload url for `Octocrab`.
    pub fn upload_uri(mut self, upload_uri: impl TryInto<Uri>) -> Result<Self> {
        self.config.upload_uri = Some(
            upload_uri
                .try_into()
                .map_err(|_| UriParseError {})
                .context(UriParseSnafu)?,
        );
        Ok(self)
    }

    pub fn cache<C>(mut self, cache: C) -> Self
    where
        C: CacheStorage + 'static,
    {
        self.config.cache_storage = Some(Arc::new(cache));
        self
    }

    #[cfg(feature = "retry")]
    #[cfg_attr(docsrs, doc(cfg(feature = "retry")))]
    pub fn set_connector_retry_service<S>(
        &self,
        connector: hyper_util::client::legacy::Client<S, OctoBody>,
    ) -> Retry<RetryConfig, hyper_util::client::legacy::Client<S, OctoBody>> {
        let retry_layer = RetryLayer::new(self.config.retry_config.clone());

        retry_layer.layer(connector)
    }

    #[cfg(feature = "timeout")]
    #[cfg_attr(docsrs, doc(cfg(feature = "timeout")))]
    pub fn set_connect_timeout_service<T>(&self, connector: T) -> TimeoutConnector<T>
    where
        T: Service<Uri> + Send,
        T::Response: hyper::rt::Read + hyper::rt::Write + Send + Unpin,
        T::Future: Send + 'static,
        T::Error: Into<BoxError>,
    {
        let mut connector = TimeoutConnector::new(connector);
        // Set the timeouts for the client
        connector.set_connect_timeout(self.config.connect_timeout);
        connector.set_read_timeout(self.config.read_timeout);
        connector.set_write_timeout(self.config.write_timeout);
        connector
    }

    /// Build a [`Client`](hyper_util::client::legacy::Client) instance with the current [`Service`] stack.
    #[cfg(feature = "default-client")]
    #[cfg_attr(docsrs, doc(cfg(feature = "default-client")))]
    pub fn build(self) -> Result<Octocrab> {
        let client: hyper_util::client::legacy::Client<_, OctoBody> = {
            #[cfg(all(not(feature = "opentls"), not(feature = "rustls")))]
            let mut connector = hyper::client::conn::http1::HttpConnector::new();

            #[cfg(all(feature = "rustls", not(feature = "opentls")))]
            let connector = {
                let builder = HttpsConnectorBuilder::new();
                // Allow user to have installed a runtime default.
                // If not, we ship with _our_ recommended default.
                let provider = rustls::crypto::CryptoProvider::get_default()
                    .cloned()
                    .unwrap_or_else(default_rustls_crypto_provider);
                #[cfg(feature = "rustls-webpki-tokio")]
                let builder = builder
                    .with_provider_and_webpki_roots(provider)
                    .map_err(Into::into)
                    .context(error::OtherSnafu)?;
                #[cfg(not(feature = "rustls-webpki-tokio"))]
                let builder = builder
                    .with_provider_and_native_roots(provider)
                    .map_err(Into::into)
                    .context(error::OtherSnafu)?; // enabled the `rustls-native-certs` feature in hyper-rustls

                builder
                    .https_or_http() //  Disable .https_only() during tests until: https://github.com/LukeMathWalker/wiremock-rs/issues/58 is resolved. Alternatively we can use conditional compilation to only enable this feature in tests, but it becomes rather ugly with integration tests.
                    .enable_http1()
                    .build()
            };

            #[cfg(all(feature = "opentls", not(feature = "rustls")))]
            let connector = HttpsConnector::new();

            #[cfg(feature = "timeout")]
            let connector = self.set_connect_timeout_service(connector);

            hyper_util::client::legacy::Client::builder(hyper_util::rt::TokioExecutor::new())
                .build(connector)
        };

        #[cfg(feature = "retry")]
        let client = self.set_connector_retry_service(client);

        #[cfg(feature = "tracing")]
        let client = TraceLayer::new_for_http()
            .make_span_with(|req: &Request<OctoBody>| {
                tracing::debug_span!(
                    "HTTP",
                     http.method = %req.method(),
                     http.url = %req.uri(),
                     http.status_code = tracing::field::Empty,
                     otel.name = req.extensions().get::<&'static str>().unwrap_or(&"HTTP"),
                     otel.kind = "client",
                     otel.status_code = tracing::field::Empty,
                )
            })
            .on_request(|_req: &Request<OctoBody>, _span: &Span| {
                tracing::debug!("requesting");
            })
            .on_response(
                |res: &Response<hyper::body::Incoming>, _latency: Duration, span: &Span| {
                    let status = res.status();
                    span.record("http.status_code", status.as_u16());
                    if status.is_client_error() || status.is_server_error() {
                        span.record("otel.status_code", "ERROR");
                    }
                },
            )
            // Explicitly disable `on_body_chunk`. The default does nothing.
            .on_body_chunk(())
            .on_eos(|_: Option<&HeaderMap>, _duration: Duration, _span: &Span| {
                tracing::debug!("stream closed");
            })
            .on_failure(
                |ec: ServerErrorsFailureClass, _latency: Duration, span: &Span| {
                    // Called when
                    // - Calling the inner service errored
                    // - Polling `Body` errored
                    // - the response was classified as failure (5xx)
                    // - End of stream was classified as failure
                    span.record("otel.status_code", "ERROR");
                    match ec {
                        ServerErrorsFailureClass::StatusCode(status) => {
                            span.record("http.status_code", status.as_u16());
                            tracing::error!("failed with status {}", status)
                        }
                        ServerErrorsFailureClass::Error(err) => {
                            tracing::error!("failed with error {}", err)
                        }
                    }
                },
            )
            .layer(client);

        #[cfg(feature = "follow-redirect")]
        let client = tower_http::follow_redirect::FollowRedirectLayer::new().layer(client);

        let executor = self.executor;
        let PreparedConfig {
            extra_headers,
            auth_header,
            auth_state,
            base_uri,
            upload_uri,
            cache_storage,
        } = Self::prepare_config(self.config)?;

        let client = ExtraHeadersLayer::new(Arc::new(extra_headers)).layer(client);

        let client = MapResponseBodyLayer::new(|body| {
            BodyExt::map_err(body, |e| HyperSnafu.into_error(e)).boxed()
        })
        .layer(client);

        let client = BaseUriLayer::new(base_uri.clone()).layer(client);

        let client =
            AuthHeaderLayer::new(auth_header, base_uri.clone(), upload_uri.clone()).layer(client);

        let client = HttpCacheLayer::new(cache_storage).layer(client);

        if let Some(executor) = executor {
            return Ok(Octocrab::new_with_executor(
                client, auth_state, base_uri, upload_uri, executor,
            ));
        }

        Ok(Octocrab::new(client, auth_state, base_uri, upload_uri))
    }

    /// Build an [`Octocrab`] instance backed by [`reqwest::Client`] instead
    /// of the default `hyper`-based client.
    ///
    /// This routes requests through the same Tower middleware stack as
    /// [`Self::build`] (retries, tracing, extra headers, base URI rewriting,
    /// auth headers, and HTTP caching), but executes them with `reqwest`.
    /// This is useful when you want `reqwest`'s HTTP/proxy handling, e.g. to
    /// pick up the `HTTP_PROXY`/`HTTPS_PROXY`/`NO_PROXY` environment
    /// variables, or an explicit [`reqwest::Proxy`], while still keeping
    /// Octocrab's authentication, retry, and caching behavior.
    ///
    /// Accepts a [`ReqwestClientConfig`], or (via [`Into`]) a
    /// caller-provided [`reqwest::Client`] directly:
    /// - [`ReqwestClientConfig::Default`] builds a fresh [`reqwest::Client`],
    ///   honoring this builder's [`Self::set_connect_timeout`] and
    ///   [`Self::set_read_timeout`] settings (there is no equivalent for
    ///   [`Self::set_write_timeout`], since `reqwest` has no separate write
    ///   timeout).
    /// - [`ReqwestClientConfig::Custom`] (or simply passing a
    ///   [`reqwest::Client`]) uses your own, already-configured client,
    ///   e.g. with a custom [`reqwest::Proxy`] or TLS settings. This
    ///   builder's timeout settings are ignored in this case; configure
    ///   them directly on the [`reqwest::ClientBuilder`] instead.
    ///
    /// This method is purely additive: it does not change the behavior of
    /// [`Self::build`], and existing code is unaffected.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// // Using a default client (respects `set_connect_timeout`/`set_read_timeout`):
    /// let octocrab = octocrab::Octocrab::builder()
    ///     .personal_token(String::from("token"))
    ///     .build_with_reqwest(octocrab::ReqwestClientConfig::Default)?;
    ///
    /// // Using a custom client, e.g. with a proxy:
    /// let http_client = reqwest::Client::builder()
    ///     // e.g. `.proxy(reqwest::Proxy::all("https://my-proxy:8080")?)`
    ///     .build()
    ///     .unwrap();
    ///
    /// let octocrab = octocrab::Octocrab::builder()
    ///     .personal_token(String::from("token"))
    ///     .build_with_reqwest(http_client)?;
    /// # Ok(())
    /// # }
    /// ```
    #[cfg(feature = "reqwest")]
    #[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
    pub fn build_with_reqwest(self, client: impl Into<ReqwestClientConfig>) -> Result<Octocrab> {
        use crate::service::middleware::reqwest_connector::ReqwestConnector;

        let http_client = match client.into() {
            ReqwestClientConfig::Custom(client) => client,
            ReqwestClientConfig::Default => {
                let mut builder = reqwest::Client::builder();

                #[cfg(feature = "timeout")]
                {
                    if let Some(connect_timeout) = self.config.connect_timeout {
                        builder = builder.connect_timeout(connect_timeout);
                    }
                    if let Some(read_timeout) = self.config.read_timeout {
                        builder = builder.read_timeout(read_timeout);
                    }
                }

                builder
                    .build()
                    .map_err(Into::into)
                    .context(error::OtherSnafu)?
            }
        };

        let client = ReqwestConnector::new(http_client);

        #[cfg(feature = "retry")]
        let client = RetryLayer::new(self.config.retry_config.clone()).layer(client);

        #[cfg(feature = "tracing")]
        let client = TraceLayer::new_for_http()
            .make_span_with(|req: &Request<OctoBody>| {
                tracing::debug_span!(
                    "HTTP",
                     http.method = %req.method(),
                     http.url = %req.uri(),
                     http.status_code = tracing::field::Empty,
                     otel.name = req.extensions().get::<&'static str>().unwrap_or(&"HTTP"),
                     otel.kind = "client",
                     otel.status_code = tracing::field::Empty,
                )
            })
            .on_request(|_req: &Request<OctoBody>, _span: &Span| {
                tracing::debug!("requesting");
            })
            .on_response(
                |res: &Response<BoxBody<Bytes, crate::Error>>, _latency: Duration, span: &Span| {
                    let status = res.status();
                    span.record("http.status_code", status.as_u16());
                    if status.is_client_error() || status.is_server_error() {
                        span.record("otel.status_code", "ERROR");
                    }
                },
            )
            // Explicitly disable `on_body_chunk`. The default does nothing.
            .on_body_chunk(())
            .on_eos(|_: Option<&HeaderMap>, _duration: Duration, _span: &Span| {
                tracing::debug!("stream closed");
            })
            .on_failure(
                |ec: ServerErrorsFailureClass, _latency: Duration, span: &Span| {
                    span.record("otel.status_code", "ERROR");
                    match ec {
                        ServerErrorsFailureClass::StatusCode(status) => {
                            span.record("http.status_code", status.as_u16());
                            tracing::error!("failed with status {}", status)
                        }
                        ServerErrorsFailureClass::Error(err) => {
                            tracing::error!("failed with error {}", err)
                        }
                    }
                },
            )
            .layer(client);

        // `TraceLayer` wraps the response body for per-frame instrumentation
        // (`on_body_chunk`/`on_eos`). Box it back down into a plain
        // `BoxBody<Bytes, crate::Error>` so that the remaining layers (which
        // are agnostic to which leaf transport produced the response) see
        // the same body type used throughout the rest of Octocrab's Tower
        // stack.
        #[cfg(feature = "tracing")]
        let client = MapResponseBodyLayer::new(|body| BodyExt::boxed(body)).layer(client);

        #[cfg(feature = "follow-redirect")]
        let client = tower_http::follow_redirect::FollowRedirectLayer::new().layer(client);

        let executor = self.executor;
        let PreparedConfig {
            extra_headers,
            auth_header,
            auth_state,
            base_uri,
            upload_uri,
            cache_storage,
        } = Self::prepare_config(self.config)?;

        let client = ExtraHeadersLayer::new(Arc::new(extra_headers)).layer(client);

        let client = BaseUriLayer::new(base_uri.clone()).layer(client);

        let client =
            AuthHeaderLayer::new(auth_header, base_uri.clone(), upload_uri.clone()).layer(client);

        let client = HttpCacheLayer::new(cache_storage).layer(client);

        if let Some(executor) = executor {
            return Ok(Octocrab::new_with_executor(
                client, auth_state, base_uri, upload_uri, executor,
            ));
        }

        Ok(Octocrab::new(client, auth_state, base_uri, upload_uri))
    }

    /// Computes the extra headers, auth header/state, and base/upload URIs
    /// shared by [`Self::build`] and [`Self::build_with_reqwest`].
    fn prepare_config(config: DefaultOctocrabBuilderConfig) -> Result<PreparedConfig> {
        let mut headers = HeaderMap::new();

        // Add the user agent header required by GitHub
        headers.insert(USER_AGENT, HeaderValue::from_static("octocrab"));

        // Add default headers specified in Cargo.toml
        // '[package.metadata.github-api].request-headers' section
        for (key, value) in _SET_HEADERS_MAP {
            headers.insert(
                HeaderName::from_bytes(key.as_bytes())
                    .map_err(http::Error::from)
                    .context(HttpSnafu)?,
                HeaderValue::from_str(value)
                    .map_err(http::Error::from)
                    .context(HttpSnafu)?,
            );
        }

        if !config.previews.is_empty() {
            let accept = config
                .previews
                .iter()
                .map(crate::format_preview)
                .collect::<Vec<_>>()
                .join(", ");
            headers.insert(
                http::header::ACCEPT,
                HeaderValue::from_str(&accept)
                    .map_err(http::Error::from)
                    .context(HttpSnafu)?,
            );
        }

        let (auth_header, auth_state): (Option<HeaderValue>, _) = match config.auth {
            BuilderAuth::Auth(auth) => match auth {
                Auth::None => (None, InternalAuthState::None),
                Auth::Basic { username, password } => {
                    (None, InternalAuthState::BasicAuth { username, password })
                }
                Auth::PersonalToken(token) => (
                    Some(format!("Bearer {}", token.expose_secret()).parse().unwrap()),
                    InternalAuthState::None,
                ),
                Auth::UserAccessToken(token) => (
                    Some(format!("Bearer {}", token.expose_secret()).parse().unwrap()),
                    InternalAuthState::None,
                ),
                #[cfg(feature = "jwt")]
                Auth::App(app_auth) => {
                    (None, InternalAuthState::App(AppCredentials::Rsa(app_auth)))
                }
                Auth::OAuth(device) => (
                    Some(
                        format!(
                            "{} {}",
                            device.token_type,
                            device.access_token.expose_secret()
                        )
                        .parse()
                        .unwrap(),
                    ),
                    InternalAuthState::None,
                ),
            },
            #[cfg(feature = "jwt")]
            BuilderAuth::AppSigner { app_id, signer } => (
                None,
                InternalAuthState::App(AppCredentials::Signer { app_id, signer }),
            ),
        };

        for (key, value) in config.extra_headers.iter() {
            headers.insert(
                key.clone(),
                HeaderValue::from_str(value.as_str())
                    .map_err(http::Error::from)
                    .context(HttpSnafu)?,
            );
        }

        let base_uri = config
            .base_uri
            .clone()
            .unwrap_or_else(|| Uri::from_str(GITHUB_BASE_URI).unwrap());

        let upload_uri = config
            .upload_uri
            .clone()
            .unwrap_or_else(|| Uri::from_str(GITHUB_BASE_UPLOAD_URI).unwrap());

        let extra_headers = headers
            .into_iter()
            .filter_map(|(k, v)| k.map(|k| (k, v)))
            .collect();

        Ok(PreparedConfig {
            extra_headers,
            auth_header,
            auth_state,
            base_uri,
            upload_uri,
            cache_storage: config.cache_storage.clone(),
        })
    }
}

/// Intermediate result of [`OctocrabBuilder::prepare_config`], shared
/// between [`OctocrabBuilder::build`] and [`OctocrabBuilder::build_with_reqwest`].
struct PreparedConfig {
    extra_headers: Vec<(HeaderName, HeaderValue)>,
    auth_header: Option<HeaderValue>,
    auth_state: InternalAuthState,
    base_uri: Uri,
    upload_uri: Uri,
    cache_storage: Option<Arc<dyn CacheStorage>>,
}

enum BuilderAuth {
    Auth(Auth),
    #[cfg(feature = "jwt")]
    AppSigner {
        app_id: AppId,
        signer: Arc<dyn AppSigner>,
    },
}

impl Default for BuilderAuth {
    fn default() -> Self {
        Self::Auth(Auth::None)
    }
}

pub struct DefaultOctocrabBuilderConfig {
    auth: BuilderAuth,
    previews: Vec<&'static str>,
    extra_headers: Vec<(HeaderName, String)>,
    #[cfg(feature = "timeout")]
    connect_timeout: Option<Duration>,
    #[cfg(feature = "timeout")]
    read_timeout: Option<Duration>,
    #[cfg(feature = "timeout")]
    write_timeout: Option<Duration>,
    base_uri: Option<Uri>,
    upload_uri: Option<Uri>,
    #[cfg(feature = "retry")]
    retry_config: RetryConfig,
    cache_storage: Option<Arc<dyn CacheStorage>>,
}

impl Default for DefaultOctocrabBuilderConfig {
    fn default() -> Self {
        Self {
            auth: BuilderAuth::default(),
            previews: Vec::new(),
            extra_headers: Vec::new(),
            #[cfg(feature = "timeout")]
            connect_timeout: None,
            #[cfg(feature = "timeout")]
            read_timeout: None,
            #[cfg(feature = "timeout")]
            write_timeout: None,
            base_uri: None,
            upload_uri: None,
            #[cfg(feature = "retry")]
            retry_config: RetryConfig::Simple(3),
            cache_storage: None,
        }
    }
}

impl DefaultOctocrabBuilderConfig {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Debug, Clone)]
struct CachedTokenInner {
    expiration: Option<Timestamp>,
    secret: SecretString,
}

impl CachedTokenInner {
    #[allow(dead_code)]
    fn new(secret: SecretString, expiration: Option<Timestamp>) -> Self {
        Self { secret, expiration }
    }

    #[allow(dead_code)]
    fn expose_secret(&self) -> &str {
        self.secret.expose_secret()
    }
}

/// A cached API access token (which may be None)
pub struct CachedToken(RwLock<Option<CachedTokenInner>>);

impl CachedToken {
    #[allow(dead_code)]
    fn clear(&self) {
        *self.0.write().unwrap() = None;
    }

    /// Returns a valid token if it exists and is not expired or if there is no expiration date.
    #[allow(dead_code)]
    fn valid_token_with_buffer(&self, buffer: SignedDuration) -> Option<SecretString> {
        let inner = self.0.read().unwrap();

        if let Some(token) = inner.as_ref() {
            if let Some(exp) = token.expiration {
                if exp.duration_since(Timestamp::now()) > buffer {
                    return Some(token.secret.clone());
                }
            } else {
                return Some(token.secret.clone());
            }
        }

        None
    }

    #[allow(dead_code)]
    fn valid_token(&self) -> Option<SecretString> {
        self.valid_token_with_buffer(SignedDuration::from_secs(30))
    }

    #[allow(dead_code)]
    fn set<S: Into<SecretString>>(&self, token: S, expiration: Option<Timestamp>) {
        *self.0.write().unwrap() = Some(CachedTokenInner::new(token.into(), expiration));
    }
}

impl fmt::Debug for CachedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.read().unwrap().fmt(f)
    }
}

impl fmt::Display for CachedToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let option = self.0.read().unwrap();
        option
            .as_ref()
            .map(|s| s.expose_secret().fmt(f))
            .unwrap_or_else(|| write!(f, "<none>"))
    }
}

impl Clone for CachedToken {
    fn clone(&self) -> CachedToken {
        CachedToken(RwLock::new(self.0.read().unwrap().clone()))
    }
}

impl Default for CachedToken {
    fn default() -> CachedToken {
        CachedToken(RwLock::new(None))
    }
}

/// State used for authenticate to Github
#[derive(Debug, Clone)]
pub enum AuthState {
    /// No state, although Auth::PersonalToken may have caused
    /// an Authorization HTTP header to be set to provide authentication.
    None,
    /// Basic Auth HTTP. (username:password)
    BasicAuth {
        /// The username
        username: String,
        /// The password
        password: String,
    },
    /// Github App authentication with the given app data
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    App(AppAuth),
    /// Authentication via a Github App repo-specific installation
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    Installation {
        /// The app authentication data (app ID and private key)
        app: AppAuth,
        /// The installation ID
        installation: InstallationId,
        /// The cached access token, if any
        token: CachedToken,
        /// Repository names the minted token is scoped to. `None` => installation-wide.
        repositories: Option<Vec<String>>,
        /// Repository IDs the minted token is scoped to. `None` => installation-wide.
        repository_ids: Option<Vec<RepositoryId>>,
    },
    /// Access token based authentication.
    AccessToken {
        /// The access token
        token: SecretString,
    },
}

#[cfg(feature = "jwt")]
#[derive(Clone)]
enum AppCredentials {
    Rsa(AppAuth),
    Signer {
        app_id: AppId,
        signer: Arc<dyn AppSigner>,
    },
}

#[cfg(feature = "jwt")]
impl fmt::Debug for AppCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rsa(app) => fmt::Debug::fmt(app, f),
            Self::Signer { app_id, .. } => f
                .debug_struct("AppSigner")
                .field("app_id", app_id)
                .finish_non_exhaustive(),
        }
    }
}

#[cfg(feature = "jwt")]
impl AppCredentials {
    async fn generate_bearer_token(&self) -> Result<String> {
        match self {
            Self::Rsa(app) => app.generate_bearer_token(),
            Self::Signer { app_id, signer } => {
                auth::create_jwt_with_signer(*app_id, signer.as_ref()).await
            }
        }
    }
}

#[derive(Debug, Clone)]
enum InternalAuthState {
    None,
    BasicAuth {
        username: String,
        password: String,
    },
    #[cfg(feature = "jwt")]
    App(AppCredentials),
    #[cfg(feature = "jwt")]
    Installation {
        app: AppCredentials,
        installation: InstallationId,
        token: CachedToken,
        repositories: Option<Vec<String>>,
        repository_ids: Option<Vec<RepositoryId>>,
    },
    AccessToken {
        token: SecretString,
    },
}

impl From<AuthState> for InternalAuthState {
    fn from(state: AuthState) -> Self {
        match state {
            AuthState::None => Self::None,
            AuthState::BasicAuth { username, password } => Self::BasicAuth { username, password },
            #[cfg(feature = "jwt")]
            AuthState::App(app) => Self::App(AppCredentials::Rsa(app)),
            #[cfg(feature = "jwt")]
            AuthState::Installation {
                app,
                installation,
                token,
                repositories,
                repository_ids,
            } => Self::Installation {
                app: AppCredentials::Rsa(app),
                installation,
                token,
                repositories,
                repository_ids,
            },
            AuthState::AccessToken { token } => Self::AccessToken { token },
        }
    }
}

#[cfg(feature = "jwt")]
#[derive(serde::Serialize)]
struct CreateInstallationAccessToken<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    repositories: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repository_ids: Option<&'a [RepositoryId]>,
}

pub type OctocrabService = Buffer<
    http::Request<OctoBody>,
    <BoxService<http::Request<OctoBody>, http::Response<BoxBody<Bytes, Error>>, BoxError> as tower::Service<http::Request<OctoBody>>>::Future
>;

/// The GitHub API client.
#[derive(Clone)]
pub struct Octocrab {
    client: OctocrabService,
    auth_state: InternalAuthState,
    base_uri: Uri,
    pub(crate) upload_uri: Uri,
}

/// A builder for an installation-authenticated `Octocrab` with an optional repository scope.
#[cfg(feature = "jwt")]
#[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
pub struct InstallationRequestBuilder<'octo> {
    crab: &'octo Octocrab,
    installation: InstallationId,
    repositories: Option<Vec<String>>,
    repository_ids: Option<Vec<RepositoryId>>,
}

#[cfg(feature = "jwt")]
impl<'octo> InstallationRequestBuilder<'octo> {
    /// Scope the minted token to these repository names.
    pub fn repositories(mut self, repositories: Vec<String>) -> Self {
        self.repositories = Some(repositories);
        self
    }

    /// Scope the minted token to these repository IDs.
    pub fn repository_ids(mut self, repository_ids: Vec<RepositoryId>) -> Self {
        self.repository_ids = Some(repository_ids);
        self
    }

    /// Build the installation-authenticated `Octocrab`.
    pub fn build(self) -> Result<Octocrab> {
        let app_auth = if let InternalAuthState::App(ref app_auth) = self.crab.auth_state {
            app_auth.clone()
        } else {
            return Err(Error::Installation {
                backtrace: Backtrace::capture(),
            });
        };

        Ok(Octocrab {
            client: self.crab.client.clone(),
            auth_state: InternalAuthState::Installation {
                app: app_auth,
                installation: self.installation,
                token: CachedToken::default(),
                repositories: self.repositories,
                repository_ids: self.repository_ids,
            },
            base_uri: self.crab.base_uri.clone(),
            upload_uri: self.crab.upload_uri.clone(),
        })
    }
}

impl fmt::Debug for Octocrab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Octocrab")
            .field("auth_state", &self.auth_state)
            .field("base_uri", &self.base_uri)
            .field("upload_uri", &self.upload_uri)
            .finish()
    }
}

/// Defaults for Octocrab:
/// - `base_uri`: `https://api.github.com`
/// - `auth`: `None`
/// - `client`: http client with the `octocrab` user agent.
#[cfg(feature = "default-client")]
#[cfg_attr(docsrs, doc(cfg(feature = "default-client")))]
impl Default for Octocrab {
    fn default() -> Self {
        OctocrabBuilder::default().build().unwrap()
    }
}

/// # Constructors
impl Octocrab {
    /// Returns a new `OctocrabBuilder`.
    pub fn builder() -> OctocrabBuilder<NoSvc, DefaultOctocrabBuilderConfig, NoAuth, NotLayerReady>
    {
        OctocrabBuilder::new_empty().with_config(DefaultOctocrabBuilderConfig::default())
    }

    /// Creates a new `Octocrab`.
    fn new<S>(service: S, auth_state: InternalAuthState, base_uri: Uri, upload_uri: Uri) -> Self
    where
        S: Service<Request<OctoBody>, Response = Response<BoxBody<Bytes, crate::Error>>>
            + Send
            + 'static,
        S::Future: Send + 'static,
        S::Error: Into<BoxError>,
    {
        let service = Buffer::new(BoxService::new(service.map_err(Into::into)), 1024);

        Self {
            client: service,
            auth_state,
            base_uri,
            upload_uri,
        }
    }

    /// Creates a new `Octocrab` with a custom executor
    fn new_with_executor<S>(
        service: S,
        auth_state: InternalAuthState,
        base_uri: Uri,
        upload_uri: Uri,
        executor: Executor,
    ) -> Self
    where
        S: Service<Request<OctoBody>, Response = Response<BoxBody<Bytes, crate::Error>>>
            + Send
            + 'static,
        S::Future: Send + 'static,
        S::Error: Into<BoxError>,
    {
        // Use Buffer pair to return the background worker
        let (service, worker) = Buffer::pair(BoxService::new(service.map_err(Into::into)), 1024);

        // Execute the background worker with the custom executor
        executor(Box::pin(worker));

        Self {
            client: service,
            auth_state,
            base_uri,
            upload_uri,
        }
    }

    /// Returns a new `Octocrab` based on the current builder but
    /// authorizing via a specific installation ID.
    /// Typically you will first construct an `Octocrab` using
    /// `OctocrabBuilder::app` to authenticate as your Github App,
    /// then obtain an installation ID, and then pass that here to
    /// obtain a new `Octocrab` with which you can make API calls
    /// with the permissions of that installation.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub fn installation(&self, id: InstallationId) -> Result<Octocrab> {
        self.installation_builder(id).build()
    }

    /// Returns a builder that authorizes via a specific installation and lets you scope the minted
    /// access token to specific repositories. The scope is retained, so automatic token refresh
    /// re-mints a token with the same scope.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub fn installation_builder(&self, id: InstallationId) -> InstallationRequestBuilder<'_> {
        InstallationRequestBuilder {
            crab: self,
            installation: id,
            repositories: None,
            repository_ids: None,
        }
    }

    /// Similar to `installation`, but also eagerly caches the installation
    /// token and returns the token. The returned token can be used to make
    /// https git requests to e.g. clone repositories that the installation
    /// has access to.
    ///
    /// See also <https://docs.github.com/en/developers/apps/building-github-apps/authenticating-with-github-apps#http-based-git-access-by-an-installation>
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub async fn installation_and_token(
        &self,
        id: InstallationId,
    ) -> Result<(Octocrab, SecretString)> {
        let crab = self.installation(id)?;
        let token = crab.request_installation_auth_token().await?;
        Ok((crab, token))
    }

    /// Acquire a GitHub App installation access token that does not expire for
    /// at least 30 seconds. A cached token will be used if its expiration is
    /// far enough in the future. Otherwise, a new token will be acquired and
    /// cached.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub async fn installation_token(&self) -> Result<SecretString> {
        self.installation_token_with_buffer(SignedDuration::from_secs(30))
            .await
    }

    /// Acquire a GitHub App installation access token that does not expire for
    /// at least the duration specified by [`buffer`]. A cached token will be
    /// used if its expiration is far enough in the future. Otherwise, a new
    /// token will be acquired and cached.
    #[cfg(feature = "jwt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "jwt")))]
    pub async fn installation_token_with_buffer(
        &self,
        buffer: SignedDuration,
    ) -> Result<SecretString> {
        let token = if let InternalAuthState::Installation { ref token, .. } = self.auth_state {
            token
        } else {
            return Err(Error::InstallationTokenInvalidAuth {
                backtrace: Backtrace::capture(),
            });
        };

        let token = match token.valid_token_with_buffer(buffer) {
            Some(token) => token,
            None => self.request_installation_auth_token().await?,
        };

        Ok(token)
    }

    /// Returns a new `Octocrab` based on the current builder but
    /// authorizing via an access token.
    ///
    /// See also <https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app>
    pub fn user_access_token<S: Into<SecretString>>(&self, token: S) -> Result<Self> {
        Ok(Octocrab {
            client: self.client.clone(),
            auth_state: InternalAuthState::AccessToken {
                token: token.into(),
            },
            base_uri: self.base_uri.clone(),
            upload_uri: self.upload_uri.clone(),
        })
    }
}

/// # GitHub API Methods
impl Octocrab {
    /// Creates a new [`actions::ActionsHandler`] for accessing information from
    /// GitHub Actions.
    pub fn actions(&self) -> actions::ActionsHandler<'_> {
        actions::ActionsHandler::new(self)
    }

    /// Creates a new [`api::agents::AgentsHandler`] for accessing GitHub Agents API
    /// (user-scoped automations and tasks).
    ///
    /// For repository-scoped agent automations, automation tags, revisions, tasks,
    /// secrets, and variables, see [`Octocrab::repos`].
    pub fn agents(&self) -> api::agents::AgentsHandler<'_> {
        api::agents::AgentsHandler::new(self)
    }

    /// Creates a [`current::CurrentAuthHandler`] that allows you to access
    /// information about the current authenticated user, including profile,
    /// repositories, invitations, issue fields, and issue types.
    pub fn current(&self) -> current::CurrentAuthHandler<'_> {
        current::CurrentAuthHandler::new(self)
    }

    /// Creates a [`codespaces::CodespacesHandler`] that allows you to access
    /// GitHub's Codespaces API for the authenticated user.
    pub fn codespaces(&self) -> codespaces::CodespacesHandler<'_> {
        codespaces::CodespacesHandler::new(self)
    }

    /// Creates a [`migrations::MigrationsHandler`] that allows you to access
    /// GitHub's Migrations API.
    pub fn migrations(&self) -> migrations::MigrationsHandler<'_> {
        migrations::MigrationsHandler::new(self)
    }

    /// Creates a [`copilot::CopilotHandler`] that allows you to access
    /// GitHub's Copilot API (organization billing, metrics, code review
    /// runner/settings/policies, and team customizations).
    ///
    /// For enterprise-level and repository-level Copilot settings and policies,
    /// see [`Octocrab::enterprises`] and [`Octocrab::repos`].
    pub fn copilot(&self) -> copilot::CopilotHandler<'_> {
        copilot::CopilotHandler::new(self)
    }

    /// Creates a [`api::copilot_spaces::CopilotSpacesHandler`] that allows you to access
    /// GitHub's Copilot Spaces API.
    pub fn copilot_spaces(&self) -> api::copilot_spaces::CopilotSpacesHandler<'_> {
        api::copilot_spaces::CopilotSpacesHandler::new(self)
    }

    /// Creates a [`activity::ActivityHandler`] for the current authenticated user.
    pub fn activity(&self) -> activity::ActivityHandler<'_> {
        activity::ActivityHandler::new(self)
    }

    /// Creates a new [`apps::AppsRequestHandler`] for the currently authenticated app.
    pub fn apps(&self) -> apps::AppsRequestHandler<'_> {
        apps::AppsRequestHandler::new(self)
    }

    /// Creates a new [`credentials::CredentialsHandler`].
    pub fn credentials(&self) -> credentials::CredentialsHandler<'_> {
        credentials::CredentialsHandler::new(self)
    }

    /// Creates a new [`emojis::EmojisHandler`].
    pub fn emojis(&self) -> emojis::EmojisHandler<'_> {
        emojis::EmojisHandler::new(self)
    }

    /// Creates a [`marketplace::MarketplaceHandler`] for accessing GitHub Marketplace API.
    pub fn marketplace(&self) -> marketplace::MarketplaceHandler<'_> {
        marketplace::MarketplaceHandler::new(self)
    }

    /// Creates an [`apps::ApplicationHandler`] for managing OAuth application authorizations.
    pub fn applications(&self, client_id: impl Into<String>) -> apps::ApplicationHandler<'_> {
        apps::ApplicationHandler::new(self, client_id.into())
    }

    /// Creates a [`gitignore::GitignoreHandler`] for accessing information
    /// about `gitignore`.
    pub fn gitignore(&self) -> gitignore::GitignoreHandler<'_> {
        gitignore::GitignoreHandler::new(self)
    }

    /// Creates a [`meta::MetaHandler`] for accessing information
    /// about the GitHub metadata API.
    pub fn meta(&self) -> meta::MetaHandler<'_> {
        meta::MetaHandler::new(self)
    }

    /// Creates a [`issues::IssueHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's issues API.
    pub fn issues(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> issues::IssueHandler<'_> {
        issues::IssueHandler::new(self, RepoRef::ByOwnerAndName(owner.into(), repo.into()))
    }

    /// Creates a [`issues::IssueHandler`] for the repo specified at repository ID,
    /// that allows you to access GitHub's issues API.
    pub fn issues_by_id(&self, id: impl Into<RepositoryId>) -> issues::IssueHandler<'_> {
        issues::IssueHandler::new(self, RepoRef::ById(id.into()))
    }

    /// List issues assigned to the authenticated user across all visible repositories
    /// including owned repositories, member repositories, and organization repositories.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/issues/issues?apiVersion=2022-11-28#list-issues-assigned-to-the-authenticated-user)
    pub fn all_issues(&self) -> current::ListAllIssuesBuilder<'_, '_> {
        current::ListAllIssuesBuilder::new(self)
    }

    /// Creates a [`code_scannings::CodeScanningHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's Code scanning API.
    pub fn code_scannings(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> code_scannings::CodeScanningHandler<'_> {
        code_scannings::CodeScanningHandler::new(self, owner.into(), Option::from(repo.into()))
    }

    /// Creates a [`code_scannings::CodeScanningHandler`] for the org specified at `owner`,
    /// that allows you to access GitHub's Code scanning API.
    pub fn code_scannings_organisation(
        &self,
        owner: impl Into<String>,
    ) -> code_scannings::CodeScanningHandler<'_> {
        code_scannings::CodeScanningHandler::new(self, owner.into(), None)
    }

    /// Creates a [`dependency_graph::RepoDependencyGraphHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's Dependency Graph API.
    pub fn dependency_graph(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> dependency_graph::RepoDependencyGraphHandler<'_> {
        self.repos(owner, repo).dependency_graph()
    }

    /// Creates a [`commits::CommitHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's commits API (getting commits, comparing
    /// commits, listing branches for HEAD commit, and managing commit comments).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let octocrab = octocrab::instance();
    /// let commits = octocrab.commits("owner", "repo");
    ///
    /// // Compare two commits
    /// let comparison = commits.compare("base-sha", "head-sha").send().await?;
    ///
    /// // List branches where a commit is the HEAD
    /// let branches = commits.branches_where_head("commit-sha").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn commits(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> commits::CommitHandler<'_> {
        commits::CommitHandler::new(self, owner.into(), repo.into())
    }

    /// Creates a [`licenses::LicenseHandler`].
    pub fn licenses(&self) -> licenses::LicenseHandler<'_> {
        licenses::LicenseHandler::new(self)
    }

    /// Creates a [`markdown::MarkdownHandler`].
    pub fn markdown(&self) -> markdown::MarkdownHandler<'_> {
        markdown::MarkdownHandler::new(self)
    }

    /// Creates an [`enterprises::EnterpriseHandler`] for the specified enterprise,
    /// that allows you to access GitHub's enterprise API.
    ///
    /// Provides access to secret scanning alerts, code security configurations,
    /// Dependabot alerts and repository access, Copilot coding agent and code
    /// review policies, and Actions cache/OIDC settings.
    pub fn enterprises(&self, enterprise: impl Into<String>) -> enterprises::EnterpriseHandler<'_> {
        enterprises::EnterpriseHandler::new(self, enterprise.into())
    }

    /// Creates an [`orgs::OrgHandler`] for the specified organization,
    /// that allows you to access GitHub's organization API.
    ///
    /// Provides access to organization webhooks, custom properties, organization roles,
    /// invitations, fine-grained personal access tokens, public members, outside collaborators,
    /// blocked users, security managers, security products enablement, app installations,
    /// Dependabot (alerts, secrets, repository access), Copilot (billing, metrics, code review
    /// runner/settings/policies, team customizations), secret scanning (alerts, custom patterns,
    /// and bulk dry runs), issue fields and issue types, agent secrets/variables, and more.
    pub fn orgs(&self, owner: impl Into<String>) -> orgs::OrgHandler<'_> {
        orgs::OrgHandler::new(self, owner.into())
    }

    /// Creates a [`pulls::PullRequestHandler`] for the repo specified at
    /// `owner/repo`, that allows you to access GitHub's pull request API
    /// (pull requests, reviews, comments, merges including async merges, and
    /// Copilot code review requests).
    pub fn pulls(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> pulls::PullRequestHandler<'_> {
        pulls::PullRequestHandler::new(self, owner.into(), repo.into())
    }

    /// Creates a [`repos::RepoHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's repository API.
    ///
    /// Provides access to branches and branch protection, repository rulesets,
    /// deployment environments, webhooks, security and vulnerability alerts,
    /// Dependabot (alerts, secrets, runner settings), secret scanning (alerts,
    /// custom patterns, and bulk dry runs), Copilot (cloud agent and code review
    /// settings), agent automations/tags/revisions, planning statuses,
    /// traffic statistics, GitHub Pages, deploy keys, autolinks, custom properties,
    /// commit comments, repository transfer, archive downloads, and more.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let octocrab = octocrab::instance();
    /// let repo = octocrab.repos("owner", "repo");
    ///
    /// // Get repository metadata
    /// let data = repo.get().await?;
    ///
    /// // Access branch protection rules
    /// let protection = repo.branches().protection("main").get().await?;
    ///
    /// // Check Dependabot vulnerability alerts and runner settings
    /// let alerts_enabled = repo.vulnerability_alerts().check().await?;
    /// let runner_settings = repo.dependabot().get_runner_settings().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn repos(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> repos::RepoHandler<'_> {
        repos::RepoHandler::new(self, RepoRef::ByOwnerAndName(owner.into(), repo.into()))
    }

    /// Creates a [`repos::RepoHandler`] for the repo specified at repository ID,
    /// that allows you to access GitHub's repository API.
    ///
    /// See [`Octocrab::repos`] for details on available repository operations.
    pub fn repos_by_id(&self, id: impl Into<RepositoryId>) -> repos::RepoHandler<'_> {
        repos::RepoHandler::new(self, RepoRef::ById(id.into()))
    }

    /// Creates a [`git::GitHandler`] for the repo specified at `owner/repo`,
    /// that allows you to access GitHub's Git database API.
    ///
    /// Provides access to Git blobs, commits, references, tags, and trees.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let master = octocrab
    ///     .git("owner", "repo")
    ///     .get_ref(&octocrab::params::repos::Reference::Branch("master".to_string()))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn git(&self, owner: impl Into<String>, repo: impl Into<String>) -> git::GitHandler<'_> {
        git::GitHandler::new(self, RepoRef::ByOwnerAndName(owner.into(), repo.into()))
    }

    /// Creates a [`git::GitHandler`] for the repo specified at repository ID,
    /// that allows you to access GitHub's Git database API.
    ///
    /// See [`Octocrab::git`] for details on available Git database operations.
    pub fn git_by_id(&self, id: impl Into<RepositoryId>) -> git::GitHandler<'_> {
        git::GitHandler::new(self, RepoRef::ById(id.into()))
    }

    /// List all public repositories in the order that they were created.
    ///
    /// Pagination is controlled by the `since` parameter specifying the integer ID
    /// of the last repository seen, returning a [`Page<models::Repository>`].
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#list-public-repositories)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let octocrab = octocrab::instance();
    /// let page = octocrab.all_repositories().since(1000u64).send().await?;
    /// for repo in page {
    ///     println!("Repository: {}", repo.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn all_repositories(&self) -> repos::ListAllRepositoriesBuilder<'_> {
        repos::ListAllRepositoriesBuilder::new(self)
    }

    /// List all public repositories in the order that they were created (alias for [`all_repositories`][Octocrab::all_repositories]).
    pub fn repositories(&self) -> repos::ListAllRepositoriesBuilder<'_> {
        self.all_repositories()
    }

    /// List all organizations in the order that they were created.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/orgs/orgs?apiVersion=2022-11-28#list-organizations)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let octocrab = octocrab::instance();
    /// let page = octocrab.all_organizations().since(1000u64).send().await?;
    /// for org in page {
    ///     println!("Organization: {}", org.login);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn all_organizations(&self) -> orgs::ListAllOrganizationsBuilder<'_> {
        orgs::ListAllOrganizationsBuilder::new(self)
    }

    /// List all organizations in the order that they were created (alias for [`all_organizations`][Octocrab::all_organizations]).
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/orgs/orgs?apiVersion=2022-11-28#list-organizations)
    pub fn list_organizations(&self) -> orgs::ListAllOrganizationsBuilder<'_> {
        self.all_organizations()
    }

    /// List all public users in the order that they signed up.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/users/users?apiVersion=2022-11-28#list-users)
    pub fn all_users(&self) -> users::ListUsersBuilder<'_> {
        users::ListUsersBuilder::new(self)
    }

    /// List all public users in the order that they signed up (alias for [`all_users`][Octocrab::all_users]).
    pub fn list_users(&self) -> users::ListUsersBuilder<'_> {
        self.all_users()
    }

    /// Creates a [`billing::BillingHandler`] providing GitHub's Billing API.
    ///
    /// You can scope to an organization or user using [`.org()`][billing::BillingHandler::org]
    /// or [`.user()`][billing::BillingHandler::user], or via [`Octocrab::orgs`] or [`Octocrab::users`].
    pub fn billing(&self) -> billing::BillingHandler<'_> {
        billing::BillingHandler::new(self)
    }

    /// Creates a [`packages::PackagesHandler`] providing GitHub's Packages API.
    ///
    /// By default, operations are scoped to the authenticated user (`/user`).
    /// You can scope to an organization or user using [`.org()`][packages::PackagesHandler::org]
    /// or [`.user()`][packages::PackagesHandler::user], or via [`Octocrab::orgs`], [`Octocrab::users`],
    /// or [`Octocrab::current`].
    pub fn packages(&self) -> packages::PackagesHandler<'_> {
        packages::PackagesHandler::new(self, packages::PackagesOwner::AuthenticatedUser)
    }

    /// Creates a [`projects::ProjectHandler`] that allows you to access GitHub's
    /// projects API (classic).
    pub fn projects(&self) -> projects::ProjectHandler<'_> {
        projects::ProjectHandler::new(self)
    }

    /// Creates a [`projects_v2::ProjectsV2Handler`] that allows you to access GitHub's
    /// projects (v2) API.
    pub fn projects_v2(&self) -> api::projects_v2::ProjectsV2Handler<'_> {
        api::projects_v2::ProjectsV2Handler::new(self)
    }

    /// Creates a [`search::SearchHandler`] that allows you to construct general queries
    /// to GitHub's API.
    pub fn search(&self) -> search::SearchHandler<'_> {
        search::SearchHandler::new(self)
    }

    /// Creates a [`teams::TeamHandler`] for the specified organization that allows
    /// you to access GitHub's teams API.
    pub fn teams(&self, owner: impl Into<String>) -> teams::TeamHandler<'_> {
        teams::TeamHandler::new(self, owner.into())
    }

    /// Creates a [`teams::TeamByIdHandler`] for the specified team ID that allows
    /// you to access GitHub's teams API by team ID.
    #[allow(deprecated)]
    #[deprecated(
        note = "Team Discussions have been deprecated and sunset by GitHub. Use teams(owner) instead."
    )]
    pub fn teams_by_id(&self, team_id: impl Into<models::TeamId>) -> teams::TeamByIdHandler<'_> {
        teams::TeamByIdHandler::new(self, team_id.into())
    }

    /// Creates a [`users::UserHandler`] for the specified user using the user name
    pub fn users(&self, user: impl Into<String>) -> users::UserHandler<'_> {
        users::UserHandler::new(self, UserRef::ByString(user.into()))
    }

    /// Creates a [`users::UserHandler`] for the specified user using the user ID
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/users/users#get-a-user-using-their-id)
    pub fn users_by_id(&self, user: impl Into<UserId>) -> users::UserHandler<'_> {
        users::UserHandler::new(self, UserRef::ById(user.into()))
    }

    /// Creates a [`workflows::WorkflowsHandler`] for the specified repository that allows
    /// you to access GitHub's workflows API.
    pub fn workflows(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> workflows::WorkflowsHandler<'_> {
        workflows::WorkflowsHandler::new(self, owner.into(), repo.into())
    }

    /// Creates an [`events::EventsBuilder`] that allows you to access
    /// GitHub's events API.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/activity/events#list-public-events)
    pub fn events(&self) -> events::EventsBuilder<'_> {
        events::EventsBuilder::new(self)
    }

    /// Creates a [`gists::GistsHandler`] that allows you to access
    /// GitHub's Gists API.
    pub fn gists(&self) -> gists::GistsHandler<'_> {
        gists::GistsHandler::new(self)
    }

    /// Creates a [`checks::ChecksHandler`] that allows to access the Checks API.
    pub fn checks(
        &self,
        owner: impl Into<String>,
        repo: impl Into<String>,
    ) -> checks::ChecksHandler<'_> {
        checks::ChecksHandler::new(self, owner.into(), repo.into())
    }

    /// Creates a [`ratelimit::RateLimitHandler`] that returns the API rate limit.
    pub fn ratelimit(&self) -> ratelimit::RateLimitHandler<'_> {
        ratelimit::RateLimitHandler::new(self)
    }

    /// Creates a [`hooks::HooksHandler`] that returns the API hooks
    pub fn hooks(&self, owner: impl Into<String>) -> hooks::HooksHandler<'_> {
        hooks::HooksHandler::new(self, owner.into())
    }

    /// Creates a [`classroom::AssignmentsHandler`] providing the GitHub Classroom _Assignments_ API
    pub fn assignments(&self) -> classroom::AssignmentsHandler<'_> {
        classroom::AssignmentsHandler::new(self)
    }

    /// Creates a [`classroom::ClassroomHandler`] providing the GitHub Classroom _Classrooms_ API
    pub fn classrooms(&self) -> classroom::ClassroomHandler<'_> {
        classroom::ClassroomHandler::new(self)
    }

    /// Creates a [`codes_of_conduct::CodesOfConductHandler`] providing the GitHub Codes of Codes of Conduct API
    pub fn codes_of_conduct(&self) -> codes_of_conduct::CodesOfConductHandler<'_> {
        codes_of_conduct::CodesOfConductHandler::new(self)
    }

    /// Creates a [`campaigns::CampaignsHandler`] providing GitHub's Campaigns API.
    pub fn campaigns(&self, org: impl Into<String>) -> campaigns::CampaignsHandler<'_> {
        campaigns::CampaignsHandler::new(self, org.into())
    }

    /// Creates a [`code_quality::CodeQualityHandler`] providing GitHub's Code Quality API.
    pub fn code_quality(
        &self,
        owner: impl Into<String>,
        repo: Option<String>,
    ) -> code_quality::CodeQualityHandler<'_> {
        code_quality::CodeQualityHandler::new(self, owner.into(), repo)
    }

    /// Creates a [`security_advisories::SecurityAdvisoriesHandler`] providing GitHub's Security Advisories API.
    pub fn security_advisories(&self) -> security_advisories::SecurityAdvisoriesHandler<'_> {
        security_advisories::SecurityAdvisoriesHandler::new(self)
    }
}

/// # GraphQL API.
impl Octocrab {
    /// Sends a graphql query to GitHub, and deserialises the response
    /// from JSON.
    /// ```no_run
    ///# async fn run() -> octocrab::Result<()> {
    /// let response: octocrab::GraphqlResponse<serde_json::Value> = octocrab::instance()
    ///     .graphql(&serde_json::json!({ "query": "{ viewer { login }}" }))
    ///     .await?;
    ///# Ok(())
    ///# }
    /// ```
    pub async fn graphql<R: serde::de::DeserializeOwned>(
        &self,
        payload: &(impl serde::Serialize + ?Sized),
    ) -> crate::Result<R> {
        let response: GraphqlResponse<R> = self
            .post("/graphql", Some(&serde_json::json!(payload)))
            .await?;

        match response {
            GraphqlResponse::Ok(res) => Ok(res.data),
            GraphqlResponse::Err(errors) => Err(error::Error::Graphql {
                source: errors.errors.into(),
                backtrace: Backtrace::capture(),
            }),
        }
    }
}

/// GraphQL Response.
/// GraphQL can return a response with `data` or `errors`, or both in the case of a partial success.
#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum GraphqlResponse<T> {
    /// A response containing errors.
    Err(GraphqlErrorResponse<T>),
    /// A response representing a complete success with no errors.
    Ok(GraphqlOkResponse<T>),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GraphqlOkResponse<T> {
    pub data: T,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GraphqlErrorResponse<T> {
    /// GraphQL returns `data` even in the case of a partial success.
    pub data: Option<T>,
    /// A list of errors encountered during the request.
    pub errors: Vec<GraphqlError>,
}

/// An individual GraphQL error.
/// Following the [GraphQL October 2021 Spec](https://spec.graphql.org/October2021/#sec-Errors).
#[derive(Serialize, Deserialize, Debug)]
pub struct GraphqlError {
    /// A description of the error intended for the developer as a guide to understand and correct the error.
    pub message: String,
    /// A particular point of reference in the GraphQL query where the error occurred.
    /// This may be `None` if the error cannot be associated with a particular point
    pub locations: Option<Vec<GraphqlErrorLocation>>,
    /// The path to the specific field that caused the error.
    /// This may be `None` if the error is not associated with a specific field
    pub path: Option<Vec<GraphqlPathSegment>>,
    /// Additional error metadata provided by the server.
    pub extensions: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GraphqlErrorLocation {
    pub line: u32,
    pub column: u32,
}

/// A path can consist of field names (Strings) and list indices (usize).
#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum GraphqlPathSegment {
    Path(String),
    Position(usize),
}

/// # HTTP Methods
/// A collection of different of HTTP methods to use with Octocrab's
/// configuration (Authenication, etc.). All of the HTTP methods (`get`, `post`,
/// etc.) perform some amount of pre-processing such as making relative urls
/// absolute, and post processing such as mapping any potential GitHub errors
/// into `Err()` variants, and deserializing the response body.
///
/// This isn't always ideal when working with GitHub's API and as such there are
/// additional methods available prefixed with `_` (e.g.  `_get`, `_post`,
/// etc.) that perform no pre or post processing and directly return the
/// `http::Response` struct.
impl Octocrab {
    /// Send a `POST` request to `route` with an optional body, returning the body
    /// of the response.
    pub async fn post<P: Serialize + ?Sized, R: FromResponse>(
        &self,
        route: impl AsRef<str>,
        body: Option<&P>,
    ) -> Result<R> {
        let response = self
            ._post(self.parameterized_uri(route, None::<&()>)?, body)
            .await?;
        R::from_response(crate::map_github_error(response).await?).await
    }

    /// Send a `POST` request with no additional pre/post-processing.
    pub async fn _post<P: Serialize + ?Sized>(
        &self,
        uri: impl TryInto<http::Uri>,
        body: Option<&P>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let request = Builder::new().method(Method::POST).uri(uri);
        let request = self.build_request(request, body)?;
        self.execute(request).await
    }

    /// Send a `GET` request to `route` with optional query parameters, returning
    /// the body of the response.
    pub async fn get<R, A, P>(&self, route: A, parameters: Option<&P>) -> Result<R>
    where
        A: AsRef<str>,
        P: Serialize + ?Sized,
        R: FromResponse,
    {
        self.get_with_headers(route, parameters, None).await
    }

    /// Send a `GET` request with no additional post-processing.
    pub async fn _get(
        &self,
        uri: impl TryInto<Uri>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        self._get_with_headers(uri, None).await
    }

    /// Convenience method to accept any &str, and attempt to convert it to a Uri.
    /// the method also attempts to serialize any parameters into a query string, and append it to the uri.
    pub(crate) fn parameterized_uri<A, P>(&self, uri: A, parameters: Option<&P>) -> Result<Uri>
    where
        A: AsRef<str>,
        P: Serialize + ?Sized,
    {
        let mut uri = uri.as_ref().to_string();
        if let Some(parameters) = parameters {
            if uri.contains('?') {
                uri = format!("{uri}&");
            } else {
                uri = format!("{uri}?");
            }
            uri = format!(
                "{}{}",
                uri,
                serde_urlencoded::to_string(parameters)
                    .context(SerdeUrlEncodedSnafu)?
                    .as_str()
            );
        }
        let uri = Uri::from_str(uri.as_str()).context(UriSnafu);
        uri
    }

    pub async fn body_to_string(
        &self,
        res: http::Response<BoxBody<Bytes, crate::Error>>,
    ) -> Result<String> {
        let body_bytes = res.into_body().collect().await?.to_bytes();
        String::from_utf8(body_bytes.to_vec()).context(InvalidUtf8Snafu)
    }

    /// Send a `GET` request to `route` with optional query parameters and headers, returning
    /// the body of the response.
    pub async fn get_with_headers<R, A, P>(
        &self,
        route: A,
        parameters: Option<&P>,
        headers: Option<http::header::HeaderMap>,
    ) -> Result<R>
    where
        A: AsRef<str>,
        P: Serialize + ?Sized,
        R: FromResponse,
    {
        let response = self
            ._get_with_headers(self.parameterized_uri(route, parameters)?, headers)
            .await?;
        R::from_response(crate::map_github_error(response).await?).await
    }

    /// Send a `GET` request including option to set headers, with no additional post-processing.
    pub async fn _get_with_headers(
        &self,
        uri: impl TryInto<Uri>,
        headers: Option<http::header::HeaderMap>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let mut request = Builder::new().method(Method::GET).uri(uri);
        if let Some(headers) = headers {
            for (key, value) in headers.iter() {
                request = request.header(key, value);
            }
        }
        let request = self.build_request(request, None::<&()>)?;
        self.execute(request).await
    }

    /// Send a `PATCH` request to `route` with optional query parameters,
    /// returning the body of the response.
    pub async fn patch<R, A, B>(&self, route: A, body: Option<&B>) -> Result<R>
    where
        A: AsRef<str>,
        B: Serialize + ?Sized,
        R: FromResponse,
    {
        let response = self
            ._patch(self.parameterized_uri(route, None::<&()>)?, body)
            .await?;
        R::from_response(crate::map_github_error(response).await?).await
    }

    /// Send a `PATCH` request with no additional post-processing.
    pub async fn _patch<B: Serialize + ?Sized>(
        &self,
        uri: impl TryInto<Uri>,
        body: Option<&B>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let request = Builder::new().method(Method::PATCH).uri(uri);
        let request = self.build_request(request, body)?;
        self.execute(request).await
    }

    /// Send a `PUT` request to `route` with optional query parameters,
    /// returning the body of the response.
    pub async fn put<R, A, B>(&self, route: A, body: Option<&B>) -> Result<R>
    where
        A: AsRef<str>,
        B: Serialize + ?Sized,
        R: FromResponse,
    {
        let response = self
            ._put(self.parameterized_uri(route, None::<&()>)?, body)
            .await?;
        R::from_response(crate::map_github_error(response).await?).await
    }

    /// Send a `PUT` request with no additional post-processing.
    pub async fn _put<B: Serialize + ?Sized>(
        &self,
        uri: impl TryInto<Uri>,
        body: Option<&B>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let request = Builder::new().method(Method::PUT).uri(uri);
        let request = self.build_request(request, body)?;
        self.execute(request).await
    }

    pub fn build_request<B: Serialize + ?Sized>(
        &self,
        mut builder: Builder,
        body: Option<&B>,
    ) -> Result<http::Request<OctoBody>> {
        // Since Octocrab doesn't require streamable bodies(aka, file upload) because it is serde::Serialize),
        // we can just use String body, since it is both http_body::Body(required by Hyper::Client), and Clone(required by BoxService).

        // In case octocrab needs to support cases where body is strictly streamable, it should use something like reqwest::Body,
        // since it differentiates between retryable bodies, and streams(aka, it implements try_clone(), which is needed for middlewares like retry).

        if let Some(body) = body {
            if !builder
                .headers_ref()
                .is_some_and(|h| h.contains_key(http::header::CONTENT_TYPE))
            {
                builder = builder.header(http::header::CONTENT_TYPE, "application/json");
            }
            let serialized = serde_json::to_string(body).context(SerdeSnafu)?;
            let body: OctoBody = serialized.into();
            let request = builder.body(body).context(HttpSnafu)?;
            Ok(request)
        } else {
            Ok(builder
                .header(http::header::CONTENT_LENGTH, "0")
                .body(OctoBody::empty())
                .context(HttpSnafu)?)
        }
    }

    /// Send a `DELETE` request to `route` with optional query body,
    /// returning the body of the response.
    pub async fn delete<R, A, B>(&self, route: A, body: Option<&B>) -> Result<R>
    where
        A: AsRef<str>,
        B: Serialize + ?Sized,
        R: FromResponse,
    {
        let response = self
            ._delete(self.parameterized_uri(route, None::<&()>)?, body)
            .await?;
        R::from_response(crate::map_github_error(response).await?).await
    }

    /// Send a `DELETE` request with no additional post-processing.
    pub async fn _delete<B: Serialize + ?Sized>(
        &self,
        uri: impl TryInto<Uri>,
        body: Option<&B>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let request = self.build_request(Builder::new().method(Method::DELETE).uri(uri), body)?;

        self.execute(request).await
    }

    /// Requests a fresh installation auth token and caches it. Returns the token.
    #[cfg(feature = "jwt")]
    async fn request_installation_auth_token(&self) -> Result<SecretString> {
        let (app, installation, token, repositories, repository_ids) =
            if let InternalAuthState::Installation {
                ref app,
                installation,
                ref token,
                ref repositories,
                ref repository_ids,
            } = self.auth_state
            {
                (app, installation, token, repositories, repository_ids)
            } else {
                return Err(Error::Installation {
                    backtrace: Backtrace::capture(),
                });
            };
        let mut request = Builder::new();
        let mut sensitive_value = HeaderValue::from_str(
            format!("Bearer {}", app.generate_bearer_token().await?).as_str(),
        )
        .map_err(http::Error::from)
        .context(HttpSnafu)?;

        let uri = http::Uri::builder()
            .path_and_query(format!("/app/installations/{installation}/access_tokens"))
            .build()
            .context(HttpSnafu)?;

        sensitive_value.set_sensitive(true);
        request = request
            .header(http::header::AUTHORIZATION, sensitive_value)
            .header(http::header::CONTENT_TYPE, "application/json")
            .method(http::Method::POST)
            .uri(uri);

        let body = CreateInstallationAccessToken {
            repositories: repositories.as_deref(),
            repository_ids: repository_ids.as_deref(),
        };
        let body = serde_json::to_string(&body).context(SerdeSnafu)?;
        let response = self
            .send(request.body(body.into()).context(HttpSnafu)?)
            .await?;
        let _status = response.status();

        let token_object =
            InstallationToken::from_response(crate::map_github_error(response).await?).await?;

        let expiration = token_object
            .expires_at
            .map(|time| {
                Timestamp::from_str(&time).map_err(|e| error::Error::Other {
                    source: Box::new(e),
                    backtrace: snafu::Backtrace::capture(),
                })
            })
            .transpose()?;

        #[cfg(feature = "tracing")]
        tracing::debug!("Token expires at: {:?}", expiration);

        token.set(token_object.token.clone(), expiration);

        Ok(SecretString::from(token_object.token))
    }

    /// Send the given request to the underlying service
    pub async fn send(
        &self,
        request: Request<OctoBody>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let mut svc = self.client.clone();
        let response: Response<BoxBody<Bytes, crate::Error>> = svc
            .ready()
            .await
            .context(ServiceSnafu)?
            .call(request)
            .await
            .context(ServiceSnafu)?;
        Ok(response)
        //todo: attempt to downcast error to something more specific before returning. (Currently having trouble with this because I am not accustomed with snafu)
        // map_err(|err| {
        //     // Error decorating request
        //     err.downcast::<Error>()
        //         .map(|e| *e)
        //         // Error requesting
        //         .or_else(|err| err.downcast::<hyper::Error>().map(|err| Error::HyperError(*err)))
        //         // Error from another middleware
        //         .unwrap_or_else(|err| Error::Service(err))
        // })?;
    }

    /// Execute the given `request` using octocrab's Client.
    pub async fn execute(
        &self,
        request: http::Request<impl Into<OctoBody>>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let (parts, body) = request.into_parts();
        let body: OctoBody = body.into();
        #[cfg(feature = "jwt")]
        let (first_body, retry_request) =
            if matches!(self.auth_state, InternalAuthState::Installation { .. }) {
                match body
                    .try_clone()
                    .or_else(|| http_body::Body::is_end_stream(&body).then(OctoBody::empty))
                {
                    Some(cloned_body) => (cloned_body, Some((parts.clone(), body))),
                    None => (body, None),
                }
            } else {
                (body, None)
            };
        #[cfg(not(feature = "jwt"))]
        let first_body = body;

        let send_request = |mut parts: http::request::Parts, body: OctoBody| {
            async move {
                let auth_header: Option<HeaderValue> = match self.auth_state {
                    InternalAuthState::None => None,
                    #[cfg(feature = "jwt")]
                    InternalAuthState::App(ref app) => Some(
                        HeaderValue::from_str(
                            format!("Bearer {}", app.generate_bearer_token().await?).as_str(),
                        )
                        .map_err(http::Error::from)
                        .context(HttpSnafu)?,
                    ),
                    InternalAuthState::BasicAuth {
                        ref username,
                        ref password,
                    } => {
                        // Equivalent implementation of: https://github.com/seanmonstar/reqwest/blob/df2b3baadc1eade54b1c22415792b778442673a4/src/util.rs#L3-L23
                        use base64::prelude::BASE64_STANDARD;
                        use base64::write::EncoderWriter;

                        let mut buf = b"Basic ".to_vec();
                        {
                            let mut encoder = EncoderWriter::new(&mut buf, &BASE64_STANDARD);
                            write!(encoder, "{username}:{password}")
                                .expect("writing to a Vec never fails");
                        }
                        Some(
                            HeaderValue::from_bytes(&buf)
                                .expect("base64 is always valid HeaderValue"),
                        )
                    }
                    #[cfg(feature = "jwt")]
                    InternalAuthState::Installation { ref token, .. } => {
                        let token = if let Some(token) = token.valid_token() {
                            token
                        } else {
                            self.request_installation_auth_token().await?
                        };

                        Some(
                            HeaderValue::from_str(
                                format!("Bearer {}", token.expose_secret()).as_str(),
                            )
                            .map_err(http::Error::from)
                            .context(HttpSnafu)?,
                        )
                    }
                    InternalAuthState::AccessToken { ref token } => Some(
                        HeaderValue::from_str(format!("Bearer {}", token.expose_secret()).as_str())
                            .map_err(http::Error::from)
                            .context(HttpSnafu)?,
                    ),
                };

                if let Some(mut auth_header) = auth_header {
                    // Only set the auth_header if the authority (host) is api.github.com,
                    // matches base_uri or upload_uri, or is empty (destined for GitHub).
                    // Otherwise, leave it off as we could have been redirected
                    // away from GitHub (via follow_location_to_data()), and we don't
                    // want to give our credentials to third-party services.
                    let authority = parts.uri.authority();
                    let allowed_authorities =
                        [self.base_uri.authority(), self.upload_uri.authority()];
                    if authority.is_none()
                        || authority.is_some_and(|a| a == "api.github.com")
                        || allowed_authorities.contains(&authority)
                    {
                        auth_header.set_sensitive(true);
                        parts
                            .headers
                            .insert(http::header::AUTHORIZATION, auth_header);
                    }
                }

                let request = http::Request::from_parts(parts, body);

                self.send(request).await
            }
        };

        let response = send_request(parts, first_body).await?;

        #[cfg(feature = "jwt")]
        if StatusCode::UNAUTHORIZED == response.status() {
            if let InternalAuthState::Installation { ref token, .. } = self.auth_state {
                token.clear();

                if let Some((parts, body)) = retry_request {
                    let response = send_request(parts, body).await?;
                    if StatusCode::UNAUTHORIZED == response.status() {
                        token.clear();
                    }
                    return Ok(response);
                }
            }
        }
        Ok(response)
    }

    pub async fn follow_location_to_data(
        &self,
        response: http::Response<BoxBody<Bytes, Error>>,
    ) -> crate::Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        if let Some(redirect) = response.headers().get(http::header::LOCATION) {
            let location = redirect.to_str().expect("Location URL not valid str");

            self._get(location).await
        } else {
            Ok(response)
        }
    }

    /// Download a file from the given URL with the given content type
    ///
    /// This is a convenience method that sets the `Accept` header to the given
    /// content type and downloads the file into a `Vec<u8>`.
    pub async fn download(
        &self,
        uri: impl TryInto<Uri>,
        content_type: impl TryInto<http::HeaderValue>,
    ) -> crate::Result<Vec<u8>> {
        let uri = uri
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;
        let content_type = content_type
            .try_into()
            .map_err(|_| UriParseError {})
            .context(UriParseSnafu)?;

        let mut request = Builder::new().method(Method::GET).uri(uri);
        request = request.header(http::header::ACCEPT, content_type);

        let request = self.build_request(request, None::<&()>)?;
        let response = self.execute(request).await?;

        let bytes = response.into_body().collect().await?.to_bytes();
        Ok(bytes.to_vec())
    }

    /// Download a zip file from the given URL into a `Vec<u8>`.
    pub async fn download_zip(&self, uri: impl TryInto<Uri>) -> crate::Result<Vec<u8>> {
        self.download(uri, "application/zip").await
    }
}

/// # Utility Methods
impl Octocrab {
    /// A convenience method to get a page of results (if present).
    pub async fn get_page<R: serde::de::DeserializeOwned>(
        &self,
        uri: &Option<Uri>,
    ) -> crate::Result<Option<Page<R>>> {
        match uri {
            Some(uri) => self.get(uri.to_string(), None::<&()>).await.map(Some),
            None => Ok(None),
        }
    }

    /// A convenience method to get all the results starting at a given
    /// page.
    pub async fn all_pages<R: serde::de::DeserializeOwned>(
        &self,
        mut page: Page<R>,
    ) -> crate::Result<Vec<R>> {
        let mut ret = page.take_items();
        while let Some(mut next_page) = self.get_page(&page.next).await? {
            ret.append(&mut next_page.take_items());
            page = next_page;
        }
        Ok(ret)
    }
}

#[cfg(test)]
mod tests {
    // tokio runtime seems to be needed for tower: https://users.rust-lang.org/t/no-reactor-running-when-calling-runtime-spawn/81256
    #[tokio::test]
    async fn parametrize_uri_valid() {
        //Previously, invalid characters were handled by url lib's parse function.
        //Todo: should we handle encoding of uri routes ourselves?
        let uri = crate::instance()
            .parameterized_uri("/help%20world", None::<&()>)
            .unwrap();
        assert_eq!(uri.path(), "/help%20world");
    }

    #[tokio::test]
    async fn extra_headers() {
        use http::header::HeaderName;
        use wiremock::{matchers, Mock, MockServer, ResponseTemplate};
        let response = ResponseTemplate::new(304).append_header("etag", "\"abcd\"");
        let mock_server = MockServer::start().await;
        Mock::given(matchers::method("GET"))
            .and(matchers::path_regex(".*"))
            .and(matchers::header("x-test1", "hello"))
            .and(matchers::header("x-test2", "goodbye"))
            .respond_with(response)
            .expect(1)
            .mount(&mock_server)
            .await;
        crate::OctocrabBuilder::default()
            .base_uri(mock_server.uri())
            .unwrap()
            .add_header(HeaderName::from_static("x-test1"), "hello".to_string())
            .add_header(HeaderName::from_static("x-test2"), "goodbye".to_string())
            .build()
            .unwrap()
            .repos("XAMPPRocky", "octocrab")
            .events()
            .send()
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn header_precedence_and_deduplication() {
        use http::header::{HeaderName, ACCEPT, AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
        use wiremock::{matchers, Mock, MockServer, ResponseTemplate};

        let api_version = HeaderName::from_static("x-github-api-version");

        async fn header_values(server: &MockServer, name: &HeaderName) -> Vec<String> {
            let reqs = server.received_requests().await.unwrap();
            let req = reqs.last().unwrap();
            req.headers
                .get_all(name)
                .iter()
                .map(|v| v.to_str().unwrap().to_string())
                .collect()
        }

        // 1. Default client sends built-in defaults once each.
        let server = MockServer::start().await;
        Mock::given(matchers::any())
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        let client = OctocrabBuilder::default()
            .base_uri(server.uri())
            .unwrap()
            .build()
            .unwrap();
        client._get("/default").await.unwrap();
        assert_eq!(header_values(&server, &api_version).await, ["2022-11-28"]);
        assert_eq!(header_values(&server, &USER_AGENT).await, ["octocrab"]);

        // 2. add_header overrides defaults (including same version) and earlier add_header without duplicating.
        for (version, expected_ua) in [("2026-03-10", "my-app"), ("2022-11-28", "final-app")] {
            let server = MockServer::start().await;
            Mock::given(matchers::any())
                .respond_with(ResponseTemplate::new(200))
                .mount(&server)
                .await;
            let client = OctocrabBuilder::default()
                .base_uri(server.uri())
                .unwrap()
                .add_header(api_version.clone(), "2022-11-28".to_string())
                .add_header(api_version.clone(), version.to_string())
                .add_header(USER_AGENT, "my-app".to_string())
                .add_header(USER_AGENT, expected_ua.to_string())
                .build()
                .unwrap();
            client._get("/override").await.unwrap();
            assert_eq!(header_values(&server, &api_version).await, [version]);
            assert_eq!(header_values(&server, &USER_AGENT).await, [expected_ua]);
        }

        // 3. Per-request headers win over add_header and defaults without duplicating.
        let server = MockServer::start().await;
        Mock::given(matchers::any())
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        let client = OctocrabBuilder::default()
            .base_uri(server.uri())
            .unwrap()
            .personal_token("client-token")
            .add_header(api_version.clone(), "2022-11-28".to_string())
            .add_header(CONTENT_TYPE, "application/json".to_string())
            .build()
            .unwrap();

        client
            ._post("/json", Some(&serde_json::json!({"ok": true})))
            .await
            .unwrap();
        assert_eq!(
            header_values(&server, &CONTENT_TYPE).await,
            ["application/json"]
        );

        let octet_req = http::Request::builder()
            .method(Method::POST)
            .uri("/upload")
            .header(CONTENT_TYPE, "application/octet-stream")
            .body(OctoBody::empty())
            .unwrap();
        client.execute(octet_req).await.unwrap();
        assert_eq!(
            header_values(&server, &CONTENT_TYPE).await,
            ["application/octet-stream"]
        );

        let mut req_headers = HeaderMap::new();
        req_headers.insert(api_version.clone(), "2026-03-10".parse().unwrap());
        req_headers.insert(AUTHORIZATION, "Bearer req-token".parse().unwrap());
        client
            ._get_with_headers("/per-req", Some(req_headers))
            .await
            .unwrap();
        assert_eq!(header_values(&server, &api_version).await, ["2026-03-10"]);
        assert_eq!(
            header_values(&server, &AUTHORIZATION).await,
            ["Bearer req-token"]
        );

        // 4. Multiple previews combine into one Accept header, overridden by per-request Accept.
        let server = MockServer::start().await;
        Mock::given(matchers::any())
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        let client = OctocrabBuilder::default()
            .base_uri(server.uri())
            .unwrap()
            .add_preview("a")
            .add_preview("b")
            .build()
            .unwrap();
        client._get("/previews").await.unwrap();
        assert_eq!(
            header_values(&server, &ACCEPT).await,
            ["application/vnd.github.a-preview, application/vnd.github.b-preview"]
        );

        let mut accept_override = HeaderMap::new();
        accept_override.insert(ACCEPT, "application/vnd.github.raw".parse().unwrap());
        client
            ._get_with_headers("/previews-override", Some(accept_override))
            .await
            .unwrap();
        assert_eq!(
            header_values(&server, &ACCEPT).await,
            ["application/vnd.github.raw"]
        );

        // 5. markdown().render_raw sends raw text and single text/x-markdown Content-Type.
        let server = MockServer::start().await;
        Mock::given(matchers::any())
            .respond_with(ResponseTemplate::new(200).set_body_string("<p>hi</p>"))
            .mount(&server)
            .await;
        let client = OctocrabBuilder::default()
            .base_uri(server.uri())
            .unwrap()
            .add_header(CONTENT_TYPE, "application/json".to_string())
            .build()
            .unwrap();
        let html = client.markdown().render_raw("**hi**").await.unwrap();
        assert_eq!(html, "<p>hi</p>");
        assert_eq!(
            header_values(&server, &CONTENT_TYPE).await,
            ["text/x-markdown"]
        );
        let reqs = server.received_requests().await.unwrap();
        assert_eq!(reqs.last().unwrap().body, b"**hi**");

        // 6. build_request preserves pre-set Content-Type on JSON body.
        let req = client
            .build_request(
                Builder::new()
                    .method(Method::POST)
                    .uri("/x")
                    .header(CONTENT_TYPE, "text/plain"),
                Some(&"hello"),
            )
            .unwrap();
        let ct: Vec<_> = req.headers().get_all(CONTENT_TYPE).iter().collect();
        assert_eq!(ct, [&"text/plain"]);
    }

    #[tokio::test]
    async fn extra_headers_layer_last_wins_and_preserves_request_headers() {
        use http::header::HeaderName;
        use tower::{service_fn, Layer, Service, ServiceExt};

        let x_foo = HeaderName::from_static("x-foo");
        let x_bar = HeaderName::from_static("x-bar");
        let layer = ExtraHeadersLayer::new(Arc::new(vec![
            (x_foo.clone(), HeaderValue::from_static("first")),
            (x_foo.clone(), HeaderValue::from_static("second")),
            (x_bar.clone(), HeaderValue::from_static("from-layer")),
        ]));
        let mut svc = layer.layer(service_fn(|req: http::Request<OctoBody>| async move {
            Ok::<_, std::convert::Infallible>(req)
        }));
        let req = http::Request::builder()
            .uri("/test")
            .header(&x_bar, "from-request")
            .body(OctoBody::empty())
            .unwrap();
        let out = svc.ready().await.unwrap().call(req).await.unwrap();
        assert_eq!(
            out.headers().get_all(&x_foo).iter().collect::<Vec<_>>(),
            [&"second"]
        );
        assert_eq!(
            out.headers().get_all(&x_bar).iter().collect::<Vec<_>>(),
            [&"from-request"]
        );
    }

    use super::*;

    #[test]
    fn clear_token() {
        let cache = CachedToken(RwLock::new(None));
        cache.set("secret".to_string(), None);
        cache.clear();

        assert!(cache.valid_token().is_none(), "Token was not cleared.");
    }

    #[test]
    fn no_token_when_expired() {
        let cache = CachedToken(RwLock::new(None));
        let expiration = Timestamp::now() + SignedDuration::from_secs(9);
        cache.set("secret".to_string(), Some(expiration));

        assert!(
            cache
                .valid_token_with_buffer(SignedDuration::from_secs(10))
                .is_none(),
            "Token should be considered expired due to buffer."
        );
    }

    #[test]
    fn get_valid_token_outside_buffer() {
        let cache = CachedToken(RwLock::new(None));
        let expiration = Timestamp::now() + SignedDuration::from_secs(12);
        cache.set("secret".to_string(), Some(expiration));

        assert!(
            cache
                .valid_token_with_buffer(SignedDuration::from_secs(10))
                .is_some(),
            "Token should still be valid outside of buffer."
        );
    }

    #[test]
    fn get_valid_token_without_expiration() {
        let cache = CachedToken(RwLock::new(None));
        cache.set("secret".to_string(), None);

        assert!(
            cache
                .valid_token_with_buffer(SignedDuration::from_secs(10))
                .is_some(),
            "Token with no expiration should always be considered valid."
        );
    }
}
