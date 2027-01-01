//! The save: a list of steps, of which one at most is out.
//!
//! It knows neither the page nor the draft. It's made of what the person has seen and saved, and nothing is added later. When it
//! ends early, the steps that are left simply never go. Nobody keeps them, so no end of the app can bring them back.

mod answers;
mod request;

use std::{
    collections::{BTreeMap, VecDeque},
    fmt,
    sync::Arc,
};

use phone_causes::Reasons;
use phone_permissions::{Became as Revoked, NotRevoked, revoke_became, revoke_params};
use phone_wire::services::{CEREBELLUM, CINGULATE, PLEXUS, PREFRONTAL};
use serde_json::{Value, json};

use crate::{
    draft::{Change, Grant, Item},
    sharing::SignedAccess,
};
use answers::Said;
pub(crate) use request::Request;

/// Which step an end belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepId(pub(crate) u64);

/// The call of a step. It goes once, byte for byte, and nothing sends it again but the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Do {
    /// The service that takes it.
    pub service: &'static str,
    /// What the service is to do.
    pub operation: &'static str,
    /// The finished parameters, a JSON object.
    pub params: String,
    /// Changes with the same name here have to arrive in the order in which they went.
    pub lane: String,
    /// The computer may ask the person first whether it's really them. Then the answer can take five minutes.
    pub asks_the_person: bool,
}

/// How a step has ended, as it came. What an answer means is read here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// The service has answered with this whole body, which can still be a "no".
    Answered(&'a [u8]),
    /// The service has refused it.
    Refused {
        /// Its code.
        code: &'a str,
        /// The `detail` beside it, as JSON.
        detail: Option<&'a [u8]>,
    },
    /// Surely nothing was sent.
    NotSent,
    /// Nobody knows whether it was done.
    NotKnown,
}

/// One step with everything that is needed to say what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// The request is only made when it goes, because it names the revision that the step before has left.
    Configure(BTreeMap<Item, Change>, Option<Arc<str>>),
    /// The same for a flow that goes alone.
    AddFlow(BTreeMap<Item, Change>),
    /// A request that went before, and that goes again as it is.
    Repeat(Request),
    /// Signed permissions for these plugins go to Approvals, which passes them on to the other computers.
    Publish(Publish),
    PluginOn {
        package: Arc<str>,
        /// The signed permission. Without one it's turned on for this computer alone.
        signed: Option<Container>,
    },
    PluginOff {
        package: Arc<str>,
        permission: Arc<str>,
        scope: OffScope,
    },
    Abilities(Vec<(Arc<str>, Grant)>),
    AbilityOff(Arc<str>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OffScope {
    Here,
    /// The access list hasn't given the fleet identifiers, so read them before revoking.
    Shared,
    All(String),
}

impl OffScope {
    pub(crate) fn all_computers(permission: &str, fleet: &crate::facts::PluginFleet) -> Self {
        Self::All(
            json!({
                "scope": "all_computers",
                "targets": [{
                    "module": PLEXUS,
                    "id": permission,
                    "grant_id": &fleet.grant_id,
                    "row_key": &fleet.row_key,
                }],
            })
            .to_string(),
        )
    }
}

/// Signed permissions on their way to Approvals.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Publish {
    pub packages: Vec<Arc<str>>,
    ids: Vec<String>,
    params: String,
}

/// One signed permission.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Container(String);

/// Without the signature.
impl fmt::Debug for Publish {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Publish({:?})", self.packages)
    }
}

/// Without the signature.
impl fmt::Debug for Container {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Container(..)")
    }
}

/// Which service takes a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Service {
    Configuration,
    Plugins,
    Approvals,
    Abilities,
}

impl Step {
    fn service(&self) -> Service {
        match self {
            Self::Configure(..) | Self::AddFlow(_) | Self::Repeat(_) => Service::Configuration,
            Self::PluginOn { .. } => Service::Plugins,
            Self::Publish(_) | Self::PluginOff { .. } => Service::Approvals,
            Self::Abilities(_) | Self::AbilityOff(_) => Service::Abilities,
        }
    }
}

