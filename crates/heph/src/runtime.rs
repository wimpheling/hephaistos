use anyhow::{Context, bail};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone)]
pub struct RuntimeLaunch {
    pub backend: String,
    pub workspace_path: String,
    pub process_id: Option<u32>,
}

pub trait RuntimeBackend: Send + Sync {
    fn start(
        &self,
        runtime_id: &str,
        repository_path: &Path,
        commit_oid: &str,
        entrypoint: &str,
        runtime_profile: &str,
        environment: &[(String, String)],
    ) -> anyhow::Result<RuntimeLaunch>;

    fn stop(&self, process_id: Option<u32>) -> anyhow::Result<()>;
}

#[derive(Debug, Clone)]
pub struct HostProcessRuntimeBackend {
    root: PathBuf,
}

impl HostProcessRuntimeBackend {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl RuntimeBackend for HostProcessRuntimeBackend {
    fn start(
        &self,
        runtime_id: &str,
        repository_path: &Path,
        commit_oid: &str,
        entrypoint: &str,
        runtime_profile: &str,
        environment: &[(String, String)],
    ) -> anyhow::Result<RuntimeLaunch> {
        if runtime_profile != "host-process-dev" {
            bail!("unsupported runtime profile: {runtime_profile}");
        }
        fs::create_dir_all(&self.root)?;
        let workspace = self.root.join(runtime_id);
        if workspace.exists() {
            bail!("runtime workspace already exists: {}", workspace.display());
        }
        run(
            Command::new("git")
                .arg("clone")
                .arg("--quiet")
                .arg("--no-checkout")
                .arg("--local")
                .arg(repository_path)
                .arg(&workspace),
            "clone agent revision",
        )?;
        run(
            Command::new("git")
                .arg("-C")
                .arg(&workspace)
                .arg("checkout")
                .arg("--quiet")
                .arg("--detach")
                .arg(commit_oid),
            "checkout agent revision",
        )?;

        let stdout = File::create(workspace.join("hephaistos.stdout.log"))?;
        let stderr = File::create(workspace.join("hephaistos.stderr.log"))?;
        let child = Command::new(workspace.join(entrypoint))
            .current_dir(&workspace)
            .envs(environment.iter().cloned())
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr))
            .spawn()
            .context("launch agent entrypoint with unsafe host-process backend")?;

        Ok(RuntimeLaunch {
            backend: "host-process-dev-unsafe".to_string(),
            workspace_path: workspace.display().to_string(),
            process_id: Some(child.id()),
        })
    }

    fn stop(&self, process_id: Option<u32>) -> anyhow::Result<()> {
        let Some(process_id) = process_id else {
            return Ok(());
        };
        let status = Command::new("kill")
            .arg("-TERM")
            .arg(process_id.to_string())
            .status()
            .context("terminate host-process agent")?;
        if !status.success() {
            bail!("failed to terminate host-process agent {process_id}");
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct StubRuntimeBackend;

impl RuntimeBackend for StubRuntimeBackend {
    fn start(
        &self,
        runtime_id: &str,
        _repository_path: &Path,
        _commit_oid: &str,
        _entrypoint: &str,
        _runtime_profile: &str,
        _environment: &[(String, String)],
    ) -> anyhow::Result<RuntimeLaunch> {
        Ok(RuntimeLaunch {
            backend: "stub-test".to_string(),
            workspace_path: format!("stub://{runtime_id}"),
            process_id: None,
        })
    }

    fn stop(&self, _process_id: Option<u32>) -> anyhow::Result<()> {
        Ok(())
    }
}

fn run(command: &mut Command, label: &str) -> anyhow::Result<()> {
    let output = command.output().with_context(|| label.to_string())?;
    if !output.status.success() {
        bail!(
            "{label} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn host_backend_checks_out_launches_and_stops_pinned_commit() -> anyhow::Result<()> {
        let root =
            std::env::temp_dir().join(format!("hephaistos-runtime-test-{}", crate::db::new_id()));
        let repository = root.join("repository");
        let runtimes = root.join("runtimes");
        fs::create_dir_all(repository.join("bin"))?;
        git(&repository, &["init", "--quiet"])?;
        let entrypoint = repository.join("bin/agent");
        fs::write(&entrypoint, "#!/bin/sh\nsleep 60\n")?;
        let mut permissions = fs::metadata(&entrypoint)?.permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&entrypoint, permissions)?;
        git(&repository, &["add", "."])?;
        git(
            &repository,
            &[
                "-c",
                "user.name=Hephaistos Test",
                "-c",
                "user.email=test@hephaistos.invalid",
                "commit",
                "--quiet",
                "-m",
                "agent v1",
            ],
        )?;
        let commit_oid = git_output(&repository, &["rev-parse", "HEAD"])?;

        let backend = HostProcessRuntimeBackend::new(&runtimes);
        let launch = backend.start(
            "runtime-one",
            &repository,
            &commit_oid,
            "bin/agent",
            "host-process-dev",
            &[],
        )?;
        assert_eq!(launch.backend, "host-process-dev-unsafe");
        assert!(Path::new(&launch.workspace_path).join("bin/agent").exists());
        backend.stop(launch.process_id)?;
        fs::remove_dir_all(root)?;
        Ok(())
    }

    fn git(repository: &Path, args: &[&str]) -> anyhow::Result<()> {
        let status = Command::new("git")
            .arg("-C")
            .arg(repository)
            .args(args)
            .status()?;
        anyhow::ensure!(status.success(), "git {} failed", args.join(" "));
        Ok(())
    }

    fn git_output(repository: &Path, args: &[&str]) -> anyhow::Result<String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(repository)
            .args(args)
            .output()?;
        anyhow::ensure!(output.status.success(), "git {} failed", args.join(" "));
        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }
}
