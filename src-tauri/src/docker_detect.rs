//! Detects whether Podman is installed and running.

use serde::Serialize;

use crate::engine;
use crate::podman_setup;
use crate::runner::{docker, RunnerError};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum DockerStatus {
    /// No `podman` CLI found (and no `CONTAINER_HOST`/`DOCKER_HOST`): no
    /// start button, no automatic start. `install_available`: this build
    /// bundles the Podman installer (Windows), so „Podman installieren“ works.
    #[serde(rename_all = "camelCase")]
    NotInstalled { install_available: bool },
    /// Podman is installed but does not answer. `reason`: what the
    /// connection attempt said (per endpoint, German), shown as detail so a
    /// report names the cause.
    NotRunning {
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
        /// Windows: the installed Podman is older than 6.2 (see
        /// [`podman_setup::Outdated`]); the app offers the update.
        #[serde(skip_serializing_if = "Option::is_none")]
        outdated: Option<podman_setup::Outdated>,
    },
    Ok {
        version: String,
        /// e.g. "Podman"
        product: String,
        /// German security warning (e.g. unencrypted `DOCKER_HOST`).
        #[serde(skip_serializing_if = "Option::is_none")]
        warning: Option<String>,
        /// As for `NotRunning`.
        #[serde(skip_serializing_if = "Option::is_none")]
        outdated: Option<podman_setup::Outdated>,
    },
}

pub async fn detect() -> DockerStatus {
    with_outdated(detect_engine().await, podman_setup::outdated().await)
}

/// Adds the „Podman ist veraltet“ information to a status (not to
/// `NotInstalled`). Pure, unit-tested.
pub fn with_outdated(status: DockerStatus, info: Option<podman_setup::Outdated>) -> DockerStatus {
    match status {
        DockerStatus::Ok {
            version,
            product,
            warning,
            ..
        } => DockerStatus::Ok {
            version,
            product,
            warning,
            outdated: info,
        },
        DockerStatus::NotRunning { reason, .. } => DockerStatus::NotRunning {
            reason,
            outdated: info,
        },
        s => s,
    }
}

async fn detect_engine() -> DockerStatus {
    let reason = match docker::connect_quick().await {
        Ok(client) => match client.version().await {
            Ok(v) => return ok_status(v),
            // The ping worked, but the engine answers with an error.
            Err(e) => format!(
                "Die Engine antwortet mit einem Fehler: {}",
                docker::describe_error(&e)
            ),
        },
        Err(RunnerError::NoEngine(reason)) => reason,
        Err(e) => e.to_string(),
    };
    classify(
        engine::podman_path().is_some() || docker::docker_host().is_some(),
        reason,
    )
}

/// Not reachable: „installed but stopped“ only with a real `podman` CLI (or
/// an explicit endpoint variable). Pure, unit-tested.
pub fn classify(podman_installed: bool, reason: String) -> DockerStatus {
    if podman_installed {
        DockerStatus::NotRunning {
            reason: Some(reason),
            outdated: None,
        }
    } else {
        DockerStatus::NotInstalled {
            install_available: podman_setup::bundled_installer().is_some(),
        }
    }
}

fn ok_status(v: bollard::models::SystemVersion) -> DockerStatus {
    DockerStatus::Ok {
        version: v.version.unwrap_or_else(|| "unbekannt".into()),
        product: engine::ENGINE_NAME.to_string(),
        warning: docker::insecure_host_warning(docker::docker_host().as_deref()),
        outdated: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_serializes_with_state_tag() {
        let s = serde_json::to_value(DockerStatus::NotRunning {
            reason: None,
            outdated: None,
        })
        .unwrap();
        assert_eq!(s, serde_json::json!({"state": "notRunning"}));
        let s = serde_json::to_value(DockerStatus::NotRunning {
            reason: Some("npipe:////./pipe/docker_engine: HTTP 500: x".into()),
            outdated: None,
        })
        .unwrap();
        assert_eq!(s["state"], "notRunning");
        assert_eq!(s["reason"], "npipe:////./pipe/docker_engine: HTTP 500: x");
        let s = serde_json::to_value(DockerStatus::Ok {
            version: "27.0".into(),
            product: "Podman".into(),
            warning: None,
            outdated: None,
        })
        .unwrap();
        assert_eq!(s["state"], "ok");
        assert_eq!(s["version"], "27.0");
        assert!(s.get("warning").is_none());
        let s = serde_json::to_value(DockerStatus::NotInstalled {
            install_available: false,
        })
        .unwrap();
        assert_eq!(
            s,
            serde_json::json!({"state": "notInstalled", "installAvailable": false})
        );
    }

    #[test]
    fn only_a_real_podman_counts_as_installed() {
        let s = classify(false, "npipe:////./pipe/docker_engine: x".into());
        assert!(matches!(s, DockerStatus::NotInstalled { .. }), "{s:?}");
        let s = classify(true, "x".into());
        assert_eq!(
            s,
            DockerStatus::NotRunning {
                reason: Some("x".into()),
                outdated: None,
            }
        );
    }

    #[test]
    fn outdated_podman_is_reported_on_ok_and_not_running() {
        let info =
            podman_setup::outdated_info(Some((5, 8, 11)), podman_setup::InstallScope::Legacy, true);
        let ok = DockerStatus::Ok {
            version: "5.8.11".into(),
            product: "Podman".into(),
            warning: None,
            outdated: None,
        };
        let s = serde_json::to_value(with_outdated(ok, info.clone())).unwrap();
        assert_eq!(s["state"], "ok");
        assert_eq!(
            s["outdated"],
            serde_json::json!({
                "found": "5.8.11",
                "target": podman_setup::PODMAN_VERSION,
                "scope": "legacy",
                "upgradeAvailable": true
            })
        );
        let s = with_outdated(classify(true, "x".into()), info.clone());
        assert!(
            matches!(&s, DockerStatus::NotRunning { outdated: Some(o), .. } if o.found == "5.8.11"),
            "{s:?}"
        );
        // Not installed stays not installed.
        let s = with_outdated(
            DockerStatus::NotInstalled {
                install_available: true,
            },
            info,
        );
        assert!(matches!(s, DockerStatus::NotInstalled { .. }));
    }
}
