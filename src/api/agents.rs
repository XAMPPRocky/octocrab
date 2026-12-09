use serde::Serialize;

use crate::models::agents::{
    AgentAutomation, AgentAutomationRevision, AgentAutomationRevisionsResponse, AgentAutomationTag,
    AgentAutomationTagMembership, AgentAutomationTagsResponse, AgentAutomationsResponse,
    AgentAvailableTool, AgentAvailableToolsResponse, AgentAvailableTrigger,
    AgentMergeConfiguration, AgentPublicKey, AgentRepositoriesResponse, AgentSecret,
    AgentSecretsResponse, AgentTask, AgentTasksResponse, AgentVariable, AgentVariablesResponse,
};
use crate::{Octocrab, Result};

/// A client to GitHub's Agents API.
///
/// Created with [`Octocrab::agents`].
pub struct AgentsHandler<'octo> {
    crab: &'octo Octocrab,
}

impl<'octo> AgentsHandler<'octo> {
    pub(crate) fn new(crab: &'octo Octocrab) -> Self {
        Self { crab }
    }

    /// Access agent automations API.
    pub fn automations(&self) -> AgentAutomationsHandler<'octo> {
        AgentAutomationsHandler { crab: self.crab }
    }

    /// Access agent tasks API.
    pub fn tasks(&self) -> AgentTasksHandler<'octo> {
        AgentTasksHandler { crab: self.crab }
    }
}

/// Handler for agent automations.
pub struct AgentAutomationsHandler<'octo> {
    crab: &'octo Octocrab,
}

impl<'octo> AgentAutomationsHandler<'octo> {
    /// List automations for user.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-automations-for-user)
    pub async fn list(&self) -> Result<Vec<AgentAutomation>> {
        self.crab.get("/agents/automations", None::<&()>).await
    }

    /// List available automation tools.
    pub async fn get_available_tools(&self) -> Result<Vec<AgentAvailableTool>> {
        let resp: AgentAvailableToolsResponse = self
            .crab
            .get("/agents/automations/available-tools", None::<&()>)
            .await?;
        Ok(resp.into())
    }

    /// List available automation triggers.
    pub async fn get_available_triggers(&self) -> Result<Vec<AgentAvailableTrigger>> {
        self.crab
            .get("/agents/automations/available-triggers", None::<&()>)
            .await
    }

    /// Get an automation by ID.
    pub async fn get(&self, automation_id: impl AsRef<str>) -> Result<AgentAutomation> {
        let route = format!("/agents/automations/{}", automation_id.as_ref());
        self.crab.get(route, None::<&()>).await
    }

    /// List tasks for an automation.
    pub async fn list_tasks(&self, automation_id: impl AsRef<str>) -> Result<AgentTasksResponse> {
        let route = format!("/agents/automations/{}/tasks", automation_id.as_ref());
        self.crab.get(route, None::<&()>).await
    }
}

/// Handler for agent tasks.
pub struct AgentTasksHandler<'octo> {
    crab: &'octo Octocrab,
}

impl<'octo> AgentTasksHandler<'octo> {
    /// List agent tasks.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-tasks/agent-tasks#list-tasks)
    pub async fn list(&self) -> Result<AgentTasksResponse> {
        self.crab.get("/agents/tasks", None::<&()>).await
    }

    /// Get a task by ID.
    pub async fn get(&self, task_id: impl AsRef<str>) -> Result<AgentTask> {
        let route = format!("/agents/tasks/{}", task_id.as_ref());
        self.crab.get(route, None::<&()>).await
    }
}

// --------------------------- Repository Agents Handlers ---------------------------

use crate::api::repos::RepoHandler;

/// Handler for repository-scoped agent operations.
pub struct RepoAgentsHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentsHandler<'octo, 'b> {
    pub(crate) fn new(handler: &'b RepoHandler<'octo>) -> Self {
        Self { handler }
    }

    pub fn automations(&self) -> RepoAgentAutomationsHandler<'octo, 'b> {
        RepoAgentAutomationsHandler {
            handler: self.handler,
        }
    }

    /// Access repository agent automation tags API.
    pub fn automation_tags(&self) -> RepoAgentAutomationTagsHandler<'octo, 'b> {
        RepoAgentAutomationTagsHandler {
            handler: self.handler,
        }
    }

