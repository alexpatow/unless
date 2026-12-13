use super::Server;
use crate::{
    access::{Kind, Member, Membership, PERSONAL, Role},
    citations,
};
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::sync::Arc;
use unless_sqlite::{Actor, Store};

fn failure(code: &str, message: &str) -> CallToolResult {
    CallToolResult::structured_error(json!({"code":code,"error":message}))
}

pub(super) fn unavailable() -> CallToolResult {
    failure(
        "unknown_workspace",
        "Unknown workspace. Use list_workspaces to see your workspaces.",
    )
}

fn worker_failed() -> CallToolResult {
    failure("storage_error", "Workspace unavailable")
}

impl Server {
    pub fn new(member: Arc<Member>, host: Option<String>) -> Self {
        Self {
            host,
            member,
            tool_router: Self::tool_router(),
        }
    }

    pub(super) fn membership(&self, workspace: Option<&str>) -> Option<&Membership> {
        self.member.spaces.get(workspace.unwrap_or(PERSONAL))
    }

    /// Keep a store lock for one operation, never across an async boundary.
    pub(super) async fn run(
        &self,
        workspace: Option<&str>,
        task: impl FnOnce(&mut Store, &Actor) -> unless_sqlite::Result<Value> + Send + 'static,
    ) -> CallToolResult {
        let Some(membership) = self.membership(workspace) else {
            return unavailable();
        };
        let space = membership.space.clone();
        let actor = self.member.actor.clone();
        tokio::task::spawn_blocking(move || {
            let Ok(mut store) = space.store() else {
                return worker_failed();
            };
            let (mut value, failed) = match task(&mut store, &actor) {
                Ok(value) => (value, false),
                Err(err) => {
                    let current = store.latest_revision().ok();
                    (super::output::error(&err, current), true)
                }
            };
            value["workspace"] = json!(space.id);
            if failed {
                CallToolResult::structured_error(value)
            } else {
                CallToolResult::structured(value)
            }
        })
        .await
        .unwrap_or_else(|_| worker_failed())
    }

    pub(super) async fn commit(&self, batch: super::Batch) -> CallToolResult {
        let Some(membership) = self.membership(batch.workspace.as_deref()) else {
            return unavailable();
        };
        if membership.role != Role::Editor {
            return failure("read_only", "You have read-only access to this workspace.");
        }
        if membership.space.kind != Kind::Personal && batch.expected_revision.is_none() {
            return failure(
                "revision_required",
                "Preview the shared edits first and pass before as expected_revision.",
            );
        }
        self.run(batch.workspace.as_deref(), move |store, actor| {
            let receipt = store.apply_as(
                actor,
                batch.expected_revision,
                &batch.edits,
                batch.request_id.as_deref(),
            )?;
            Ok(json!(receipt))
        })
        .await
    }

    pub async fn cited(&self, id: String) -> CallToolResult {
        let Some(citation) = citations::Citation::resolve(&self.member, id) else {
            return failure("unknown_citation", "Unknown citation");
        };
        let host = self.host.clone();
        let workspace = citation.workspace.clone();
        self.run(Some(&workspace), move |store, _| {
            citation.fetch(store, host.as_deref())
        })
        .await
    }

    /// Fan out exclusively over this member's handles. Never hold two locks at once.
    pub(super) async fn across(
        &self,
        scope: Option<&str>,
        task: impl FnOnce(Vec<Membership>) -> unless_sqlite::Result<Value> + Send + 'static,
    ) -> CallToolResult {
        let memberships = match scope {
            Some(id) => match self.member.spaces.get(id) {
                Some(m) => vec![m.clone()],
                None => return unavailable(),
            },
            None => self.member.spaces.values().cloned().collect(),
        };
        tokio::task::spawn_blocking(move || match task(memberships) {
            Ok(value) => CallToolResult::structured(value),
            Err(error) => CallToolResult::structured_error(super::output::error(&error, None)),
        })
        .await
        .unwrap_or_else(|_| worker_failed())
    }
}