/// What a refusal says besides its code.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Detail {
    pub reason: Option<Arc<str>>,
    pub token: Option<Arc<str>>,
    pub is_retryable: bool,
    /// What the service itself says about the refusal.
    pub reasons: Option<Reasons>,
    pub field: Option<Arc<str>>,
    pub max: Option<usize>,
    /// The abilities that it names. `None` if it names some in a way that can't be right.
    pub abilities: Option<Vec<Arc<str>>>,
}

impl Detail {
    fn read(detail: &Value, asked: &[Arc<str>]) -> Self {
        let text = |name: &str| detail[name].as_str().map(Arc::from);
        Self {
            reason: text("reason").or_else(|| text("code")),
            token: text("token"),
            is_retryable: detail["retryable"] == true,
            reasons: Reasons::in_value(detail),
            field: text("field"),
            max: detail["max"].as_u64().and_then(|max| max.try_into().ok()),
            abilities: named(detail, asked),
        }
    }
}

/// The abilities of a request that a refusal names, in the order of the request. The first one alone, or the first and then all.
fn named(detail: &Value, asked: &[Arc<str>]) -> Option<Vec<Arc<str>>> {
    let (one, several) = (&detail["ability"], &detail["abilities"]);
    if one.is_null() && several.is_null() {
        return Some(Vec::new());
    }
    let first = asked.iter().find(|id| Some(&***id) == one.as_str())?;
    if several.is_null() {
        return Some(vec![first.clone()]);
    }
    let named: Option<Vec<&str>> = several.as_array()?.iter().map(Value::as_str).collect();
    let named = named?;
    let found: Vec<Arc<str>> = (asked.iter())
        .filter(|id| named.contains(&&***id))
        .cloned()
        .collect();
    let is_right = found.len() > 1
        && found.first() == Some(first)
        && found.len() == named.len()
        && found.iter().zip(&named).all(|(id, name)| **id == **name);
    is_right.then_some(found)
}

/// What became of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Became {
    Saved {
        revision: Option<i64>,
        changes: Vec<Option<bool>>,
    },
    /// The computer has saved a flow and still sets it up.
    BeingSetUp,
    /// The computer has turned a plugin off. Its list has to show it.
    TurnedOff,
    /// The computer has saved that a plugin is to be off, and hasn't done it yet.
    Pending {
        message: Option<Arc<str>>,
    },
    Refused {
        code: Arc<str>,
        detail: Detail,
    },
    /// Nobody knows what became of the first send of a request, and its repeat was refused for a reason that says nothing about
    /// that one.
    StillInDoubt {
        code: Arc<str>,
        detail: Detail,
    },
    Moving,
    Elsewhere,
    NotSent,
    NotKnown,
}

#[derive(Debug)]
pub(crate) enum Went {
    Configure(Request),
    Other(Step),
}

/// A save under way.
#[derive(Debug)]
pub(crate) struct Save {
    fonso: Arc<str>,
    steps: VecDeque<Step>,
    out: Option<(StepId, Went)>,
    /// The revision that the next request names.
    revision: i64,
    /// A number that the caller has drawn for this save.
    key: u128,
    requests: u32,
    /// Requests of earlier saves that the computer may have taken, and whose end isn't known.
    unfinished: Vec<Request>,
}

impl Save {
    pub fn new(
        fonso: Arc<str>,
        steps: Vec<Step>,
        revision: i64,
        key: u128,
        unfinished: Vec<Request>,
    ) -> Self {
        Self {
            fonso,
            steps: steps.into(),
            out: None,
            revision,
            key,
            requests: 0,
            unfinished,
        }
    }

    /// Which permission needs to be looked up before the next step can go.
    pub fn to_locate(&self) -> Option<&str> {
        if self.out.is_some() {
            return None;
        }
        match self.steps.front()? {
            Step::PluginOff {
                permission,
                scope: OffScope::Shared,
                ..
            } => Some(permission),
            _ => None,
        }
    }

