use serde_json::Value;

pub const QUESTION: &str = "ask-review-news";
pub const ANSWERED_AT: i64 = 10;
pub const ORIGINAL: &str = "original";
pub const REVISED: &str = "revised";

pub const RECORDINGS: [&str; 7] = [
    include_str!("before-review.json"),
    include_str!("open-notes.json"),
    include_str!("after-replies.json"),
    include_str!("after-notice.json"),
    include_str!("changed-document.json"),
    include_str!("after-changed-notice.json"),
    include_str!("disappeared-document.json"),
];

pub fn recording(recorded: &str) -> Value {
    let concrete = recorded
        .replace("<asking-agent>", "ada")
        .replace("<original-artifact>", ORIGINAL)
        .replace("<revised-artifact>", REVISED)
        .replace("\"<served-at>\"", &ANSWERED_AT.to_string());
    serde_json::from_str(&concrete).expect("synthetic ask recording")
}
