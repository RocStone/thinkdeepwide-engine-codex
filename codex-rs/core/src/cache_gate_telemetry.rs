use serde::Serialize;
use serde_json::Value;
use std::time::Duration;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;
use tracing::info;

const ROOT_SENTINEL_ENV: &str = "CODEX_CHAT_TREE_CACHE_GATE_ROOT_SENTINEL";
const LEFT_SENTINEL_ENV: &str = "CODEX_CHAT_TREE_CACHE_GATE_LEFT_SENTINEL";
const RIGHT_SENTINEL_ENV: &str = "CODEX_CHAT_TREE_CACHE_GATE_RIGHT_SENTINEL";

pub(crate) fn record_serialized_request<T: Serialize>(transport: &str, request: &T) {
    if !tracing::enabled!(target: "codex_chat_tree_cache_gate", tracing::Level::INFO) {
        return;
    }

    let Ok(value) = serde_json::to_value(request) else {
        return;
    };
    let Some(object) = value.as_object() else {
        return;
    };

    let input_item_fingerprints = object
        .get("input")
        .and_then(Value::as_array)
        .map(|items| items.iter().map(value_fingerprint).collect::<Vec<_>>())
        .unwrap_or_default();
    let input_item_fingerprints =
        serde_json::to_string(&input_item_fingerprints).unwrap_or_default();
    let mut request_properties = value.clone();
    if let Some(properties) = request_properties.as_object_mut() {
        properties.remove("input");
        properties.remove("client_metadata");
        properties.remove("previous_response_id");
        properties.remove("generate");
    }
    let serialized = serde_json::to_string(&value).unwrap_or_default();
    let root_sentinel_count = marker_count(&serialized, ROOT_SENTINEL_ENV);
    let left_sentinel_count = marker_count(&serialized, LEFT_SENTINEL_ENV);
    let right_sentinel_count = marker_count(&serialized, RIGHT_SENTINEL_ENV);
    let timestamp_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let timestamp_ms = u64::try_from(timestamp_ms).unwrap_or(u64::MAX);
    let model = object.get("model").and_then(Value::as_str).unwrap_or("");
    let prompt_cache_key = object
        .get("prompt_cache_key")
        .and_then(Value::as_str)
        .unwrap_or("");
    let previous_response_id = object
        .get("previous_response_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let generate = object.get("generate").and_then(Value::as_bool);
    let instructions_fingerprint =
        value_fingerprint(object.get("instructions").unwrap_or(&Value::Null));
    let tools_fingerprint = value_fingerprint(object.get("tools").unwrap_or(&Value::Null));
    let input_fingerprint = value_fingerprint(object.get("input").unwrap_or(&Value::Null));
    let request_properties_fingerprint = value_fingerprint(&request_properties);

    info!(
        target: "codex_chat_tree_cache_gate",
        gate_event = "request",
        transport,
        timestamp_ms,
        model,
        prompt_cache_key,
        previous_response_id,
        generate = ?generate,
        instructions_fingerprint,
        tools_fingerprint,
        input_fingerprint,
        input_item_fingerprints,
        request_properties_fingerprint,
        request_bytes = serialized.len(),
        root_sentinel_count,
        left_sentinel_count,
        right_sentinel_count,
    );
}

pub(crate) fn record_turn_ttft(turn_id: &str, duration: Duration) {
    if !tracing::enabled!(target: "codex_chat_tree_cache_gate", tracing::Level::INFO) {
        return;
    }
    let time_to_first_token_ms = u64::try_from(duration.as_millis()).unwrap_or(u64::MAX);
    info!(
        target: "codex_chat_tree_cache_gate",
        gate_event = "turn_ttft",
        turn_id,
        time_to_first_token_ms,
    );
}

fn marker_count(serialized: &str, env_name: &str) -> usize {
    std::env::var(env_name)
        .ok()
        .filter(|marker| !marker.is_empty())
        .map(|marker| serialized.matches(&marker).count())
        .unwrap_or(0)
}

fn value_fingerprint(value: &Value) -> String {
    let bytes = serde_json::to_vec(value).unwrap_or_default();
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
#[path = "cache_gate_telemetry_tests.rs"]
mod tests;
