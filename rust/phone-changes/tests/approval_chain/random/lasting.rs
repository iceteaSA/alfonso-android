//! Ordinary cards with choices that count on several computers: what is really behind them, who may sign it, and how the
//! computer takes it.
//!
//! The world knows of each record that was ever made which sentences it stands for, and for which ticks. So it can say of each
//! signature what the person must have read, without asking the crate.

use std::collections::BTreeSet;

use phone_approval::{
    Event, ForGood, Line, Millis, Names, Offer, Page, Pale, ReadId, Reading, Rows, RowsId, Sign,
    State, Tap, TicksAllow,
};
use phone_signed::{OwnName, ResourceKind};
use serde_json::{Value, json};

use super::{CardKey, Ceremony, Truth, Way, World, told};
use crate::choice_support::{FIRST, FONSOS, SECOND_ONE, behind_with, grant_called, grant_id, row};
use crate::signed_support::{Key, decode, digest, digests_in, list_text};
use crate::support::{bytes, with};

/// What stands behind the choices of a card.
#[derive(Clone, Debug, Default)]
pub(super) struct Choices {
    /// The digest of the record behind the option "always", and its id.
    option: Option<(String, String)>,
    /// The number and the time of the permission behind the ticks.
    ticks: Option<(u64, i64)>,
    /// The members of the signature that was recorded.
    signature: Option<Value>,
}

/// What a record stands for.
#[derive(Clone, Debug)]
pub(super) struct Meant {
    sentences: Vec<String>,
    /// A tap can be enough for it.
    pub is_everyday: bool,
    /// The ticks that it was made for.
    ticks: Option<Vec<String>>,
}

/// What a permission allows a Fonso.
#[derive(Clone, Debug)]
pub(super) enum With {
    /// To send email to this address, which is never an everyday thing.
    Address(String),
    /// To send email from this account, which is one.
    Account(String),
}

impl With {
    fn row(&self, fonso: &str) -> Value {
        match self {
            Self::Address(address) => row(fonso, address),
            Self::Account(account) => with(row(fonso, "anna@example.com"), |row| {
                row["subject"] = json!({"kind": "connection", "id": "mail-1"});
                row["resource"] = json!({"kind": "account", "key": account, "label": account});
            }),
        }
    }
}

/// What has to stand on the page, whatever the computer calls the Fonso: the phone's own name, or the id if it has none.
fn sentence(fonso: &str, what: &With) -> String {
    let name = match fonso {
        // The phone doesn't know this one, and its computer gives it the name of another.
        "wren" => "Lark ‹agent-wren›".to_owned(),
        _ => format!("{}{}", fonso[..1].to_uppercase(), &fonso[1..]),
    };
    match what {
        With::Address(address) => format!("{name} may send email with Gmail to {address}."),
        With::Account(account) => format!("{name} may send email with Mail on {account}."),
    }
}

/// A phone that knows two of the four Fonsos and one of the two computers by itself.
pub(super) fn knows_some(mut names: Names) -> Names {
    let known = &mut names.computers;
    known.own_fonsos.retain(|its| its.agent_id != "agent-wren");
    known.own_names = vec![OwnName {
        machine_id: FIRST.to_owned(),
        name: "studio".to_owned(),
    }];
    names
}

/// Those of these ticks that have something behind them.
fn with_something(ticks: &[String]) -> Vec<String> {
    let mut all: Vec<String> = ticks.iter().filter(|id| *id != "birch").cloned().collect();
    all.sort_unstable();
    all
}

/// The members that a signature has in an answer.
pub(super) fn signature_of(params: &Value) -> Option<Value> {
    let names = ["grantSignatures", "grantListSignature"];
    let mut found = names.iter().filter_map(|name| params.get(name));
    let one = found.next().cloned();
    assert!(found.next().is_none(), "two forms at once: {params}");
    one
}

/// The sentences that these rows are.
fn words_of(rows: Rows, offer: &Offer, page: &Page) -> Vec<String> {
    let all = sentences(offer, page);
    let own = offer.signs.as_ref().and_then(|signs| signs.choice.as_ref());
    let own = own.map_or(0, |its| its.lines.len());
    all[if rows.on_a_sheet { 0 } else { own }..].to_vec()
}

