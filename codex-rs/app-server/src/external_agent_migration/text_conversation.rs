use crate::error_code::invalid_request;
use codex_app_server_protocol::JSONRPCErrorError;
use codex_app_server_protocol::ThreadImportParams;
use codex_external_agent_migration::sessions::ImportedExternalAgentSession;
use codex_protocol::models::ContentItem;
use codex_protocol::models::ResponseItem;
use codex_protocol::protocol::AgentMessageEvent;
use codex_protocol::protocol::EventMsg;
use codex_protocol::protocol::TurnCompleteEvent;
use codex_protocol::protocol::TurnStartedEvent;
use codex_protocol::protocol::UserMessageEvent;
use codex_rollout::RolloutItem;

pub(super) fn imported_conversation(
    params: ThreadImportParams,
) -> Result<ImportedExternalAgentSession, JSONRPCErrorError> {
    if !params.cwd.is_absolute() || !params.cwd.is_dir() {
        return Err(invalid_request(
            "Import cwd must be an existing absolute directory",
        ));
    }
    if params.title.trim().is_empty() || params.title.len() > 1_000 {
        return Err(invalid_request(
            "Import title must contain between 1 and 1000 bytes",
        ));
    }
    if params.turns.is_empty() || params.turns.len() > 10_000 {
        return Err(invalid_request(
            "Import requires between 1 and 10000 completed turns",
        ));
    }
    let mut bytes = 0usize;
    for turn in &params.turns {
        bytes = bytes
            .saturating_add(turn.prompt.len())
            .saturating_add(turn.response.len());
        if turn.prompt.trim().is_empty()
            || turn.response.trim().is_empty()
            || bytes > 8 * 1024 * 1024
        {
            return Err(invalid_request(
                "Imported turns require nonempty prompt and response text, up to 8 MiB total",
            ));
        }
    }
    let first_user_message = params.turns.first().map(|turn| turn.prompt.clone());
    let mut rollout_items = Vec::with_capacity(params.turns.len() * 6);
    for (index, turn) in params.turns.into_iter().enumerate() {
        let turn_id = format!("import-turn-{}", index + 1);
        rollout_items.push(RolloutItem::EventMsg(EventMsg::TurnStarted(
            TurnStartedEvent {
                turn_id: turn_id.clone(),
                root_turn_id: None,
                turn_attribution: None,
                trace_id: None,
                started_at: None,
                model_context_window: None,
                collaboration_mode_kind: Default::default(),
            },
        )));
        rollout_items.push(RolloutItem::EventMsg(EventMsg::UserMessage(
            UserMessageEvent {
                message: turn.prompt.clone(),
                ..Default::default()
            },
        )));
        rollout_items.push(RolloutItem::ResponseItem(
            ResponseItem::Message {
                id: None,
                encrypted_content: None,
                status: None,
                role: "user".to_string(),
                content: vec![ContentItem::InputText { text: turn.prompt }],
                phase: None,
                internal_chat_message_metadata_passthrough: None,
            }
            .into(),
        ));
        rollout_items.push(RolloutItem::EventMsg(EventMsg::AgentMessage(
            AgentMessageEvent {
                moderation: None,
                message: turn.response.clone(),
                phase: None,
                memory_citation: None,
                delivery: None,
                questions: None,
            },
        )));
        rollout_items.push(RolloutItem::ResponseItem(
            ResponseItem::Message {
                id: None,
                encrypted_content: None,
                status: None,
                role: "assistant".to_string(),
                content: vec![ContentItem::OutputText {
                    text: turn.response,
                    annotations: None,
                    logprobs: None,
                }],
                phase: None,
                internal_chat_message_metadata_passthrough: None,
            }
            .into(),
        ));
        rollout_items.push(RolloutItem::EventMsg(EventMsg::TurnComplete(
            TurnCompleteEvent {
                turn_id,
                root_turn_id: None,
                last_agent_message: None,
                error: None,
                started_at: None,
                completed_at: None,
                duration_ms: None,
                time_to_first_token_ms: None,
            },
        )));
    }
    Ok(ImportedExternalAgentSession {
        cwd: params.cwd,
        title: Some(params.title),
        first_user_message,
        rollout_items,
    })
}

#[cfg(test)]
#[path = "text_conversation_tests.rs"]
mod tests;