    pub fn tasks(&self) -> RepoAgentTasksHandler<'octo, 'b> {
        RepoAgentTasksHandler {
            handler: self.handler,
        }
    }

    pub fn agent_merge(&self, pull_number: u64) -> AgentMergeHandler<'octo, 'b> {
        AgentMergeHandler::new(self.handler, pull_number)
    }

    pub fn secrets(&self) -> RepoAgentSecretsHandler<'octo, 'b> {
        RepoAgentSecretsHandler {
            handler: self.handler,
        }
    }

    pub fn variables(&self) -> RepoAgentVariablesHandler<'octo, 'b> {
        RepoAgentVariablesHandler {
            handler: self.handler,
        }
    }
}

pub struct RepoAgentAutomationsHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentAutomationsHandler<'octo, 'b> {
    /// List automations for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-automations-for-a-repository)
    pub async fn list(&self) -> Result<AgentAutomationsResponse> {
        let route = format!("/agents/{}/automations", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Create an automation for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#create-an-automation-for-a-repository)
    pub async fn create(&self, body: &impl Serialize) -> Result<AgentAutomation> {
        let route = format!("/agents/{}/automations", self.handler.repo);
        self.handler.crab.post(route, Some(body)).await
    }

    /// List available automation tools for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-available-automation-tools-for-a-repository)
    pub async fn get_available_tools(&self) -> Result<AgentAvailableToolsResponse> {
        let route = format!("/agents/{}/automations/available-tools", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// List available automation triggers for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-available-automation-triggers-for-a-repository)
    pub async fn get_available_triggers(&self) -> Result<Vec<AgentAvailableTrigger>> {
        let route = format!(
            "/agents/{}/automations/available-triggers",
            self.handler.repo
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Get an automation for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#get-an-automation)
    pub async fn get(&self, automation_id: impl AsRef<str>) -> Result<AgentAutomation> {
        let route = format!(
            "/agents/{}/automations/{}",
            self.handler.repo,
            automation_id.as_ref()
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Edit an automation for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#update-an-automation)
    pub async fn update(
        &self,
        automation_id: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<AgentAutomation> {
        let route = format!(
            "/agents/{}/automations/{}",
            self.handler.repo,
            automation_id.as_ref()
        );
        self.handler.crab.patch(route, Some(body)).await
    }

    /// Delete an automation for a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#delete-an-automation)
    pub async fn delete(&self, automation_id: impl AsRef<str>) -> Result<()> {
        let route = format!(
            "/agents/{}/automations/{}",
            self.handler.repo,
            automation_id.as_ref()
        );
        let res = self.handler.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// List tasks for an automation in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-tasks-for-an-automation-in-a-repository)
    pub async fn list_tasks(&self, automation_id: impl AsRef<str>) -> Result<AgentTasksResponse> {
        let route = format!(
            "/agents/{}/automations/{}/tasks",
            self.handler.repo,
            automation_id.as_ref()
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Run an automation.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#run-an-automation)
    pub async fn run_task(
        &self,
        automation_id: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<AgentTask> {
        let route = format!(
            "/agents/{}/automations/{}/tasks",
            self.handler.repo,
            automation_id.as_ref()
        );
        self.handler.crab.post(route, Some(body)).await
    }

    /// List revisions for an automation.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-revisions-for-an-automation)
    pub fn list_revisions(
        &self,
        automation_id: impl Into<String>,
    ) -> ListAutomationRevisionsBuilder<'octo, 'b> {
        ListAutomationRevisionsBuilder {
            handler: self.handler,
            automation_id: automation_id.into(),
            cursor: None,
            per_page: None,
        }
    }

    /// Get an automation revision.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#get-an-automation-revision)
    pub async fn get_revision(
        &self,
        automation_id: impl AsRef<str>,
        revision_id: impl AsRef<str>,
    ) -> Result<AgentAutomationRevision> {
        let route = format!(
            "/agents/{}/automations/{}/revisions/{}",
            self.handler.repo,
            automation_id.as_ref(),
            revision_id.as_ref()
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Attach an automation tag.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#attach-an-automation-tag)
    pub async fn attach_tag(
        &self,
        automation_id: impl AsRef<str>,
        tag_id: impl AsRef<str>,
        expected_tag_membership_version: impl AsRef<str>,
    ) -> Result<AgentAutomationTagMembership> {
        let route = format!(
            "/agents/{}/automations/{}/tags/{}",
            self.handler.repo,
            automation_id.as_ref(),
            tag_id.as_ref()
        );
        let body = serde_json::json!({
            "expected_tag_membership_version": expected_tag_membership_version.as_ref(),
        });
        self.handler.crab.put(route, Some(&body)).await
    }

    /// Detach an automation tag.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#detach-an-automation-tag)
    pub async fn detach_tag(
        &self,
        automation_id: impl AsRef<str>,
        tag_id: impl AsRef<str>,
        expected_tag_membership_version: impl AsRef<str>,
    ) -> Result<AgentAutomationTagMembership> {
        let route = format!(
            "/agents/{}/automations/{}/tags/{}",
            self.handler.repo,
            automation_id.as_ref(),
            tag_id.as_ref()
        );
        let uri = self.handler.crab.parameterized_uri(
            route,
            Some(&[(
                "expected_tag_membership_version",
                expected_tag_membership_version.as_ref(),
            )]),
        )?;
        let res = self.handler.crab._delete(uri, None::<&()>).await?;
        <AgentAutomationTagMembership as crate::FromResponse>::from_response(
            crate::map_github_error(res).await?,
        )
        .await
    }
}

/// Builder for listing revisions of a repository agent automation.
#[derive(Serialize)]
pub struct ListAutomationRevisionsBuilder<'octo, 'b> {
    #[serde(skip)]
    handler: &'b RepoHandler<'octo>,
    #[serde(skip)]
    automation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    per_page: Option<u8>,
}

impl<'octo, 'b> ListAutomationRevisionsBuilder<'octo, 'b> {
    /// Cursor for pagination.
    pub fn cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    /// Results per page.
    pub fn per_page(mut self, per_page: impl Into<u8>) -> Self {
        self.per_page = Some(per_page.into());
        self
    }

    /// Sends the request and returns the automation revisions.
    pub async fn send(self) -> Result<AgentAutomationRevisionsResponse> {
        let route = format!(
            "/agents/{}/automations/{}/revisions",
            self.handler.repo, self.automation_id
        );
        self.handler.crab.get(route, Some(&self)).await
    }
}

/// Handler for repository agent automation tags.
pub struct RepoAgentAutomationTagsHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentAutomationTagsHandler<'octo, 'b> {
    /// List automation tags in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#list-automation-tags-in-a-repository)
    pub fn list(&self) -> ListRepoAgentAutomationTagsBuilder<'octo, 'b> {
        ListRepoAgentAutomationTagsBuilder {
            handler: self.handler,
            page: None,
            per_page: None,
        }
    }

    /// Create an automation tag in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#create-an-automation-tag-in-a-repository)
    pub async fn create(&self, body: &impl Serialize) -> Result<AgentAutomationTag> {
        let route = format!("/agents/{}/automation-tags", self.handler.repo);
        self.handler.crab.post(route, Some(body)).await
    }

    /// Get an automation tag in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#get-an-automation-tag-in-a-repository)
    pub async fn get(&self, tag_id: impl AsRef<str>) -> Result<AgentAutomationTag> {
        let route = format!(
            "/agents/{}/automation-tags/{}",
            self.handler.repo,
            tag_id.as_ref()
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Update an automation tag in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#update-an-automation-tag-in-a-repository)
    pub async fn update(
        &self,
        tag_id: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<AgentAutomationTag> {
        let route = format!(
            "/agents/{}/automation-tags/{}",
            self.handler.repo,
            tag_id.as_ref()
        );
        self.handler.crab.patch(route, Some(body)).await
    }

    /// Delete an automation tag in a repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-automations/agent-automations#delete-an-automation-tag-in-a-repository)
    pub async fn delete(
        &self,
        tag_id: impl AsRef<str>,
        expected_tag_version: impl AsRef<str>,
    ) -> Result<()> {
        let route = format!(
            "/agents/{}/automation-tags/{}",
            self.handler.repo,
            tag_id.as_ref()
        );
        let uri = self.handler.crab.parameterized_uri(
            route,
            Some(&[("expected_tag_version", expected_tag_version.as_ref())]),
        )?;
        let res = self.handler.crab._delete(uri, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}

/// Builder for listing repository agent automation tags.
#[derive(Serialize)]
pub struct ListRepoAgentAutomationTagsBuilder<'octo, 'b> {
    #[serde(skip)]
    handler: &'b RepoHandler<'octo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    per_page: Option<u8>,
}

impl<'octo, 'b> ListRepoAgentAutomationTagsBuilder<'octo, 'b> {
    /// Page number of the results to fetch.
    pub fn page(mut self, page: impl Into<u32>) -> Self {
        self.page = Some(page.into());
        self
    }

    /// Results per page.
    pub fn per_page(mut self, per_page: impl Into<u8>) -> Self {
        self.per_page = Some(per_page.into());
        self
    }

    /// Sends the request and returns the automation tags.
    pub async fn send(self) -> Result<AgentAutomationTagsResponse> {
        let route = format!("/agents/{}/automation-tags", self.handler.repo);
        self.handler.crab.get(route, Some(&self)).await
    }
}

/// Handler for pull request Agent Merge operations.
pub struct AgentMergeHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
    pull_number: u64,
}

impl<'octo, 'b> AgentMergeHandler<'octo, 'b> {
    pub(crate) fn new(handler: &'b RepoHandler<'octo>, pull_number: u64) -> Self {
        Self {
            handler,
            pull_number,
        }
    }

    /// Get Agent Merge configuration for a pull request.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/pulls/agent-merge#get-agent-merge-configuration-for-a-pull-request)
    pub async fn get(&self) -> Result<AgentMergeConfiguration> {
        let route = format!(
            "/agents/{}/pulls/{}/agent-merge",
            self.handler.repo, self.pull_number
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Update Agent Merge configuration for a pull request.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/pulls/agent-merge#update-agent-merge-configuration-for-a-pull-request)
    pub async fn update(&self, body: &impl Serialize) -> Result<AgentMergeConfiguration> {
        let route = format!(
            "/agents/{}/pulls/{}/agent-merge",
            self.handler.repo, self.pull_number
        );
        self.handler.crab.put(route, Some(body)).await
    }

    /// Disable Agent Merge for a pull request.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/pulls/agent-merge#disable-agent-merge-for-a-pull-request)
    pub async fn disable(&self) -> Result<()> {
        let route = format!(
            "/agents/{}/pulls/{}/agent-merge",
            self.handler.repo, self.pull_number
        );
        let res = self.handler.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}

pub struct RepoAgentTasksHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentTasksHandler<'octo, 'b> {
    /// List tasks for repository.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-tasks/agent-tasks#list-tasks-for-repository)
    pub async fn list(&self) -> Result<AgentTasksResponse> {
        let route = format!("/agents/{}/tasks", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Start a task.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-tasks/agent-tasks#start-a-task)
    pub async fn start(&self, body: &impl Serialize) -> Result<AgentTask> {
        let route = format!("/agents/{}/tasks", self.handler.repo);
        self.handler.crab.post(route, Some(body)).await
    }

    /// Get a task by repo.
    ///
    /// See: [GitHub API Documentation](https://docs.github.com/rest/agent-tasks/agent-tasks#get-a-task-by-repo)
    pub async fn get(&self, task_id: impl AsRef<str>) -> Result<AgentTask> {
        let route = format!("/agents/{}/tasks/{}", self.handler.repo, task_id.as_ref());
        self.handler.crab.get(route, None::<&()>).await
    }
}

pub struct RepoAgentSecretsHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentSecretsHandler<'octo, 'b> {
    /// List repository organization secrets.
    pub async fn list_org_secrets(&self) -> Result<AgentSecretsResponse> {
        let route = format!("/{}/agents/organization-secrets", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// List repository secrets.
    pub async fn list(&self) -> Result<AgentSecretsResponse> {
        let route = format!("/{}/agents/secrets", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Get a repository public key.
    pub async fn get_public_key(&self) -> Result<AgentPublicKey> {
        let route = format!("/{}/agents/secrets/public-key", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Get a repository secret.
    pub async fn get(&self, secret_name: impl AsRef<str>) -> Result<AgentSecret> {
        let route = format!(
            "/{}/agents/secrets/{}",
            self.handler.repo,
            secret_name.as_ref()
        );
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Create or update a repository secret.
    pub async fn create_or_update(
        &self,
        secret_name: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<()> {
        let route = format!(
            "/{}/agents/secrets/{}",
            self.handler.repo,
            secret_name.as_ref()
        );
        let res = self.handler.crab._put(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Delete a repository secret.
    pub async fn delete(&self, secret_name: impl AsRef<str>) -> Result<()> {
        let route = format!(
            "/{}/agents/secrets/{}",
            self.handler.repo,
            secret_name.as_ref()
        );
        let res = self.handler.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}

pub struct RepoAgentVariablesHandler<'octo, 'b> {
    handler: &'b RepoHandler<'octo>,
}

impl<'octo, 'b> RepoAgentVariablesHandler<'octo, 'b> {
    /// List repository organization variables.
    pub async fn list_org_variables(&self) -> Result<AgentVariablesResponse> {
        let route = format!("/{}/agents/organization-variables", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// List repository variables.
    pub async fn list(&self) -> Result<AgentVariablesResponse> {
        let route = format!("/{}/agents/variables", self.handler.repo);
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Create a repository variable.
    pub async fn create(&self, body: &impl Serialize) -> Result<AgentVariable> {
        let route = format!("/{}/agents/variables", self.handler.repo);
        self.handler.crab.post(route, Some(body)).await
    }

    /// Get a repository variable.
    pub async fn get(&self, name: impl AsRef<str>) -> Result<AgentVariable> {
        let route = format!("/{}/agents/variables/{}", self.handler.repo, name.as_ref());
        self.handler.crab.get(route, None::<&()>).await
    }

    /// Update a repository variable.
    pub async fn update(&self, name: impl AsRef<str>, body: &impl Serialize) -> Result<()> {
        let route = format!("/{}/agents/variables/{}", self.handler.repo, name.as_ref());
        let res = self.handler.crab._patch(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Delete a repository variable.
    pub async fn delete(&self, name: impl AsRef<str>) -> Result<()> {
        let route = format!("/{}/agents/variables/{}", self.handler.repo, name.as_ref());
        let res = self.handler.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}

// --------------------------- Organization Agents Handlers ---------------------------

/// Handler for organization-scoped agent operations.
pub struct OrgAgentsHandler<'octo, 'b> {
    crab: &'octo Octocrab,
    org: &'b str,
}

impl<'octo, 'b> OrgAgentsHandler<'octo, 'b> {
    pub(crate) fn new(crab: &'octo Octocrab, org: &'b str) -> Self {
        Self { crab, org }
    }

    pub fn secrets(&self) -> OrgAgentSecretsHandler<'octo, 'b> {
        OrgAgentSecretsHandler {
            crab: self.crab,
            org: self.org,
        }
    }

    pub fn variables(&self) -> OrgAgentVariablesHandler<'octo, 'b> {
        OrgAgentVariablesHandler {
            crab: self.crab,
            org: self.org,
        }
    }
}

pub struct OrgAgentSecretsHandler<'octo, 'b> {
    crab: &'octo Octocrab,
    org: &'b str,
}

impl<'octo, 'b> OrgAgentSecretsHandler<'octo, 'b> {
    /// List organization secrets.
    pub async fn list(&self) -> Result<AgentSecretsResponse> {
        let route = format!("/orgs/{}/agents/secrets", self.org);
        self.crab.get(route, None::<&()>).await
    }

    /// Get an organization public key.
    pub async fn get_public_key(&self) -> Result<AgentPublicKey> {
        let route = format!("/orgs/{}/agents/secrets/public-key", self.org);
        self.crab.get(route, None::<&()>).await
    }

    /// Get an organization secret.
    pub async fn get(&self, secret_name: impl AsRef<str>) -> Result<AgentSecret> {
        let route = format!("/orgs/{}/agents/secrets/{}", self.org, secret_name.as_ref());
        self.crab.get(route, None::<&()>).await
    }

    /// Create or update an organization secret.
    pub async fn create_or_update(
        &self,
        secret_name: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<()> {
        let route = format!("/orgs/{}/agents/secrets/{}", self.org, secret_name.as_ref());
        let res = self.crab._put(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Delete an organization secret.
    pub async fn delete(&self, secret_name: impl AsRef<str>) -> Result<()> {
        let route = format!("/orgs/{}/agents/secrets/{}", self.org, secret_name.as_ref());
        let res = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// List selected repositories for an organization secret.
    pub async fn list_repositories(
        &self,
        secret_name: impl AsRef<str>,
    ) -> Result<AgentRepositoriesResponse> {
        let route = format!(
            "/orgs/{}/agents/secrets/{}/repositories",
            self.org,
            secret_name.as_ref()
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Set selected repositories for an organization secret.
    pub async fn set_repositories(
        &self,
        secret_name: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/secrets/{}/repositories",
            self.org,
            secret_name.as_ref()
        );
        let res = self.crab._put(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Add selected repository to an organization secret.
    pub async fn add_repository(
        &self,
        secret_name: impl AsRef<str>,
        repository_id: u64,
    ) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/secrets/{}/repositories/{}",
            self.org,
            secret_name.as_ref(),
            repository_id
        );
        let res = self.crab._put(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Remove selected repository from an organization secret.
    pub async fn remove_repository(
        &self,
        secret_name: impl AsRef<str>,
        repository_id: u64,
    ) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/secrets/{}/repositories/{}",
            self.org,
            secret_name.as_ref(),
            repository_id
        );
        let res = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}

pub struct OrgAgentVariablesHandler<'octo, 'b> {
    crab: &'octo Octocrab,
    org: &'b str,
}

impl<'octo, 'b> OrgAgentVariablesHandler<'octo, 'b> {
    /// List organization variables.
    pub async fn list(&self) -> Result<AgentVariablesResponse> {
        let route = format!("/orgs/{}/agents/variables", self.org);
        self.crab.get(route, None::<&()>).await
    }

    /// Create an organization variable.
    pub async fn create(&self, body: &impl Serialize) -> Result<AgentVariable> {
        let route = format!("/orgs/{}/agents/variables", self.org);
        self.crab.post(route, Some(body)).await
    }

    /// Get an organization variable.
    pub async fn get(&self, name: impl AsRef<str>) -> Result<AgentVariable> {
        let route = format!("/orgs/{}/agents/variables/{}", self.org, name.as_ref());
        self.crab.get(route, None::<&()>).await
    }

    /// Update an organization variable.
    pub async fn update(&self, name: impl AsRef<str>, body: &impl Serialize) -> Result<()> {
        let route = format!("/orgs/{}/agents/variables/{}", self.org, name.as_ref());
        let res = self.crab._patch(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Delete an organization variable.
    pub async fn delete(&self, name: impl AsRef<str>) -> Result<()> {
        let route = format!("/orgs/{}/agents/variables/{}", self.org, name.as_ref());
        let res = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// List selected repositories for an organization variable.
    pub async fn list_repositories(
        &self,
        name: impl AsRef<str>,
    ) -> Result<AgentRepositoriesResponse> {
        let route = format!(
            "/orgs/{}/agents/variables/{}/repositories",
            self.org,
            name.as_ref()
        );
        self.crab.get(route, None::<&()>).await
    }

    /// Set selected repositories for an organization variable.
    pub async fn set_repositories(
        &self,
        name: impl AsRef<str>,
        body: &impl Serialize,
    ) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/variables/{}/repositories",
            self.org,
            name.as_ref()
        );
        let res = self.crab._put(route, Some(body)).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Add selected repository to an organization variable.
    pub async fn add_repository(&self, name: impl AsRef<str>, repository_id: u64) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/variables/{}/repositories/{}",
            self.org,
            name.as_ref(),
            repository_id
        );
        let res = self.crab._put(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }

    /// Remove selected repository from an organization variable.
    pub async fn remove_repository(&self, name: impl AsRef<str>, repository_id: u64) -> Result<()> {
        let route = format!(
            "/orgs/{}/agents/variables/{}/repositories/{}",
            self.org,
            name.as_ref(),
            repository_id
        );
        let res = self.crab._delete(route, None::<&()>).await?;
        crate::map_github_error(res).await.map(drop)
    }
}