/// The sentences on the option and below the ticks.
fn sentences(offer: &Offer, page: &Page) -> Vec<String> {
    let choice = offer.signs.as_ref().and_then(|signs| signs.choice.as_ref());
    let of_choice = choice.iter().flat_map(|its| its.lines.iter());
    let below = match &page.ticks_allow {
        Some(TicksAllow::These(grants)) => &grants[..],
        _ => &[],
    };
    let below = below.iter().flat_map(|its| its.lines.iter());
    of_choice
        .chain(below)
        .map(|line| line.text.clone())
        .collect()
}

impl World {
    /// What a computer calls the Fonsos and the computers. Half of the time somebody has taken it over, and it gives one the name of
    /// another.
    fn names_of_the_computer(&mut self) -> cingulate_grant::Names {
        let mut names = crate::choice_support::names();
        let mut calls = |id: &str, name: &str| {
            let all = names.agents.iter_mut().chain(&mut names.computers);
            let (_, one) = all
                .into_iter()
                .find(|(its, _)| *its == id)
                .expect("it has a name");
            name.clone_into(&mut one.name);
        };
        calls("agent-wren", "Lark");
        if self.random.one_in(2) {
            calls("agent-cedar", "Marble");
            calls("agent-marble", "Cedar");
            calls(FIRST, "home-pc");
            calls(SECOND_ONE, "studio");
            self.reached.insert("a computer with false names");
        }
        names
    }

    /// Puts something to sign behind the choices of a new card, or behind those of one that has changed.
    pub(super) fn has_choices(&mut self, card: &mut Value, clock: i64) -> Choices {
        let mut choices = Choices::default();
        card["requesterLabel"] = json!("reserved:plexus");
        let sort = self.random.below(4);
        if sort != 0 {
            let number = self.count();
            // With the ticks beside them, some fit on the card and some don't.
            let count = match self.random.one_in(2) {
                true => 1,
                false => 2 + self.random.below(6),
            };
            let is_everyday = self.asks_for_an_everyday_thing();
            let all: Vec<With> = (0..count)
                .map(|place| match is_everyday {
                    // One that isn't everyday can't hide behind others that are. The rows stand in the order of their keys.
                    false if place + 1 == count => {
                        With::Address(format!("n{number}p{place}@example.com"))
                    }
                    _ => With::Account(format!("n{number}p{place}")),
                })
                .collect();
            let rows: Vec<Value> = all.iter().map(|one| one.row("cedar")).collect();
            let grant = grant_called(number, &rows, clock, &self.names_of_the_computer());
            let hash = digest(&decode(&grant["record_b64url"]));
            let sentences = all.iter().map(|one| sentence("cedar", one)).collect();
            self.meant.insert(
                hash.clone(),
                Meant {
                    sentences,
                    is_everyday,
                    ticks: None,
                },
            );
            choices.option = Some((hash, grant_id(number)));
            let always = json!({
                "id": "always", "label": "UNSIGNED always", "detail": "UNSIGNED detail", "effect": "grant", "grant": grant,
            });
            let options = card["options"].as_array_mut().expect("a list");
            options.retain(|option| option["id"] != "always");
            options.insert(1, always);
        }
        if sort < 3 {
            let number = self.count();
            choices.ticks = Some((number, clock));
            let options: Vec<Value> = (FONSOS.iter())
                .map(|id| json!({"id": id, "label": format!("The Fonso {id}")}))
                .collect();
            let digest = format!("digest {number}");
            card["picksDigest"] = json!(digest);
            card["cardPicks"] = json!({"sections": [{
                "key": "things", "kind": "agents", "label": digest, "min": 0, "max": 4, "options": options,
                "providerModule": "plexus", "signsGrants": true,
            }]});
        }
        if !self.random.one_in(4) {
            card["signatureList"] = json!(true);
        }
        choices
    }