    /// Makes the next step ready, or skips just that step if the permission couldn't be located.
    pub fn located(&mut self, params: Option<String>) -> Option<Arc<str>> {
        let Step::PluginOff { package, scope, .. } = self.steps.front_mut()? else {
            return None;
        };
        let package = package.clone();
        if let Some(params) = params {
            *scope = OffScope::All(params);
        } else {
            self.steps.pop_front();
        }
        Some(package)
    }

    /// The next step, if none is out. `id` is its number.
    pub fn next(&mut self, id: StepId) -> Option<(Do, &Went)> {
        if self.out.is_some() {
            return None;
        }
        let (what, went) = match self.steps.pop_front()? {
            Step::Configure(items, skills_from) => {
                let request = self.request(items, skills_from);
                (self.configure(&request), Went::Configure(request))
            }
            Step::AddFlow(items) => {
                let request = Request {
                    goes_alone: true,
                    ..self.request(items, None)
                };
                (self.configure(&request), Went::Configure(request))
            }
            Step::Repeat(request) => (self.configure(&request), Went::Configure(request)),
            step => {
                let what = self.other(&step);
                (what, Went::Other(step))
            }
        };
        let (_, went) = self.out.insert((id, went));
        Some((what, went))
    }

    fn configure(&self, request: &Request) -> Do {
        Do {
            service: PREFRONTAL,
            operation: "agent.configure",
            params: request.params.clone(),
            lane: format!("configuration {}", self.fonso),
            asks_the_person: false,
        }
    }

    /// The call of a step that isn't about the configuration.
    fn other(&self, step: &Step) -> Do {
        let fonso = &*self.fonso;
        let abilities = |operation, params: Value, asks_the_person| Do {
            service: CEREBELLUM,
            operation,
            params: params.to_string(),
            lane: format!("abilities {fonso}"),
            asks_the_person,
        };
        let permissions = |service, operation, params| Do {
            service,
            operation,
            params,
            lane: "permissions".into(),
            asks_the_person: true,
        };
        match step {
            Step::Publish(publish) => Do {
                asks_the_person: false,
                ..permissions(CINGULATE, "fleet.record_publish", publish.params.clone())
            },
            Step::PluginOn { package, signed } => {
                let mut params = json!({ "agent_id": fonso, "package": &**package });
                if let Some(Container(signed)) = signed {
                    params["container_b64url"] = signed.as_str().into();
                }
                Do {
                    // The signature is the person's yes already.
                    asks_the_person: signed.is_none(),
                    ..permissions(PLEXUS, "plugin_access.grant", params.to_string())
                }
            }
            // A person can have chosen that their computer asks before it ends a permission, too.
            Step::PluginOff {
                permission, scope, ..
            } => {
                let params = match scope {
                    OffScope::Here => revoke_params(PLEXUS, permission),
                    OffScope::All(params) => params.clone(),
                    OffScope::Shared => unreachable!("shared permissions are read before sending"),
                };
                permissions(CINGULATE, "permissions.revoke", params)
            }
            Step::Abilities(grants) => {
                abilities("ability_access.grant", grant_params(fonso, grants), true)
            }
            Step::AbilityOff(id) => {
                let params = json!({ "agent_id": fonso, "ability": &**id });
                abilities("ability_access.revoke", params, false)
            }
            Step::Configure(..) | Step::AddFlow(_) | Step::Repeat(_) => {
                unreachable!("their requests are made when they go")
            }
        }
    }

    /// Whether this very request was sent by an earlier save, and nobody knows what became of it.
    fn went_before(&self, went: &Went) -> bool {
        let Went::Configure(request) = went else {
            return false;
        };
        self.unfinished
            .iter()
            .any(|old| old.params == request.params)
    }

    /// The same request as before if the same changes are saved again to the same revision, and nobody knows what became of the
    /// first. Then the computer sees that it's one.
    fn request(&mut self, items: BTreeMap<Item, Change>, skills_from: Option<Arc<str>>) -> Request {
        let revision = self.revision;
        let is_same = |old: &&Request| {
            old.revision == revision
                && old.items == items
                && (!old.has_skills() || old.skills_from == skills_from)
        };
        if let Some(old) = self.unfinished.iter().find(is_same) {
            return old.clone();
        }
        self.requests += 1;
        let key = format!("{:032x}-{}", self.key, self.requests);
        Request::new(&self.fonso, revision, items, skills_from, &key)
    }

