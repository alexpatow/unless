use super::Server;
use rmcp::{
    ErrorData,
    model::{
        CallToolResponse, CallToolResult, ElicitRequest, ElicitRequestParams, ElicitResult,
        ElicitationAction, InputRequest, InputRequests, InputRequiredResult, InputResponses,
        ProtocolVersion,
    },
    service::{RequestContext, RoleServer},
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::BTreeSet, time::Duration};
use unless_sqlite::{Edit, Side};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    decision: Proposition,
    /// Proposed claims. Use existing keys and wording where available.
    conditions: Vec<Proposition>,
    /// Stable key for this rule. Alternatives append the condition key.
    rule_key: String,
    /// Source of the proposed rule, such as a section of a memo.
    rationale: String,
    /// Supply only when the relationship is clear. Omit to clarify with the user.
    mode: Option<Mode>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Proposition {
    key: String,
    text: String,
}

#[derive(Clone, Copy, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Mode {
    All,
    Any,
}

impl Draft {
    fn question(&self) -> String {
        let lines = self
            .conditions
            .iter()
            .map(|p| format!("• {}", p.text))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "For “{}”, must all these conditions hold together, or is any one enough?\n{lines}\nCancel if the rule needs a different grouping. This only drafts a rule.",
            self.decision.text
        )
    }

    fn edits(self, mode: Mode) -> Vec<Edit> {
        let mut edits = std::iter::once(&self.decision)
            .chain(&self.conditions)
            .map(|p| Edit::Claim {
                key: p.key.clone(),
                text: p.text.clone(),
            })
            .collect::<Vec<_>>();
        let rule = |key, premises| Edit::Reason {
            key,
            claim: self.decision.key.clone(),
            source: self.rationale.clone(),
            side: Side::For,
            premises,
        };
        let keys = self.conditions.into_iter().map(|p| p.key);
        match mode {
            Mode::All => edits.push(rule(self.rule_key, keys.collect())),
            Mode::Any => {
                edits.extend(keys.map(|key| rule(format!("{}.{}", self.rule_key, key), vec![key])))
            }
        }
        edits
    }
}

fn invalid() -> ErrorData {
    ErrorData::invalid_params(
        "expected an accepted all/any choice, decline or cancel",
        None,
    )
}

pub async fn draft(
    server: &Server,
    args: Draft,
    ctx: RequestContext<RoleServer>,
    responses: Option<InputResponses>,
) -> Result<CallToolResponse, ErrorData> {
    let mut keys = BTreeSet::new();
    if !(1..=12).contains(&args.conditions.len())
        || args.rule_key.trim().is_empty()
        || args.rationale.trim().is_empty()
        || std::iter::once(&args.decision)
            .chain(&args.conditions)
            .any(|p| {
                p.key.trim().is_empty()
                    || p.text.trim().is_empty()
                    || p.text.chars().count() > 500
                    || !keys.insert(&p.key)
            })
    {
        return Err(ErrorData::invalid_params(
            "Supply a rule key, rationale, decision and 1–12 distinct conditions with unique keys and text up to 500 characters.",
            None,
        ));
    }
    let mode = if let Some(mode) = args.mode {
        mode
    } else if args.conditions.len() == 1 {
        Mode::All
    } else {
        let answer: ElicitResult = if let Some(responses) = responses {
            serde_json::from_value(responses.get("conditions").ok_or_else(invalid)?.clone())
                .map_err(|_| invalid())?
        } else {
            let message = args.question();
            let forms = ctx
                .client_capabilities()
                .and_then(|caps| caps.elicitation)
                .is_some_and(|e| e.form.is_some() || e.url.is_none());
            let modern = ctx
                .protocol_version()
                .is_some_and(|v| v.as_str() >= ProtocolVersion::V_2026_07_28.as_str());
            let fallback = || {
                CallToolResult::structured(json!({"status":"needs_clarification","question":message,"choices":["all","any"]})).into()
            };
            if !forms || (!modern && server.host.is_some()) {
                return Ok(fallback());
            }
            let schema = json!({
                "type":"object",
                "properties":{"mode":{"type":"string","title":"Required conditions","enum":["all","any"]}},
                "required":["mode"]
            });
            let form = ElicitRequestParams::FormElicitationParams {
                meta: None,
                message: message.clone(),
                requested_schema: serde_json::from_value(schema)
                    .map_err(|_| ErrorData::internal_error("invalid form schema", None))?,
            };
            if modern {
                let mut requests = InputRequests::new();
                requests.insert(
                    "conditions".into(),
                    InputRequest::Elicitation(ElicitRequest::new(form)),
                );
                return Ok(InputRequiredResult::new(Some(requests), None).into());
            }
            // Only a stateful stdio peer can answer a legacy server request.
            let Ok(answer) = ctx
                .peer
                .create_elicitation_with_timeout(form, Some(Duration::from_secs(120)))
                .await
            else {
                return Ok(fallback());
            };
            answer
        };
        if !matches!(answer.action, ElicitationAction::Accept) {
            return Ok(CallToolResult::structured(json!({"status":answer.action})).into());
        }
        serde_json::from_value(answer.content.ok_or_else(invalid)?["mode"].clone())
            .map_err(|_| invalid())?
    };
    // Never hold the graph lock across a user interaction. Validate the draft
    // against the revision visible after the user responds.
    let edits = args.edits(mode);
    let result = server
        .run(move |store| {
            let preview = store.preview(None, &edits, None)?;
            Ok(json!({
                "status": "draft", "mode": mode, "expected_revision": preview.before,
                "edits": edits, "preview": preview
            }))
        })
        .await;
    Ok(result.into())
}
