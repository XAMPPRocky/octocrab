use octocrab::models::repos::secret_scanning_alert::SecretScanningCustomPatternToDryRun;
use octocrab::Octocrab;
use serde_json::json;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn setup_octocrab(uri: &str) -> Octocrab {
    Octocrab::builder().base_uri(uri).unwrap().build().unwrap()
}

#[tokio::test]
async fn test_agent_automation_tags_and_revisions() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    // 1. List automation tags in a repository
    Mock::given(method("GET"))
        .and(path("/agents/repos/owner/repo/automation-tags"))
        .and(query_param("page", "2"))
        .and(query_param("per_page", "25"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "tags": [{
                "id": "tag-1",
                "name": "triage",
                "description": "Triage automations",
                "version": "v1",
                "created_at": "2026-01-01T00:00:00Z",
                "updated_at": "2026-01-02T00:00:00Z"
            }],
            "total_count": 1
        })))
        .mount(&mock_server)
        .await;

    let tags = octocrab
        .repos("owner", "repo")
        .agents()
        .automation_tags()
        .list()
        .page(2u32)
        .per_page(25)
        .send()
        .await
        .unwrap();
    assert_eq!(tags.total_count, 1);
    assert_eq!(tags.tags[0].name, "triage");

    // 2. Create an automation tag
    Mock::given(method("POST"))
        .and(path("/agents/repos/owner/repo/automation-tags"))
        .and(body_json(json!({
            "name": "triage",
            "description": "Triage automations",
            "idempotency_key": "key-1"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": "tag-1",
            "name": "triage",
            "description": "Triage automations",
            "version": "v1",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-02T00:00:00Z"
        })))
        .mount(&mock_server)
        .await;

    let created = octocrab
        .repos("owner", "repo")
        .agents()
        .automation_tags()
        .create(&json!({
            "name": "triage",
            "description": "Triage automations",
            "idempotency_key": "key-1"
        }))
        .await
        .unwrap();
    assert_eq!(created.id, "tag-1");

    // 3. Get an automation tag
    Mock::given(method("GET"))
        .and(path("/agents/repos/owner/repo/automation-tags/tag-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "tag-1",
            "name": "triage",
            "description": "Triage automations",
            "version": "v1",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-02T00:00:00Z"
        })))
        .mount(&mock_server)
        .await;

    let fetched = octocrab
        .repos("owner", "repo")
        .agents()
        .automation_tags()
        .get("tag-1")
        .await
        .unwrap();
    assert_eq!(fetched.version, "v1");

    // 4. Update an automation tag
    Mock::given(method("PATCH"))
        .and(path("/agents/repos/owner/repo/automation-tags/tag-1"))
        .and(body_json(json!({
            "name": "triage-v2",
            "expected_tag_version": "v1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "tag-1",
            "name": "triage-v2",
            "description": "Triage automations",
            "version": "v2",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-03T00:00:00Z"
        })))
        .mount(&mock_server)
        .await;

    let updated = octocrab
        .repos("owner", "repo")
        .agents()
        .automation_tags()
        .update(
            "tag-1",
            &json!({
                "name": "triage-v2",
                "expected_tag_version": "v1"
            }),
        )
        .await
        .unwrap();
    assert_eq!(updated.version, "v2");

    // 5. Delete an automation tag (query param)
    Mock::given(method("DELETE"))
        .and(path("/agents/repos/owner/repo/automation-tags/tag-1"))
        .and(query_param("expected_tag_version", "v2/a+b"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab
        .repos("owner", "repo")
        .agents()
        .automation_tags()
        .delete("tag-1", "v2/a+b")
        .await
        .unwrap();

    // 6. List revisions for an automation
    Mock::given(method("GET"))
        .and(path(
            "/agents/repos/owner/repo/automations/auto-1/revisions",
        ))
        .and(query_param("cursor", "cur-1"))
        .and(query_param("per_page", "10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "revisions": [{
                "id": "rev-1",
                "automation_id": "auto-1",
                "revision_number": 1,
                "change_type": "created",
                "creator": { "id": 100 },
                "editor_type": "user",
                "changed_at": "2026-01-01T00:00:00Z"
            }]
        })))
        .mount(&mock_server)
        .await;

    let revs = octocrab
        .repos("owner", "repo")
        .agents()
        .automations()
        .list_revisions("auto-1")
        .cursor("cur-1")
        .per_page(10)
        .send()
        .await
        .unwrap();
    assert_eq!(revs.revisions.len(), 1);
    assert_eq!(revs.revisions[0].revision_number, 1);

    // 7. Get an automation revision (with snapshot)
    Mock::given(method("GET"))
        .and(path(
            "/agents/repos/owner/repo/automations/auto-1/revisions/rev-1",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "rev-1",
            "automation_id": "auto-1",
            "revision_number": 1,
            "change_type": "edited",
            "changed_at": "2026-01-01T00:00:00Z",
            "snapshot": {
                "id": "auto-1",
                "name": "Auto Triage",
                "type": "shared",
                "model": "gpt-5",
                "reasoning_effort": "medium",
                "created_by": { "id": 42 }
            }
        })))
        .mount(&mock_server)
        .await;

    let rev = octocrab
        .repos("owner", "repo")
        .agents()
        .automations()
        .get_revision("auto-1", "rev-1")
        .await
        .unwrap();
    let snap = rev.snapshot.unwrap();
    assert_eq!(snap.automation_type.as_deref(), Some("shared"));
    assert_eq!(snap.model.as_deref(), Some("gpt-5"));
    assert_eq!(snap.created_by.unwrap().id, Some(42));

    // 8. Attach an automation tag
    Mock::given(method("PUT"))
        .and(path(
            "/agents/repos/owner/repo/automations/auto-1/tags/tag-1",
        ))
        .and(body_json(json!({
            "expected_tag_membership_version": "m-1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "automation_id": "auto-1",
            "tag_ids": ["tag-1"],
            "unavailable_tag_ids": [],
            "version": "m-2"
        })))
        .mount(&mock_server)
        .await;

    let attached = octocrab
        .repos("owner", "repo")
        .agents()
        .automations()
        .attach_tag("auto-1", "tag-1", "m-1")
        .await
        .unwrap();
    assert_eq!(attached.tag_ids, vec!["tag-1"]);

    // 9. Detach an automation tag (query param, 200 JSON)
    Mock::given(method("DELETE"))
        .and(path(
            "/agents/repos/owner/repo/automations/auto-1/tags/tag-1",
        ))
        .and(query_param("expected_tag_membership_version", "m-2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "automation_id": "auto-1",
            "tag_ids": [],
            "unavailable_tag_ids": [],
            "version": "m-3"
        })))
        .mount(&mock_server)
        .await;

    let detached = octocrab
        .repos("owner", "repo")
        .agents()
        .automations()
        .detach_tag("auto-1", "tag-1", "m-2")
        .await
        .unwrap();
    assert!(detached.tag_ids.is_empty());
    assert_eq!(detached.version, "m-3");
}

