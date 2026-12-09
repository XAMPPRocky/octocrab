//! The repositories API.

use bytes::Bytes;
use http::header::ACCEPT;
use http::request::Builder;
use http::Uri;
use http_body_util::combinators::BoxBody;
use snafu::ResultExt;

pub mod activity;
pub mod all_repositories;
pub mod attestations;
pub use attestations::{ListRepoAttestationsBuilder, RepoAttestationsHandler};
pub mod autolinks;
pub mod branches;
pub mod code_scanning;
pub mod codeowners;
pub mod codespaces;
mod collaborators;
pub mod comments;
mod commits;
mod contributors;
pub mod custom_properties;
mod dependabot;
pub mod dependency_graph;
pub mod deployments;
mod dispatches;
pub mod environments;
pub mod events;
mod file;
pub mod forks;
mod generate;
pub mod hooks;
pub mod import;
mod invitations;
pub mod keys;
mod merges;
pub mod pages;
mod pr_stacks;
mod pulls;
pub mod release_assets;
pub mod releases;
pub mod rulesets;
mod sbom;
pub(crate) mod secret_scanning_alerts;
mod secrets;
pub mod security;
pub mod security_advisories;
mod stargazers;
pub mod stats;
mod status;
pub mod subscription;
pub mod tags;
mod teams;
pub mod topics;
pub mod traffic;
pub mod transfer;
mod variables;
pub mod watchers;

pub use crate::api::actions::RepoActionsHandler;
pub use crate::api::git::{
    CreateBlobBuilder, CreateGitCommitObjectBuilder, CreateTagBuilder, CreateTreeBuilder,
    GetTreeBuilder, UpdateRefBuilder,
};
use crate::error::HttpSnafu;
use crate::models::commits::GitCommitObject;
use crate::models::interaction_limits::{
    InteractionLimit, InteractionLimitExpiry, InteractionLimitType,
};
use crate::models::RepositoryId;
pub use crate::repos::collaborators::GetCollaboratorPermissionBuilder;
use crate::repos::file::GetReadmeBuilder;
use crate::repos::sbom::RepoSbomHandler;
use crate::repos::variables::RepoVariablesHandler;
use crate::{models, params, Octocrab, Result};
pub use activity::{ListActivitiesBuilder, RepoActivityHandler};
pub use all_repositories::ListAllRepositoriesBuilder;
pub use autolinks::{CreateAutolinkBuilder, RepoAutolinksHandler};
pub use branches::{
    ListBranchesBuilder, RepoBranchAdminEnforcementHandler, RepoBranchProtectionHandler,
    RepoBranchPullRequestReviewsHandler, RepoBranchRestrictionAppsHandler,
    RepoBranchRestrictionTeamsHandler, RepoBranchRestrictionUsersHandler,
    RepoBranchRestrictionsHandler, RepoBranchSignaturesHandler,
    RepoBranchStatusCheckContextsHandler, RepoBranchStatusChecksHandler, RepoBranchesHandler,
    UpdateBranchProtectionBuilder, UpdatePullRequestReviewsBuilder, UpdateStatusChecksBuilder,
};
pub use code_scanning::RepoCodeScanningHandler;
pub use codeowners::ListCodeownersErrorsBuilder;
pub use codespaces::RepoCodespacesHandler;
pub use collaborators::{AddCollaboratorBuilder, ListCollaboratorsBuilder};
pub use comments::{
    CreateRepoCommentBuilder, ListRepoCommentReactionsBuilder, ListRepoCommentsBuilder,
    RepoCommentsHandler,
};
pub use commits::{ListCommitsBuilder, RepoCompareCommitsBuilder};
pub use contributors::ListContributorsBuilder;
pub use custom_properties::RepoCustomPropertiesHandler;
pub use dependabot::{RepoDependabotAlertsHandler, RepoDependabotHandler};
pub use dependency_graph::{CompareDependenciesBuilder, RepoDependencyGraphHandler};
pub use deployments::{
    CreateDeploymentBuilder, CreateDeploymentStatusBuilder, DeploymentStatusesHandler,
    ListDeploymentStatusesBuilder, ListDeploymentsBuilder, RepoDeploymentsHandler,
};
pub use dispatches::{CreateDispatchBuilder, RepoDispatchesHandler};
pub use environments::{
    CreateDeploymentBranchPolicyBuilder, CreateOrUpdateEnvironmentBuilder,
    ListCustomDeploymentRuleAppsBuilder, ListDeploymentBranchPoliciesBuilder,
    ListEnvironmentsBuilder, RepoEnvironmentBranchPoliciesHandler,
    RepoEnvironmentProtectionRulesHandler, RepoEnvironmentsHandler,
    UpdateDeploymentBranchPolicyBuilder,
};
pub use file::{DeleteFileBuilder, GetContentBuilder, UpdateFileBuilder};
pub use generate::GenerateRepositoryBuilder;
pub use hooks::{
    ListHooksBuilder, ListRepoHookDeliveriesBuilder, RepoHookDeliveriesHandler, RepoHooksHandler,
    UpdateHookBuilder, UpdateHookConfigBuilder,
};
pub use import::RepoImportHandler;
pub use invitations::{
    ListRepoInvitationsBuilder, RepoInvitationsHandler, UpdateRepoInvitationBuilder,
};
pub use keys::{CreateKeyBuilder, ListKeysBuilder, RepoKeysHandler};
pub use merges::MergeBranchBuilder;
pub use pages::{
    CreatePagesDeploymentBuilder, CreatePagesSiteBuilder, ListPagesBuildsBuilder,
    RepoPagesBuildsHandler, RepoPagesDeploymentsHandler, RepoPagesHandler, UpdatePagesSiteBuilder,
};
pub use pr_stacks::StackedPrsHandler;
pub use pulls::ListPullsBuilder;
pub use release_assets::ReleaseAssetsHandler;
pub use releases::{ListReleaseReactionsBuilder, ReleasesHandler};
pub use rulesets::{
    GetRepoRulesetBuilder, ListRepoRuleSuitesBuilder, ListRepoRulesetsBuilder,
    ListRulesForBranchBuilder, RepoRuleSuitesHandler, RepoRulesetsHandler,
};
pub use secret_scanning_alerts::RepoSecretScanningAlertsHandler;
pub use secrets::RepoSecretsHandler;
pub use security::{
    RepoAutomatedSecurityFixesHandler, RepoPrivateVulnerabilityReportingHandler,
    RepoVulnerabilityAlertsHandler,
};
pub use security_advisories::{
    ListRepoSecurityAdvisoriesBuilder, ListRepoSecurityAdvisoryCommentsBuilder,
    RepoSecurityAdvisoriesHandler, RepoSecurityAdvisoryCommentsHandler,
};
pub use stargazers::{ListStarGazersBuilder, ListStarHistoryBuilder};
pub use stats::RepoStatsHandler;
pub use status::{CreateStatusBuilder, ListStatusesBuilder};
pub use subscription::{RepoSubscriptionHandler, SetRepoSubscriptionBuilder};
#[allow(deprecated)]
pub use tags::{ListTagsBuilder, RepoTagProtectionHandler, RepoTagsHandler};
pub use teams::ListTeamsBuilder;
pub use topics::{ListRepoTopicsBuilder, RepoTopicsHandler};
pub use traffic::{ClonesBuilder, RepoTrafficHandler, ViewsBuilder};
pub use transfer::TransferRepoBuilder;
pub use watchers::ListWatchersBuilder;

#[derive(Clone)]
pub(crate) enum RepoRef {
    ByOwnerAndName(String, String),
    ById(RepositoryId),
}

impl std::fmt::Display for RepoRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepoRef::ByOwnerAndName(owner, name) => write!(f, "repos/{owner}/{name}"),
            RepoRef::ById(id) => write!(f, "repositories/{id}"),
        }
    }
}

