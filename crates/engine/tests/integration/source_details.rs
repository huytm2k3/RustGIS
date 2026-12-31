//! `sources.save` and `sources.favourite` say which of the details given they couldn't keep
//! (#6402).
use rustgis_engine::Project;
use rustgis_engine::data::loss::LossCode;
use serde_json::{Value, json};

/// The `dropped.source-details` notices of one run of `command` with `extra`.
fn said(command: &str, extra: Value) -> Vec<String> {
    let mut s = crate::common::new_session(Project::default());
    let mark = s.notice_mark();
    s.run(command, &json!({"kind": "tiles", "address": "https://tiles.example/{z}/{x}/{y}.png", "extra": extra})).unwrap();
    s.notices_since(mark).iter().filter(|n| n.loss() == Some(LossCode::DroppedSourceDetails)).map(|n| n.text.clone()).collect()
}

#[test]
fn a_detail_that_cannot_be_kept_is_said() {
    for command in ["sources.save", "sources.favourite"] {
        let notices = said(command, json!({"maxZoom": 9, "attribution": "credits", "layer": ["a"]}));
        assert_eq!(notices.len(), 1, "{command}: {notices:?}");
        assert!(notices[0].contains("2 details") && notices[0].contains("layer, maxZoom"), "{command}: {notices:?}");
        let notices = said(command, json!("maxZoom=9"));
        assert_eq!(notices.len(), 1, "{command}: {notices:?}");
        for kept in [json!({"maxZoom": "9", "attribution": "credits"}), json!({}), Value::Null] {
            assert_eq!(said(command, kept.clone()), Vec::<String>::new(), "{command}: {kept}");
        }
    }
}