#[tokio::test]
async fn test_copilot_code_review_and_team_customizations() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    // 1. Enterprise code review policy GET & PUT
    Mock::given(method("GET"))
        .and(path("/enterprises/my-ent/copilot/policies/code-review"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "policy_state": "configured_by_organization_admins"
        })))
        .mount(&mock_server)
        .await;

    let ent_policy = octocrab
        .enterprises("my-ent")
        .copilot()
        .get_code_review_policy()
        .await
        .unwrap();
    assert_eq!(
        ent_policy.policy_state.as_deref(),
        Some("configured_by_organization_admins")
    );

    Mock::given(method("PUT"))
        .and(path("/enterprises/my-ent/copilot/policies/code-review"))
        .and(body_json(json!({
            "policy_state": "enabled_for_all_organizations"
        })))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab
        .enterprises("my-ent")
        .copilot()
        .set_code_review_policy(&json!({
            "policy_state": "enabled_for_all_organizations"
        }))
        .await
        .unwrap();

    // 2. Org code review runner GET & PUT
    Mock::given(method("GET"))
        .and(path("/orgs/my-org/copilot/code-review/runner"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "runner_type": "labeled",
            "runner_labels": ["self-hosted", "linux"],
            "runner_group_name": "default",
            "allow_repository_customization": true,
            "configured_by": "code_review"
        })))
        .mount(&mock_server)
        .await;

    let runner = octocrab
        .orgs("my-org")
        .copilot()
        .get_code_review_runner()
        .await
        .unwrap();
    assert_eq!(runner.runner_type, "labeled");
    assert_eq!(runner.runner_labels, vec!["self-hosted", "linux"]);

    Mock::given(method("PUT"))
        .and(path("/orgs/my-org/copilot/code-review/runner"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "runner_type": "standard",
            "runner_labels": [],
            "runner_group_name": null,
            "allow_repository_customization": false,
            "configured_by": "code_review"
        })))
        .mount(&mock_server)
        .await;

    let updated_runner = octocrab
        .orgs("my-org")
        .copilot()
        .set_code_review_runner(&json!({ "runner_type": "standard" }))
        .await
        .unwrap();
    assert_eq!(updated_runner.runner_type, "standard");

    // 3. Org code review settings GET & PATCH
    Mock::given(method("GET"))
        .and(path("/orgs/my-org/copilot/code-review/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "default_review_effort": {
                "configured": "medium",
                "effective": "medium",
                "github_default": "low",
                "editable": true,
                "managed_by": "organization"
            },
            "available_review_efforts": ["low", "medium", "high"]
        })))
        .mount(&mock_server)
        .await;

    let org_settings = octocrab
        .orgs("my-org")
        .copilot()
        .get_code_review_settings()
        .await
        .unwrap();
    assert_eq!(org_settings.default_review_effort.effective, "medium");

    Mock::given(method("PATCH"))
        .and(path("/orgs/my-org/copilot/code-review/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "default_review_effort": {
                "configured": "high",
                "effective": "high",
                "github_default": "low",
                "editable": true,
                "managed_by": "organization"
            },
            "available_review_efforts": ["low", "medium", "high"]
        })))
        .mount(&mock_server)
        .await;

    let patched_org_settings = octocrab
        .orgs("my-org")
        .copilot()
        .update_code_review_settings(&json!({ "default_review_effort": "high" }))
        .await
        .unwrap();
    assert_eq!(patched_org_settings.default_review_effort.effective, "high");

    // 4. Org code review policy GET & PUT
    Mock::given(method("GET"))
        .and(path("/orgs/my-org/copilot/policies/code-review"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "configured_state": "enabled",
            "effective_state": "enabled",
            "editable": true,
            "managed_by": "organization"
        })))
        .mount(&mock_server)
        .await;

    let org_policy = octocrab
        .orgs("my-org")
        .copilot()
        .get_code_review_policy()
        .await
        .unwrap();
    assert_eq!(org_policy.effective_state, "enabled");

    Mock::given(method("PUT"))
        .and(path("/orgs/my-org/copilot/policies/code-review"))
        .and(body_json(json!({ "state": "disabled" })))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab
        .orgs("my-org")
        .copilot()
        .set_code_review_policy(&json!({ "state": "disabled" }))
        .await
        .unwrap();

    // 5. Team Copilot customizations GET, PUT, DELETE
    Mock::given(method("GET"))
        .and(path("/orgs/my-org/teams/core/copilot/customizations"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "pluginAssignments": {
                "linter": { "state": "defaultEnabled" }
            },
            "extraKnownMarketplaces": {
                "internal": { "url": "https://example.com" }
            }
        })))
        .mount(&mock_server)
        .await;

    let custom = octocrab
        .orgs("my-org")
        .copilot()
        .get_team_customizations("core")
        .await
        .unwrap();
    assert_eq!(
        custom
            .plugin_assignments
            .as_ref()
            .unwrap()
            .get("linter")
            .unwrap()
            .state
            .as_deref(),
        Some("defaultEnabled")
    );
    assert!(custom.extra_known_marketplaces.is_some());

    Mock::given(method("PUT"))
        .and(path("/orgs/my-org/teams/core/copilot/customizations"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "pluginAssignments": {
                "linter": { "state": "defaultEnabled" }
            }
        })))
        .mount(&mock_server)
        .await;

    let set_custom = octocrab
        .orgs("my-org")
        .copilot()
        .set_team_customizations(
            "core",
            &json!({ "pluginAssignments": { "linter": { "state": "defaultEnabled" } } }),
        )
        .await
        .unwrap();
    assert!(set_custom.plugin_assignments.is_some());

    Mock::given(method("DELETE"))
        .and(path("/orgs/my-org/teams/core/copilot/customizations"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab
        .orgs("my-org")
        .copilot()
        .delete_team_customizations("core")
        .await
        .unwrap();

    // 6. Repo code review settings GET & PATCH
    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/copilot/code-review/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "review_effort": {
                "configured": null,
                "effective": "medium"
            },
            "available_review_efforts": ["low", "medium", "high"],
            "severity_filter": "no_filter",
            "custom_instructions_enabled": true,
            "mcp_enabled": false,
            "cross_repo_context_enabled": true
        })))
        .mount(&mock_server)
        .await;

    let repo_settings = octocrab
        .repos("owner", "repo")
        .copilot()
        .get_code_review_settings()
        .await
        .unwrap();
    assert_eq!(repo_settings.severity_filter, "no_filter");
    assert!(repo_settings.custom_instructions_enabled);

    Mock::given(method("PATCH"))
        .and(path("/repos/owner/repo/copilot/code-review/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "review_effort": {
                "configured": "high",
                "effective": "high"
            },
            "available_review_efforts": ["low", "medium", "high"],
            "severity_filter": "low",
            "custom_instructions_enabled": true,
            "mcp_enabled": true,
            "cross_repo_context_enabled": true
        })))
        .mount(&mock_server)
        .await;

    let updated_repo_settings = octocrab
        .repos("owner", "repo")
        .copilot()
        .update_code_review_settings(&json!({
            "review_effort": "high",
            "severity_filter": "low",
            "mcp_enabled": true
        }))
        .await
        .unwrap();
    assert_eq!(updated_repo_settings.review_effort.effective, "high");
    assert!(updated_repo_settings.mcp_enabled);
}

