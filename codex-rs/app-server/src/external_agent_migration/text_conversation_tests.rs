use super::*;
use codex_app_server_protocol::ThreadImportTurn;
use codex_app_server_protocol::TurnStatus;
use codex_app_server_protocol::build_turns_from_rollout_items;

#[test]
fn imported_text_materializes_only_completed_user_and_assistant_turns() {
    let directory = tempfile::tempdir().unwrap();
    let imported = imported_conversation(ThreadImportParams {
        cwd: directory.path().to_path_buf(),
        title: "Exported conversation".to_string(),
        turns: vec![
            ThreadImportTurn {
                prompt: "first question".to_string(),
                response: "first answer".to_string(),
            },
            ThreadImportTurn {
                prompt: "second question".to_string(),
                response: "second answer".to_string(),
            },
        ],
    })
    .unwrap();
    assert_eq!(
        imported.first_user_message.as_deref(),
        Some("first question")
    );
    let turns = build_turns_from_rollout_items(&imported.rollout_items);
    assert_eq!(turns.len(), 2);
    for turn in &turns {
        assert_eq!(turn.status, TurnStatus::Completed);
        assert_eq!(turn.items.len(), 2);
    }
    let messages = imported
        .rollout_items
        .iter()
        .filter_map(|item| match item {
            RolloutItem::EventMsg(EventMsg::UserMessage(event)) => Some(event.message.as_str()),
            RolloutItem::EventMsg(EventMsg::AgentMessage(event)) => Some(event.message.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        messages,
        vec![
            "first question",
            "first answer",
            "second question",
            "second answer"
        ]
    );
    assert!(imported.rollout_items.iter().all(|item| matches!(
        item,
        RolloutItem::ResponseItem(_)
            | RolloutItem::EventMsg(
                EventMsg::TurnStarted(_)
                    | EventMsg::UserMessage(_)
                    | EventMsg::AgentMessage(_)
                    | EventMsg::TurnComplete(_)
            )
    )));
}

#[test]
fn rejects_missing_workspace_and_incomplete_text_before_persistence() {
    let directory = tempfile::tempdir().unwrap();
    for (cwd, turns) in [
        (
            directory.path().join("missing"),
            vec![ThreadImportTurn {
                prompt: "q".into(),
                response: "a".into(),
            }],
        ),
        (directory.path().to_path_buf(), vec![]),
        (
            directory.path().to_path_buf(),
            vec![ThreadImportTurn {
                prompt: "q".into(),
                response: " ".into(),
            }],
        ),
    ] {
        assert!(
            imported_conversation(ThreadImportParams {
                cwd,
                title: "title".into(),
                turns
            })
            .is_err()
        );
    }
}