    // Plugins

    /// This plugin isn't turned on after all.
    pub fn leaves_out(&mut self, package: &str) {
        self.steps.retain(
            |step| !matches!(step, Step::PluginOn { package: its, .. } if **its == *package),
        );
    }

    /// This plugin is turned on, with this permission if it has one. It keeps its place if it has one already.
    pub fn turns_on(&mut self, package: &Arc<str>, signed: Option<Container>) {
        for step in &mut self.steps {
            if let Step::PluginOn {
                package: its,
                signed: before,
            } = step
                && its == package
            {
                *before = signed;
                return;
            }
        }
        let package = package.clone();
        self.steps.push_back(Step::PluginOn { package, signed });
    }

    /// The person has signed these. Approvals gets them before the first plugin goes.
    pub fn has_signed(&mut self, signed: SignedAccess) {
        let SignedAccess { publish, packages } = signed;
        for (package, container) in packages.iter().zip(publish.containers) {
            self.turns_on(package, Some(Container(container)));
        }
        let mut steps = self.steps.iter();
        let first = steps.position(|step| matches!(step, Step::PluginOn { .. }));
        let publish = Publish {
            packages,
            ids: publish.ids,
            params: publish.params,
        };
        self.steps
            .insert(first.unwrap_or(self.steps.len()), Step::Publish(publish));
    }

    /// This very step goes once more, before all others.
    pub fn again(&mut self, step: Step) {
        self.steps.push_front(step);
    }

    /// Takes out the plugins with a signed permission that haven't gone yet.
    pub fn takes_signed(&mut self) -> Vec<Arc<str>> {
        let mut taken = Vec::new();
        self.steps.retain(|step| match step {
            Step::PluginOn {
                package,
                signed: Some(_),
            } => {
                taken.push(package.clone());
                false
            }
            _ => true,
        });
        taken
    }

    /// No further step begins. What is out goes on.
    pub fn stop(&mut self) {
        self.steps.clear();
    }

    pub fn is_out(&self) -> Option<&Went> {
        self.out.as_ref().map(|(_, went)| went)
    }

    pub fn is_over(&self) -> bool {
        self.out.is_none() && self.steps.is_empty()
    }

    /// The step that is out has ended. Says which one it was and what became of it, and decides what may still go.
    pub fn ended(&mut self, id: StepId, end: &End<'_>) -> Option<(Went, Became)> {
        let (_, went) = self.out.take_if(|(out, _)| *out == id)?;
        let became = became(&went, end, self.went_before(&went));
        let service = match &went {
            Went::Configure(_) => Service::Configuration,
            Went::Other(step) => step.service(),
        };
        match &became {
            Became::Saved { revision, .. } => self.revision = revision.unwrap_or(self.revision),
            Became::TurnedOff | Became::Pending { .. } => {}
            Became::Refused { code, .. } => {
                if matches!(&went, Went::Other(Step::Abilities(_)))
                    && matches!(&**code, "ability_changes_required" | "save_unconfirmed")
                {
                    self.stop();
                } else if let Went::Configure(request) = &went {
                    if request.has_skills() {
                        // The person looks at their choices again, and the rest was meant to come with them.
                        self.stop();
                    } else if &**code == "configuration_changed" {
                        // The next flow would name the same old revision.
                        self.steps.retain(|step| step.service() != service);
                    }
                }
            }
            Became::NotSent | Became::StillInDoubt { .. } => {
                if let Went::Configure(request) = &went
                    && request.has_skills()
                {
                    self.stop();
                }
                // The service isn't there, and the person shouldn't wait for it at each step. The others may be.
                self.steps.retain(|step| step.service() != service);
            }
            Became::BeingSetUp | Became::Moving | Became::Elsewhere | Became::NotKnown => {
                self.stop();
            }
        }
        Some((went, became))
    }
}