/// Handler for GitHub's repository API.
///
/// Created with [`Octocrab::repos`].
pub struct RepoHandler<'octo> {
    pub(crate) crab: &'octo Octocrab,
    pub(crate) repo: RepoRef,
}

impl<'octo> RepoHandler<'octo> {
    pub(crate) fn new(crab: &'octo Octocrab, repo: RepoRef) -> Self {
        Self { crab, repo }
    }

    /// Get's a repository's license.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let license = octocrab::instance().repos("owner", "repo").license().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn license(&self) -> Result<models::repos::Content> {
        let route = format!("/{}/license", self.repo);

        self.crab.get(route, None::<&()>).await
    }

    /// Get's a repository's public key.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let public_key = octocrab::instance().repos("owner", "repo").public_key().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn public_key(&self) -> Result<models::PublicKey> {
        let route = format!("/{}/actions/secrets/public-key", self.repo);

        self.crab.get(route, None::<&()>).await
    }

    /// Fetches a single repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/repos#get-a-repository)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let repo = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get(&self) -> Result<models::Repository> {
        let route = format!("/{}", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Gets a repository installation for the authenticated app.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/apps/apps?apiVersion=2022-11-28#get-a-repository-installation-for-the-authenticated-app)
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let installation = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .installation()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn installation(&self) -> Result<models::Installation> {
        let route = format!("/{}/installation", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Fetches a repository's metrics.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let repo = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_community_profile_metrics()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_community_profile_metrics(&self) -> Result<models::RepositoryMetrics> {
        let route = format!("/{}/community/profile", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Fetches a single reference in the Git database.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// use octocrab::params::repos::Reference;
    ///
    /// let master = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_ref(&Reference::Branch("master".to_string()))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    /// Creates a [`crate::api::git::GitHandler`] for this repository, allowing access to GitHub's Git database API.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/git?apiVersion=2022-11-28)
    pub fn git(&self) -> crate::api::git::GitHandler<'octo> {
        crate::api::git::GitHandler::new(self.crab, self.repo.clone())
    }

    /// Fetches information about a Git reference.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// use octocrab::params::repos::Reference;
    ///
    /// let master = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_ref(&Reference::Branch("master".to_string()))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_ref(
        &self,
        reference: &params::repos::Reference,
    ) -> Result<models::repos::Ref> {
        let route = format!(
            "/{repo}/git/ref/{reference}",
            repo = self.repo,
            reference = reference.ref_url(),
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Fetches information about a git tag with the given `tag_sha`.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// use octocrab::params::repos::Reference;
    ///
    /// let master = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_tag("402b2026a41b26b691c429ddb0b9c27a31b27a6b")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_tag(&self, tag_sha: impl Into<String>) -> Result<models::repos::GitTag> {
        let route = format!(
            "/{repo}/git/tags/{tag_sha}",
            repo = self.repo,
            tag_sha = tag_sha.into(),
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Creates a new reference for the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// # let master_sha = "";
    /// use octocrab::params::repos::Reference;
    ///
    /// // Given the SHA of the master branch, creates a 1.0 tag (🎉)
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .create_ref(&Reference::Tag("1.0".to_string()), master_sha)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create_ref(
        &self,
        reference: &params::repos::Reference,
        sha: impl Into<String>,
    ) -> Result<models::repos::Ref> {
        let route = format!("/{}/git/refs", self.repo);
        self.crab
            .post(
                route,
                Some(&serde_json::json!({
                    "ref": reference.full_ref_url(),
                    "sha": sha.into(),
                })),
            )
            .await
    }

    /// Updates a Git reference in the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// use octocrab::params::repos::Reference;
    ///
    /// let r#ref = octocrab
    ///     .repos("owner", "repo")
    ///     .update_ref(&Reference::Branch("main".to_string()), "sha")
    ///     .force(true)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_ref(
        &self,
        reference: &params::repos::Reference,
        sha: impl Into<String>,
    ) -> crate::api::git::UpdateRefBuilder<'octo> {
        self.git().update_ref(reference, sha)
    }

    /// Deletes an existing reference from the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// # let master_sha = "";
    /// use octocrab::params::repos::Reference;
    ///
    /// // Deletes the "heads/temporary-branch" reference.
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .delete_ref(&Reference::Branch("temporary-branch".to_string()))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn delete_ref(&self, reference: &params::repos::Reference) -> Result<()> {
        let route = format!(
            "/{repo}/git/refs/{ref}",
            repo = self.repo,
            ref = reference.ref_url()
        );
        crate::map_github_error(self.crab._delete(route, None::<&()>).await?)
            .await
            .map(drop)
    }

    /// Lists Git references that match the supplied sub-string.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let refs = octocrab
    ///     .repos("owner", "repo")
    ///     .list_matching_refs("heads/")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list_matching_refs(
        &self,
        reference: impl AsRef<str>,
    ) -> Result<Vec<models::repos::Ref>> {
        self.git().list_matching_refs(reference).await
    }

    /// Creates a new Git tag object in the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let tag = octocrab
    ///     .repos("owner", "repo")
    ///     .create_tag("v0.1.0", "Initial release", "commit_sha", "commit")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_tag(
        &self,
        tag: impl Into<String>,
        message: impl Into<String>,
        object: impl Into<String>,
        object_type: impl Into<String>,
    ) -> crate::api::git::CreateTagBuilder<'octo> {
        self.git().create_tag(tag, message, object, object_type)
    }

    /// Gets a Git commit object from the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let commit = octocrab
    ///     .repos("owner", "repo")
    ///     .get_commit("sha")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_commit(&self, commit_sha: impl Into<String>) -> Result<GitCommitObject> {
        self.git().get_commit(commit_sha).await
    }

    /// Gets a Git blob from the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let blob = octocrab
    ///     .repos("owner", "repo")
    ///     .get_blob("file_sha")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_blob(&self, file_sha: impl Into<String>) -> Result<models::git::GitBlob> {
        self.git().get_blob(file_sha).await
    }

    /// Creates a new Git blob in the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let blob = octocrab
    ///     .repos("owner", "repo")
    ///     .create_blob("Hello World")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_blob(
        &self,
        content: impl Into<String>,
    ) -> crate::api::git::CreateBlobBuilder<'octo> {
        self.git().create_blob(content)
    }

    /// Gets a Git tree object from the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let tree = octocrab
    ///     .repos("owner", "repo")
    ///     .get_tree("tree_sha")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_tree(&self, tree_sha: impl Into<String>) -> crate::api::git::GetTreeBuilder<'octo> {
        self.git().get_tree(tree_sha)
    }

    /// Creates a new Git tree object in the repository.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let tree = octocrab
    ///     .repos("owner", "repo")
    ///     .create_tree(vec![])
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_tree(
        &self,
        tree: Vec<models::git::CreateTreeEntry>,
    ) -> crate::api::git::CreateTreeBuilder<'octo> {
        self.git().create_tree(tree)
    }

    /// Get repository content.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    ///
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_content()
    ///     .path("path/to/file")
    ///     .r#ref("main")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_content(&self) -> GetContentBuilder<'_, '_> {
        GetContentBuilder::new(self)
    }

    /// Get repository readme.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/contents#get-a-repository-readme)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    ///
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .get_readme()
    ///     .path("path/to/file")
    ///     .r#ref("main")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_readme(&self) -> GetReadmeBuilder<'_, '_> {
        GetReadmeBuilder::new(self)
    }

    /// Creates a new file in the repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// use octocrab::models::repos::CommitAuthor;
    ///
    /// // Commit to add "crabs/ferris.txt"
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .create_file(
    ///         "crabs/ferris.txt",
    ///         "Created ferris.txt",
    ///         "Thought there’d never be a Rust Rap?\n"
    ///     )
    ///     .branch("master")
    ///     .commiter(CommitAuthor {
    ///         name: "Octocat".to_string(),
    ///         email: Some("octocat@github.com".to_string()),
    ///         date: None,
    ///     })
    ///     .author(CommitAuthor {
    ///         name: "Ferris".to_string(),
    ///         email: Some("ferris@rust-lang.org".to_string()),
    ///         date: None,
    ///     })
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_file(
        &self,
        path: impl Into<String>,
        message: impl Into<String>,
        content: impl AsRef<[u8]>,
    ) -> UpdateFileBuilder<'_, '_> {
        use base64::Engine;
        UpdateFileBuilder::new(
            self,
            path.into(),
            message.into(),
            base64::prelude::BASE64_STANDARD.encode(content),
            None,
        )
    }

    /// Update an existing file.
    ///
    /// - `path`: the path of the updated file.
    /// - `message`: the message of the commit used to update the file
    /// - `content`: the updated contents of the file (base64 encoding is done
    ///   automatically).
    /// - `sha`: the blob SHA of the file being updated. This can be obtained
    ///   using the [RepoHandler::get_content] function.
    ///
    /// [GitHub API documentation](https://docs.github.com/en/rest/repos/contents?apiVersion=2022-11-28#create-or-update-file-contents)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// # let blob_sha = "";
    /// use octocrab::models::repos::CommitAuthor;
    ///
    /// // Given the file blob for "crabs/ferris.txt", commit to update the file.
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .update_file(
    ///         "crabs/ferris.txt",
    ///         "Updated ferris.txt",
    ///         "But me and Ferris Crab: best friends to the end.\n",
    ///         blob_sha
    ///     )
    ///     .branch("master")
    ///     .commiter(CommitAuthor {
    ///         name: "Octocat".to_string(),
    ///         email: Some("octocat@github.com".to_string()),
    ///         date: None,
    ///     })
    ///     .author(CommitAuthor {
    ///         name: "Ferris".to_string(),
    ///         email: Some("ferris@rust-lang.org".to_string()),
    ///         date: None,
    ///     })
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update_file(
        &self,
        path: impl Into<String>,
        message: impl Into<String>,
        content: impl AsRef<[u8]>,
        sha: impl Into<String>,
    ) -> UpdateFileBuilder<'_, '_> {
        use base64::Engine;
        UpdateFileBuilder::new(
            self,
            path.into(),
            message.into(),
            base64::prelude::BASE64_STANDARD.encode(content),
            Some(sha.into()),
        )
    }

    /// Deletes a file in the repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// # let blob_sha = "";
    /// use octocrab::models::repos::CommitAuthor;
    ///
    /// // Commit to delete "crabs/ferris.txt"
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .delete_file(
    ///         "crabs/ferris.txt",
    ///         "Deleted ferris.txt",
    ///         blob_sha
    ///     )
    ///     .branch("master")
    ///     .commiter(CommitAuthor {
    ///         name: "Octocat".to_string(),
    ///         email: Some("octocat@github.com".to_string()),
    ///         date: None,
    ///     })
    ///     .author(CommitAuthor {
    ///         name: "Ferris".to_string(),
    ///         email: Some("ferris@rust-lang.org".to_string()),
    ///         date: None,
    ///     })
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete_file(
        &self,
        path: impl Into<String>,
        message: impl Into<String>,
        sha: impl Into<String>,
    ) -> DeleteFileBuilder<'_, '_> {
        DeleteFileBuilder::new(self, path.into(), message.into(), sha.into())
    }

    /// List tags from a repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let tags = octocrab::instance().repos("owner", "repo").list_tags().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_tags(&self) -> ListTagsBuilder<'_, '_> {
        ListTagsBuilder::new(self)
    }

    /// Handle tags on the repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let tags = octocrab.repos("owner", "repo").tags().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn tags(&self) -> RepoTagsHandler<'octo, '_> {
        RepoTagsHandler::new(self)
    }

    /// Handle tag protection on the repository.
    #[deprecated(
        note = "Tag protection is closing down in GitHub. Use repository rulesets instead."
    )]
    #[allow(deprecated)]
    pub fn tag_protection(&self) -> RepoTagProtectionHandler<'octo, '_> {
        RepoTagProtectionHandler::new(self)
    }

    /// Handle branches and branch protection on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let branch = octocrab.repos("owner", "repo").branches().get("main").await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn branches(&self) -> RepoBranchesHandler<'octo, '_> {
        RepoBranchesHandler::new(self)
    }

    /// Handle rulesets on the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/rules?apiVersion=2022-11-28)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let rulesets = octocrab.repos("owner", "repo").rulesets().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn rulesets(&self) -> RepoRulesetsHandler<'octo, '_> {
        RepoRulesetsHandler::new(self)
    }

    /// Get all active rules that apply to the specified branch.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/rules?apiVersion=2022-11-28#get-rules-for-a-branch)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let rules = octocrab
    ///     .repos("owner", "repo")
    ///     .rules_for_branch("main")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn rules_for_branch(
        &self,
        branch: impl Into<String>,
    ) -> ListRulesForBranchBuilder<'octo, '_> {
        self.rulesets().rules_for_branch(branch)
    }

    /// List branches from a repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let branches = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .list_branches()
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_branches(&self) -> ListBranchesBuilder<'_, '_> {
        ListBranchesBuilder::new(self)
    }

    /// List commits from a repository
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let commits = octocrab::instance().repos("owner", "repo").list_commits().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_commits(&self) -> ListCommitsBuilder<'_, '_> {
        ListCommitsBuilder::new(self)
    }

    /// List branches where the given commit is the HEAD commit.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/commits/commits?apiVersion=2022-11-28#list-branches-for-head-commit)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let branches = octocrab
    ///     .repos("owner", "repo")
    ///     .branches_where_head("commit_sha")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn branches_where_head(
        &self,
        commit_sha: impl AsRef<str>,
    ) -> Result<Vec<models::repos::Branch>> {
        let route = format!(
            "/{}/commits/{}/branches-where-head",
            self.repo,
            commit_sha.as_ref()
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Compare two commits on the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/commits/commits?apiVersion=2022-11-28#compare-two-commits)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let diff = octocrab
    ///     .repos("owner", "repo")
    ///     .compare_commits("base", "head")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn compare_commits(
        &self,
        base: impl Into<String>,
        head: impl Into<String>,
    ) -> RepoCompareCommitsBuilder<'octo, '_> {
        RepoCompareCommitsBuilder::new(self, format!("{}...{}", base.into(), head.into()))
    }

    /// Compare two commits or revisions using a basehead range (e.g. "base...head" or "base..head").
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/commits/commits?apiVersion=2022-11-28#compare-two-commits)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let diff = octocrab
    ///     .repos("owner", "repo")
    ///     .compare_commits_range("base...head")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn compare_commits_range(
        &self,
        basehead: impl Into<String>,
    ) -> RepoCompareCommitsBuilder<'octo, '_> {
        RepoCompareCommitsBuilder::new(self, basehead.into())
    }

    /// Sync a fork branch with the upstream repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/branches/branches?apiVersion=2022-11-28#sync-a-fork-branch-with-the-upstream-repository)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let merged = octocrab
    ///     .repos("owner", "repo")
    ///     .merge_upstream("main")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn merge_upstream(
        &self,
        branch: impl Into<String>,
    ) -> Result<models::repos::MergedUpstream> {
        let route = format!("/{}/merge-upstream", self.repo);
        let body = serde_json::json!({ "branch": branch.into() });
        self.crab.post(route, Some(&body)).await
    }

    /// List teams from a repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let teams = octocrab::instance().repos("owner", "repo").list_teams().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_teams(&self) -> ListTeamsBuilder<'_, '_> {
        ListTeamsBuilder::new(self)
    }

    /// List collaborators from a repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let collaborators = octocrab::instance().repos("owner", "repo").list_collaborators().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_collaborators(&self) -> ListCollaboratorsBuilder<'_, '_> {
        ListCollaboratorsBuilder::new(self)
    }

    /// Checks the repository permission and role of a collaborator.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let permission = octocrab::instance().repos("owner", "repo").get_contributor_permission("username").send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn get_contributor_permission(
        &self,
        username: impl Into<String>,
    ) -> GetCollaboratorPermissionBuilder<'_, '_> {
        GetCollaboratorPermissionBuilder::new(self, username)
    }

    /// Adds a user as a collaborator to the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/collaborators/collaborators?apiVersion=2022-11-28#add-a-repository-collaborator)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// use octocrab::params::teams::Permission;
    ///
    /// let invitation = octocrab
    ///     .repos("owner", "repo")
    ///     .add_collaborator("username")
    ///     .permission(Permission::Push)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add_collaborator(
        &self,
        username: impl Into<String>,
    ) -> AddCollaboratorBuilder<'octo, '_> {
        AddCollaboratorBuilder::new(self, username)
    }

    /// Removes a collaborator from the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/collaborators/collaborators?apiVersion=2022-11-28#remove-a-repository-collaborator)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab
    ///     .repos("owner", "repo")
    ///     .remove_collaborator("username")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn remove_collaborator(&self, username: impl AsRef<str>) -> Result<()> {
        let route = format!(
            "/{repo}/collaborators/{username}",
            repo = self.repo,
            username = username.as_ref(),
        );
        let response = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// List contributors from a repository.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let contributors = octocrab::instance().repos("owner", "repo").list_contributors().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_contributors(&self) -> ListContributorsBuilder<'_, '_> {
        ListContributorsBuilder::new(self)
    }

    /// List star_gazers from a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/activity/starring#list-stargazers)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let stargazers = octocrab::instance().repos("owner", "repo").list_stargazers().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_stargazers(&self) -> ListStarGazersBuilder<'_, '_> {
        ListStarGazersBuilder::new(self)
    }

    /// Gets the stargazer count for the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/starring?apiVersion=2022-11-28#get-stargazer-count)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let count = octocrab.repos("owner", "repo").stargazer_count().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn stargazer_count(&self) -> Result<models::activity::StargazerCount> {
        let route = format!("/{}/stargazers/count", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Gets the weekly star history for the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/starring?apiVersion=2022-11-28#get-repository-star-history)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let history = octocrab
    ///     .repos("owner", "repo")
    ///     .star_history()
    ///     .per_page(30)
    ///     .page(1u32)
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn star_history(&self) -> ListStarHistoryBuilder<'octo> {
        ListStarHistoryBuilder::with_route(self.crab, format!("/{}/stargazers/history", self.repo))
    }

    /// Gets the weekly star history for the repository (alias for [`Self::star_history`]).
    pub fn stargazers_history(&self) -> ListStarHistoryBuilder<'octo> {
        self.star_history()
    }

    /// Lists languages for the specified repository.
    /// The value shown for each language is the number of bytes of code written in that language.
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    ///
    /// // Get the languages used in the repository
    /// let languages = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .list_languages()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn list_languages(&self) -> Result<models::repos::Languages> {
        let route = format!("/{}/languages", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Creates a `ReleaseAssetsHandler` for the specified repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let asset = octocrab
    ///     .repos("owner", "repo")
    ///     .release_assets()
    ///     .get(1)
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn release_assets(&self) -> release_assets::ReleaseAssetsHandler<'_, '_> {
        release_assets::ReleaseAssetsHandler::new(self)
    }

    /// Creates a `ReleasesHandler` for the specified repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let releases = octocrab.repos("owner", "repo").releases().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn releases(&self) -> releases::ReleasesHandler<'_, '_> {
        releases::ReleasesHandler::new(self)
    }

    /// Create a status for a specified commit in the specified repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// use octocrab::models::StatusState;
    ///
    /// let status = octocrab
    ///     .repos("owner", "repo")
    ///     .create_status("commit_sha".to_string(), StatusState::Success)
    ///     .context("ci/test".to_string())
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_status(
        &self,
        sha: String,
        state: models::StatusState,
    ) -> CreateStatusBuilder<'_, '_> {
        CreateStatusBuilder::new(self, sha, state)
    }

    /// List statuses for a reference.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let statuses = octocrab
    ///     .repos("owner", "repo")
    ///     .list_statuses("commit_sha".to_string())
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_statuses(&self, sha: String) -> ListStatusesBuilder<'_, '_> {
        ListStatusesBuilder::new(self, sha)
    }

    /// List pull requests for a reference.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let pulls = octocrab
    ///     .repos("owner", "repo")
    ///     .list_pulls("commit_sha".to_string())
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_pulls(&self, sha: String) -> ListPullsBuilder<'_, '_> {
        ListPullsBuilder::new(self, sha)
    }

    /// List events on this repository.
    ///
    /// Takes an optional etag which allows for efficient polling. Here is a quick example to poll a
    /// repositories events.
    /// ```no_run
    /// # use std::convert::TryFrom;
    /// # use octocrab::{models::events::Event, etag::{Etagged,EntityTag}, Page};
    /// # async fn run() -> octocrab::Result<()> {
    /// let mut etag = None;
    /// loop {
    ///     let response: Etagged<Page<Event>> = octocrab::instance()
    ///         .repos("owner", "repo")
    ///         .events()
    ///         .etag(etag)
    ///         .send()
    ///         .await?;
    ///     if let Some(page) = response.value {
    ///         // do something with the page ...
    ///     } else {
    ///         println!("No new data received, trying again soon");
    ///     }
    ///     etag = response.etag;
    ///     // add a delay before the next iteration
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn events(&self) -> events::ListRepoEventsBuilder<'_, '_> {
        events::ListRepoEventsBuilder::new(self)
    }

    /// Handle webhooks on the repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let hooks = octocrab.repos("owner", "repo").hooks().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn hooks(&self) -> hooks::RepoHooksHandler<'octo, '_> {
        hooks::RepoHooksHandler::new(self)
    }

    /// Creates a new webhook for the specified repository.
    ///
    /// # Notes
    /// Only authorized users or apps can modify repository webhooks.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// use octocrab::models::hooks::{Hook, Config as HookConfig, ContentType as HookContentType};
    ///
    /// let config = HookConfig {
    ///   url: "https://example.com".to_string(),
    ///   content_type: Some(HookContentType::Json),
    ///   insecure_ssl: None,
    ///   secret: None
    /// };
    ///
    /// let hook = Hook {
    ///   name: "web".to_string(),
    ///   config,
    ///   ..Hook::default()
    /// };
    ///
    /// let hook = octocrab.repos("owner", "repo").create_hook(hook).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create_hook(
        &self,
        hook: crate::models::hooks::Hook,
    ) -> crate::Result<crate::models::hooks::Hook> {
        self.hooks().create(hook).await
    }

    /// Gets the combined status for the specified reference.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/commits/statuses#get-the-combined-status-for-a-specific-reference)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// use octocrab::params::repos::Reference;
    ///
    /// let master = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .combined_status_for_ref(&Reference::Branch("main".to_string()))
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn combined_status_for_ref(
        &self,
        reference: &params::repos::Reference,
    ) -> Result<models::CombinedStatus> {
        let route = format!(
            "/{repo}/commits/{reference}/status",
            repo = self.repo,
            reference = reference.ref_url(),
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Creates a new repository from repository if it is a template.
    /// ```no_run
    /// # use http::Response;
    ///  async fn run() -> octocrab::Result<octocrab::models::Repository> {
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .generate("rust")
    ///     .owner("new_owner")
    ///     .description("Description")
    ///     .include_all_branches(true)
    ///     .private(true)
    ///     .send()
    ///     .await
    /// # }
    /// ```
    pub fn generate(&self, name: &str) -> GenerateRepositoryBuilder<'_, '_> {
        GenerateRepositoryBuilder::new(self, name)
    }

    /// Retrieve the contents of a file in raw format
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let resp = octocrab
    ///     .repos("owner", "repo")
    ///     .raw_file("main", "README.md")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn raw_file(
        self,
        reference: impl Into<params::repos::Commitish>,
        path: impl AsRef<str>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let route = format!(
            "/{repo}/contents/{path}",
            repo = self.repo,
            path = path.as_ref(),
        );

        let uri = self
            .crab
            .parameterized_uri(route, Some(&[("ref", &reference.into().0)]))?;
        let request = Builder::new()
            .uri(uri)
            .method(http::Method::GET)
            .header(ACCEPT, "application/vnd.github.v3.raw");
        self.crab
            .execute(self.crab.build_request(request, None::<&()>)?)
            .await
    }

    /// Deletes this repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/repos#delete-a-repository)
    ///
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// octocrab::instance().repos("owner", "repo").delete().await
    /// # }
    /// ```
    pub async fn delete(self) -> Result<()> {
        let route = format!("/{}", self.repo);
        let uri = Uri::builder()
            .path_and_query(route)
            .build()
            .context(HttpSnafu)?;
        crate::map_github_error(self.crab._delete(uri, None::<&()>).await?)
            .await
            .map(drop)
    }

    /// Stream the repository contents as a .tar.gz
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/contents#download-a-repository-archive-tar)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let resp = octocrab
    ///     .repos("owner", "repo")
    ///     .download_tarball("main")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn download_tarball(
        &self,
        reference: impl Into<params::repos::Commitish>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let route = format!(
            "/{repo}/tarball/{reference}",
            repo = self.repo,
            reference = reference.into(),
        );
        let uri = Uri::builder()
            .path_and_query(route)
            .build()
            .context(HttpSnafu)?;
        self.crab
            .follow_location_to_data(self.crab._get(uri).await?)
            .await
    }

    /// Stream the repository contents as a .zip
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/contents#download-a-repository-archive-zip)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let resp = octocrab
    ///     .repos("owner", "repo")
    ///     .download_zipball("main")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn download_zipball(
        &self,
        reference: impl Into<params::repos::Commitish>,
    ) -> Result<http::Response<BoxBody<Bytes, crate::Error>>> {
        let route = format!(
            "/{repo}/zipball/{reference}",
            repo = self.repo,
            reference = reference.into(),
        );
        let uri = Uri::builder()
            .path_and_query(route)
            .build()
            .context(HttpSnafu)?;
        self.crab
            .follow_location_to_data(self.crab._get(uri).await?)
            .await
    }

    /// Check if a user is a repository collaborator
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let is_collab = octocrab
    ///     .repos("owner", "repo")
    ///     .is_collaborator("username")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn is_collaborator(&self, username: impl AsRef<str>) -> Result<bool> {
        let route = format!(
            "/{repo}/collaborators/{username}",
            repo = self.repo,
            username = username.as_ref(),
        );
        let uri = Uri::builder()
            .path_and_query(route)
            .build()
            .context(HttpSnafu)?;

        let response = self.crab._get(uri).await?;
        Ok(response.status().is_success())
    }

    /// Merges `head` into the `base` branch.
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    ///
    /// // Merges a feature branch into the master branch.
    /// octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .merge("feature", "master")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn merge(
        &self,
        head: impl Into<String>,
        base: impl Into<String>,
    ) -> MergeBranchBuilder<'octo, '_> {
        MergeBranchBuilder::new(self, head, base)
    }

    /// Handle activity on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let activity = octocrab.repos("owner", "repo").activity().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn activity(&self) -> RepoActivityHandler<'octo, '_> {
        RepoActivityHandler::new(self)
    }

    /// Creates a [`ListActivitiesBuilder`] to list activity on the repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let activities = octocrab.repos("owner", "repo").list_activities().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_activities(&self) -> ListActivitiesBuilder<'octo, '_> {
        ListActivitiesBuilder::new(self)
    }

    /// Handle autolinks on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let autolinks = octocrab.repos("owner", "repo").autolinks().list().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn autolinks(&self) -> RepoAutolinksHandler<'octo, '_> {
        RepoAutolinksHandler::new(self)
    }

    /// Handle commit comments on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let comments = octocrab.repos("owner", "repo").comments().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn comments(&self) -> RepoCommentsHandler<'octo, '_> {
        RepoCommentsHandler::new(self)
    }

    /// Handle deployments on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let deployments = octocrab.repos("owner", "repo").deployments().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn deployments(&self) -> RepoDeploymentsHandler<'octo, '_> {
        RepoDeploymentsHandler::new(self)
    }

    /// Handle environments and deployment protection rules on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let envs = octocrab.repos("owner", "repo").environments().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn environments(&self) -> RepoEnvironmentsHandler<'octo, '_> {
        RepoEnvironmentsHandler::new(self)
    }

    /// Handle dispatches on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab
    ///     .repos("owner", "repo")
    ///     .dispatches()
    ///     .create("my-event")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn dispatches(&self) -> RepoDispatchesHandler<'octo, '_> {
        RepoDispatchesHandler::new(self)
    }

    /// Creates a [`CreateDispatchBuilder`] to trigger a `repository_dispatch` webhook event.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab
    ///     .repos("owner", "repo")
    ///     .create_dispatch("my-event")
    ///     .send()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn create_dispatch(
        &self,
        event_type: impl Into<String>,
    ) -> CreateDispatchBuilder<'octo, '_> {
        CreateDispatchBuilder::new(self, event_type.into())
    }

    /// Handle invitations on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let invites = octocrab.repos("owner", "repo").invitations().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn invitations(&self) -> RepoInvitationsHandler<'octo, '_> {
        RepoInvitationsHandler::new(self)
    }

    /// Creates a [`ListRepoInvitationsBuilder`] to list open invitations for the repository.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let invites = octocrab.repos("owner", "repo").list_invitations().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_invitations(&self) -> ListRepoInvitationsBuilder<'octo, '_> {
        ListRepoInvitationsBuilder::new(self)
    }

    /// Handle deploy keys on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let keys = octocrab.repos("owner", "repo").keys().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn keys(&self) -> RepoKeysHandler<'octo, '_> {
        RepoKeysHandler::new(self)
    }

    /// Handle GitHub Pages on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let page = octocrab.repos("owner", "repo").pages().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn pages(&self) -> RepoPagesHandler<'octo, '_> {
        RepoPagesHandler::new(self)
    }

    /// Handle repository statistics
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let stats = octocrab.repos("owner", "repo").stats().contributors().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn stats(&self) -> RepoStatsHandler<'octo, '_> {
        RepoStatsHandler::new(self)
    }

    /// Handle traffic metrics on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let views = octocrab.repos("owner", "repo").traffic().views().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn traffic(&self) -> RepoTrafficHandler<'octo, '_> {
        RepoTrafficHandler::new(self)
    }

    /// Handle topics on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let topics = octocrab.repos("owner", "repo").topics().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn topics(&self) -> RepoTopicsHandler<'octo, '_> {
        RepoTopicsHandler::new(self)
    }

    /// Handle secrets on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let secrets = octocrab.repos("owner", "repo").secrets().get_secrets().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn secrets(&self) -> RepoSecretsHandler<'_> {
        RepoSecretsHandler::new(self)
    }

    /// Handle codespaces on the repository
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/codespaces?apiVersion=2022-11-28)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let codespaces = octocrab.repos("owner", "repo").codespaces().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn codespaces(&self) -> RepoCodespacesHandler<'octo> {
        RepoCodespacesHandler::new(self.crab, self.repo.clone())
    }

    /// Handle source imports for the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/migrations/source-imports?apiVersion=2022-11-28)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let import = octocrab.repos("owner", "repo").import().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn import(&self) -> RepoImportHandler<'octo> {
        RepoImportHandler::new(self.crab, self.repo.clone())
    }

    /// Handle source imports for the repository (alias for [`import`][RepoHandler::import]).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let import = octocrab.repos("owner", "repo").imports().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn imports(&self) -> RepoImportHandler<'octo> {
        self.import()
    }

    /// Handle Actions variables for the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/actions/variables?apiVersion=2022-11-28)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let vars = octocrab.repos("owner", "repo").variables().list().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn variables(&self) -> RepoVariablesHandler<'_> {
        RepoVariablesHandler::new(self)
    }

    /// Handle dependabot on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let alerts = octocrab.repos("owner", "repo").dependabot().get_alerts().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn dependabot(&self) -> RepoDependabotHandler<'octo> {
        RepoDependabotHandler::new(self.crab, self.repo.clone())
    }

    /// Handle secrets scanning alerts on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let alerts = octocrab.repos("owner", "repo").secrets_scanning().get_alerts().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn secrets_scanning(&self) -> RepoSecretScanningAlertsHandler<'_> {
        RepoSecretScanningAlertsHandler::new(self)
    }

    /// Handle secret scanning alerts on the repository (alias for [`secrets_scanning`][RepoHandler::secrets_scanning]).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let alerts = octocrab.repos("owner", "repo").secret_scanning().get_alerts().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn secret_scanning(&self) -> RepoSecretScanningAlertsHandler<'_> {
        self.secrets_scanning()
    }

    /// Handle dependency graph for the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let diff = octocrab.repos("owner", "repo").dependency_graph().compare("base...head").send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn dependency_graph(&self) -> RepoDependencyGraphHandler<'octo> {
        RepoDependencyGraphHandler::new(self.crab, self.repo.clone())
    }

    /// Returns a [`StackedPrsHandler`] to interact with GitHub's Stacked
    /// Pull Requests API for this repository.
    ///
    /// # Example
    /// ```no_run
    /// # async fn run() -> octocrab::Result<()> {
    /// let page = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .stacks()
    ///     .list()
    ///     .await?;
    /// # Ok(()) }
    /// ```
    ///
    /// See <https://docs.github.com/en/rest/pulls/stacks?apiVersion=2022-11-28>
    pub fn stacks(&self) -> StackedPrsHandler<'_> {
        StackedPrsHandler::new(self)
    }

    /// Handle SBOM report generation
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let sbom = octocrab.repos("owner", "repo").sbom().generate_report().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn sbom(&self) -> RepoSbomHandler<'octo> {
        RepoSbomHandler::new(self.crab, self.repo.clone())
    }

    /// Handle repository security advisories
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let advisories = octocrab.repos("owner", "repo").security_advisories().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn security_advisories(&self) -> RepoSecurityAdvisoriesHandler<'octo, '_> {
        RepoSecurityAdvisoriesHandler::new(self)
    }

    /// Handle vulnerability alerts for the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let enabled = octocrab.repos("owner", "repo").vulnerability_alerts().check().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn vulnerability_alerts(&self) -> RepoVulnerabilityAlertsHandler<'octo, '_> {
        RepoVulnerabilityAlertsHandler::new(self)
    }

    /// Handle automated security fixes (Dependabot security updates) for the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let fixes = octocrab.repos("owner", "repo").automated_security_fixes().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn automated_security_fixes(&self) -> RepoAutomatedSecurityFixesHandler<'octo, '_> {
        RepoAutomatedSecurityFixesHandler::new(self)
    }

    /// Handle private vulnerability reporting for the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let reporting = octocrab.repos("owner", "repo").private_vulnerability_reporting().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn private_vulnerability_reporting(
        &self,
    ) -> RepoPrivateVulnerabilityReportingHandler<'octo, '_> {
        RepoPrivateVulnerabilityReportingHandler::new(self)
    }

    /// Handle code scanning on the repository
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let alerts = octocrab.repos("owner", "repo").code_scanning().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn code_scanning(&self) -> RepoCodeScanningHandler<'octo, '_> {
        RepoCodeScanningHandler::new(self)
    }

    /// Handle Agents on the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/agents?apiVersion=2022-11-28)
    pub fn agents(&self) -> crate::api::agents::RepoAgentsHandler<'octo, '_> {
        crate::api::agents::RepoAgentsHandler::new(self)
    }

    /// Handle Copilot on the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/copilot?apiVersion=2022-11-28)
    pub fn copilot(&self) -> RepoCopilotHandler<'octo, '_> {
        RepoCopilotHandler::new(self)
    }

    /// Handle GitHub Actions on the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/actions?apiVersion=2022-11-28)
    pub fn actions(&self) -> RepoActionsHandler<'octo> {
        let (owner, repo) = match &self.repo {
            RepoRef::ByOwnerAndName(o, r) => (o.clone(), r.clone()),
            RepoRef::ById(id) => (String::new(), id.to_string()),
        };
        RepoActionsHandler::new(self.crab, owner, repo)
    }

    /// Handle code scanning on the repository (alias for [`code_scanning`][RepoHandler::code_scanning]).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let alerts = octocrab.repos("owner", "repo").code_scannings().list().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn code_scannings(&self) -> RepoCodeScanningHandler<'octo, '_> {
        self.code_scanning()
    }

    /// List CODEOWNERS syntax errors in the repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#list-codeowners-errors)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let errors = octocrab.repos("owner", "repo").codeowners_errors().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn codeowners_errors(&self) -> ListCodeownersErrorsBuilder<'octo, '_> {
        ListCodeownersErrorsBuilder::new(self)
    }

    /// Handle repository custom property values.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/custom-properties?apiVersion=2022-11-28)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let props = octocrab.repos("owner", "repo").custom_properties().get_values().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn custom_properties(&self) -> RepoCustomPropertiesHandler<'octo, '_> {
        RepoCustomPropertiesHandler::new(self)
    }

    /// Transfer a repository to a new owner.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#transfer-a-repository)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let repo = octocrab.repos("owner", "repo").transfer("new_owner").send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn transfer(&self, new_owner: impl Into<String>) -> TransferRepoBuilder<'octo, '_> {
        TransferRepoBuilder::new(self, new_owner.into())
    }

    /// Creates a new Git commit object.
    ///
    /// Note: This method is also available via [`RepoHandler::git`].
    /// See <https://docs.github.com/en/rest/git/commits?apiVersion=2022-11-28#create-a-commit>
    /// ```no_run
    /// # use octocrab::models::commits::GitCommitObject;
    /// use octocrab::models::repos::CommitAuthor;
    ///  async fn run() -> octocrab::Result<(GitCommitObject)> {
    ///
    /// let git_commit_object = octocrab::instance()
    ///     .repos("owner", "repo")
    ///     .create_git_commit_object("message", "tree")
    ///     .signature("signature")
    ///     .author(CommitAuthor{
    ///             name: "name".to_owned(),
    ///             email: Some("email".to_owned()),
    ///             date: None
    ///         })
    ///     .send()
    ///     .await;
    /// #   git_commit_object
    /// # }
    /// ```
    pub fn create_git_commit_object(
        &self,
        message: impl Into<String>,
        tree: impl Into<String>,
    ) -> CreateGitCommitObjectBuilder<'octo> {
        self.git().create_commit(message, tree)
    }

    /// ### Get interaction restrictions for a repository
    ///
    /// Shows which type of GitHub user can interact with this repository and when the restriction expires. If there is no restrictions, you will see an empty response.
    ///
    /// Fine-grained access tokens for "Get interaction restrictions for a repository"
    ///
    /// This endpoint works with the following fine-grained token types:
    ///
    /// - GitHub App user access tokens
    /// - GitHub App installation access tokens
    /// - Fine-grained personal access tokens
    ///
    /// The fine-grained token must have the following permission set:
    ///
    /// - "Administration" repository permissions (read)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let limits = octocrab.repos("owner", "repo").get_interaction_restrictions().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_interaction_restrictions(&self) -> Result<InteractionLimit> {
        if let RepoRef::ById(_) = &self.repo {
            return Err(crate::Error::Other {
                source: "This endpoint does not support repositories by id, please use `repos` (not `repos_by_id`)"
                    .into(),
                backtrace: snafu::Backtrace::capture(),
            }
            );
        }
        let route = format!("/{}/interaction-limits", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// ### Set interaction restrictions for a repository
    ///
    /// Temporarily restricts interactions to a certain type of GitHub user within the given repository. You must have owner or admin access to set these restrictions. If an interaction limit is set for the user or organization that owns this repository, you will receive a `409 Conflict` response and will not be able to use this endpoint to change the interaction limit for a single repository.
    ///
    /// Fine-grained access tokens for "Set interaction restrictions for a repository"
    ///
    /// This endpoint works with the following fine-grained token types:
    ///
    /// - GitHub App user access tokens
    /// - GitHub App installation access tokens
    /// - Fine-grained personal access tokens
    ///
    /// The fine-grained token must have the following permission set:
    ///
    /// - "Administration" repository permissions (write)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// use octocrab::models::interaction_limits::{InteractionLimitExpiry, InteractionLimitType};
    ///
    /// let limits = octocrab
    ///     .repos("owner", "repo")
    ///     .set_interaction_restrictions(
    ///         InteractionLimitType::ExistingUsers,
    ///         InteractionLimitExpiry::OneDay,
    ///     )
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn set_interaction_restrictions(
        &self,
        limit_type: InteractionLimitType,
        expiry: InteractionLimitExpiry,
    ) -> crate::Result<InteractionLimit> {
        if let RepoRef::ById(_) = &self.repo {
            return Err(crate::Error::Other {
                source: "This endpoint does not support repositories by id, please use `repos` (not `repos_by_id`)"
                    .into(),
                backtrace: snafu::Backtrace::capture(),
            }
            );
        }
        let route = format!("/{}/interaction-limits", self.repo);
        let body = serde_json::json!({
            "limit": limit_type,
            "expiry": expiry,
        });
        self.crab.put(route, Some(&body)).await
    }

    /// ### Remove interaction restrictions for a repository
    ///
    /// Removes all interaction restrictions from the given repository. You must have owner or admin access to remove restrictions. If the interaction limit is set for the user or organization that owns this repository, you will receive a `409 Conflict` response and will not be able to use this endpoint to change the interaction limit for a single repository.
    ///
    /// Fine-grained access tokens for "Remove interaction restrictions for an organization"
    ///
    /// This endpoint works with the following fine-grained token types:
    ///
    /// - GitHub App user access tokens
    /// - GitHub App installation access tokens
    /// - Fine-grained personal access tokens
    ///
    /// The fine-grained token must have the following permission set:
    ///
    /// - "Administration" organization permissions (write)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab.repos("owner", "repo").remove_interaction_restrictions().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn remove_interaction_restrictions(&self) -> crate::Result<()> {
        if let RepoRef::ById(_) = &self.repo {
            return Err(crate::Error::Other {
                source: "This endpoint does not support repositories by id, please use `repos` (not `repos_by_id`)"
                    .into(),
                backtrace: snafu::Backtrace::capture(),
            }
            );
        }
        let route = format!("/{}/interaction-limits", self.repo);
        let response = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// Lists the people watching the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/watching?apiVersion=2022-11-28#list-watchers)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let watchers = octocrab.repos("owner", "repo").list_watchers().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn list_watchers(&self) -> ListWatchersBuilder<'octo> {
        ListWatchersBuilder::new(self.crab, format!("/{}/subscribers", self.repo))
    }

    /// Manage subscription for the repository.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/watching?apiVersion=2022-11-28#get-a-repository-subscription)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let sub = octocrab.repos("owner", "repo").subscription().get().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn subscription(&self) -> RepoSubscriptionHandler<'octo> {
        RepoSubscriptionHandler::new(self.crab, format!("/{}/subscription", self.repo))
    }

    /// List public events for a network of repositories.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/events?apiVersion=2022-11-28#list-public-events-for-a-network-of-repositories)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let events = octocrab.repos("owner", "repo").network_events().send().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn network_events(&self) -> crate::api::events::EventsBuilder<'octo> {
        let route = match &self.repo {
            RepoRef::ByOwnerAndName(owner, name) => format!("/networks/{}/{}/events", owner, name),
            RepoRef::ById(id) => format!("/networks/{}/events", id),
        };
        crate::api::events::EventsBuilder::with_route(self.crab, route)
    }

    /// Checks whether the repository is starred by the authenticated user.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/starring?apiVersion=2022-11-28#check-if-a-repository-is-starred-by-the-authenticated-user)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// let starred = octocrab.repos("owner", "repo").is_starred().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn is_starred(&self) -> Result<bool> {
        let route = match &self.repo {
            RepoRef::ByOwnerAndName(owner, name) => format!("/user/starred/{}/{}", owner, name),
            RepoRef::ById(id) => format!("/user/starred/{}", id),
        };
        let response = self.crab._get(route).await?;
        match response.status() {
            http::StatusCode::NO_CONTENT => Ok(true),
            http::StatusCode::NOT_FOUND => Ok(false),
            _ => Err(crate::map_github_error(response).await.unwrap_err()),
        }
    }

    /// Stars the repository for the authenticated user.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/starring?apiVersion=2022-11-28#star-a-repository-for-the-authenticated-user)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab.repos("owner", "repo").star().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn star(&self) -> Result<()> {
        let route = match &self.repo {
            RepoRef::ByOwnerAndName(owner, name) => format!("/user/starred/{}/{}", owner, name),
            RepoRef::ById(id) => format!("/user/starred/{}", id),
        };
        let response = self.crab._put(route, None::<&()>).await?;
        if !response.status().is_success() {
            return Err(crate::map_github_error(response).await.unwrap_err());
        }
        Ok(())
    }

    /// Unstars the repository for the authenticated user.
    ///
    /// [See the GitHub API documentation](https://docs.github.com/en/rest/activity/starring?apiVersion=2022-11-28#unstar-a-repository-for-the-authenticated-user)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # async fn run(octocrab: &octocrab::Octocrab) -> octocrab::Result<()> {
    /// octocrab.repos("owner", "repo").unstar().await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn unstar(&self) -> Result<()> {
        let route = match &self.repo {
            RepoRef::ByOwnerAndName(owner, name) => format!("/user/starred/{}/{}", owner, name),
            RepoRef::ById(id) => format!("/user/starred/{}", id),
        };
        let response = self.crab._delete(route, None::<&()>).await?;
        if !response.status().is_success() {
            return Err(crate::map_github_error(response).await.unwrap_err());
        }
        Ok(())
    }

    /// Attestations operations for this repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/attestations?apiVersion=2022-11-28)
    pub fn attestations(&self) -> RepoAttestationsHandler<'octo, '_> {
        RepoAttestationsHandler::new(self)
    }

    /// List issue types for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#list-issue-types-for-a-repository)
    pub async fn issue_types(&self) -> Result<Vec<models::repos::IssueType>> {
        let route = format!("/{}/issue-types", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// List planning statuses for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/repos/planning-statuses#list-planning-statuses-for-a-repository)
    pub async fn planning_statuses(&self) -> Result<Vec<models::repos::PlanningStatus>> {
        let route = format!("/{}/planning-statuses", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Update a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#update-a-repository)
    pub fn update(&self) -> UpdateRepoBuilder<'octo, '_> {
        UpdateRepoBuilder::new(self)
    }

    /// Get the object hash algorithm of a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#get-the-object-hash-algorithm-of-a-repository)
    pub async fn hash_algorithm(&self) -> Result<models::repos::RepoHashAlgorithm> {
        let route = format!("/{}/hash-algorithm", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Check if immutable releases are enabled for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#check-if-immutable-releases-are-enabled-for-a-repository)
    pub async fn immutable_releases(&self) -> Result<models::repos::ImmutableReleasesStatus> {
        let route = format!("/{}/immutable-releases", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Enable immutable releases for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#enable-immutable-releases)
    pub async fn enable_immutable_releases(&self) -> Result<()> {
        let route = format!("/{}/immutable-releases", self.repo);
        let response = self.crab._put(route, None::<&()>).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// Disable immutable releases for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/repos/repos?apiVersion=2022-11-28#disable-immutable-releases)
    pub async fn disable_immutable_releases(&self) -> Result<()> {
        let route = format!("/{}/immutable-releases", self.repo);
        let response = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// Get pull request creation cap for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/interactions/repo-restrictions?apiVersion=2022-11-28#get-pull-request-creation-cap-for-a-repository)
    pub async fn pull_request_creation_cap(
        &self,
    ) -> Result<models::interaction_limits::PullRequestCreationCap> {
        let route = format!("/{}/interaction-limits/pulls/creation-cap", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Update pull request creation cap for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/interactions/repo-restrictions?apiVersion=2022-11-28#update-pull-request-creation-cap-for-a-repository)
    pub async fn update_pull_request_creation_cap(
        &self,
        cap: &models::interaction_limits::PullRequestCreationCap,
    ) -> Result<models::interaction_limits::PullRequestCreationCap> {
        let route = format!("/{}/interaction-limits/pulls/creation-cap", self.repo);
        self.crab.patch(route, Some(cap)).await
    }

    /// Get pull request creation cap bypass list for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/interactions/repo-restrictions?apiVersion=2022-11-28#get-pull-request-creation-cap-bypass-list-for-a-repository)
    pub async fn pull_request_creation_cap_bypass_list(&self) -> Result<Vec<models::Author>> {
        let route = format!("/{}/interaction-limits/pulls/bypass-list", self.repo);
        self.crab.get(route, None::<&()>).await
    }

    /// Add users to the pull request creation cap bypass list for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/interactions/repo-restrictions?apiVersion=2022-11-28#add-users-to-the-pull-request-creation-cap-bypass-list-for-a-repository)
    pub async fn add_users_to_pull_request_creation_cap_bypass_list(
        &self,
        users: &[impl AsRef<str>],
    ) -> Result<()> {
        let route = format!("/{}/interaction-limits/pulls/bypass-list", self.repo);
        let user_list: Vec<&str> = users.iter().map(|u| u.as_ref()).collect();
        let body = serde_json::json!({ "users": user_list });
        let response = self.crab._put(route, Some(&body)).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// Remove users from the pull request creation cap bypass list for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/interactions/repo-restrictions?apiVersion=2022-11-28#remove-users-from-the-pull-request-creation-cap-bypass-list-for-a-repository)
    pub async fn remove_users_from_pull_request_creation_cap_bypass_list(
        &self,
        users: &[impl AsRef<str>],
    ) -> Result<()> {
        let route = format!("/{}/interaction-limits/pulls/bypass-list", self.repo);
        let user_list: Vec<&str> = users.iter().map(|u| u.as_ref()).collect();
        let body = serde_json::json!({ "users": user_list });
        let response = self.crab._delete(route, Some(&body)).await?;
        crate::map_github_error(response).await.map(drop)
    }

    /// Get the code security configuration associated with a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/en/rest/code-security/configurations?apiVersion=2022-11-28#get-the-code-security-configuration-associated-with-a-repository)
    pub async fn code_security_configuration(
        &self,
    ) -> Result<models::code_security::RepoCodeSecurityConfiguration> {
        let route = format!("/{}/code-security-configuration", self.repo);
        self.crab.get(route, None::<&()>).await
    }
}

/// Builder for updating a repository.
#[derive(serde::Serialize)]
pub struct UpdateRepoBuilder<'octo, 'b> {
    #[serde(skip)]
    handler: &'b RepoHandler<'octo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    homepage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    visibility: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_issues: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_projects: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_wiki: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    is_template: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_forking: Option<bool>,
}

impl<'octo, 'b> UpdateRepoBuilder<'octo, 'b> {
    pub(crate) fn new(handler: &'b RepoHandler<'octo>) -> Self {
        Self {
            handler,
            name: None,
            description: None,
            homepage: None,
            private: None,
            visibility: None,
            has_issues: None,
            has_projects: None,
            has_wiki: None,
            is_template: None,
            default_branch: None,
            archived: None,
            allow_forking: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn homepage(mut self, homepage: impl Into<String>) -> Self {
        self.homepage = Some(homepage.into());
        self
    }

    pub fn private(mut self, private: bool) -> Self {
        self.private = Some(private);
        self
    }

    pub fn visibility(mut self, visibility: impl Into<String>) -> Self {
        self.visibility = Some(visibility.into());
        self
    }

    pub fn has_issues(mut self, has_issues: bool) -> Self {
        self.has_issues = Some(has_issues);
        self
    }

    pub fn has_projects(mut self, has_projects: bool) -> Self {
        self.has_projects = Some(has_projects);
        self
    }

    pub fn has_wiki(mut self, has_wiki: bool) -> Self {
        self.has_wiki = Some(has_wiki);
        self
    }

    pub fn is_template(mut self, is_template: bool) -> Self {
        self.is_template = Some(is_template);
        self
    }

    pub fn default_branch(mut self, default_branch: impl Into<String>) -> Self {
        self.default_branch = Some(default_branch.into());
        self
    }

    pub fn archived(mut self, archived: bool) -> Self {
        self.archived = Some(archived);
        self
    }

    pub fn allow_forking(mut self, allow_forking: bool) -> Self {
        self.allow_forking = Some(allow_forking);
        self
    }

    pub async fn send(self) -> Result<models::Repository> {
        let route = format!("/{}", self.handler.repo);
        self.handler.crab.patch(route, Some(&self)).await
    }
}

/// Handler for repository Copilot API.
pub struct RepoCopilotHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoCopilotHandler<'octo, 'b> {
    pub(crate) fn new(handler: &'b RepoHandler<'octo>) -> Self {
        Self { handler }
    }

    /// Get Copilot cloud agent configuration for a repository.
    pub async fn get_cloud_agent_configuration(
        &self,
    ) -> Result<crate::models::CopilotCloudAgentConfiguration> {
        let route = format!("/{}/copilot/cloud-agent/configuration", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Get Copilot code review settings for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/copilot/copilot-code-review#get-copilot-code-review-settings-for-a-repository)
    pub async fn get_code_review_settings(
        &self,
    ) -> Result<crate::models::RepoCopilotCodeReviewSettings> {
        let route = format!("/{}/copilot/code-review/settings", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Update Copilot code review settings for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/copilot/copilot-code-review#update-copilot-code-review-settings-for-a-repository)
    pub async fn update_code_review_settings(
        &self,
        body: &impl serde::Serialize,
    ) -> Result<crate::models::RepoCopilotCodeReviewSettings> {
        let route = format!("/{}/copilot/code-review/settings", self.handler.repo);
        self.handler.crab.patch(route, Some(body)).await
    }
}
