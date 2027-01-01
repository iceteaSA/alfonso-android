//! Which calls belong to each thing that is kept up to date. This is the only place that knows it.

use std::sync::LazyLock;

use phone_approval::{Draws, client_features};
use phone_link::Thing;
use phone_views::{FonsoId, Json};
use phone_wire::services::{CINGULATE, CLAUSTRUM, PREFRONTAL};
use phone_wire::{ASK_FEATURES, SECRETS_READ, SENDER_KEYS};
use serde_json::{
    Map, Value, json,
    value::{RawValue, to_raw_value},
};

/// The computers take at most this many Fonsos in one question about places.
const PLACES_IN_A_CALL: usize = 64;

pub(crate) const APPROVAL_DRAWS: Draws = Draws {
    folder_choice: true,
    // The page shows this card already. No computer files one for this app until a real one has been tried.
    program_input: false,
};
static APPROVAL_FEATURES: LazyLock<String> =
    LazyLock::new(|| json!(client_features(APPROVAL_DRAWS)).to_string());
static QUESTION_FEATURES: LazyLock<String> = LazyLock::new(|| json!(ASK_FEATURES).to_string());

/// One call to a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// Without the parameters of sealed answers, signatures or text challenges. Those of a call with a Fonso hold what was said, and addresses.
impl std::fmt::Debug for Call {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let secrets = ["signature_b64url", "previewChallenge"];
        let is_secret = self.operation.starts_with("realtime.")
            || self.operation == "consent.answer" && self.params.contains("\"inputs\":")
            || secrets.iter().any(|name| self.params.contains(name));
        let params = if is_secret { "secret" } else { &self.params };
        f.debug_struct("Call")
            .field("service", &self.service)
            .field("operation", &self.operation)
            .field("params", &params)
            .finish()
    }
}

/// The question for the secrets that a computer's vault shares with this phone.
pub(crate) fn secrets() -> Call {
    Call {
        service: CLAUSTRUM,
        operation: SECRETS_READ,
        params: "{}".to_owned(),
    }
}

/// One line of the table.
struct How {
    service: &'static str,
    /// The operation that watches it, and the parameter that says where to go on.
    watch: Option<(&'static str, Option<&'static str>)>,
    /// The operation that reads it.
    read: &'static str,
    /// The parameter of a reading that names what the phone holds already.
    held: Option<&'static str>,
    /// The parameter that asks for another page.
    page: Option<&'static str>,
    /// What the Android app can show goes along with every call, as a JSON array.
    ///
    /// The service of the approvals leaves out what the caller hasn't declared, and refuses an answer that doesn't declare
    /// what the card came under. So the list, its watch, each reading and each answer have to say the same.
    features: Option<&'static str>,
}

fn how(thing: Thing) -> How {
    let (service, watch, cursor, read, held, page) = match thing {
        Thing::Names => (
            "entorhinal",
            Some("agent.fleet_identity_watch"),
            Some("token"),
            "agent.fleet_identity",
            Some("token"),
            None,
        ),
        Thing::Places => (
            "entorhinal",
            Some("agent.where_watch"),
            None,
            "agent.where_many",
            None,
            None,
        ),
        Thing::Fleet => (
            PREFRONTAL,
            Some("fleet.status_watch"),
            Some("cursor"),
            "fleet.status",
            Some("token"),
            None,
        ),
        Thing::Questions => (
            PREFRONTAL,
            Some("ask.watch_pending_for_user"),
            Some("cursor"),
            "ask.list_pending_for_user",
            None,
            None,
        ),
        Thing::Approvals => (
            CINGULATE,
            Some("consent.watch_pending"),
            Some("cursor"),
            "consent.list_pending",
            Some("if_revision"),
            Some("continuation"),
        ),
        Thing::Rooms => (
            PREFRONTAL,
            Some("rooms.watch_for_user"),
            Some("cursor"),
            "rooms.list_for_user",
            None,
            None,
        ),
        Thing::OwnProof => (
            "callosum",
            None,
            None,
            "callosum.own_proof_read",
            None,
            None,
        ),
        Thing::SenderKeys => (PREFRONTAL, None, None, SENDER_KEYS, None, None),
        // The Fonso is named beside it, see `watch_board` and `read_board`.
        Thing::Board(_) | Thing::NextBoard(_) => (
            PREFRONTAL,
            Some("board.versions_watch"),
            // Without one, the first notice always names the version that is there now.
            None,
            "board.state",
            Some("ifVersion"),
            None,
        ),
        // The parameters of these are made elsewhere, because only the history knows how it goes on.
        Thing::Details(_) => (PREFRONTAL, None, None, "agent.details", None, None),
        Thing::Room(_) => (
            PREFRONTAL,
            Some("rooms.posts_watch"),
            None,
            "rooms.read_for_user",
            None,
            None,
        ),
        // Its parameters are made by the rules for the page, see `read_permissions`.
        Thing::Permissions => (CINGULATE, None, None, "permissions.list_all", None, None),
    };
    let features: Option<&str> = match thing {
        Thing::Approvals => Some(&APPROVAL_FEATURES),
        Thing::Questions => Some(&QUESTION_FEATURES),
        _ => None,
    };
    How {
        service,
        watch: watch.map(|operation| (operation, cursor)),
        read,
        held,
        page,
        features,
    }
}

