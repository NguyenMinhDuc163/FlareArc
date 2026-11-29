//! cloudflared install and run commands per OS. Sources: Cloudflare Tunnel downloads page and
//! pkg.cloudflare.com. Commands are text only; nothing here is ever executed.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Os {
    Debian,
    Rhel,
    Windows,
    MacOs,
    Docker,
    Compose,
}

impl Os {
    pub const ALL: [Os; 6] = [
        Os::Debian,
        Os::Rhel,
        Os::Windows,
        Os::MacOs,
        Os::Docker,
        Os::Compose,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Os::Debian => "Debian / Ubuntu",
            Os::Rhel => "RHEL / Fedora",
            Os::Windows => "Windows",
            Os::MacOs => "macOS",
            Os::Docker => "Docker",
            Os::Compose => "Docker Compose",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Os::Debian => "debian",
            Os::Rhel => "rhel",
            Os::Windows => "windows",
            Os::MacOs => "macos",
            Os::Docker => "docker",
            Os::Compose => "compose",
        }
    }

    pub fn from_key(k: &str) -> Option<Os> {
        Os::ALL.into_iter().find(|o| o.key() == k)
    }

    /// Architectures offered for the OS. Package repositories pick the CPU themselves,
    /// so only direct downloads need a choice.
    pub fn arches(self) -> &'static [Arch] {
        match self {
            Os::Debian | Os::Rhel => &[Arch::Amd64, Arch::Arm64, Arch::Arm, Arch::X86],
            Os::Windows => &[Arch::Amd64, Arch::X86],
            Os::MacOs => &[Arch::Arm64, Arch::Amd64],
            Os::Docker | Os::Compose => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arch {
    Amd64,
    Arm64,
    Arm,
    X86,
}

impl Arch {
    pub fn label(self) -> &'static str {
        match self {
            Arch::Amd64 => "x86-64",
            Arch::Arm64 => "ARM64",
            Arch::Arm => "ARM 32-bit",
            Arch::X86 => "x86 32-bit",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Arch::Amd64 => "amd64",
            Arch::Arm64 => "arm64",
            Arch::Arm => "arm",
            Arch::X86 => "386",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub title: String,
    pub body: String,
}

pub const TOKEN_PLACEHOLDER: &str = "<TUNNEL_TOKEN>";

/// Shell-safe token substitution. Tunnel tokens are base64 JSON, but anything unexpected
/// falls back to the placeholder so a malformed value can never break out of the command.
fn tok(token: Option<&str>) -> &str {
    match token {
        Some(t)
            if !t.is_empty()
                && t.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'=' | b'_' | b'-' | b'+' | b'/')
                }) =>
        {
            t
        }
        _ => TOKEN_PLACEHOLDER,
    }
}

