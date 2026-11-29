use super::{dns as dnsops, id_arg, s};
use crate::logic::{ingress, validate};
use crate::model::*;
use crate::server::guard::Guard;
use serde_json::{json, Map, Value};

fn base(g: &Guard) -> String {
    format!("/accounts/{}", g.account)
}

fn tunnel_from(v: &Value) -> Option<Tunnel> {
    Some(Tunnel {
        id: s(v, "id")?,
        name: s(v, "name")?,
        status: s(v, "status").unwrap_or_else(|| "inactive".into()),
        config_src: s(v, "config_src").unwrap_or_else(|| {
            if v.get("remote_config").and_then(Value::as_bool) == Some(true) {
                "cloudflare".into()
            } else {
                "local".into()
            }
        }),
        created_at: s(v, "created_at"),
        conns_active_at: s(v, "conns_active_at"),
    })
}

pub async fn list(g: &Guard) -> Result<Vec<Tunnel>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{}/cfd_tunnel", base(g)),
            &[("is_deleted", "false".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    let mut v: Vec<Tunnel> = rows
        .iter()
        .filter(|r| {
            s(r, "tun_type")
                .as_deref()
                .is_none_or(|t| t == "cfd_tunnel")
        })
        .filter_map(tunnel_from)
        .collect();
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(v)
}

pub async fn get(g: &Guard, id: &str) -> Result<Tunnel, AppError> {
    let id = id_arg("Tunnel", id)?;
    let v = g
        .app
        .cf
        .get_value(g.az(), &format!("{}/cfd_tunnel/{id}", base(g)), &[])
        .await
        .map_err(|e| g.map(e))?;
    tunnel_from(&v).ok_or_else(|| AppError::Upstream("Unexpected tunnel response.".into()))
}

pub async fn create(g: &Guard, name: &str) -> Result<Tunnel, AppError> {
    let name = validate::required("Tunnel name", name).map_err(AppError::Invalid)?;
    validate::max_len("Tunnel name", &name, 100).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .post(
            g.az(),
            &format!("{}/cfd_tunnel", base(g)),
            &json!({"name": name, "config_src": "cloudflare"}),
        )
        .await
        .map_err(|e| g.map(e))?;
    tunnel_from(&v).ok_or_else(|| {
        AppError::Upstream(
            "Tunnel created, but the response was unexpected. Reload the list.".into(),
        )
    })
}

pub async fn rename(g: &Guard, id: &str, name: &str) -> Result<Tunnel, AppError> {
    let id = id_arg("Tunnel", id)?;
    let name = validate::required("Tunnel name", name).map_err(AppError::Invalid)?;
    validate::max_len("Tunnel name", &name, 100).map_err(AppError::Invalid)?;
    let v = g
        .app
        .cf
        .patch(
            g.az(),
            &format!("{}/cfd_tunnel/{id}", base(g)),
            &json!({"name": name}),
        )
        .await
        .map_err(|e| g.map(e))?;
    tunnel_from(&v).ok_or_else(|| {
        AppError::Upstream("Renamed, but the response was unexpected. Reload the list.".into())
    })
}

pub async fn dependencies(g: &Guard, id: &str) -> Result<TunnelDeps, AppError> {
    let id = id_arg("Tunnel", id)?;
    let routes = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{}/teamnet/routes", base(g)),
            &[("tunnel_id", id.clone()), ("is_deleted", "false".into())],
        )
        .await;
    let private_routes = routes
        .map(|r| r.iter().filter_map(|x| s(x, "network")).collect())
        .unwrap_or_default();
    let hostnames = match get_config(g, &id).await {
        Ok(c) => c
            .ingress
            .iter()
            .filter_map(|r| r.hostname.clone())
            .collect(),
        Err(_) => vec![],
    };
    let connectors = connectors(g, &id).await.map(|c| c.len()).unwrap_or(0);
    Ok(TunnelDeps {
        hostnames,
        private_routes,
        connectors,
    })
}

