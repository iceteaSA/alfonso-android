//! What the makers of tools have drawn for their calls, as a computer serves it: recorded samples of Agent Foundational Toolkit.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use super::computer::{Chat, Computer};
use crate::{Failure, refused};

macro_rules! sample {
    ($name:literal) => {
        include_str!(concat!("../../../phone-display/fixtures/", $name, ".json"))
    };
}

/// The version of the tool that runs commands, as the calls in these chats name it.
pub const BASH: &str =
    "tp1:bash:019128a28f9f2724d2c086f93a1c74222b294ad95fee8b255fa799b257397a4f:3";
/// The same for the tool that reads files. Its row is made from what was recorded of the call.
pub const READ: &str =
    "tp2:read:0da9a959f3b60fb7c692d98564ebf8b4733370abdf713150f07b46afecca2cfe:1";

/// What a computer has of cards.
#[derive(Clone, Default)]
pub struct Makers {
    /// What the makers have for each version of a tool.
    pub views: Map<String, Value>,
    /// The templates, by their digests.
    pub templates: BTreeMap<String, Value>,
    /// It's too old to know of cards.
    pub is_old: bool,
    /// Which views and templates were asked for, each time.
    pub asked: Vec<String>,
    /// Why no detail can be read.
    pub refuses_details: Option<Failure>,
    /// What the modules say now to a read that a view declares, by its name.
    pub reads: BTreeMap<String, Result<Value, Failure>>,
}

impl Makers {
    /// Those of Agent Foundational Toolkit for its commands and for reading files.
    pub fn of_code_tools() -> Self {
        let mut makers = Self::default();
        let parsed = |text: &str| serde_json::from_str::<Value>(text).expect("a recorded answer");
        for views in [
            sample!("phone-reader-provider-views-v1/02-views"),
            sample!("phone-reader-aft-read-side-v2/02-views"),
        ] {
            let mut views = parsed(views);
            let views = views["result"]["views"].as_object_mut().expect("views");
            makers.views.append(views);
        }
        let templates = [
            (
                sample!("phone-reader-provider-views-v1/05-template-bash-row-1.request"),
                sample!("phone-reader-provider-views-v1/05-template-bash-row-1"),
            ),
            (
                sample!("phone-reader-provider-views-v1/05-template-bash-page-1.request"),
                sample!("phone-reader-provider-views-v1/05-template-bash-page-1"),
            ),
            (
                sample!(
                    "phone-reader-provider-views-v1/05-template-notice-bash_finished-row-1.request"
                ),
                sample!("phone-reader-provider-views-v1/05-template-notice-bash_finished-row-1"),
            ),
            (
                sample!(
                    "phone-reader-provider-views-v1/05-template-notice-bash_finished-page-1.request"
                ),
                sample!("phone-reader-provider-views-v1/05-template-notice-bash_finished-page-1"),
            ),
            (
                sample!("phone-reader-aft-read-side-v2/04-template-read-row-1.request"),
                sample!("phone-reader-aft-read-side-v2/04-template-read-row-1"),
            ),
            (
                sample!("phone-reader-aft-read-side-v2/04-template-read-page-1.request"),
                sample!("phone-reader-aft-read-side-v2/04-template-read-page-1"),
            ),
        ];
        for (request, answer) in templates {
            let digest = parsed(request)["params"]["digest"].clone();
            let digest = digest.as_str().expect("a digest").to_owned();
            makers
                .templates
                .insert(digest, parsed(answer)["result"].take());
        }
        makers
    }
}

/// The recorded view of a command whose page shows the live output that its maker writes, for the version of the tool in these chats.
pub fn with_a_live_page(makers: &mut Makers) {
    let parsed = |text: &str| serde_json::from_str::<Value>(text).expect("a recorded answer");
    let mut views = parsed(sample!("phone-reader-tool-live-v2/02-views"));
    let views = views["result"]["views"].as_object_mut().expect("views");
    let view = views.values_mut().next().expect("a view").take();
    for (name, template) in [
        ("row", sample!("phone-reader-tool-live-v2/12-template-row")),
        (
            "page",
            sample!("phone-reader-tool-live-v2/13-template-page"),
        ),
    ] {
        let digest = view[name].as_str().expect("a digest").to_owned();
        makers
            .templates
            .insert(digest, parsed(template)["result"].take());
    }
    makers.views.insert(BASH.into(), view);
}

/// The page of a read file that also names the file, as its maker exports it. What it names is in the record of the call: the folder of the
/// project and the computer.
pub fn with_a_page_that_names_its_file(makers: &mut Makers) {
    // The checksum of the template in the form in which the service sends it.
    const DIGEST: &str = "sha256:1e6c7dc7929681525a70a9841c5905f0fcd0d83c27dfc760022c62793165bc58";
    let export = sample!(
        "file-pages-v1/tool-views-check/tp2_read_0da9a959f3b60fb7c692d98564ebf8b4733370abdf713150f07b46afecca2cfe_1"
    );
    let mut export = serde_json::from_str::<Value>(export).expect("a recorded view");
    let page = export["view"]["template"]["page"].take();
    let view = makers.views.get_mut(READ).expect("the view of a read file");
    view["page"] = DIGEST.into();
    view["templateRevision"] = export["view"]["template_revision"].take();
    makers
        .templates
        .insert(DIGEST.into(), json!({ "template": page }));
}