/// The parameters that turn on these abilities.
fn grant_params(fonso: &str, grants: &[(Arc<str>, Grant)]) -> Value {
    let one = |(id, grant): &(Arc<str>, Grant)| {
        let mut item = json!({
            "ability": &**id,
            "reach_digest": &*grant.reach_digest,
            "picks": grant.picks,
        });
        if let Some(changes) = grant.changes {
            item["changes"] = changes.into();
        }
        item
    };
    match grants {
        // Older computers only know this form, for a single ability.
        [grant] => {
            let mut params = one(grant);
            params["agent_id"] = fonso.into();
            params
        }
        grants => {
            let items: Vec<Value> = grants.iter().map(one).collect();
            json!({ "agent_id": fonso, "items": items })
        }
    }
}

fn became(went: &Went, end: &End<'_>, went_before: bool) -> Became {
    match end {
        End::NotSent => return Became::NotSent,
        End::NotKnown => return Became::NotKnown,
        End::Answered(_) | End::Refused { .. } => {}
    }
    match answers::refusal(end).as_ref().map(|(code, _)| &**code) {
        Some("agent_moving") => return Became::Moving,
        Some("agent_held_elsewhere") => return Became::Elsewhere,
        _ => {}
    }
    let mut asked = Vec::new();
    let said = match went {
        Went::Configure(_) => answers::configured(end),
        Went::Other(Step::Publish(publish)) => answers::published(end, &publish.ids),
        Went::Other(Step::PluginOn { .. }) => answers::plugin_on(end),
        Went::Other(Step::PluginOff { permission, .. }) => return plugin_off(permission, end),
        Went::Other(Step::Abilities(grants)) => {
            asked = grants.iter().map(|(id, _)| id.clone()).collect();
            answers::abilities_on(end, grants)
        }
        Went::Other(Step::AbilityOff(_)) => answers::ability_off(end),
        Went::Other(Step::Configure(..) | Step::AddFlow(_) | Step::Repeat(_)) => {
            unreachable!("they went as requests")
        }
    };
    let (code, detail) = match said {
        Said::Done { revision } => {
            return Became::Saved {
                revision,
                changes: Vec::new(),
            };
        }
        Said::Granted(changes) => {
            return Became::Saved {
                revision: None,
                changes,
            };
        }
        Said::Unclear => return Became::NotKnown,
        Said::Refused { code, detail } => (code, Detail::read(&detail, &asked)),
    };
    let is_set_up = matches!(went, Went::Configure(request) if !request.has_skills())
        && &*code == "flow_change_unconfirmed"
        && detail.is_retryable;
    // The change is saved, or may be, so nobody may say that nothing was. The next reading shows it.
    let may_be_saved = matches!(went, Went::Configure(_))
        && (&*code == "flow_change_unconfirmed"
            || (detail.reasons.as_ref()).is_some_and(Reasons::may_have_changed));
    if is_set_up {
        Became::BeingSetUp
    } else if may_be_saved {
        Became::NotKnown
    } else if went_before && !answers::settles(&code) {
        Became::StillInDoubt { code, detail }
    } else {
        Became::Refused { code, detail }
    }
}

/// The crate of the permissions reads what became of ending one.
fn plugin_off(permission: &str, end: &End<'_>) -> Became {
    use phone_permissions::End as Its;
    let end = match end {
        End::Answered(body) => Its::Answer(body),
        End::Refused { code, .. } => Its::Refused(code, None),
        End::NotSent => Its::NotSent,
        End::NotKnown => Its::NotKnown,
    };
    match revoke_became(PLEXUS, permission, end) {
        Revoked::Over { .. } => Became::TurnedOff,
        Revoked::Pending { message, .. } => Became::Pending {
            message: message.map(|message| message.as_str().into()),
        },
        Revoked::NotKnown => Became::NotKnown,
        Revoked::NotSent => Became::NotSent,
        Revoked::NotRevoked(why, _) => {
            let code = match why {
                NotRevoked::NotVerified => "operator_confirmation_declined".into(),
                NotRevoked::RowChanged => "row_changed".into(),
                NotRevoked::Unavailable => "permissions_unavailable".into(),
                NotRevoked::Refused { code } => code.unwrap_or_default(),
            };
            let detail = Detail::default();
            Became::Refused { code, detail }
        }
    }
}
