# Octocrab: A modern, extensible GitHub API client.

[![Rust](https://github.com/XAMPPRocky/octocrab/workflows/Rust/badge.svg)](https://github.com/XAMPPRocky/octocrab/actions?query=workflow%3ARust)
[![REST API v2022-11-28 Coverage](https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FXAMPPRocky%2Foctocrab%2Fbadges%2Fendpoint-coverage.json&query=%24.message&label=API%20Coverage&color=brightgreen)](https://docs.github.com/en/rest?apiVersion=2022-11-28)
[![crates.io](https://img.shields.io/crates/d/octocrab.svg)](https://crates.io/crates/octocrab)
[![Help Wanted](https://img.shields.io/github/issues/XAMPPRocky/octocrab/help%20wanted?color=green)](https://github.com/XAMPPRocky/octocrab/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22)
[![Documentation](https://docs.rs/octocrab/badge.svg)](https://docs.rs/octocrab/)
[![Crates.io](https://img.shields.io/crates/v/octocrab?logo=rust)](https://crates.io/crates/octocrab/)

Octocrab is a third party GitHub API client, allowing you to easily build
your own GitHub integrations or bots in Rust. `Octocrab` comes with two primary
sets of APIs for communicating with GitHub, a high level strongly typed
semantic API, and a lower level HTTP API for extending behaviour.

## Adding Octocrab
Run this command in your terminal to add the latest version of `Octocrab`.

```bash
cargo add octocrab
```

## Semantic API
The semantic API provides strong typing around GitHub's API, a set of
[`models`] that maps to GitHub's types, and [`auth`] functions that are useful
for GitHub apps.
Currently, the following modules are available as of version `0.54`.

- [`actions`] GitHub Actions
- [`activity`] GitHub Activity
- [`agents`] GitHub Agents
- [`apps`] GitHub Apps
- [`billing`] Billing
- [`campaigns`] Campaigns
- [`checks`] GitHub Checks
- [`classroom`] GitHub Classroom
- [`code_quality`] Code Quality
- [`code_scannings`] Code Scanning
- [`codes_of_conduct`] GitHub Codes of Conduct
- [`codespaces`] GitHub Codespaces
- [`commits`] GitHub Commits
- [`copilot`] GitHub Copilot
- [`copilot_spaces`] Copilot Spaces
- [`credentials`] Credentials
- [`current`] Information about the current user
- [`dependency_graph`] Dependency Graph
- [`emojis`] Emojis
- [`enterprises`] GitHub Enterprises
- [`events`] GitHub Events
- [`gist_comments`] Gist Comments
- [`gists`] Gists
- [`git`] GitHub Git Database API
- [`gitignore`] Gitignore templates
- [`graphql`] GraphQL
- [`hooks`] Webhooks
- [`issues`] Issues and related items, e.g. comments, labels, etc.
- [`licenses`] License Metadata
- [`markdown`] Rendering Markdown with GitHub
- [`marketplace`] GitHub Marketplace
- [`meta`] GitHub Metadata
- [`migrations`] Migrations
- [`orgs`] GitHub Organisations
- [`packages`] GitHub Packages
- [`projects`] GitHub Projects
- [`projects_v2`] GitHub Projects V2
- [`pulls`] Pull Requests
- [`ratelimit`] Rate Limiting
- [`repos`] Repositories
- [`search`] Using GitHub's search
- [`security_advisories`] Security Advisories
- [`teams`] Teams *(Note: Deprecated/legacy `/teams/{team_id}/...` endpoints are intentionally omitted in favor of the organization-scoped `/orgs/{org}/teams/{team_slug}/...` endpoints)*
- [`users`] Users
- [`workflows`] GitHub Workflows

[`models`]: https://docs.rs/octocrab/latest/octocrab/models/index.html
[`auth`]: https://docs.rs/octocrab/latest/octocrab/auth/index.html
[`actions`]: https://docs.rs/octocrab/latest/octocrab/actions/struct.ActionsHandler.html
[`activity`]: https://docs.rs/octocrab/latest/octocrab/activity/struct.ActivityHandler.html
[`agents`]: https://docs.rs/octocrab/latest/octocrab/agents/struct.AgentsHandler.html
[`apps`]: https://docs.rs/octocrab/latest/octocrab/apps/struct.AppsHandler.html
[`billing`]: https://docs.rs/octocrab/latest/octocrab/billing/struct.BillingHandler.html
[`campaigns`]: https://docs.rs/octocrab/latest/octocrab/campaigns/struct.CampaignsHandler.html
[`checks`]: https://docs.rs/octocrab/latest/octocrab/checks/struct.ChecksHandler.html
[`classroom`]: https://docs.rs/octocrab/latest/octocrab/classroom/struct.ClassroomHandler.html
[`code_quality`]: https://docs.rs/octocrab/latest/octocrab/code_quality/struct.CodeQualityHandler.html
[`code_scannings`]: https://docs.rs/octocrab/latest/octocrab/code_scannings/struct.CodeScanningHandler.html
[`codes_of_conduct`]: https://docs.rs/octocrab/latest/octocrab/codes_of_conduct/struct.CodesOfConductHandler.html
[`codespaces`]: https://docs.rs/octocrab/latest/octocrab/codespaces/struct.CodespacesHandler.html
[`commits`]: https://docs.rs/octocrab/latest/octocrab/commits/struct.CommitHandler.html
[`copilot`]: https://docs.rs/octocrab/latest/octocrab/copilot/struct.CopilotHandler.html
[`copilot_spaces`]: https://docs.rs/octocrab/latest/octocrab/copilot_spaces/struct.CopilotSpacesHandler.html
[`credentials`]: https://docs.rs/octocrab/latest/octocrab/credentials/struct.CredentialsHandler.html
[`current`]: https://docs.rs/octocrab/latest/octocrab/current/struct.CurrentAuthHandler.html
[`dependency_graph`]: https://docs.rs/octocrab/latest/octocrab/dependency_graph/struct.RepoDependencyGraphHandler.html
[`emojis`]: https://docs.rs/octocrab/latest/octocrab/emojis/struct.EmojisHandler.html
[`enterprises`]: https://docs.rs/octocrab/latest/octocrab/enterprises/struct.EnterpriseHandler.html
[`events`]: https://docs.rs/octocrab/latest/octocrab/events/struct.EventsBuilder.html
[`gist_comments`]: https://docs.rs/octocrab/latest/octocrab/gist_comments/struct.GistCommentsHandler.html
[`gists`]: https://docs.rs/octocrab/latest/octocrab/gists/struct.GistsHandler.html
[`git`]: https://docs.rs/octocrab/latest/octocrab/git/struct.GitHandler.html
[`gitignore`]: https://docs.rs/octocrab/latest/octocrab/gitignore/struct.GitignoreHandler.html
[`graphql`]: https://docs.rs/octocrab/latest/octocrab/struct.Octocrab.html#graphql-api
[`hooks`]: https://docs.rs/octocrab/latest/octocrab/hooks/struct.HooksHandler.html
[`issues`]: https://docs.rs/octocrab/latest/octocrab/issues/struct.IssueHandler.html
[`licenses`]: https://docs.rs/octocrab/latest/octocrab/licenses/struct.LicenseHandler.html
[`markdown`]: https://docs.rs/octocrab/latest/octocrab/markdown/struct.MarkdownHandler.html
[`marketplace`]: https://docs.rs/octocrab/latest/octocrab/marketplace/struct.MarketplaceHandler.html
[`meta`]: https://docs.rs/octocrab/latest/octocrab/meta/struct.MetaHandler.html
[`migrations`]: https://docs.rs/octocrab/latest/octocrab/migrations/struct.MigrationsHandler.html
[`orgs`]: https://docs.rs/octocrab/latest/octocrab/orgs/struct.OrgHandler.html
[`packages`]: https://docs.rs/octocrab/latest/octocrab/packages/struct.PackagesHandler.html
[`projects`]: https://docs.rs/octocrab/latest/octocrab/projects/struct.ProjectHandler.html
[`projects_v2`]: https://docs.rs/octocrab/latest/octocrab/projects_v2/struct.ProjectsV2Handler.html
[`pulls`]: https://docs.rs/octocrab/latest/octocrab/pulls/struct.PullRequestHandler.html
[`ratelimit`]: https://docs.rs/octocrab/latest/octocrab/ratelimit/struct.RateLimitHandler.html
[`repos`]: https://docs.rs/octocrab/latest/octocrab/repos/struct.RepoHandler.html
[`search`]: https://docs.rs/octocrab/latest/octocrab/search/struct.SearchHandler.html
[`security_advisories`]: https://docs.rs/octocrab/latest/octocrab/security_advisories/struct.SecurityAdvisoriesHandler.html
[`teams`]: https://docs.rs/octocrab/latest/octocrab/teams/struct.TeamHandler.html
[`users`]: https://docs.rs/octocrab/latest/octocrab/users/struct.UserHandler.html
[`workflows`]: https://docs.rs/octocrab/latest/octocrab/workflows/struct.WorkflowsHandler.html

#### Getting a Pull Request
```rust
// Get pull request #5 from `XAMPPRocky/octocrab`.
let issue = octocrab::instance().pulls("XAMPPRocky", "octocrab").get(5).await?;
```

All methods with multiple optional parameters are built as `Builder`
structs, allowing you to easily specify parameters.

#### Listing issues
```rust
let octocrab = octocrab::instance();
// Returns the first page of all issues.
let mut page = octocrab
    .issues("XAMPPRocky", "octocrab")
    .list()
    // Optional Parameters
    .creator("XAMPPRocky")
    .state(params::State::All)
    .per_page(50)
    .send()
    .await?;

// Go through every page of issues. Warning: There's no rate limiting so
// be careful.
loop {
    for issue in &page {
        println!("{}", issue.title);
    }
    page = match octocrab
        .get_page::<models::issues::Issue>(&page.next)
        .await?
    {
        Some(next_page) => next_page,
        None => break,
    }
}
```

## HTTP API
The typed API currently doesn't cover all of GitHub's API at this time, and
even if it did GitHub is in active development and this library will
likely always be somewhat behind GitHub at some points in time. However that
shouldn't mean that in order to use those features, you have to fork
or replace `octocrab` with your own solution.

Instead `octocrab` exposes a suite of HTTP methods allowing you to easily
extend `Octocrab`'s existing behaviour. Using these HTTP methods allows you
to keep using the same authentication and configuration, while having
control over the request and response. There is a method for each HTTP
method, `get`, `post`, `patch`, `put`, `delete`, all of which accept a
relative route and a optional body.

```rust
let user: octocrab::models::User = octocrab::instance()
    .get("/user", None::<&()>)
    .await?;
```

Each of the HTTP methods expects a body, formats the URL with the base
URL, and errors if GitHub doesn't return a successful status, but this isn't
always desired when working with GitHub's API, sometimes you need to check
the response status or headers. As such there are companion methods `_get`,
`_post`, etc. that perform no additional pre or post-processing to
the request.

```rust
let octocrab = octocrab::instance();
let response = octocrab
    ._get("https://api.github.com/organizations")
    .await?;

// You can also use `Uri::builder().authority("<my custom base>").path_and_query("<my custom path>")` if you want to customize the base uri and path.
let response =  octocrab
    ._get(Uri::builder().path_and_query("/organizations").build().expect("valid uri"))
    .await?;
```

You can use the those HTTP methods to easily create your own extensions to
`Octocrab`'s typed API.

```rust
use octocrab::{Octocrab, Page, Result, models};

trait OrganisationExt {
  async fn list_every_organisation(&self) -> Result<Page<models::Organization>>;
}

impl OrganisationExt for Octocrab {
  async fn list_every_organisation(&self) -> Result<Page<models::Organization>> {
    self.get("/organizations", None::<&()>).await
  }
}
```

You can also easily access new properties that aren't available in the
current models using `serde`.

```rust
#[derive(Deserialize)]
struct RepositoryWithVisibility {
    #[serde(flatten)]
    inner: octocrab::models::Repository,
    visibility: String,
}

let my_repo = octocrab::instance()
    .get::<RepositoryWithVisibility>("https://api.github.com/repos/XAMPPRocky/octocrab", None::<&()>)
    .await?;
```

## Static API
`Octocrab` also provides a statically reference counted version of its API,
allowing you to easily plug it into existing systems without worrying
about having to integrate and pass around the client.

```rust
// Initialises the static instance with your configuration and returns an
// instance of the client.
octocrab::initialise(octocrab::Octocrab::builder());
// Gets a instance of `Octocrab` from the static API. If you call this
// without first calling `octocrab::initialise` a default client will be
// initialised and returned instead.
let octocrab = octocrab::instance();
```

## GitHub Webhook Support

`octocrab` provides [deserializable datatypes](https://docs.rs/octocrab/latest/octocrab/models/webhook_events/index.html)
for the payloads received by a GitHub application [responding to
webhooks](https://docs.github.com/en/apps/creating-github-apps/writing-code-for-a-github-app/building-a-github-app-that-responds-to-webhook-events).
This allows you to write a typesafe application using Rust with
pattern-matching/enum-dispatch to respond to events.

**Note**: Webhook support in `octocrab` is still beta, not all known webhook events are
strongly typed.

```rust
use http::request::Request;
use tracing::{warn, info};
use octocrab::models::webhook_events::*;

let request_from_github = Request::post("https://my-webhook-url.com").body(vec![0_u8]).unwrap();
// request_from_github is the HTTP request your webhook handler received
let (parts, body) = request_from_github.into_parts();
let header = parts.headers.get("X-GitHub-Event").unwrap().to_str().unwrap();

let event = WebhookEvent::try_from_header_and_body(header, &body).unwrap();
// Now you can match on event type and call any specific handling logic
match event.kind {
    WebhookEventType::Ping => info!("Received a ping"),
    WebhookEventType::PullRequest => info!("Received a pull request event"),
    // ...
    _ => warn!("Ignored event"),
};
```

## Feature Flags

Octocrab provides configurable feature flags to adapt to different runtime environments and cryptographic requirements:

### Cryptographic & JWT Backends
Octocrab supports authenticating as a GitHub App via JWT (using the `jwt` feature, included in `default`):

- **`jwt-aws-lc-rs`** *(default)*: Enables JWT support and uses AWS-LC (`aws-lc-rs`) for JWT cryptography. Recommended for most environments and prevents `RUSTSEC-2023-0071` (Marvin Attack timing advisory in `rsa 0.9.x`).
- **`jwt-rust-crypto`**: Enables JWT support and uses pure Rust cryptography (`RustCrypto`). Useful for targets without C compiler toolchains or for `wasm32-unknown-unknown`. *Note: Pulls in `rsa 0.9.x` which triggers `RUSTSEC-2023-0071`.*
- **Minimal builds without JWT**: If your application only uses personal access tokens, OAuth, or unauthenticated requests, you can disable default features and omit JWT support entirely to eliminate all JWT/crypto dependencies and minimize build times:
  ```toml
  [dependencies]
  octocrab = { version = "...", default-features = false, features = ["default-client", "rustls", "rustls-ring"] }
  ```

If the app's private key lives in a cloud KMS or an HSM, implement `auth::AppSigner` and use `OctocrabBuilder::app_with_signer`. octocrab builds the JWT and the signer only has to produce its RS256 signature.

### TLS Providers
- **`rustls-ring`** *(default)*: Uses `rustls` with the `ring` cryptography provider.
- **`rustls-aws-lc-rs`**: Uses `rustls` with AWS-LC.
- **`opentls`**: Uses native system TLS via OpenSSL / Security-Framework / SChannel.

## Playground
- Take a look at [playground](./playground/README.md) for a simple example of using Octocrab with [Dioxus](https://dioxuslabs.com/).
