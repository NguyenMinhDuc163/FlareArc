//! Shared contracts for FlareArc Deploy. Secret inputs are deliberately separate from responses.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeployPlatform {
    #[default]
    Pages,
    Workers,
}

impl DeployPlatform {
    pub fn key(self) -> &'static str {
        match self {
            Self::Pages => "pages",
            Self::Workers => "workers",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProviderIssue {
    pub platform: DeployPlatform,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployProject {
    pub name: String,
    pub platform: DeployPlatform,
    pub provider_id: String,
    pub worker_tag: Option<String>,
    pub status: String,
    pub production_url: Option<String>,
    pub repository: Option<String>,
    pub framework: Option<String>,
    pub branch: Option<String>,
    pub modified_on: Option<String>,
    pub live_deployment_id: Option<String>,
    pub git_connected: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployProjectList {
    pub projects: Vec<DeployProject>,
    pub issues: Vec<ProviderIssue>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployCommit {
    pub hash: Option<String>,
    pub message: Option<String>,
    pub branch: Option<String>,
    pub author: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deployment {
    #[serde(default)]
    pub stages: Vec<(String, String)>,
    pub id: String,
    pub status: String,
    pub outcome: Option<String>,
    pub environment: String,
    pub url: Option<String>,
    pub created_on: Option<String>,
    pub modified_on: Option<String>,
    pub duration_ms: Option<u64>,
    pub commit: DeployCommit,
    pub live: bool,
    pub can_cancel: bool,
    pub can_retry: bool,
    pub can_rollback: bool,
    pub version_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DomainStatus {
    pub name: String,
    pub status: String,
    pub validation_status: Option<String>,
    pub verification_status: Option<String>,
    pub error: Option<String>,
    pub txt_name: Option<String>,
    pub txt_value: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployVariable {
    pub name: String,
    pub environment: String,
    pub secret: bool,
    pub value: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployBinding {
    pub name: String,
    pub kind: String,
    pub resource: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployHook {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub created_on: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Capability {
    pub available: bool,
    pub reason: Option<String>,
    pub dashboard_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployProjectDetail {
    pub project: DeployProject,
    pub deployments: Vec<Deployment>,
    pub domains: Vec<DomainStatus>,
    pub variables: Vec<DeployVariable>,
    pub bindings: Vec<DeployBinding>,
    pub hooks: Vec<DeployHook>,
    pub environment_capability: Capability,
    pub domain_capability: Capability,
    pub binding_capability: Capability,
    pub hook_capability: Capability,
    pub usage_note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployLog {
    pub cursor: Option<String>,
    pub lines: Vec<String>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GitRepository {
    pub id: String,
    pub owner_id: String,
    pub owner: String,
    pub name: String,
    pub full_name: String,
    pub default_branch: String,
    pub private: bool,
    pub avatar_url: Option<String>,
    pub html_url: String,
    pub commit_sha: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepoFile {
    pub path: String,
    pub content: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DetectionResult {
    pub preset: String,
    pub framework: String,
    pub platform: DeployPlatform,
    pub compatible: bool,
    pub confidence: String,
    pub root_dir: String,
    pub build_command: String,
    pub deploy_command: String,
    pub output_dir: String,
    pub package_manager: Option<String>,
    #[serde(default)]
    pub package_manager_version: Option<String>,
    #[serde(default)]
    pub package_managers: Vec<String>,
    pub node_version: Option<String>,
    pub environment_names: Vec<String>,
    pub evidence: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicRepoRequest {
    pub url: String,
    pub branch: Option<String>,
    pub root_dir: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RepoInspection {
    pub repository: GitRepository,
    pub detection: DetectionResult,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectConfig {
    #[serde(default)]
    pub package_manager: Option<String>,
    #[serde(default)]
    pub package_manager_version: Option<String>,
    #[serde(default)]
    pub node_version: Option<String>,
    pub name: String,
    pub platform: DeployPlatform,
    pub repository: GitRepository,
    pub production_branch: String,
    pub root_dir: String,
    pub build_command: String,
    pub deploy_command: String,
    pub output_dir: String,
    pub production_deployments: bool,
    pub preview_deployments: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DeployPreflight {
    pub valid: bool,
    pub project_exists: bool,
    pub repository_access: String,
    pub git_connection: String,
    pub platform: DeployPlatform,
    pub checks: Vec<(String, String)>,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CreateProjectResult {
    pub project: DeployProject,
    pub deployment: Option<Deployment>,
    pub note: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VariableInput {
    pub name: String,
    pub value: String,
    pub environment: String,
    pub secret: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomainInput {
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HookInput {
    pub name: String,
    pub branch: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DeploymentAction {
    Retry,
    Rollback,
    Cancel,
}
