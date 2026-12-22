use super::value_fingerprint;
use pretty_assertions::assert_eq;
use serde_json::json;

#[test]
fn value_fingerprint_is_stable_and_content_sensitive() {
    let first = json!({"type": "message", "content": "root"});
    let same = json!({"type": "message", "content": "root"});
    let different = json!({"type": "message", "content": "left"});

    assert_eq!(value_fingerprint(&first), value_fingerprint(&same));
    assert_ne!(value_fingerprint(&first), value_fingerprint(&different));
}
