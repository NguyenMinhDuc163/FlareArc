//! Deterministic repository detection and deploy input validation. Repository files are data only.

use crate::cloud_deploy::*;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};

const MAX_FILE_BYTES: usize = 512 * 1024;

pub fn project_name(value: &str) -> Result<String, String> {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty() || value.len() > 58 {
        return Err("Project name must be between 1 and 58 characters.".into());
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        || !value.as_bytes()[0].is_ascii_alphanumeric()
    {
        return Err(
            "Use lowercase letters, numbers and hyphens; start with a letter or number.".into(),
        );
    }
    Ok(value)
}

pub fn relative_path(label: &str, value: &str, empty_ok: bool) -> Result<String, String> {
    let value = value.trim().trim_matches('/');
    if value.is_empty() && empty_ok {
        return Ok(String::new());
    }
    if value.is_empty()
        || value.starts_with('.') && value.split('/').any(|p| p == "..")
        || value
            .split('/')
            .any(|p| p.is_empty() || p == "." || p == "..")
        || value.contains(['\\', '\0'])
    {
        return Err(format!(
            "{label} must be a relative path inside the repository."
        ));
    }
    Ok(value.to_string())
}

pub fn validate_config(mut c: ProjectConfig) -> Result<ProjectConfig, String> {
    c.name = project_name(&c.name)?;
    if c.package_manager
        .as_deref()
        .is_some_and(|manager| !matches!(manager, "npm" | "yarn" | "pnpm" | "bun"))
    {
        return Err("Choose npm, Yarn, pnpm or Bun.".into());
    }
    for version in [&c.package_manager_version, &c.node_version]
        .into_iter()
        .flatten()
    {
        if version.is_empty()
            || version.len() > 64
            || !version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        {
            return Err("Use a version number such as 1.22.22 or 22.".into());
        }
    }
    c.root_dir = relative_path("Root directory", &c.root_dir, true)?;
    c.output_dir = relative_path(
        "Output directory",
        &c.output_dir,
        c.platform == DeployPlatform::Workers,
    )?;
    if c.production_branch.trim().is_empty()
        || c.production_branch.len() > 255
        || c.production_branch.contains("..")
    {
        return Err("Choose a valid production branch.".into());
    }
    if c.build_command.len() > 500 || c.deploy_command.len() > 500 {
        return Err("Build and deploy commands must be 500 characters or fewer.".into());
    }
    if c.repository.private {
        return Err("Private repositories require the operator GitHub App connection.".into());
    }
    Ok(c)
}

fn file_map(files: &[RepoFile]) -> HashMap<&str, &str> {
    files
        .iter()
        .filter(|f| f.content.len() <= MAX_FILE_BYTES)
        .map(|f| (f.path.as_str(), f.content.as_str()))
        .collect()
}

fn has_dep(package: &Value, name: &str) -> bool {
    ["dependencies", "devDependencies"].iter().any(|key| {
        package
            .get(key)
            .and_then(Value::as_object)
            .is_some_and(|m| m.contains_key(name))
    })
}

fn script(package: &Value, name: &str) -> Option<String> {
    package
        .pointer(&format!("/scripts/{name}"))
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn env_names(content: Option<&&str>) -> Vec<String> {
    let mut names = BTreeSet::new();
    if let Some(content) = content {
        for line in content.lines().take(200) {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((name, _)) = line.split_once('=') {
                let name = name.trim();
                if !name.is_empty()
                    && name.len() <= 100
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                {
                    names.insert(name.to_string());
                }
            }
        }
    }
    names.into_iter().collect()
}

pub fn detect(files: &[RepoFile]) -> DetectionResult {
    let map = file_map(files);
    let package: Value = map
        .get("package.json")
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or(Value::Null);
    let mut r = DetectionResult {
        compatible: true,
        confidence: "medium".into(),
        platform: DeployPlatform::Pages,
        ..Default::default()
    };
    r.environment_names = env_names(map.get(".env.example"));
    r.package_managers = [
        ("package-lock.json", "npm"),
        ("yarn.lock", "yarn"),
        ("pnpm-lock.yaml", "pnpm"),
        ("bun.lockb", "bun"),
    ]
    .into_iter()
    .filter(|(path, _)| map.contains_key(path))
    .map(|(_, manager)| manager.to_string())
    .collect();
    r.package_manager = package
        .get("packageManager")
        .and_then(Value::as_str)
        .map(|v| v.split('@').next().unwrap_or(v).to_string())
        .or_else(|| {
            let locks = [
                ("pnpm-lock.yaml", "pnpm"),
                ("yarn.lock", "yarn"),
                ("bun.lockb", "bun"),
                ("package-lock.json", "npm"),
            ];
            let found: Vec<_> = locks.iter().filter(|(p, _)| map.contains_key(*p)).collect();
            if found.len() > 1 {
                r.warnings
                    .push("Multiple lockfiles were found; verify the package manager.".into());
            }
            found.first().map(|(_, p)| p.to_string())
        });
    r.package_manager_version = package
        .get("packageManager")
        .and_then(Value::as_str)
        .and_then(|value| {
            value
                .split_once('@')
                .map(|(_, version)| version.split('+').next().unwrap_or(version).to_string())
        })
        .or_else(|| {
            (r.package_manager.as_deref() == Some("yarn")
                && map
                    .get("yarn.lock")
                    .is_some_and(|content| content.contains("# yarn lockfile v1")))
            .then(|| "1.22.22".into())
        });
    if let Some(manager) = r.package_manager.as_ref() {
        if !r.package_managers.contains(manager) {
            r.package_managers.push(manager.clone());
        }
        r.evidence.push(format!(
            "Package manager: {manager}{}.",
            r.package_manager_version
                .as_ref()
                .map(|version| format!(" {version}"))
                .unwrap_or_default()
        ));
    }
    r.node_version = package
        .pointer("/engines/node")
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| map.get(".nvmrc").map(|v| v.trim().to_string()));
    let run = |name: &str| {
        script(&package, name).map(|_| {
            let manager = r.package_manager.as_deref().unwrap_or("npm");
            format!("{manager} run {name}")
        })
    };

    if let Some(wrangler) = map
        .get("wrangler.json")
        .or_else(|| map.get("wrangler.jsonc"))
        .or_else(|| map.get("wrangler.toml"))
    {
        r.preset = "workers".into();
        r.framework = "Cloudflare Workers".into();
        r.platform = DeployPlatform::Workers;
        r.confidence = "high".into();
        r.build_command = run("build").unwrap_or_default();
        r.deploy_command = run("deploy").unwrap_or_else(|| "npx wrangler deploy".into());
        r.evidence
            .push("Wrangler configuration declares a Worker deployment.".into());
        if wrangler.contains("assets") {
            r.evidence
                .push("Wrangler static assets configuration is present.".into());
        }
    } else if has_dep(&package, "hono") {
        r.preset = "hono".into();
        r.framework = "Hono".into();
        r.platform = DeployPlatform::Workers;
        r.confidence = "high".into();
        r.build_command = run("build").unwrap_or_default();
        r.deploy_command = run("deploy").unwrap_or_else(|| "npx wrangler deploy".into());
        r.evidence.push("package.json includes Hono.".into());
    } else if has_dep(&package, "next") {
        r.preset = "next".into();
        r.framework = "Next.js".into();
        r.build_command = run("build").unwrap_or_else(|| "npm run build".into());
        let exported = map
            .iter()
            .filter(|(p, _)| p.starts_with("next.config."))
            .any(|(_, c)| c.contains("output") && c.contains("export"));
        if exported {
            r.output_dir = "out".into();
            r.evidence
                .push("Next.js config declares output: export.".into());
            r.confidence = "high".into();
        } else {
            r.platform = DeployPlatform::Workers;
            r.compatible = false;
            r.warnings.push("Next.js is not configured for static export. Add the supported Cloudflare adapter/runtime before deploying to Workers.".into());
        }
    } else if has_dep(&package, "nuxt") {
        r.preset = "nuxt".into();
        r.framework = "Nuxt".into();
        r.platform = DeployPlatform::Workers;
        r.compatible = false;
        r.build_command = run("generate")
            .or_else(|| run("build"))
            .unwrap_or_else(|| "npm run build".into());
        r.output_dir = ".output/public".into();
        r.warnings.push(
            "Confirm the Nuxt Cloudflare adapter or static generate contract before deploy.".into(),
        );
    } else if has_dep(&package, "astro") {
        r.preset = "astro".into();
        r.framework = "Astro".into();
        r.build_command = run("build").unwrap_or_else(|| "npm run build".into());
        r.output_dir = "dist".into();
        r.evidence.push("package.json includes Astro.".into());
        if map
            .iter()
            .filter(|(p, _)| p.starts_with("astro.config."))
            .any(|(_, c)| c.contains("cloudflare"))
        {
            r.platform = DeployPlatform::Workers;
            r.confidence = "high".into();
            r.evidence
                .push("Astro Cloudflare adapter is configured.".into());
        }
    } else if has_dep(&package, "vitepress") {
        r.preset = "vitepress".into();
        r.framework = "VitePress".into();
        r.build_command = run("docs:build")
            .or_else(|| run("build"))
            .unwrap_or_else(|| "npm run docs:build".into());
        r.output_dir = ".vitepress/dist".into();
        r.evidence.push("package.json includes VitePress.".into());
    } else if has_dep(&package, "vite")
        || has_dep(&package, "react")
        || has_dep(&package, "vue")
        || has_dep(&package, "svelte")
    {
        r.preset = "vite".into();
        r.framework = if has_dep(&package, "react") {
            "React"
        } else if has_dep(&package, "vue") {
            "Vue"
        } else if has_dep(&package, "svelte") {
            "Svelte"
        } else {
            "Vite"
        }
        .into();
        r.build_command = run("build").unwrap_or_else(|| "npm run build".into());
        r.output_dir = "dist".into();
        r.evidence
            .push("package.json declares a Vite-compatible frontend.".into());
    } else if map.contains_key("angular.json") {
        r.preset = "angular".into();
        r.framework = "Angular".into();
        r.build_command = run("build").unwrap_or_else(|| "npm run build".into());
        r.output_dir = "dist".into();
        r.warnings
            .push("Verify Angular outputPath and its browser subdirectory.".into());
    } else if map
        .keys()
        .any(|p| p.ends_with("hugo.toml") || p.ends_with("config.toml"))
    {
        r.preset = "hugo".into();
        r.framework = "Hugo".into();
        r.build_command = "hugo".into();
        r.output_dir = "public".into();
        r.evidence
            .push("A Hugo configuration file is present.".into());
    } else if map.contains_key("index.html") {
        r.preset = "static".into();
        r.framework = "Static HTML".into();
        r.output_dir = ".".into();
        r.evidence
            .push("index.html is present and no build framework was detected.".into());
        r.confidence = "high".into();
    } else if map.contains_key("requirements.txt")
        || map.contains_key("manage.py")
        || map.contains_key("pom.xml")
    {
        r.preset = "server".into();
        r.framework = "Server application".into();
        r.compatible = false;
        r.warnings.push("This repository needs a long-running server or container and cannot use this static/Git deploy flow directly.".into());
    } else {
        r.preset = "unknown".into();
        r.framework = "Unknown".into();
        r.compatible = false;
        r.warnings.push("No supported build or static entrypoint was detected. Choose a root and verify the provider configuration.".into());
    }
    if r.platform == DeployPlatform::Pages
        && matches!(
            r.preset.as_str(),
            "static" | "vite" | "astro" | "vitepress" | "angular" | "hugo"
        )
    {
        r.evidence.push("Static output is compatible with Pages; Workers Static Assets is recommended for new projects when the repository has a Worker deploy contract.".into());
    }
    r
}