pub fn steps(os: Os, arch: Arch, token: Option<&str>) -> Vec<Step> {
    let t = tok(token);
    let s = |title: &str, body: String| Step {
        title: title.to_string(),
        body,
    };
    match os {
        Os::Debian => vec![
            s(
                "Add the Cloudflare package repository",
                "sudo mkdir -p --mode=0755 /usr/share/keyrings\n\
                 curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg | sudo tee /usr/share/keyrings/cloudflare-main.gpg >/dev/null\n\
                 echo 'deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main' | sudo tee /etc/apt/sources.list.d/cloudflared.list"
                    .into(),
            ),
            s("Install cloudflared", "sudo apt-get update && sudo apt-get install cloudflared".into()),
            s("Register the connector as a service", format!("sudo cloudflared service install {t}")),
            s(
                "No package repository? Install the .deb directly",
                format!(
                    "curl -fsSL -o cloudflared.deb https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-{}.deb\nsudo dpkg -i cloudflared.deb",
                    arch.key()
                ),
            ),
        ],
        Os::Rhel => {
            let rpm_arch = match arch {
                Arch::Amd64 => "x86_64",
                Arch::Arm64 => "aarch64",
                Arch::Arm => "arm",
                Arch::X86 => "386",
            };
            vec![
                s(
                    "Add the Cloudflare package repository",
                    "curl -fsSl https://pkg.cloudflare.com/cloudflared.repo | sudo tee /etc/yum.repos.d/cloudflared.repo".into(),
                ),
                s("Install cloudflared", "sudo yum update && sudo yum install cloudflared".into()),
                s("Register the connector as a service", format!("sudo cloudflared service install {t}")),
                s(
                    "No package repository? Install the .rpm directly",
                    format!(
                        "sudo rpm -ivh https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-{rpm_arch}.rpm"
                    ),
                ),
            ]
        }
        Os::MacOs => vec![
            s("Install cloudflared with Homebrew", "brew install cloudflared".into()),
            s("Register the connector as a service", format!("sudo cloudflared service install {t}")),
            s(
                "No Homebrew? Download the binary",
                format!(
                    "curl -fsSL https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-darwin-{}.tgz | tar -xz",
                    if arch == Arch::Arm64 { "arm64" } else { "amd64" }
                ),
            ),
        ],
        Os::Windows => vec![
            s("Install cloudflared (PowerShell, administrator)", "winget install --id Cloudflare.cloudflared".into()),
            s("Register the connector as a service", format!("cloudflared.exe service install {t}")),
            s(
                "No winget? Download the installer",
                format!(
                    "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-windows-{}.msi",
                    if arch == Arch::X86 { "386" } else { "amd64" }
                ),
            ),
        ],
        Os::Docker => vec![s(
            "Run the connector",
            format!("docker run -d --name cloudflared --restart unless-stopped cloudflare/cloudflared:latest tunnel --no-autoupdate run --token {t}"),
        )],
        Os::Compose => vec![s(
            "docker-compose.yml",
            format!(
                "services:\n  cloudflared:\n    image: cloudflare/cloudflared:latest\n    container_name: cloudflared\n    restart: unless-stopped\n    command: tunnel --no-autoupdate run\n    environment:\n      - TUNNEL_TOKEN={t}\n"
            ),
        )],
    }
}

/// The commands joined for one-click copy.
pub fn script(os: Os, arch: Arch, token: Option<&str>) -> String {
    steps(os, arch, token)
        .into_iter()
        .map(|s| s.body)
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_service_command_uses_token() {
        let st = steps(Os::Debian, Arch::Amd64, Some("eyJhIjoiYWJjIn0="));
        assert!(st
            .iter()
            .any(|s| s.body == "sudo cloudflared service install eyJhIjoiYWJjIn0="));
        assert!(st[0]
            .body
            .contains("pkg.cloudflare.com/cloudflared any main"));
    }

    #[test]
    fn placeholder_when_token_hidden_or_hostile() {
        let st = steps(Os::Docker, Arch::Amd64, None);
        assert!(st[0].body.ends_with("--token <TUNNEL_TOKEN>"));
        let st = steps(Os::Docker, Arch::Amd64, Some("x; rm -rf /"));
        assert!(st[0].body.ends_with("--token <TUNNEL_TOKEN>"));
        assert!(!st[0].body.contains("rm -rf"));
    }

    #[test]
    fn os_commands_do_not_mix() {
        let win = script(Os::Windows, Arch::Amd64, None);
        assert!(win.contains("cloudflared.exe service install"));
        assert!(!win.contains("sudo"));
        let lin = script(Os::Rhel, Arch::Arm64, None);
        assert!(lin.contains("cloudflared-linux-aarch64.rpm"));
        assert!(!lin.contains(".exe"));
        let mac = script(Os::MacOs, Arch::Arm64, None);
        assert!(mac.contains("brew install cloudflared") && mac.contains("darwin-arm64"));
    }

    #[test]
    fn compose_is_valid_yaml_shape() {
        let c = script(Os::Compose, Arch::Amd64, Some("abc123"));
        assert!(c.starts_with("services:\n  cloudflared:\n"));
        assert!(c.contains("TUNNEL_TOKEN=abc123"));
        assert!(c.contains("command: tunnel --no-autoupdate run"));
    }

    #[test]
    fn arch_selection_per_os() {
        assert!(Os::Docker.arches().is_empty());
        assert!(Os::Debian.arches().contains(&Arch::Arm64));
        assert_eq!(Os::from_key("macos"), Some(Os::MacOs));
        assert_eq!(Os::from_key("nope"), None);
    }
}