/// Deleting needs the connectors stopped. Cloudflare reports it; we pass the reason through.
pub async fn delete(g: &Guard, id: &str) -> Result<(), AppError> {
    let id = id_arg("Tunnel", id)?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/cfd_tunnel/{id}", base(g)))
        .await
        .map_err(|e| match e {
            AppError::Invalid(m) | AppError::Upstream(m)
                if m.to_lowercase().contains("active connection")
                    || m.to_lowercase().contains("connections") =>
            {
                AppError::Conflict(format!(
                    "{m} Stop the cloudflared connectors for this tunnel first, then delete it."
                ))
            }
            other => g.map(other),
        })?;
    Ok(())
}

pub async fn connectors(g: &Guard, id: &str) -> Result<Vec<Connector>, AppError> {
    let id = id_arg("Tunnel", id)?;
    let v = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("{}/cfd_tunnel/{id}/connections", base(g)),
            &[],
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|c| {
                    Some(Connector {
                        id: s(c, "id")?,
                        version: s(c, "version"),
                        arch: s(c, "arch"),
                        run_at: s(c, "run_at"),
                        conns: c
                            .get("conns")
                            .and_then(Value::as_array)
                            .map(|a| {
                                a.iter()
                                    .map(|x| ConnectorConn {
                                        colo: s(x, "colo_name"),
                                        origin_ip: s(x, "origin_ip"),
                                        opened_at: s(x, "opened_at"),
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

/// The tunnel token is fetched on demand and returned only to the caller who asked.
pub async fn token(g: &Guard, id: &str) -> Result<String, AppError> {
    let id = id_arg("Tunnel", id)?;
    let v = g
        .app
        .cf
        .get_value(g.az(), &format!("{}/cfd_tunnel/{id}/token", base(g)), &[])
        .await
        .map_err(|e| g.map(e))?;
    v.as_str()
        .map(str::to_string)
        .ok_or_else(|| AppError::Upstream("Cloudflare did not return a token.".into()))
}

pub fn parse_config(v: &Value) -> TunnelConfig {
    let cfg = v
        .get("config")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let ingress = cfg
        .get("ingress")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|r| serde_json::from_value::<IngressRule>(r.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    let other: Map<String, Value> = cfg.into_iter().filter(|(k, _)| k != "ingress").collect();
    TunnelConfig {
        version: v.get("version").and_then(Value::as_i64),
        ingress,
        other,
    }
}

pub fn config_body(c: &TunnelConfig) -> Value {
    let mut cfg = c.other.clone();
    cfg.insert(
        "ingress".into(),
        serde_json::to_value(&c.ingress).unwrap_or(Value::Array(vec![])),
    );
    json!({ "config": Value::Object(cfg) })
}

pub async fn get_config(g: &Guard, id: &str) -> Result<TunnelConfig, AppError> {
    let id = id_arg("Tunnel", id)?;
    let v = g
        .app
        .cf
        .get_value(
            g.az(),
            &format!("{}/cfd_tunnel/{id}/configurations", base(g)),
            &[],
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(parse_config(&v))
}

/// GET latest, refuse when it moved since the editor loaded it, merge one change, PUT the whole
/// config, read it back, then (optionally) publish the DNS record.
pub async fn save_ingress(
    g: &Guard,
    id: &str,
    base_version: Option<i64>,
    op: IngressOp,
    publish: Option<PublishOpts>,
) -> Result<SaveIngressResult, AppError> {
    let id = id_arg("Tunnel", id)?;
    let t = get(g, &id).await?;
    if t.config_src != "cloudflare" {
        return Err(AppError::Invalid("This tunnel is managed locally (config file). FlareArc edits remotely managed tunnels only.".into()));
    }
    let mut cfg = get_config(g, &id).await?;
    if base_version.is_some() && cfg.version != base_version {
        return Err(AppError::Conflict("This tunnel's configuration changed elsewhere (for example in the Cloudflare dashboard). Reload to see the latest, then repeat your change.".into()));
    }
    let hostname_for_dns = match &op {
        IngressOp::Upsert { rule, .. } => {
            rule.hostname.clone().map(|h| h.trim().to_ascii_lowercase())
        }
        _ => None,
    };
    ingress::apply(&mut cfg.ingress, op).map_err(AppError::Conflict)?;
    // DNS is checked before the ingress is written so a refused conflict leaves nothing half done.
    let mut dns_out = None;
    if let (Some(p), Some(host)) = (&publish, &hostname_for_dns) {
        if let Some(zone) = &p.zone_id {
            let z = g.zone(zone).await?;
            if !validate::in_zone(host, &z.name) {
                return Err(AppError::Invalid(format!(
                    "{host} is not inside the zone {}.",
                    z.name
                )));
            }
            let existing = dnsops::by_name(g, &z.id, host).await?;
            if let crate::logic::dns::DnsPlan::Conflict { content, .. } =
                crate::logic::dns::plan_tunnel_cname(&existing, host, &id)
            {
                if !p.replace_conflicting_dns {
                    return Err(AppError::Conflict(format!("{host} already has a CNAME pointing to {content}. Confirm to replace it, or publish without DNS.")));
                }
            }
        }
    }
    g.app
        .cf
        .put(
            g.az(),
            &format!("{}/cfd_tunnel/{id}/configurations", base(g)),
            &config_body(&cfg),
        )
        .await
        .map_err(|e| g.map(e))?;
    let saved = get_config(g, &id).await?;
    if let (Some(p), Some(host)) = (publish, hostname_for_dns) {
        if let Some(zone) = p.zone_id {
            dns_out = Some(
                dnsops::publish_tunnel_cname(g, &zone, &host, &id, p.replace_conflicting_dns)
                    .await?,
            );
        }
    }
    Ok(SaveIngressResult {
        config: saved,
        dns: dns_out,
    })
}

// ------------------------------------------------------------ private routes

fn route_from(v: &Value) -> Option<PrivateRoute> {
    Some(PrivateRoute {
        id: s(v, "id")?,
        network: s(v, "network")?,
        tunnel_id: s(v, "tunnel_id"),
        tunnel_name: s(v, "tunnel_name"),
        comment: s(v, "comment").filter(|c| !c.is_empty()),
        virtual_network_id: s(v, "virtual_network_id"),
        virtual_network_name: s(v, "virtual_network_name"),
    })
}

pub async fn routes(g: &Guard) -> Result<Vec<PrivateRoute>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{}/teamnet/routes", base(g)),
            &[("is_deleted", "false".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows.iter().filter_map(route_from).collect())
}

pub async fn virtual_networks(g: &Guard) -> Result<Vec<VirtualNetwork>, AppError> {
    let rows = g
        .app
        .cf
        .get_all(
            g.az(),
            &format!("{}/teamnet/virtual_networks", base(g)),
            &[("is_deleted", "false".into())],
        )
        .await
        .map_err(|e| g.map(e))?;
    Ok(rows
        .iter()
        .filter_map(|v| {
            Some(VirtualNetwork {
                id: s(v, "id")?,
                name: s(v, "name")?,
                is_default: v
                    .get("is_default_network")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        })
        .collect())
}

fn route_body(i: &PrivateRouteInput, with_tunnel: bool) -> Result<Value, AppError> {
    let network = validate::cidr(&i.network).map_err(AppError::Invalid)?;
    validate::max_len("Comment", &i.comment, 100).map_err(AppError::Invalid)?;
    let mut m = json!({"network": network, "comment": i.comment.trim()});
    if with_tunnel {
        m["tunnel_id"] = json!(id_arg("Tunnel", &i.tunnel_id)?);
    }
    if let Some(v) = i.virtual_network_id.as_deref().filter(|v| !v.is_empty()) {
        m["virtual_network_id"] = json!(id_arg("Virtual network", v)?);
    }
    Ok(m)
}

pub async fn create_route(g: &Guard, i: PrivateRouteInput) -> Result<(), AppError> {
    let body = route_body(&i, true)?;
    g.app.cf.post(g.az(), &format!("{}/teamnet/routes", base(g)), &body).await.map_err(|e| match e {
        AppError::Invalid(m) | AppError::Conflict(m) if m.to_lowercase().contains("exist") || m.to_lowercase().contains("overlap") => AppError::Conflict(format!("{m} A route for this network (or an overlapping one) already exists in this virtual network.")),
        o => g.map(o),
    })?;
    Ok(())
}

pub async fn update_route(g: &Guard, route_id: &str, i: PrivateRouteInput) -> Result<(), AppError> {
    let rid = id_arg("Route", route_id)?;
    let body = route_body(&i, !i.tunnel_id.is_empty())?;
    g.app
        .cf
        .patch(g.az(), &format!("{}/teamnet/routes/{rid}", base(g)), &body)
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

pub async fn delete_route(g: &Guard, route_id: &str) -> Result<(), AppError> {
    let rid = id_arg("Route", route_id)?;
    g.app
        .cf
        .delete(g.az(), &format!("{}/teamnet/routes/{rid}", base(g)))
        .await
        .map_err(|e| g.map(e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trip_keeps_unknown_keys() {
        let v = json!({"version": 7, "config": {
            "ingress": [
                {"hostname": "a.example.com", "service": "http://localhost:80", "originRequest": {"noTLSVerify": true}, "futureField": 1},
                {"service": "http_status:404"}
            ],
            "warp-routing": {"enabled": true},
            "originRequest": {"connectTimeout": 10}
        }});
        let c = parse_config(&v);
        assert_eq!(c.version, Some(7));
        assert_eq!(c.ingress.len(), 2);
        assert!(c.ingress[1].is_catch_all());
        let body = config_body(&c);
        assert_eq!(body["config"]["ingress"][0]["futureField"], json!(1));
        assert_eq!(
            body["config"]["ingress"][0]["originRequest"]["noTLSVerify"],
            json!(true)
        );
        assert_eq!(body["config"]["warp-routing"]["enabled"], json!(true));
        assert_eq!(body["config"]["originRequest"]["connectTimeout"], json!(10));
        assert!(body["config"]["ingress"][1].get("hostname").is_none());
    }

    #[test]
    fn empty_config_is_handled() {
        let c = parse_config(&json!({"config": null}));
        assert!(c.ingress.is_empty() && c.other.is_empty());
        let c = parse_config(&Value::Null);
        assert_eq!(c.version, None);
    }

    #[test]
    fn tunnel_parsing_prefers_config_src() {
        let t = tunnel_from(&json!({"id":"i","name":"n","status":"healthy","config_src":"local"}))
            .unwrap();
        assert_eq!(t.config_src, "local");
        let t = tunnel_from(&json!({"id":"i","name":"n","remote_config":true})).unwrap();
        assert_eq!(t.config_src, "cloudflare");
        assert_eq!(t.status, "inactive");
        assert!(tunnel_from(&json!({"name":"x"})).is_none());
    }

    #[test]
    fn route_body_validates_and_normalises() {
        let i = PrivateRouteInput {
            network: "10.1.0.5".into(),
            tunnel_id: "a".repeat(32),
            comment: " lab ".into(),
            virtual_network_id: None,
        };
        let b = route_body(&i, true).unwrap();
        assert_eq!(b["network"], json!("10.1.0.5/32"));
        assert_eq!(b["comment"], json!("lab"));
        let bad = PrivateRouteInput {
            network: "10.1.0.0/40".into(),
            ..i.clone()
        };
        assert!(route_body(&bad, true).is_err());
        let bad_t = PrivateRouteInput {
            tunnel_id: "../x".into(),
            ..i
        };
        assert!(route_body(&bad_t, true).is_err());
    }
}