impl How {
    fn call(&self, operation: &'static str, mut params: String) -> Call {
        if let Some(features) = self.features {
            let comma = if params == "{}" { "" } else { "," };
            params.truncate(params.len() - 1);
            params.push_str(&format!(r#"{comma}"clientFeatures":{features}}}"#));
        }
        Call {
            service: self.service,
            operation,
            params,
        }
    }
}

/// The call that opens a watch. `None` for a thing without one.
pub(crate) fn watch(thing: Thing, cursor: Option<&Json>) -> Option<Call> {
    let how = how(thing);
    let (operation, parameter) = how.watch?;
    Some(how.call(operation, one(parameter.zip(cursor))))
}

/// The call that opens the watch of a Fonso's board.
pub(crate) fn watch_board(thing: Thing, fonso: &FonsoId) -> Option<Call> {
    let how = how(thing);
    let (operation, _) = how.watch?;
    let params = json!({ "agentIds": [fonso.as_str()] });
    Some(how.call(operation, params.to_string()))
}

/// The call that reads a Fonso's board. `held` is the version that the phone has.
pub(crate) fn read_board(thing: Thing, fonso: &FonsoId, held: Option<&str>) -> Call {
    let how = how(thing);
    let mut params = Map::new();
    params.insert("agentId".into(), fonso.as_str().into());
    if let Some((name, held)) = how.held.zip(held) {
        params.insert(name.into(), held.into());
    }
    how.call(how.read, Value::Object(params).to_string())
}

/// The call that reads what may be done without asking, with these parameters.
/// Has a computer prepare what is signed on the page of the permissions.
pub(crate) fn prepare_permissions(params: String) -> Call {
    Call {
        service: CINGULATE,
        operation: "permissions.prepare",
        params,
    }
}

pub(crate) fn read_permissions(params: String) -> Call {
    let how = how(Thing::Permissions);
    how.call(how.read, params)
}

/// The calls of a reading. All answers together are the answer.
pub(crate) fn read(thing: Thing, held: Option<&str>, fonsos: &[FonsoId]) -> Vec<Call> {
    let how = how(thing);
    if thing == Thing::Places {
        let ids = |some: &[FonsoId]| some.iter().map(|id| id.as_str().into()).collect();
        let params = |some| json!({ "agentIds": Value::Array(ids(some)) }).to_string();
        return (fonsos.chunks(PLACES_IN_A_CALL))
            .map(|some| how.call(how.read, params(some)))
            .collect();
    }
    let mut params = Map::new();
    if let Some((name, held)) = how.held.zip(held) {
        params.insert(name.into(), held.into());
    }
    vec![how.call(how.read, Value::Object(params).to_string())]
}

/// The call that asks for another page. `None` for a thing whose answers have only one.
pub(crate) fn page(thing: Thing, next: &Json) -> Option<Call> {
    let how = how(thing);
    let params = one(Some((how.page?, next)));
    Some(how.call(how.read, params))
}

/// The card in a notice of the approvals, if it's about one. It may have ended.
pub(crate) fn card_in(notice: &[u8]) -> Option<Json> {
    #[derive(serde::Deserialize)]
    struct Notice<'a> {
        #[serde(borrow)]
        card: Option<&'a RawValue>,
    }
    let notice: Notice<'_> = serde_json::from_slice(notice).ok()?;
    Some(Json::from(notice.card?.to_owned()))
}

/// An object with one member, or an empty one. The value goes back byte for byte as the computer has sent it.
fn one(member: Option<(&str, &Json)>) -> String {
    match member {
        Some((name, value)) => {
            let name = to_raw_value(name).expect("a text can be written");
            format!("{{{}:{}}}", name.get(), value.get())
        }
        None => "{}".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approval_features() -> Value {
        json!(
            [
                phone_approval::CLIENT_FEATURES.as_slice(),
                &["folder-choice"]
            ]
            .concat()
        )
    }

    fn text(call: Option<Call>) -> String {
        let call = call.expect("there is such a call");
        format!("{} {} {}", call.service, call.operation, call.params)
    }

    #[test]
    fn a_cursor_goes_back_as_it_came() {
        let cursor = to_raw_value(&json!({"incarnation": "a", "seq": 7})).expect("it's JSON");
        let cursor = Json::from(cursor);
        assert_eq!(
            text(watch(Thing::Questions, Some(&cursor))),
            r#"prefrontal ask.watch_pending_for_user {"cursor":{"incarnation":"a","seq":7},"clientFeatures":["hire-change-titles"]}"#
        );
        assert_eq!(
            text(watch(Thing::Places, Some(&cursor))),
            "entorhinal agent.where_watch {}"
        );
        assert_eq!(watch(Thing::OwnProof, None), None);
        assert_eq!(
            text(page(Thing::Approvals, &cursor)),
            format!(
                r#"cingulate consent.list_pending {{"continuation":{{"incarnation":"a","seq":7}},"clientFeatures":{}}}"#,
                approval_features()
            )
        );
    }

    /// With another list the service would leave cards out, or refuse even a no.
    #[test]
    fn every_call_about_approvals_says_what_this_version_can_show() {
        let features = approval_features();
        let calls = [
            watch(Thing::Approvals, None),
            read(Thing::Approvals, None, &[]).pop(),
        ];
        for call in calls {
            let params = call.expect("there is such a call").params;
            let params: Value = serde_json::from_str(&params).expect("it's JSON");
            assert_eq!(params, json!({ "clientFeatures": features }));
        }
    }

    #[test]
    fn places_are_asked_for_by_64() {
        let fonsos: Vec<FonsoId> = (0..130).map(|number| number.to_string().into()).collect();
        let calls = read(Thing::Places, None, &fonsos);
        let count = |call: &Call| {
            let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
            params["agentIds"].as_array().map(Vec::len)
        };
        let counts: Vec<_> = calls.iter().map(count).collect();
        assert_eq!(counts, [Some(64), Some(64), Some(2)]);
    }

    #[test]
    fn a_reading_names_what_is_held() {
        let of = |thing, held| read(thing, held, &[]).swap_remove(0).params;
        assert_eq!(of(Thing::Names, Some("run:1")), r#"{"token":"run:1"}"#);
        assert_eq!(
            of(Thing::Approvals, Some("r")),
            format!(
                r#"{{"if_revision":"r","clientFeatures":{}}}"#,
                approval_features()
            )
        );
        assert_eq!(of(Thing::Rooms, None), "{}");
        assert_eq!(
            of(Thing::Questions, None),
            r#"{"clientFeatures":["hire-change-titles"]}"#
        );
    }

    #[test]
    fn a_board_is_asked_for_by_its_fonso() {
        let (board, ada) = (Thing::Board(phone_link::FonsoNumber(7)), "ada".into());
        assert_eq!(
            text(watch_board(board, &ada)),
            r#"prefrontal board.versions_watch {"agentIds":["ada"]}"#
        );
        assert_eq!(
            text(Some(read_board(board, &ada, None))),
            r#"prefrontal board.state {"agentId":"ada"}"#
        );
        assert_eq!(
            text(Some(read_board(board, &ada, Some("bv2-1")))),
            r#"prefrontal board.state {"agentId":"ada","ifVersion":"bv2-1"}"#
        );
    }
}
