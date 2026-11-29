//! Quick Deploy planning. Order matters: a protected service gets its Access app and policy
//! before the hostname is routed or published, so it is never reachable unprotected.

use super::{ingress, validate};
use crate::model::{DeployInput, DeployReport, DeployStep, StepStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKey {
    Tunnel,
    Access,
    Ingress,
    Dns,
}

impl StepKey {
    pub fn key(self) -> &'static str {
        match self {
            StepKey::Tunnel => "tunnel",
            StepKey::Access => "access",
            StepKey::Ingress => "ingress",
            StepKey::Dns => "dns",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            StepKey::Tunnel => "Create tunnel",
            StepKey::Access => "Protect with Access",
            StepKey::Ingress => "Route hostname to origin",
            StepKey::Dns => "Publish DNS record",
        }
    }
}

pub fn validate_input(mut i: DeployInput, zone_name: &str) -> Result<DeployInput, String> {
    i.service_name = validate::required("Service name", &i.service_name)?;
    validate::max_len("Service name", &i.service_name, 64)?;
    i.hostname = validate::hostname(&i.hostname, false)?;
    if !validate::in_zone(&i.hostname, zone_name) {
        return Err(format!(
            "{} is not inside the zone {zone_name}.",
            i.hostname
        ));
    }
    if !ingress::PROTOCOLS.contains(&i.protocol.as_str()) {
        return Err("Choose a protocol: http, https, ssh, rdp, tcp or vnc.".into());
    }
    i.origin_host = validate::required("Origin host", &i.origin_host)?;
    ingress::service_url(&i.protocol, &i.origin_host, i.origin_port)?;
    match (&i.tunnel_id, i.new_tunnel_name.trim()) {
        (Some(id), _) => {
            validate::cf_id("Tunnel", id)?;
        }
        (None, "") => return Err("Pick a tunnel or name a new one.".into()),
        (None, n) => validate::max_len("Tunnel name", n, 100)?,
    }
    i.emails = i
        .emails
        .iter()
        .map(|e| validate::email(e))
        .collect::<Result<_, _>>()?;
    i.email_domains = i
        .email_domains
        .iter()
        .map(|d| validate::hostname(d.trim_start_matches('@'), false))
        .collect::<Result<_, _>>()?;
    if i.protect {
        if i.emails.is_empty() && i.email_domains.is_empty() && i.existing_policy_ids.is_empty() {
            return Err(
                "Protected services need at least one allowed email, domain or existing policy."
                    .into(),
            );
        }
        i.session_duration = validate::session_duration(if i.session_duration.is_empty() {
            "24h"
        } else {
            &i.session_duration
        })?;
    }
    if i.browser_access && !matches!(i.protocol.as_str(), "ssh" | "vnc") {
        return Err("Browser access is available for SSH and VNC origins.".into());
    }
    if i.browser_access && !i.protect {
        return Err("Browser access needs Access protection.".into());
    }
    Ok(i)
}

pub fn plan(i: &DeployInput) -> Vec<StepKey> {
    let mut v = Vec::new();
    if i.tunnel_id.is_none() {
        v.push(StepKey::Tunnel);
    }
    if i.protect {
        v.push(StepKey::Access);
    }
    v.push(StepKey::Ingress);
    v.push(StepKey::Dns);
    v
}

/// Collects step outcomes. After the first failure every later step is marked skipped.
pub struct Reporter {
    pub report: DeployReport,
    failed: Option<String>,
}

impl Reporter {
    pub fn new(input: &DeployInput) -> Self {
        let steps = plan(input)
            .into_iter()
            .map(|k| DeployStep {
                key: k.key().into(),
                label: k.label().into(),
                status: StepStatus::Pending,
                detail: String::new(),
                resource_id: None,
            })
            .collect();
        Reporter {
            report: DeployReport {
                steps,
                hostname: input.hostname.clone(),
                ..Default::default()
            },
            failed: None,
        }
    }

    pub fn should_run(&self) -> bool {
        self.failed.is_none()
    }