impl Chat {
    /// What the maker has kept for the page of this call.
    fn detail_of(&self, call: &str) -> Option<Value> {
        let kept = || {
            let is_kept = self.keeps_details && call.len().is_multiple_of(2);
            is_kept.then(|| json!({ "stdout": "kept beside the call\n" }))
        };
        self.details.get(call).cloned().or_else(kept)
    }

    /// Puts the version of the card into a call, and what was recorded of it once it has ended.
    pub(super) fn names_its_card(&self, call: &mut Map<String, Value>) {
        let has_ended = call.contains_key("finishedAtMs");
        let (pin, record) = match call["tool"].as_str() {
            Some("bash") => {
                let record = json!({"exitCode": 0, "endReason": "exited", "outputBytes": 12});
                (BASH, record)
            }
            Some("read") => {
                let path = call["input"]["path"].clone();
                let record = json!({
                    "outcome": "success", "path": path, "readKind": "text", "shownStart": 1, "shownEnd": 40,
                    "totalLines": 40,
                });
                (READ, record)
            }
            _ => return,
        };
        call.insert("schemaPin".into(), pin.into());
        let key = call["callKey"].as_str().unwrap_or_default();
        let has_detail = self.details.contains_key(key)
            || pin == BASH && has_ended && self.detail_of(key).is_some();
        call.insert("detail".into(), has_detail.into());
        if has_ended {
            call.insert("record".into(), record);
        }
    }
}

impl Computer {
    /// What the maker of a tool has kept for the page of a call. It's only asked for by a page that reads it, and if there's one.
    pub(super) fn detail(&mut self, params: &Value) -> Result<Value, Failure> {
        let call = params["callKey"].as_str().expect("a call").to_owned();
        let (pin, _) = self.call_named(params, &call)?;
        // By the version of the tool and not by the template that this computer has: a phone can have a better one from another computer.
        assert_eq!(pin, BASH, "the page of the other tool reads no detail");
        let detail = self.of(params)?.detail_of(&call);
        let detail = detail.expect("the chat has said that there's none");
        match &self.makers.refuses_details {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(json!({ "detail": detail })),
        }
    }

    /// What a module says now, for the page of a call. A view has to declare it.
    pub(super) fn read_for_a_page(&mut self, params: &Value) -> Result<Value, Failure> {
        let call = params["callKey"].as_str().expect("a call").to_owned();
        let name = params["read"].as_str().expect("a name").to_owned();
        let (pin, message) = self.call_named(params, &call)?;
        assert_eq!(params["messageId"].as_str(), message.as_deref());
        let declared = self.makers.views[pin]["reads"].as_array().expect("reads");
        assert!(
            declared.iter().any(|read| read["name"] == name.as_str()),
            "{name} isn't declared"
        );
        let said = self.makers.reads.get(&name).cloned();
        said.unwrap_or_else(|| Ok(json!({ "lines": [name] })))
    }

    /// The version of the tool that a call belongs to, and the message that has it, if it has ended. The chat can have moved away, or lost
    /// the call, while the question was on its way.
    fn call_named(
        &mut self,
        params: &Value,
        call: &str,
    ) -> Result<(&'static str, Option<String>), Failure> {
        let chat = self.of(params)?;
        let messages = chat.messages.iter();
        let mut parts = messages.flat_map(|message| {
            let parts = message["parts"].as_array().into_iter().flatten();
            parts.map(move |part| (message, part))
        });
        let found = parts.find(|(_, part)| part["callKey"] == call);
        let gone = || refused("not_found", "that message holds no such call", None);
        let (message, part) = found.ok_or_else(gone)?;
        let pin = if part["tool"] == "bash" { BASH } else { READ };
        let has_ended = part.get("finishedAtMs").is_some();
        let name = message["messageId"].as_str().map(str::to_owned);
        Ok((pin, name.filter(|_| has_ended)))
    }

    /// The two questions about cards.
    pub(super) fn draws(&mut self, operation: &str, params: &Value) -> Result<Value, Failure> {
        let its = &mut self.makers;
        if its.is_old {
            return Err(refused(
                "unknown_method",
                "there is no such operation",
                None,
            ));
        }
        if operation == "display.template" {
            let digest = params["digest"].as_str().expect("a digest");
            its.asked.push(digest.to_owned());
            let template = its.templates.get(digest).cloned();
            return template.ok_or_else(|| refused("not_found", "no such template", None));
        }
        let mut views = Map::new();
        for pin in params["pins"].as_array().expect("the pins") {
            let pin = pin.as_str().expect("a pin");
            its.asked.push(pin.to_owned());
            if let Some(view) = its.views.get(pin) {
                views.insert(pin.to_owned(), view.clone());
            }
        }
        Ok(json!({ "views": views }))
    }
}