#[tokio::test]
async fn test_dependabot_runner_settings() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/dependabot/runner-settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "runner_type": "labeled",
            "runner_labels": ["dependabot-runner"],
            "runner_group": "my-group"
        })))
        .mount(&mock_server)
        .await;

    let settings = octocrab
        .repos("owner", "repo")
        .dependabot()
        .get_runner_settings()
        .await
        .unwrap();
    assert_eq!(settings.runner_type, "labeled");
    assert_eq!(settings.runner_group.as_deref(), Some("my-group"));

    Mock::given(method("PUT"))
        .and(path("/repos/owner/repo/dependabot/runner-settings"))
        .and(body_json(json!({ "runner_type": "standard" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "runner_type": "standard",
            "runner_labels": [],
            "runner_group": null
        })))
        .mount(&mock_server)
        .await;

    let updated = octocrab
        .repos("owner", "repo")
        .dependabot()
        .set_runner_settings(&json!({ "runner_type": "standard" }))
        .await
        .unwrap();
    assert_eq!(updated.runner_type, "standard");
}

#[tokio::test]
async fn test_pull_request_copilot_code_review() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    Mock::given(method("POST"))
        .and(path("/repos/owner/repo/pulls/42/copilot-code-review"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "node_id": "CR_kwDO...",
            "state": "PENDING"
        })))
        .mount(&mock_server)
        .await;

    let res = octocrab
        .pulls("owner", "repo")
        .request_copilot_code_review(42, None)
        .await
        .unwrap();
    assert_eq!(res.state, "PENDING");

    Mock::given(method("POST"))
        .and(path("/repos/owner/repo/pulls/43/copilot-code-review"))
        .and(body_json(json!({ "review_effort": "high" })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "node_id": "CR_kwDO2...",
            "state": "PENDING"
        })))
        .mount(&mock_server)
        .await;

    let res_with_effort = octocrab
        .pulls("owner", "repo")
        .request_copilot_code_review(43, Some("high"))
        .await
        .unwrap();
    assert_eq!(res_with_effort.node_id, "CR_kwDO2...");
}

