use crate::db::RequiredResource;
use anyhow::{Context, bail, ensure};
use serde::Deserialize;
use std::path::{Component, Path};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ImportedAgentRevision {
    pub name: String,
    pub source_ref: String,
    pub commit_oid: String,
    pub manifest_blob_oid: String,
    pub entrypoint: String,
    pub runtime_profile: String,
    pub required_resources: Vec<RequiredResource>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AgentManifest {
    schema_version: u32,
    name: String,
    entrypoint: String,
    #[serde(default = "default_runtime_profile")]
    runtime_profile: String,
    #[serde(default)]
    resources: Vec<ManifestResource>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestResource {
    surface: String,
    provider_kind: String,
    capabilities: Vec<String>,
}

pub fn import(
    repository_path: &Path,
    source_ref: &str,
    manifest_path: &str,
) -> anyhow::Result<ImportedAgentRevision> {
    validate_repo_relative_path(manifest_path, "manifest path")?;
    let commit_oid = git(
        repository_path,
        &["rev-parse", "--verify", &format!("{source_ref}^{{commit}}")],
    )?;
    let manifest_spec = format!("{commit_oid}:{manifest_path}");
    let manifest_text = git(repository_path, &["show", &manifest_spec])?;
    let manifest_blob_oid = git(repository_path, &["rev-parse", &manifest_spec])?;
    let manifest: AgentManifest = toml::from_str(&manifest_text).context("parse agent manifest")?;

    ensure!(
        manifest.schema_version == 1,
        "unsupported agent manifest schema"
    );
    ensure!(
        !manifest.name.trim().is_empty(),
        "agent manifest name is required"
    );
    validate_repo_relative_path(&manifest.entrypoint, "entrypoint")?;
    git(
        repository_path,
        &[
            "cat-file",
            "-e",
            &format!("{commit_oid}:{}", manifest.entrypoint),
        ],
    )
    .context("agent entrypoint does not exist at imported commit")?;
    ensure_unique_surfaces(&manifest.resources)?;

    Ok(ImportedAgentRevision {
        name: manifest.name,
        source_ref: source_ref.to_string(),
        commit_oid,
        manifest_blob_oid,
        entrypoint: manifest.entrypoint,
        runtime_profile: manifest.runtime_profile,
        required_resources: manifest
            .resources
            .into_iter()
            .map(|resource| RequiredResource {
                surface: resource.surface,
                provider_kind: normalize_provider_kind(&resource.provider_kind),
                capabilities: resource.capabilities,
            })
            .collect(),
    })
}

pub fn retain(repository_path: &Path, retention_ref: &str, commit_oid: &str) -> anyhow::Result<()> {
    git(repository_path, &["update-ref", retention_ref, commit_oid])
        .context("retain imported agent commit")?;
    Ok(())
}

pub fn release(repository_path: &Path, retention_ref: &str) -> anyhow::Result<()> {
    git(repository_path, &["update-ref", "-d", retention_ref])
        .context("release imported agent commit")?;
    Ok(())
}

fn ensure_unique_surfaces(resources: &[ManifestResource]) -> anyhow::Result<()> {
    for (index, resource) in resources.iter().enumerate() {
        ensure!(
            !resource.surface.trim().is_empty(),
            "resource surface is required"
        );
        ensure!(
            !resource.capabilities.is_empty(),
            "resource {} requires at least one capability",
            resource.surface
        );
        if resources[..index]
            .iter()
            .any(|existing| existing.surface == resource.surface)
        {
            bail!("duplicate resource surface: {}", resource.surface);
        }
    }
    Ok(())
}

fn validate_repo_relative_path(value: &str, label: &str) -> anyhow::Result<()> {
    let path = Path::new(value);
    ensure!(!path.is_absolute(), "{label} must be repository-relative");
    ensure!(
        path.components()
            .all(|component| matches!(component, Component::Normal(_))),
        "{label} cannot contain traversal or special components"
    );
    Ok(())
}

fn git(repository_path: &Path, args: &[&str]) -> anyhow::Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repository_path)
        .args(args)
        .output()
        .with_context(|| format!("run git in {}", repository_path.display()))?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

fn normalize_provider_kind(value: &str) -> String {
    match value.to_ascii_lowercase().as_str() {
        "sqlite" => "SQLite".to_string(),
        "filesystem" => "Filesystem".to_string(),
        "cdn" => "CDN".to_string(),
        other => other.to_string(),
    }
}

fn default_runtime_profile() -> String {
    "host-process-dev".to_string()
}
