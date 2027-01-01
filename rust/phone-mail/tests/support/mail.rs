//! The three Mail services with invented accounts and a shared assignment list.

use serde_json::{Value, json};

pub const ADDRESS: &str = "garden+orders@example.org";
pub const HOME: &str = "00000000000000000000000000000001";
pub const AWAY: &str = "00000000000000000000000000000002";

#[derive(Default)]
pub struct Services {
    pub assigned: Option<Value>,
    reviews: Vec<(u64, Value)>,
    receipt: Option<(String, Value)>,
    pub committed: usize,
    pub reviewed_on: Vec<u64>,
    pub source_reads: Vec<(String, &'static str)>,
}

impl Services {
    pub fn read(
        &mut self,
        computer: &str,
        session: u64,
        part: &'static str,
        operation: &str,
        params: &Value,
        wall: i64,
    ) -> Value {
        match (part, operation) {
            ("entorhinal", "mail.assignments_read") => {
                let mut result = json!({
                    "sync_state": "current", "log_position": (1 + self.committed).to_string(),
                    "assignments": self.assigned.iter().collect::<Vec<_>>(),
                    "limit": {"restricted": self.assigned.is_some(), "restriction_revision": self.committed.to_string(), "active": [], "waiting": []}
                });
                if let Some(id) = params.get("agent_id") {
                    result["agent_id"] = id.clone();
                }
                json!({"result": result})
            }
            ("entorhinal", "mail.prepare") => {
                self.reviewed_on.push(session);
                self.reviews.push((session, params.clone()));
                json!({"result": {
                    "agent_id": params["agent_id"], "change": params["change"], "address": ADDRESS,
                    "change_kind": "assign", "review_id": format!("{:032x}", self.reviews.len()),
                    "digest": "74046aba98bb4c60294747162697f2946aab4650c814fd4f0e0108d74d1faffd",
                    "expires_at_ms": wall + 60_000, "needs_presence": true, "rule_change": "none",
                    "limits_now": [{"computer_id": HOME, "module_id": "plexus", "source": "gmail"}],
                    "waiting": []
                }})
            }
            ("entorhinal", "mail.result") => {
                assert_eq!(
                    computer, HOME,
                    "only the original registry reads the result"
                );
                let result = self
                    .receipt
                    .as_ref()
                    .filter(|(request, _)| params["request_id"] == *request)
                    .map(|(_, result)| result.clone());
                json!({"result": result.unwrap_or_else(|| json!({"status": "unknown"}))})
            }
            ("plexus" | "cerebellum", "mail.source_addresses") => {
                self.source_reads.push((computer.into(), part));
                let (source, id, address) = if part == "plexus" {
                    ("gmail", "opaque-gmail", ADDRESS)
                } else {
                    ("apple_mail", "opaque-apple", "orchard@example.net")
                };
                json!({"result": {"source": source, "addresses": [
                    {"address_id": id, "address": address, "account_name": "Test mailbox", "can_assign": true}
                ]}})
            }
            ("plexus", "mail.source_state") => json!({"result": {
                "assignment_id": params["assignment_id"], "revision": params["revision"],
                "last_checked_ms": wall, "next_check_ms": null, "state": {"code": "ok"}
            }}),
            _ => panic!("unexpected Mail question {part}/{operation}"),
        }
    }

    /// The caller can let this complete only after it has verified the person's answer.
    pub fn commit(&mut self, computer: &str, session: u64, params: &Value, wall: i64) -> Value {
        assert_eq!(computer, HOME);
        let review = usize::from_str_radix(params["review_id"].as_str().unwrap(), 16).unwrap();
        let (reviewed, request) = &self.reviews[review - 1];
        assert_eq!(session, *reviewed, "a review only belongs to its session");
        assert_eq!(self.committed, 0, "a commit never goes twice");
        self.committed += 1;
        self.assigned = Some(json!({
            "address": ADDRESS, "address_id": "opaque-gmail", "agent_id": request["agent_id"],
            "assignment_id": "assigned-mail", "computer_id": HOME, "effective_ms": wall,
            "module_id": "plexus", "revision": "1", "rule": request["change"]["rule"],
            "source": "gmail", "state": "active"
        }));
        let result = json!({"status": "done", "assignment_id": "assigned-mail", "change_kind": "assign",
            "revision": "1", "state": "active", "effective_ms": wall, "restriction_revision": "1"});
        self.receipt = Some((
            params["request_id"].as_str().unwrap().into(),
            result.clone(),
        ));
        json!({"result": result})
    }
}
