//! Core comparison engine for grant-sieve.
//!
//! Snapshots declare a finite universe of concrete resources and actions. Grant
//! patterns are evaluated over each snapshot's own universe, which makes every
//! reported permission reproducible and exposes newly inventoried resources
//! without pretending that a wildcard has meaning outside an inventory.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use thiserror::Error;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

/// The only snapshot schema supported by this release.
pub const SNAPSHOT_VERSION: u32 = 1;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u32,
    pub as_of: String,
    pub resources: Vec<String>,
    pub actions: Vec<String>,
    pub grants: Vec<Grant>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Grant {
    pub id: String,
    pub principal: String,
    pub resource: String,
    pub actions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct Permission {
    pub principal: String,
    pub resource: String,
    pub action: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct PermissionChange {
    #[serde(flatten)]
    pub permission: Permission,
    pub evidence_grant_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct ExpiryExtension {
    pub grant_id: String,
    pub principal: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Comparison {
    pub before_as_of: String,
    pub after_as_of: String,
    pub added: Vec<PermissionChange>,
    pub removed: Vec<PermissionChange>,
    pub retained_count: usize,
    pub expiry_extensions: Vec<ExpiryExtension>,
}

#[derive(Debug, Error)]
pub enum GrantSieveError {
    #[error("could not read {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid JSON in {path}: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid snapshot: {0}")]
    Validation(String),
}

#[derive(Debug)]
struct Validated<'a> {
    snapshot: &'a Snapshot,
    as_of: OffsetDateTime,
    expiries: BTreeMap<&'a str, Option<OffsetDateTime>>,
}

/// Load and validate one snapshot from a JSON file.
pub fn load_snapshot(path: &Path) -> Result<Snapshot, GrantSieveError> {
    let body = fs::read_to_string(path).map_err(|source| GrantSieveError::Read {
        path: path.display().to_string(),
        source,
    })?;
    let snapshot = serde_json::from_str(&body).map_err(|source| GrantSieveError::Json {
        path: path.display().to_string(),
        source,
    })?;
    validate(&snapshot)?;
    Ok(snapshot)
}

/// Compare effective permissions and expiry changes between two snapshots.
pub fn compare(before: &Snapshot, after: &Snapshot) -> Result<Comparison, GrantSieveError> {
    let before = validate(before)?;
    let after = validate(after)?;

    let before_resources = before.snapshot.resources.iter().cloned().collect();
    let before_actions = before.snapshot.actions.iter().cloned().collect();
    let after_resources = after.snapshot.resources.iter().cloned().collect();
    let after_actions = after.snapshot.actions.iter().cloned().collect();

    let before_effective = effective_permissions(&before, &before_resources, &before_actions);
    let after_effective = effective_permissions(&after, &after_resources, &after_actions);

    let added = after_effective
        .iter()
        .filter(|(permission, _)| !before_effective.contains_key(*permission))
        .map(|(permission, grants)| PermissionChange {
            permission: permission.clone(),
            evidence_grant_ids: grants.iter().cloned().collect(),
        })
        .collect();
    let removed = before_effective
        .iter()
        .filter(|(permission, _)| !after_effective.contains_key(*permission))
        .map(|(permission, grants)| PermissionChange {
            permission: permission.clone(),
            evidence_grant_ids: grants.iter().cloned().collect(),
        })
        .collect();
    let retained_count = before_effective
        .keys()
        .filter(|permission| after_effective.contains_key(*permission))
        .count();

    Ok(Comparison {
        before_as_of: before.snapshot.as_of.clone(),
        after_as_of: after.snapshot.as_of.clone(),
        added,
        removed,
        retained_count,
        expiry_extensions: expiry_extensions(&before, &after),
    })
}

fn validate(snapshot: &Snapshot) -> Result<Validated<'_>, GrantSieveError> {
    if snapshot.version != SNAPSHOT_VERSION {
        return Err(GrantSieveError::Validation(format!(
            "unsupported version {}; expected {SNAPSHOT_VERSION}",
            snapshot.version
        )));
    }
    let as_of = parse_time("as_of", &snapshot.as_of)?;
    validate_inventory("resource", &snapshot.resources)?;
    validate_inventory("action", &snapshot.actions)?;
    if snapshot.resources.is_empty() || snapshot.actions.is_empty() {
        return Err(GrantSieveError::Validation(
            "resources and actions must not be empty".into(),
        ));
    }

    let mut ids = BTreeSet::new();
    let mut expiries = BTreeMap::new();
    for grant in &snapshot.grants {
        if grant.id.trim().is_empty()
            || grant.principal.trim().is_empty()
            || grant.resource.trim().is_empty()
        {
            return Err(GrantSieveError::Validation(
                "grant id, principal, and resource must not be blank".into(),
            ));
        }
        if !ids.insert(grant.id.as_str()) {
            return Err(GrantSieveError::Validation(format!(
                "duplicate grant id {:?}",
                grant.id
            )));
        }
        if grant.actions.is_empty() || grant.actions.iter().any(|action| action.trim().is_empty()) {
            return Err(GrantSieveError::Validation(format!(
                "grant {:?} must contain non-blank actions",
                grant.id
            )));
        }
        let expiry = grant
            .expires_at
            .as_deref()
            .map(|value| parse_time(&format!("grant {:?} expires_at", grant.id), value))
            .transpose()?;
        expiries.insert(grant.id.as_str(), expiry);
    }
    Ok(Validated {
        snapshot,
        as_of,
        expiries,
    })
}

fn validate_inventory(kind: &str, values: &[String]) -> Result<(), GrantSieveError> {
    let mut unique = BTreeSet::new();
    for value in values {
        if value.trim().is_empty() {
            return Err(GrantSieveError::Validation(format!(
                "{kind} inventory contains a blank value"
            )));
        }
        if !unique.insert(value) {
            return Err(GrantSieveError::Validation(format!(
                "duplicate {kind} inventory value {value:?}"
            )));
        }
    }
    Ok(())
}

fn parse_time(field: &str, value: &str) -> Result<OffsetDateTime, GrantSieveError> {
    OffsetDateTime::parse(value, &Rfc3339)
        .map_err(|error| GrantSieveError::Validation(format!("{field} must be RFC 3339 ({error})")))
}

fn effective_permissions(
    validated: &Validated<'_>,
    resources: &BTreeSet<String>,
    actions: &BTreeSet<String>,
) -> BTreeMap<Permission, BTreeSet<String>> {
    let mut permissions = BTreeMap::<Permission, BTreeSet<String>>::new();
    for grant in &validated.snapshot.grants {
        let active = validated
            .expiries
            .get(grant.id.as_str())
            .copied()
            .flatten()
            .is_none_or(|expiry| expiry > validated.as_of);
        if !active {
            continue;
        }
        for resource in resources
            .iter()
            .filter(|value| wildcard_matches(&grant.resource, value))
        {
            for action in actions.iter().filter(|value| {
                grant
                    .actions
                    .iter()
                    .any(|pattern| wildcard_matches(pattern, value))
            }) {
                permissions
                    .entry(Permission {
                        principal: grant.principal.clone(),
                        resource: resource.clone(),
                        action: action.clone(),
                    })
                    .or_default()
                    .insert(grant.id.clone());
            }
        }
    }
    permissions
}

fn expiry_extensions(before: &Validated<'_>, after: &Validated<'_>) -> Vec<ExpiryExtension> {
    let old = before
        .snapshot
        .grants
        .iter()
        .map(|grant| (grant.id.as_str(), grant))
        .collect::<BTreeMap<_, _>>();
    let mut result = Vec::new();
    for grant in &after.snapshot.grants {
        let Some(old_grant) = old.get(grant.id.as_str()) else {
            continue;
        };
        let old_expiry = before.expiries[grant.id.as_str()];
        let new_expiry = after.expiries[grant.id.as_str()];
        let extended = matches!((old_expiry, new_expiry), (Some(_), None))
            || matches!((old_expiry, new_expiry), (Some(old), Some(new)) if new > old);
        if extended {
            result.push(ExpiryExtension {
                grant_id: grant.id.clone(),
                principal: old_grant.principal.clone(),
                before: old_grant
                    .expires_at
                    .clone()
                    .unwrap_or_else(|| "never".into()),
                after: grant.expires_at.clone().unwrap_or_else(|| "never".into()),
            });
        }
    }
    result.sort_by(|a, b| a.grant_id.cmp(&b.grant_id));
    result
}

/// Match a string using a deliberately small glob dialect where an asterisk
/// matches zero or more Unicode scalar values. All other characters are literal.
pub fn wildcard_matches(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let value: Vec<char> = value.chars().collect();
    let (mut p, mut v, mut star, mut checkpoint) = (0, 0, None, 0);
    while v < value.len() {
        if p < pattern.len() && pattern[p] == value[v] {
            p += 1;
            v += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            p += 1;
            checkpoint = v;
        } else if let Some(star_index) = star {
            p = star_index + 1;
            checkpoint += 1;
            v = checkpoint;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(as_of: &str, resources: &[&str], grants: Vec<Grant>) -> Snapshot {
        Snapshot {
            version: 1,
            as_of: as_of.into(),
            resources: resources.iter().map(ToString::to_string).collect(),
            actions: ["read", "write", "delete"]
                .iter()
                .map(ToString::to_string)
                .collect(),
            grants,
        }
    }

    fn grant(id: &str, resource: &str, actions: &[&str], expiry: Option<&str>) -> Grant {
        Grant {
            id: id.into(),
            principal: "deploy-bot".into(),
            resource: resource.into(),
            actions: actions.iter().map(ToString::to_string).collect(),
            expires_at: expiry.map(ToString::to_string),
            note: None,
        }
    }

    #[test]
    fn wildcard_is_anchored_and_unicode_safe() {
        assert!(wildcard_matches("repo:*/api", "repo:cafe/api"));
        assert!(wildcard_matches("é*", "éclair"));
        assert!(wildcard_matches("*", ""));
        assert!(!wildcard_matches("api", "api-prod"));
        assert!(!wildcard_matches("repo:*/api", "repo:x/api/log"));
    }

    #[test]
    fn reports_permissions_added_by_broader_patterns() {
        let before = snapshot(
            "2026-01-01T00:00:00Z",
            &["repo:acme/api", "repo:acme/web"],
            vec![grant("deploy", "repo:acme/api", &["read"], None)],
        );
        let after = snapshot(
            "2026-01-02T00:00:00Z",
            &["repo:acme/api", "repo:acme/web"],
            vec![grant("deploy", "repo:acme/*", &["read", "write"], None)],
        );
        let report = compare(&before, &after).unwrap();
        assert_eq!(report.added.len(), 3);
        assert_eq!(report.removed.len(), 0);
        assert_eq!(report.retained_count, 1);
        assert!(report.added.iter().any(|change| {
            change.permission.resource == "repo:acme/web" && change.permission.action == "write"
        }));
    }

    #[test]
    fn new_inventory_exposes_access_to_a_new_resource() {
        let before = snapshot(
            "2026-01-01T00:00:00Z",
            &["repo:acme/api"],
            vec![grant("reader", "repo:acme/*", &["read"], None)],
        );
        let after = snapshot(
            "2026-01-02T00:00:00Z",
            &["repo:acme/api", "repo:acme/payments"],
            vec![grant("reader", "repo:acme/*", &["read"], None)],
        );
        let report = compare(&before, &after).unwrap();
        assert_eq!(report.added.len(), 1);
        assert_eq!(report.added[0].permission.resource, "repo:acme/payments");
    }

    #[test]
    fn expired_grants_do_not_contribute_permissions() {
        let before = snapshot(
            "2026-01-01T00:00:00Z",
            &["repo:acme/api"],
            vec![grant(
                "temporary",
                "*",
                &["delete"],
                Some("2026-01-02T00:00:00Z"),
            )],
        );
        let after = snapshot(
            "2026-01-03T00:00:00Z",
            &["repo:acme/api"],
            vec![grant(
                "temporary",
                "*",
                &["delete"],
                Some("2026-01-02T00:00:00Z"),
            )],
        );
        let report = compare(&before, &after).unwrap();
        assert_eq!(report.removed.len(), 1);
        assert!(report.added.is_empty());
    }

    #[test]
    fn extension_to_permanent_is_reported() {
        let before = snapshot(
            "2026-01-01T00:00:00Z",
            &["repo:acme/api"],
            vec![grant(
                "temporary",
                "*",
                &["read"],
                Some("2026-01-02T00:00:00Z"),
            )],
        );
        let after = snapshot(
            "2026-01-01T12:00:00Z",
            &["repo:acme/api"],
            vec![grant("temporary", "*", &["read"], None)],
        );
        let report = compare(&before, &after).unwrap();
        assert_eq!(report.expiry_extensions.len(), 1);
        assert_eq!(report.expiry_extensions[0].after, "never");
    }

    #[test]
    fn invalid_version_and_duplicate_ids_fail_closed() {
        let mut candidate = snapshot(
            "2026-01-01T00:00:00Z",
            &["repo:acme/api"],
            vec![grant("same", "*", &["read"], None)],
        );
        candidate.version = 2;
        assert!(compare(&candidate, &candidate).is_err());
        candidate.version = 1;
        candidate.grants.push(grant("same", "*", &["write"], None));
        assert!(compare(&candidate, &candidate).is_err());
    }

    #[test]
    fn load_snapshot_rejects_unknown_fields() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("bad.json");
        fs::write(
            &path,
            r#"{"version":1,"as_of":"2026-01-01T00:00:00Z","resources":["x"],"actions":["read"],"grants":[],"surprise":true}"#,
        )
        .unwrap();
        assert!(matches!(
            load_snapshot(&path),
            Err(GrantSieveError::Json { .. })
        ));
    }
}

/// Command-line adapter shared with the kit.
pub mod cli;