    /// The computer says what these ticks allow.
    pub(super) fn says_what_ticks_allow(
        &mut self,
        number: ReadId,
        key: &CardKey,
        params: &Value,
        asked: Millis,
    ) {
        let age = self.age(asked);
        let end = if self.is_lost(6) {
            Reading::Failed
        } else {
            match self.what_ticks_allow(key, params) {
                Ok(reply) => Reading::Answered(bytes(&json!({ "result": reply })), age),
                Err(code) => Reading::Refused(code.to_owned(), age),
            }
        };
        self.sends(Way::Arrives(Event::Read(number, end)));
    }

    fn what_ticks_allow(&mut self, key: &CardKey, params: &Value) -> Result<Value, &'static str> {
        let called = self.names_of_the_computer();
        let Some(truth) = self.truths.get(key) else {
            return Err("elicitation_not_found");
        };
        let no = |code: &str| json!({"ok": false, "code": code, "elicitation": told(&truth.card)});
        if truth.card["state"] != "pending" {
            return Ok(no("conflict"));
        }
        if truth.card["picksDigest"] != params["picksDigest"] {
            return Ok(no("elicitation_card_changed"));
        }
        let (number, made) = truth.choices.ticks.expect("the card signs ticks");
        let ticks: Vec<String> =
            serde_json::from_value(params["selections"]["things"].clone()).expect("a list");
        let names: Vec<&str> = ticks.iter().map(String::as_str).collect();
        let what = self.taps.behind_ticks();
        let mut reply = behind_with(&truth.card, number, &names, made, &called, |id| {
            what.row(id)
        });
        self.says_which_key(&key.0, &mut reply);
        if let Some(grant) = reply["grants"].get_mut(0) {
            grant["section"] = json!("things");
            let sentences = with_something(&ticks);
            let sentences = sentences.iter().map(|id| sentence(id, &what));
            self.meant.insert(
                digest(&decode(&grant["record_b64url"])),
                Meant {
                    sentences: sentences.collect(),
                    is_everyday: self.taps.is_everyday,
                    ticks: Some(with_something(&ticks)),
                },
            );
        }
        Ok(reply)
    }

    /// The records that a yes with this option and these ticks has to sign, by the word of the computer.
    fn has_to_sign(&self, truth: &Truth, params: &Value) -> BTreeSet<String> {
        let mut all = BTreeSet::new();
        if params["choiceId"] == "always" {
            let option = truth.choices.option.as_ref();
            all.insert(option.expect("there's something behind it").0.clone());
        }
        let ticks: Vec<String> =
            serde_json::from_value(params["selections"]["things"].clone()).unwrap_or_default();
        let names: Vec<&str> = ticks.iter().map(String::as_str).collect();
        if let Some((number, made)) = truth.choices.ticks {
            let (called, what) = (crate::choice_support::names(), self.taps.behind_ticks());
            let reply = behind_with(&truth.card, number, &names, made, &called, |id| {
                what.row(id)
            });
            let grants = reply["grants"].as_array().expect("a list").iter();
            all.extend(grants.map(|its| digest(&decode(&its["record_b64url"]))));
        }
        all
    }

    /// What the computer has against the signature of an answer, or against that there's none.
    ///
    /// The phone may have answered a card that was another one a moment ago. Everything else is a fault of the phone.
    pub(super) fn refuses_the_signature(
        &self,
        key: &CardKey,
        params: &Value,
    ) -> Option<&'static str> {
        let truth = &self.truths[key];
        let signature = signature_of(params);
        if params["choiceId"] == "always" && truth.choices.option.is_none() {
            return Some("elicitation_choice_not_offered");
        }
        let needed = self.has_to_sign(truth, params);
        let given: BTreeSet<String> = match &signature {
            None => BTreeSet::new(),
            Some(Value::Array(one)) => {
                let id = one[0]["grant_id"].as_str().expect("an id");
                let its = needed.iter().find(|record| self.id_of(truth, record) == id);
                its.cloned().into_iter().collect()
            }
            Some(list) => digests_in(list).into_iter().collect(),
        };
        if signature.is_some() {
            assert_eq!(params.get("userPresence"), None, "the signature says it");
        }
        (given != needed || (needed.is_empty() && signature.is_some()))
            .then_some("elicitation_invalid_answer")
    }

    fn id_of(&self, truth: &Truth, record: &str) -> String {
        match (&truth.choices.option, truth.choices.ticks) {
            (Some((its, id)), _) if its == record => id.clone(),
            (_, Some((number, _))) => grant_id(number),
            _ => panic!("no record of this card"),
        }
    }

    pub(super) fn takes_the_signature(&mut self, key: &CardKey, params: &Value) {
        let truth = self.truths.get_mut(key).expect("it's there");
        truth.choices.signature = signature_of(params);
        match &truth.choices.signature {
            Some(Value::Array(_)) => self.reached.insert("one signed choice"),
            Some(_) => self.reached.insert("a choice and ticks"),
            None => false,
        };
    }

    /// Whether this is the very answer that was recorded.
    pub(super) fn is_the_same_signature(&self, key: &CardKey, params: &Value) -> bool {
        self.truths[key].choices.signature == signature_of(params)
    }

    // ---- The rules ----

    /// The person has tapped a yes that takes a signature. Everything that it signs was on the screen, long enough and to its end.
    pub(super) fn judge_the_choice(&self, tap: &Tap, page: &Page) {
        let story = || self.story();
        assert_eq!(page.state, State::Open { without: None });
        assert_eq!((tap.version, tap.choices), (page.version, page.choices));
        let offer = |page: &Page| -> Offer {
            let mut offers = page.options.iter();
            let its = offers.find(|offer| offer.id == tap.option);
            its.cloned().expect("it was offered")
        };
        let its = offer(page);
        assert!(its.is_ready && its.pale.is_none(), "{}", story());
        assert!(!its.takes_two_taps || its.is_armed, "a first tap is no yes");
        let (since, _) = self.since[&page.version];
        assert!(self.now() - since >= 700, "{}", story());
        // Since when these very words stand there, with a yes that can be tapped.
        let words = sentences(&its, page);
        let same = |old: &&(Millis, Page)| {
            let mut there = old.1.options.iter().filter(|offer| offer.id == tap.option);
            old.1.id == page.id
                && there.any(|there| there.is_ready && sentences(there, &old.1) == words)
        };
        let since = self.seen.iter().rev().take_while(same).last();
        let since = since.map_or(0, |(since, _)| *since);
        assert!(self.now() - since >= 700, "its words are new\n{}", story());
        let rows = its.signs.as_ref().and_then(|signs| signs.rows);
        let own = its.signs.as_ref().and_then(|signs| signs.choice.as_ref());
        let is_ticked = words.len() > own.map_or(0, |its| its.lines.len());
        assert_eq!(rows.is_some(), is_ticked || words.len() > 6);
        if let Some(rows) = rows {
            assert_eq!(rows.on_a_sheet, words.len() > 6);
            assert!(
                self.rows_read.contains(&rows.id),
                "nobody has read it\n{}",
                story()
            );
            // What was read under this number were these words, always.
            let words = words_of(rows, &its, page);
            for (_, old) in &self.seen {
                for offer in &old.options {
                    let same = offer.signs.as_ref().and_then(|signs| signs.rows);
                    if let Some(same) = same.filter(|its| its.id == rows.id) {
                        assert_eq!(words_of(same, offer, old), words, "{}", story());
                    }
                }
            }
        }
        self.judge_that_it_is_the_only_one(self.open.as_ref().expect("a page"), page);
    }

    /// Android is asked for the signature of a choice.
    pub(super) fn asks_to_sign_a_choice(&self, sign: &Sign, tap: &Tap, page: &Page) {
        self.judge_the_choice(tap, page);
        if !self.is_an_introduction(&sign.bytes) {
            self.judge_what_is_signed(&sign.bytes, &tap.option, page);
        }
    }

    /// The bytes stand for just those sentences that were on the screen, and for just the ticks beside them.
    pub(super) fn judge_what_is_signed(&self, signed: &[u8], option: &str, page: &Page) {
        let first: Value = serde_json::from_slice(signed).unwrap_or_default();
        let records: Vec<String> = match first["kind"].as_str() {
            Some("signature-list/v1") => digests_in(&first),
            // A record that is signed alone.
            _ => vec![
                first["record_digest"]
                    .as_str()
                    .expect("a digest")
                    .to_owned(),
            ],
        };
        let meant: Vec<&Meant> = records.iter().map(|record| &self.meant[record]).collect();
        let mut offers = page.options.iter();
        let offer = offers.find(|offer| offer.id == option).expect("offered");
        let shown: BTreeSet<String> = sentences(offer, page).into_iter().collect();
        let said = meant.iter().flat_map(|its| its.sentences.clone());
        assert_eq!(shown, said.collect(), "{}", self.story());
        let signing = page.sections.iter().filter(|its| its.section.signs_grants);
        let ticked = signing.flat_map(|its| with_something(&its.chosen));
        let for_ticks = meant.iter().filter_map(|its| its.ticks.clone());
        let for_ticks: Vec<String> = for_ticks.flatten().collect();
        assert_eq!(ticked.collect::<Vec<_>>(), for_ticks, "{}", self.story());
    }

    /// A signed choice leaves.
    pub(super) fn judge_the_signed_choice(
        &mut self,
        ceremony: &Ceremony,
        params: &Value,
        before: &Page,
    ) {
        assert!(ceremony.is_right, "a wrong one");
        assert!(matches!(before.state, State::Signing { .. }));
        let page = &ceremony.page;
        assert_eq!(
            (&page.what, &page.sections),
            (&before.what, &before.sections)
        );
        assert_eq!(page.ticks_allow, before.ticks_allow, "{}", self.story());
        assert_eq!(page.place, before.place);
        let option = params["choiceId"].as_str().expect("a word");
        assert_eq!(
            before.state,
            State::Signing {
                length: option.to_owned()
            }
        );
        self.judge_what_is_signed(&ceremony.bytes, option, page);
        self.judge_the_members(params, page);
        let signature = signature_of(params).expect("a choice has its signature");
        let key = Key::new(ceremony.by);
        assert_eq!(self.tapped_with(params).is_some(), ceremony.is_tapped);
        if ceremony.is_tapped {
            let was_free = if ceremony.finger.is_some() {
                "a yes right behind the introduction"
            } else {
                "a yes without a finger"
            };
            self.reached.insert(was_free);
        }
        match &signature {
            Value::Array(one) => {
                assert_eq!(one.len(), 1);
                assert!(key.fits(&ceremony.bytes, &decode(&one[0]["signature_b64url"])));
            }
            list => {
                let text = list_text(&digests_in(list), key.public().fingerprint().as_str());
                assert_eq!(text, ceremony.bytes);
                assert!(key.fits(&text, &decode(&list["signature_b64url"])));
            }
        }
        self.given.push((
            self.open.clone().expect("a page"),
            option.to_owned(),
            signature,
        ));
    }

    fn judge_the_members(&self, params: &Value, page: &Page) {
        match page.sections.first() {
            Some(section) => {
                assert_eq!(params["picksDigest"], json!(section.section.label.text));
                assert_eq!(params["selections"], json!({"things": section.chosen}));
            }
            None => assert_eq!(params.get("selections"), None),
        }
    }

    /// The same signature leaves once more, after a tap on the same yes. Nobody knew what had become of the first.
    pub(super) fn judge_the_same_again(&mut self, tap: &Tap, params: &Value, page: &Page) {
        self.judge_the_choice(tap, page);
        self.judge_the_members(params, page);
        let key = self.open.clone().expect("a page");
        let signature = signature_of(params).expect("a choice has its signature");
        let its = (key, tap.option.clone(), signature);
        assert!(
            self.given.contains(&its),
            "nobody has given it\n{}",
            self.story()
        );
        self.reached.insert("the same signature again");
    }

    /// An answer without a signature leaves. By the word of the page nothing needs one.
    pub(super) fn judge_that_nothing_is_to_sign(&self, params: &Value, page: &Page) {
        assert_eq!(signature_of(params), None);
        let mut offers = page.options.iter();
        let offer = offers.find(|offer| params["choiceId"] == offer.id.as_str());
        if offer.is_some_and(|offer| offer.allows) {
            assert_ne!(params["choiceId"], "always", "{}", self.story());
            let of_sections = (page.sections.iter()).filter(|its| its.section.signs_grants);
            for section in of_sections {
                assert!(
                    with_something(&section.chosen).is_empty(),
                    "{}",
                    self.story()
                );
            }
        }
    }

    /// How many permissions this yes signs, if all of them are everyday ones.
    pub(super) fn count_of_everyday(offer: &Offer, page: &Page) -> Option<usize> {
        let choice = offer.signs.as_ref().and_then(|signs| signs.choice.as_ref());
        let below = match &page.ticks_allow {
            Some(TicksAllow::These(grants)) => &grants[..],
            _ => &[],
        };
        let all: Vec<&ForGood> = choice.iter().map(|its| &***its).chain(below).collect();
        // The rows of this world are either about an account or about an address.
        let mut rows = all.iter().flat_map(|its| &its.permission.rows);
        let is_everyday = rows.all(|row| {
            let resource = row.resource.as_ref().expect("each has one");
            resource.kind == ResourceKind::Account
        });
        is_everyday.then_some(all.len())
    }

    /// The rules for a page with such choices, after every event.
    pub(super) fn check_the_choices(&self, page: &Page) {
        let text = format!("{page:?}");
        assert!(!text.contains("UNSIGNED"), "{text}");
        self.check_the_taps(page);
        let is_open = matches!(page.state, State::Open { .. });
        for offer in &page.options {
            assert!(offer.pale.is_none() || !offer.is_ready);
            let has_words = offer.signs.as_ref().is_some_and(|its| its.choice.is_some());
            assert_eq!(offer.id == "always", has_words, "{}", self.story());
            let choice = offer.signs.as_ref().and_then(|signs| signs.choice.as_ref());
            for computer in choice.iter().flat_map(|its| &its.permission.computers) {
                // The phone is paired with the first one and has never heard of the other. If that one is called alike, both show
                // which they are.
                let is_known = computer.machine_id == FIRST;
                assert!(computer.needs_id || is_known, "{}", self.story());
                assert!(!is_known || computer.name.as_deref() == Some("studio"));
            }
            let rows = offer.signs.as_ref().and_then(|signs| signs.rows);
            let is_unread = rows.is_some_and(|rows| !rows.was_read);
            assert!(!is_unread || !offer.is_ready, "{}", self.story());
            if offer.waits_for_the_end {
                assert!(is_unread && offer.allows && offer.pale.is_none());
            }
            // The no is there whatever else there is.
            assert!(offer.allows || !is_open || offer.is_ready);
        }
        let Some(section) = page.sections.first().filter(|its| its.section.signs_grants) else {
            assert_eq!(page.ticks_allow, None);
            return;
        };
        match &page.ticks_allow {
            Some(TicksAllow::These(_)) => {
                // What stands there is about the ticks beside it, always.
                let nobody = page.options.iter().find(|offer| offer.id == "no");
                let shown = sentences(nobody.expect("the no"), page);
                let ticked = with_something(&section.chosen);
                let what = self.taps.behind_ticks();
                let ticked = ticked.iter().map(|id| sentence(id, &what));
                assert_eq!(shown, ticked.collect::<Vec<_>>(), "{}", self.story());
            }
            None => assert!(
                with_something(&section.chosen).is_empty(),
                "{}",
                self.story()
            ),
            Some(TicksAllow::CannotBeSigned(why)) => panic!("{why:?}\n{}", self.story()),
            Some(TicksAllow::Reading | TicksAllow::NotRead) => {
                let is_ready = |offer: &Offer| offer.allows && offer.is_ready;
                assert!(!page.options.iter().any(is_ready), "{}", self.story());
            }
        }
        if is_open && page.ticks_allow == Some(TicksAllow::Reading) {
            assert!(self.phone.approval.wake_at().is_some(), "for ever");
        }
    }

    /// When everything works, each yes can be tapped, or says why no phone can give it.
    pub(super) fn check_that_choices_are_well(&self, page: &Page) {
        let reading = [Some(TicksAllow::Reading), Some(TicksAllow::NotRead)];
        assert!(!reading.contains(&page.ticks_allow), "{}", self.story());
        for offer in &page.options {
            let is_well = matches!(offer.pale, None | Some(Pale::ComputerTooOld));
            assert!(is_well, "{:?}\n{}", offer.pale, self.story());
            // Or the person has something to do first, and the page shows what.
            let has_a_reason = offer.pale.is_some()
                || offer.waits_for_the_end
                || page.text.is_some()
                || page.sections.iter().any(|section| !section.fits);
            assert!(
                offer.is_ready || has_a_reason,
                "{offer:?}\n{}",
                self.story()
            );
        }
        self.check_that_the_key_is_right(page);
    }

    /// While a signed yes is on its way, the card gets another permission under the same option. Only the signature shows that the
    /// yes was for the one before.
    pub(super) fn asks_for_another_permission(&mut self, key: &CardKey) {
        let clock = self.clock(&key.0);
        let number = self.count();
        let names = self.names_of_the_computer();
        let is_everyday = self.asks_for_an_everyday_thing();
        let waits = |truth: &&mut Truth| truth.card["state"] == "pending";
        let Some(truth) = self.truths.get_mut(key).filter(waits) else {
            return;
        };
        if truth.choices.option.is_none() {
            return;
        }
        let options = truth.card["options"].as_array_mut().expect("a list");
        let option = options.iter_mut().find(|option| option["id"] == "always");
        let option = option.expect("the permission stands behind it");
        let what = match is_everyday {
            true => With::Account(format!("n{number}")),
            false => With::Address(format!("n{number}@example.com")),
        };
        let grant = grant_called(number, &[what.row("cedar")], clock, &names);
        let hash = digest(&decode(&grant["record_b64url"]));
        option["grant"] = grant;
        truth.choices.option = Some((hash.clone(), grant_id(number)));
        let meant = Meant {
            sentences: vec![sentence("cedar", &what)],
            is_everyday,
            ticks: None,
        };
        self.meant.insert(hash, meant);
        self.tells(key);
    }

    /// Nobody knows whether a signed yes has arrived, and the person taps the same one again.
    pub(super) fn person_taps_the_same_again(&mut self, page: &Page) -> bool {
        let is_doubt =
            page.line == Some(Line::NotAnswered) && page.state == (State::Open { without: None });
        let last = (self.given.last()).filter(|(key, ..)| self.open.as_ref() == Some(key));
        let Some((_, option, _)) = last.filter(|_| is_doubt) else {
            return false;
        };
        let tap = Tap {
            version: page.version,
            choices: page.choices,
            option: option.clone(),
        };
        self.happens(Event::Tap(tap));
        true
    }

    /// The person scrolls to the last row of what a yes signs, on the page or on a sheet.
    pub(super) fn person_reads_the_rows(&mut self, page: &Page) -> bool {
        let all = page
            .options
            .iter()
            .filter_map(|its| its.signs.as_ref()?.rows);
        let Some(rows) = all.into_iter().find(|rows| !rows.was_read) else {
            return false;
        };
        let last: Vec<RowsId> = self.rows_read.iter().copied().collect();
        // Sometimes the screen says it of some that aren't there any more.
        let id = match last.last() {
            Some(old) if self.random.one_in(4) => *old,
            _ => rows.id,
        };
        self.rows_read.insert(id);
        self.reached.insert(match rows.on_a_sheet {
            true => "a sheet read",
            false => "rows on the page read",
        });
        self.happens(Event::RowsWereRead(id));
        true
    }
}

/// What changes on a page without a new version: whatever comes of the ticks, and what of it was read.
pub(super) fn without_what_changes(page: &mut Page) {
    page.ticks_allow = None;
    for offer in &mut page.options {
        offer.pale = None;
        if let Some(signs) = &mut offer.signs {
            signs.rows = None;
        }
        offer.signs = offer.signs.take().filter(|signs| signs.choice.is_some());
        offer.needs_check = false;
        offer.then_a_tap_is_enough = false;
        offer.waits_for_the_end = false;
    }
}