#[tokio::test]
async fn test_repo_planning_statuses() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    Mock::given(method("GET"))
        .and(path("/repos/owner/repo/planning-statuses"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            { "id": 1, "name": "Todo", "category": "unstarted" },
            { "id": 2, "name": "In Progress", "category": "started" }
        ])))
        .mount(&mock_server)
        .await;

    let statuses = octocrab
        .repos("owner", "repo")
        .planning_statuses()
        .await
        .unwrap();
    assert_eq!(statuses.len(), 2);
    assert_eq!(statuses[0].name, "Todo");
    assert_eq!(statuses[1].category, "started");
}

#[tokio::test]
async fn test_current_user_issue_fields_and_types() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());

    // Issue fields: list, create, update (PATCH), delete
    Mock::given(method("GET"))
        .and(path("/user/issue-fields"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "id": 10,
            "node_id": "IF_10",
            "name": "Priority",
            "data_type": "single_select",
            "visibility": "all",
            "options": [{
                "id": 1,
                "name": "P0",
                "color": "red",
                "priority": 1
            }]
        }])))
        .mount(&mock_server)
        .await;

    let fields = octocrab.current().issue_fields().list().await.unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0].name, "Priority");

    Mock::given(method("POST"))
        .and(path("/user/issue-fields"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 11,
            "node_id": "IF_11",
            "name": "Estimate",
            "data_type": "number"
        })))
        .mount(&mock_server)
        .await;

    let created_field = octocrab
        .current()
        .issue_fields()
        .create(&json!({ "name": "Estimate", "data_type": "number" }))
        .await
        .unwrap();
    assert_eq!(created_field.id, 11);

    Mock::given(method("PATCH"))
        .and(path("/user/issue-fields/11"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 11,
            "node_id": "IF_11",
            "name": "Story Points",
            "data_type": "number"
        })))
        .mount(&mock_server)
        .await;

    let updated_field = octocrab
        .current()
        .issue_fields()
        .update(11, &json!({ "name": "Story Points" }))
        .await
        .unwrap();
    assert_eq!(updated_field.name, "Story Points");

    Mock::given(method("DELETE"))
        .and(path("/user/issue-fields/11"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab.current().issue_fields().delete(11).await.unwrap();

    // Issue types: list, create, update (PUT), delete
    Mock::given(method("GET"))
        .and(path("/user/issue-types"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "id": 20,
            "node_id": "IT_20",
            "name": "Bug",
            "description": "Something is broken",
            "color": "red",
            "is_enabled": true
        }])))
        .mount(&mock_server)
        .await;

    let types = octocrab.current().issue_types().list().await.unwrap();
    assert_eq!(types.len(), 1);
    assert_eq!(types[0].name, "Bug");

    Mock::given(method("POST"))
        .and(path("/user/issue-types"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 21,
            "node_id": "IT_21",
            "name": "Feature",
            "is_enabled": true
        })))
        .mount(&mock_server)
        .await;

    let created_type = octocrab
        .current()
        .issue_types()
        .create(&json!({ "name": "Feature", "is_enabled": true }))
        .await
        .unwrap();
    assert_eq!(created_type.id, 21);

    Mock::given(method("PUT"))
        .and(path("/user/issue-types/21"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 21,
            "node_id": "IT_21",
            "name": "Enhancement",
            "is_enabled": true
        })))
        .mount(&mock_server)
        .await;

    let updated_type = octocrab
        .current()
        .issue_types()
        .update(21, &json!({ "name": "Enhancement", "is_enabled": true }))
        .await
        .unwrap();
    assert_eq!(updated_type.name, "Enhancement");

    Mock::given(method("DELETE"))
        .and(path("/user/issue-types/21"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock_server)
        .await;

    octocrab.current().issue_types().delete(21).await.unwrap();
}

