use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Author;

/// Copilot Cloud Agent configuration for a repository.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotCloudAgentConfiguration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_configuration: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_tools: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_actions_workflow_approval: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_firewall_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_firewall_recommended_allowlist_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_allowlist: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_automations_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_write_access_for_automation_triggers: Option<bool>,
}

/// Copilot Coding Agent permissions for an organization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotCodingAgentPermissions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_repositories: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_repositories_url: Option<String>,
}

/// Copilot Metrics report with download links.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotMetricsReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_links: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_day: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_start_day: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_end_day: Option<String>,
}

/// A Copilot Space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpace {
    pub id: u64,
    pub number: u64,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub general_instructions: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<Author>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
}

/// Response for listing Copilot Spaces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpacesResponse {
    pub spaces: Vec<CopilotSpace>,
}

/// A collaborator in a Copilot Space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpaceCollaborator {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub login: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
}

/// Response for listing Copilot Space collaborators.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpaceCollaboratorsResponse {
    pub collaborators: Vec<CopilotSpaceCollaborator>,
}

/// A resource in a Copilot Space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpaceResource {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resource_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copilot_chat_attachment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
}

/// Response for listing Copilot Space resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotSpaceResourcesResponse {
    pub resources: Vec<CopilotSpaceResource>,
}

/// Copilot code review policy for an enterprise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EnterpriseCopilotCodeReviewPolicy {
    pub policy_state: Option<String>,
}

/// Copilot code review runner configuration for an organization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrgCopilotCodeReviewRunner {
    pub runner_type: String,
    #[serde(default)]
    pub runner_labels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner_group_name: Option<String>,
    pub allow_repository_customization: bool,
    pub configured_by: String,
}

/// Default review effort configuration for an organization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrgCopilotDefaultReviewEffort {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configured: Option<String>,
    pub effective: String,
    pub github_default: String,
    pub editable: bool,
    pub managed_by: String,
}

/// Copilot code review settings for an organization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrgCopilotCodeReviewSettings {
    pub default_review_effort: OrgCopilotDefaultReviewEffort,
    #[serde(default)]
    pub available_review_efforts: Vec<String>,
}

/// Copilot code review policy for an organization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OrgCopilotCodeReviewPolicy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configured_state: Option<String>,
    pub effective_state: String,
    pub editable: bool,
    pub managed_by: String,
}

/// Plugin assignment state for a Copilot team customization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CopilotTeamPluginAssignment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// Copilot customizations for a team.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CopilotTeamCustomizations {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin_assignments: Option<std::collections::HashMap<String, CopilotTeamPluginAssignment>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_known_marketplaces: Option<std::collections::HashMap<String, serde_json::Value>>,
}

/// Review effort configuration for a repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RepoCopilotReviewEffort {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configured: Option<String>,
    pub effective: String,
}

/// Copilot code review settings for a repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RepoCopilotCodeReviewSettings {
    pub review_effort: RepoCopilotReviewEffort,
    #[serde(default)]
    pub available_review_efforts: Vec<String>,
    pub severity_filter: String,
    pub custom_instructions_enabled: bool,
    pub mcp_enabled: bool,
    pub cross_repo_context_enabled: bool,
}