    pub fn record(&mut self, key: StepKey, outcome: Result<(String, Option<String>), String>) {
        let Some(step) = self.report.steps.iter_mut().find(|s| s.key == key.key()) else {
            return;
        };
        match outcome {
            Ok((detail, id)) => {
                step.status = StepStatus::Done;
                step.detail = detail;
                step.resource_id = id;
            }
            Err(e) => {
                step.status = StepStatus::Failed;
                step.detail = e;
                self.failed = Some(key.label().to_string());
            }
        }
    }

    pub fn skip(&mut self, key: StepKey, why: &str) {
        if let Some(step) = self.report.steps.iter_mut().find(|s| s.key == key.key()) {
            step.status = StepStatus::Skipped;
            step.detail = why.into();
        }
    }

    pub fn finish(mut self) -> DeployReport {
        if let Some(f) = &self.failed {
            for s in self
                .report
                .steps
                .iter_mut()
                .filter(|s| s.status == StepStatus::Pending)
            {
                s.status = StepStatus::Skipped;
                s.detail = format!("Not run because \"{f}\" failed.");
            }
        }
        self.report.ok = self.failed.is_none();
        self.report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> DeployInput {
        DeployInput {
            new_tunnel_name: "home".into(),
            service_name: "Grafana".into(),
            zone_id: "a".repeat(32),
            hostname: "grafana.example.com".into(),
            protocol: "http".into(),
            origin_host: "localhost".into(),
            origin_port: 3000,
            protect: true,
            emails: vec!["me@example.com".into()],
            session_duration: "24h".into(),
            ..Default::default()
        }
    }

    #[test]
    fn protection_comes_before_publication() {
        let order = plan(&input());
        let at = |k| order.iter().position(|x| *x == k).unwrap();
        assert!(at(StepKey::Access) < at(StepKey::Ingress));
        assert!(at(StepKey::Access) < at(StepKey::Dns));
        assert_eq!(order[0], StepKey::Tunnel);
    }

    #[test]
    fn existing_tunnel_and_public_service_skip_steps() {
        let mut i = input();
        i.tunnel_id = Some("a".repeat(32));
        i.protect = false;
        assert_eq!(plan(&i), vec![StepKey::Ingress, StepKey::Dns]);
    }

    #[test]
    fn protected_service_needs_an_allow_rule() {
        let mut i = input();
        i.emails.clear();
        assert!(validate_input(i.clone(), "example.com").is_err());
        i.existing_policy_ids = vec!["p".repeat(32)];
        assert!(validate_input(i, "example.com").is_ok());
    }

    #[test]
    fn hostname_must_be_in_zone() {
        let mut i = input();
        i.hostname = "grafana.other.net".into();
        assert!(validate_input(i, "example.com").is_err());
    }

    #[test]
    fn browser_access_rules() {
        let mut i = input();
        i.browser_access = true;
        assert!(validate_input(i.clone(), "example.com").is_err());
        i.protocol = "ssh".into();
        i.origin_port = 22;
        assert!(validate_input(i.clone(), "example.com").is_ok());
        i.protect = false;
        assert!(validate_input(i, "example.com").is_err());
    }

    #[test]
    fn failure_stops_the_run_and_keeps_ids() {
        let i = input();
        let mut r = Reporter::new(&i);
        r.record(StepKey::Tunnel, Ok(("Created".into(), Some("t-1".into()))));
        assert!(r.should_run());
        r.record(StepKey::Access, Err("403".into()));
        assert!(!r.should_run());
        let rep = r.finish();
        assert!(!rep.ok);
        let st = |k: &str| rep.steps.iter().find(|s| s.key == k).unwrap();
        assert_eq!(st("tunnel").status, StepStatus::Done);
        assert_eq!(st("tunnel").resource_id.as_deref(), Some("t-1"));
        assert_eq!(st("access").status, StepStatus::Failed);
        assert_eq!(st("ingress").status, StepStatus::Skipped);
        assert_eq!(st("dns").status, StepStatus::Skipped);
        assert!(st("dns").detail.contains("Protect with Access"));
    }

    #[test]
    fn success_marks_report_ok() {
        let mut i = input();
        i.protect = false;
        let mut r = Reporter::new(&i);
        for k in plan(&i) {
            r.record(k, Ok(("ok".into(), None)));
        }
        assert!(r.finish().ok);
    }
}