#[tokio::test]
async fn test_secret_scanning_custom_patterns_bulk_dry_runs() {
    let mock_server = MockServer::start().await;
    let octocrab = setup_octocrab(&mock_server.uri());
    let patterns = vec![SecretScanningCustomPatternToDryRun::new(7, None)];

    // Org bulk dry run: POST (202), GET (200), DELETE (202)
    Mock::given(method("POST"))
        .and(path(
            "/orgs/my-org/secret-scanning/custom-patterns/dry-runs",
        ))
        .and(body_json(json!({
            "patterns": [{ "pattern_id": 7, "custom_pattern_version": null }],
            "selected_repository_ids": [123]
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "dry_run_id": 99
        })))
        .mount(&mock_server)
        .await;

    let started_org = octocrab
        .orgs("my-org")
        .secret_scanning()
        .bulk_dry_run_custom_patterns(&patterns, Some(&[123]))
        .await
        .unwrap();
    assert_eq!(started_org.dry_run_id, 99);

    Mock::given(method("GET"))
        .and(path(
            "/orgs/my-org/secret-scanning/custom-patterns/dry-runs/99",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "dry_run_id": 99,
            "status": "completed",
            "total_repos": 1,
            "started_at": "2026-01-01T00:00:00Z",
            "finished_at": "2026-01-01T00:01:00Z",
            "patterns": [{
                "id": 7,
                "name": "My Token",
                "custom_pattern_version": null,
                "status": "completed",
                "match_count": 3,
                "reason": null
            }]
        })))
        .mount(&mock_server)
        .await;

    let org_status = octocrab
        .orgs("my-org")
        .secret_scanning()
        .get_bulk_dry_run_custom_patterns(99)
        .await
        .unwrap();
    assert_eq!(org_status.status, "completed");
    assert_eq!(org_status.patterns[0].match_count, 3);

    Mock::given(method("DELETE"))
        .and(path(
            "/orgs/my-org/secret-scanning/custom-patterns/dry-runs/99",
        ))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "dry_run_id": 99,
            "status": "cancelling"
        })))
        .mount(&mock_server)
        .await;

    let org_cancelled = octocrab
        .orgs("my-org")
        .secret_scanning()
        .cancel_bulk_dry_run_custom_patterns(99)
        .await
        .unwrap();
    assert_eq!(org_cancelled.status, "cancelling");

    // Repo bulk dry run: POST (202), GET (200), DELETE (202)
    Mock::given(method("POST"))
        .and(path(
            "/repos/owner/repo/secret-scanning/custom-patterns/dry-runs",
        ))
        .and(body_json(json!({
            "patterns": [{ "pattern_id": 7, "custom_pattern_version": null }]
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "dry_run_id": 100
        })))
        .mount(&mock_server)
        .await;

    let started_repo = octocrab
        .repos("owner", "repo")
        .secret_scanning()
        .bulk_dry_run_custom_patterns(&patterns)
        .await
        .unwrap();
    assert_eq!(started_repo.dry_run_id, 100);

    Mock::given(method("GET"))
        .and(path(
            "/repos/owner/repo/secret-scanning/custom-patterns/dry-runs/100",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "dry_run_id": 100,
            "status": "in_progress",
            "total_repos": 1,
            "started_at": "2026-01-01T00:00:00Z",
            "finished_at": null,
            "patterns": []
        })))
        .mount(&mock_server)
        .await;

    let repo_status = octocrab
        .repos("owner", "repo")
        .secret_scanning()
        .get_bulk_dry_run_custom_patterns(100)
        .await
        .unwrap();
    assert_eq!(repo_status.status, "in_progress");

    Mock::given(method("DELETE"))
        .and(path(
            "/repos/owner/repo/secret-scanning/custom-patterns/dry-runs/100",
        ))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "dry_run_id": 100,
            "status": "cancelling"
        })))
        .mount(&mock_server)
        .await;

    let repo_cancelled = octocrab
        .repos("owner", "repo")
        .secret_scanning()
        .cancel_bulk_dry_run_custom_patterns(100)
        .await
        .unwrap();
    assert_eq!(repo_cancelled.status, "cancelling");
}
