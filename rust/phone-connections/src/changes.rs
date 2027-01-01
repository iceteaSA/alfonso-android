//! A change of a connection, from the tap to what became of it: what goes out, what the reply means, and what a list that was read
//! afterwards says about it.

use std::sync::Arc;

use serde::Serialize;

use crate::{
    draft::{For, NewRule},
    json::{Members, Unexpected},
    limits,
    overview::Identity,
    policies::{Holder, Policies, Rule, Setting, Subject},
    rows::{ChangeKind, ChangeState, Effect, Refused, RuleEffect, TargetKind, ToolKey},
    sharing::Way,
    tools::{Status, ToolList},
    words::{TheirWords, code},
};

/// Which call a change is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operation {
    /// `policies.set`.
    SetPolicy,
    /// `rules.add`.
    AddRule,
    /// `connections.tools.approve`.
    ApproveTools,
    /// `connections.tools.set`.
    SetTool,
    /// `connections.ask_for_access.set`.
    AskForAccess,
}

impl Operation {
    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::SetPolicy => "policies.set",
            Self::AddRule => "rules.add",
            Self::ApproveTools => "connections.tools.approve",
            Self::SetTool => "connections.tools.set",
            Self::AskForAccess => "connections.ask_for_access.set",
        }
    }
}

/// What the person wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Wish {
    Set {
        action: Arc<str>,
        effect: Effect,
        /// The Fonsos can do more with it than before. `None` if nobody can say it.
        lifts: Option<bool>,
        /// The action couldn't run any more, and only its saved setting kept it in the list. A tighter one doesn't, so the row
        /// goes.
        may_leave: bool,
    },
    Add {
        rule: NewRule,
        /// The draft that it was made with.
        draft: u64,
    },
    Approve(Vec<ToolKey>),
    Switch {
        tool: ToolKey,
        on: bool,
    },
    AskForAccess(bool),
}

/// A change that was tapped.
#[derive(Debug)]
pub(crate) struct Change {
    pub wish: Wish,
    /// To whom the connection on the screen belonged.
    pub identity: Arc<Identity>,
    pub phase: Phase,
    /// How it gets to the computer.
    pub way: Way,
    /// It was ordered, and what the person has said yes to isn't so any more. It doesn't leave if it hasn't yet.
    pub is_void: bool,
    pub explanation: Option<(phone_causes::Reasons, Option<TheirWords>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// The list of the computer is read first, with this call or a later one. It says whether the connection is still the one on
    /// the screen.
    Looks(u64),
    /// The computer is asked how far a rule would reach, with this number.
    Prepares(u64),
    /// The person reads the sheet.
    Reviews,
    /// It was refused for a moment, and goes again soon.
    Waits,
    /// It's out, under this number.
    Out(u64),
    /// The computer has answered, or nobody knows. The number is that of the last call before that moment, and only a list that was
    /// asked for with a higher one shows how the change stands.
    Reads(Said, u64),
    Over(ChangeState),
}

/// What the computer has said about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    Done {
        /// The id of the rule.
        rule: Option<Arc<str>>,
        /// The rule was there before this change.
        was_there: bool,
    },
    NotKnown,
}

/// How a call has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer.
    Answer(&'a [u8]),
    /// The computer has refused it.
    Refused {
        /// Its code.
        code: &'a str,
        /// The detail beside it, as JSON.
        detail: Option<&'a [u8]>,
        /// The message beside it. Only one that the computer has written for a person is shown.
        message: Option<&'a str>,
    },
    /// The computer didn't answer in time, and surely nothing was sent.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// What the end of a call means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Said(Said),
    Over(ChangeState),
    /// The computer knows no such connection.
    Gone,
}

impl Change {
    /// Whether another one has to wait for it.
    pub(crate) fn is_open(&self) -> bool {
        !matches!(self.phase, Phase::Over(_))
    }

    /// `None` while the person has the sheet in front of them.
    pub(crate) fn state(&self) -> Option<ChangeState> {
        Some(match &self.phase {
            Phase::Reviews => return None,
            Phase::Looks(_) | Phase::Prepares(_) | Phase::Waits | Phase::Out(_) => {
                ChangeState::Saving {
                    asks_the_person: self.way.may_ask() && self.wish.asks_the_person(),
                }
            }
            // The computer has said it. The list is only what the person sees of it.
            Phase::Reads(Said::Done { .. }, _) => ChangeState::Saving {
                asks_the_person: false,
            },
            Phase::Reads(Said::NotKnown, _) => ChangeState::Checking,
            Phase::Over(state) => state.clone(),
        })
    }
}

#[derive(Serialize)]
struct SetPolicy<'a> {
    connection_id: &'a str,
    action: &'a str,
    effect: &'static str,
}

#[derive(Serialize)]
struct AddRule<'a> {
    connection_id: &'a str,
    action: &'a str,
    holder: To<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<Reaches<'a>>,
    effect: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    container_b64url: Option<&'a str>,
}

#[derive(Serialize)]
struct To<'a> {
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    agent_id: Option<&'a str>,
}

#[derive(Serialize)]
struct Reaches<'a> {
    kind: &'static str,
    scope: &'static str,
    value: &'a str,
}

#[derive(Serialize)]
struct ApproveTools<'a> {
    connection_id: &'a str,
    tools: Vec<OneTool<'a>>,
}

#[derive(Serialize)]
struct OneTool<'a> {
    name: &'a str,
    revision: &'a str,
}

#[derive(Serialize)]
struct SetTool<'a> {
    connection_id: &'a str,
    tool: &'a str,
    off: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    revision: Option<&'a str>,
}

#[derive(Serialize)]
struct AskForAccess<'a> {
    connection_id: &'a str,
    on: bool,
}

fn text(params: &impl Serialize) -> String {
    serde_json::to_string(params).expect("texts can always be written")
}

impl Wish {
    /// Whether the computer asks the person who is there before it does this: always when the Fonsos can do more afterwards.
    pub(crate) fn asks_the_person(&self) -> bool {
        match self {
            Self::Set { lifts, .. } => *lifts == Some(true),
            Self::Add { rule, .. } => rule.effect == RuleEffect::Allow,
            Self::Approve(_) => true,
            Self::Switch { on, .. } => *on,
            // It only lets a Fonso ask. What it asks for is given by the person, with the sign-in.
            Self::AskForAccess(_) => false,
        }
    }

    /// Whether it can ask. The answer takes as long as the person does then, so the phone has to wait for it.
    pub(crate) fn may_ask_the_person(&self) -> bool {
        matches!(self, Self::Set { lifts: None, .. }) || self.asks_the_person()
    }

    pub(crate) fn operation(&self) -> Operation {
        match self {
            Self::Set { .. } => Operation::SetPolicy,
            Self::Add { .. } => Operation::AddRule,
            Self::Approve(_) => Operation::ApproveTools,
            Self::Switch { .. } => Operation::SetTool,
            Self::AskForAccess(_) => Operation::AskForAccess,
        }
    }

    pub(crate) fn kind(&self) -> ChangeKind {
        match self {
            Self::Set { action, effect, .. } => ChangeKind::Set {
                action: action.clone(),
                effect: *effect,
            },
            Self::Add { rule, .. } => ChangeKind::AddRule {
                effect: rule.effect,
            },
            Self::Approve(tools) => ChangeKind::ApproveTools { count: tools.len() },
            Self::Switch { tool, on } => ChangeKind::SwitchTool {
                tool: tool.name.clone(),
                on: *on,
            },
            Self::AskForAccess(on) => ChangeKind::AskForAccess { on: *on },
        }
    }

    /// The parameters of the call. Nothing is in them that didn't stand on the screen. `container` is the signed permission of a rule for
    /// all computers.
    pub(crate) fn params(&self, connection_id: &str, container: Option<&str>) -> String {
        match self {
            Self::Set { action, effect, .. } => text(&SetPolicy {
                connection_id,
                action,
                effect: match effect {
                    Effect::AskFirst => "ask_first",
                    Effect::Allow => "allow",
                    Effect::Block => "block",
                },
            }),
            Self::Add { rule, .. } => text(&AddRule {
                connection_id,
                action: &rule.action,
                holder: match &rule.who {
                    For::AnyFonso => To {
                        kind: "any_local",
                        agent_id: None,
                    },
                    For::Fonso(id) => To {
                        kind: "agent",
                        agent_id: Some(id),
                    },
                },
                target: rule.target.as_ref().map(|target| Reaches {
                    kind: match target.kind {
                        TargetKind::Address => "email",
                        TargetKind::Site => "web.host",
                    },
                    scope: if target.whole_domain {
                        "domain"
                    } else {
                        "exact"
                    },
                    value: &target.value,
                }),
                effect: match rule.effect {
                    RuleEffect::Allow => "allow",
                    RuleEffect::Deny => "deny",
                },
                container_b64url: container,
            }),
            Self::Approve(tools) => text(&ApproveTools {
                connection_id,
                tools: (tools.iter())
                    .map(|tool| OneTool {
                        name: &tool.name,
                        revision: &tool.revision,
                    })
                    .collect(),
            }),
            Self::Switch { tool, on } => text(&SetTool {
                connection_id,
                tool: &tool.name,
                off: !on,
                // Switching off needs none: it's right for each revision.
                revision: on.then_some(&*tool.revision),
            }),
            Self::AskForAccess(on) => text(&AskForAccess {
                connection_id,
                on: *on,
            }),
        }
    }

    /// Reads how a call has ended. An answer that can't be read is a doubt: the computer may have done it.
    pub(crate) fn outcome(&self, end: End<'_>) -> (Outcome, Option<Unexpected>) {
        match end {
            End::NotSent => (Outcome::Over(ChangeState::NotSent), None),
            End::NotKnown => (Outcome::Said(Said::NotKnown), None),
            End::Refused {
                code,
                detail,
                message,
            } => (refusal(code, detail, message), None),
            End::Answer(body) => match Members::of_answer(body) {
                Ok(answer) => (self.answer(&answer), None),
                Err(unexpected) => (Outcome::Said(Said::NotKnown), Some(unexpected)),
            },
        }
    }

    fn answer(&self, answer: &Members<'_>) -> Outcome {
        let done = |rule, was_there| Outcome::Said(Said::Done { rule, was_there });
        let not_known = Outcome::Said(Said::NotKnown);
        if let Self::AskForAccess(on) = self {
            let is_so = answer.flag("ask_for_access") == Some(*on);
            return if is_so { done(None, false) } else { not_known };
        }
        let outcome = answer.text("outcome");
        match (self, outcome.as_deref()) {
            (_, Some("declined")) => Outcome::Over(ChangeState::NotVerified),
            (Self::Set { .. }, Some("set" | "unchanged")) => done(None, false),
            (Self::Add { .. }, Some(word @ ("added" | "unchanged"))) => {
                done(answer.id("rule_id"), word == "unchanged")
            }
            (Self::Approve(_), Some("approved")) | (Self::Switch { .. }, Some("updated")) => {
                done(None, false)
            }
            // Also a word of a later version. It may have been done.
            _ => not_known,
        }
    }

    /// What a list of the settings and rules says about it, if it's about them.
    pub(crate) fn in_policies(&self, said: &Said, list: &Policies) -> Option<ChangeState> {
        let is_shown = match self {
            Self::Set {
                action,
                effect,
                may_leave,
                ..
            } => match list.of(action) {
                Some(policy) => policy.setting == Setting::Own(*effect),
                // That it isn't there any more proves nothing by itself: the service can have lost the action, too.
                None => *may_leave && *said != Said::NotKnown && list.is_complete(),
            },
            Self::Add { rule, .. } => match said {
                Said::Done { rule: Some(id), .. } => list.rule(id).is_some(),
                _ => list.rules.iter().any(|its| rule.is(its)),
            },
            Self::Approve(_) | Self::Switch { .. } | Self::AskForAccess(_) => return None,
        };
        Some(state(said, is_shown))
    }

    /// The same for a list of tools.
    pub(crate) fn in_tools(&self, said: &Said, list: &ToolList) -> Option<ChangeState> {
        let is_shown = match self {
            Self::Approve(tools) => tools.iter().all(|key| {
                let status = list.find(key).map(|tool| tool.status);
                matches!(status, Some(Status::Active | Status::Off))
            }),
            Self::Switch { tool, on } => {
                let its = list.tools.iter().find(|its| its.name == tool.name);
                its.is_some_and(|its| match its.status {
                    Status::Off => !on,
                    Status::Active | Status::Held(_) => *on,
                    Status::Unknown => false,
                })
            }
            _ => return None,
        };
        Some(state(said, is_shown))
    }

    /// The same for the facts of the connection.
    pub(crate) fn in_facts(&self, said: &Said, asks: Option<bool>) -> Option<ChangeState> {
        match self {
            Self::AskForAccess(on) => Some(state(said, asks == Some(*on))),
            _ => None,
        }
    }

    /// The list that says something about it couldn't be read.
    pub(crate) fn unread(said: &Said) -> ChangeState {
        state(said, false)
    }
}

/// "Done" needs the word of the computer or the list. Neither a wish nor a guess is enough.
fn state(said: &Said, is_shown: bool) -> ChangeState {
    match said {
        Said::Done {
            was_there: true, ..
        } => ChangeState::WasThere,
        _ if is_shown => ChangeState::Saved,
        Said::Done { .. } => ChangeState::SavedNotShown,
        Said::NotKnown => ChangeState::NotKnown,
    }
}

impl NewRule {
    /// Whether a rule of the list is this one. The computer writes addresses and sites in small letters.
    fn is(&self, rule: &Rule) -> bool {
        let is_for = match (&self.who, &rule.holder) {
            (For::AnyFonso, Holder::AnyFonso) => true,
            (For::Fonso(one), Holder::Fonso(other)) => one == other,
            _ => false,
        };
        let reaches = match (&self.target, &rule.subject) {
            (None, Subject::WholeAction) => true,
            (Some(ours), Subject::Target(theirs)) => {
                ours.kind == theirs.kind
                    && ours.whole_domain == theirs.whole_domain
                    && ours.value.eq_ignore_ascii_case(&theirs.value)
            }
            _ => false,
        };
        is_for && reaches && self.action == rule.action && Some(self.effect) == rule.effect
    }
}

fn refusal(word: &str, detail: Option<&[u8]>, message: Option<&str>) -> Outcome {
    let detail = detail.and_then(|detail| Members::of_answer(detail).ok());
    let field = |name| detail.as_ref()?.text(name);
    let refused = match word {
        "unknown_connection" => return Outcome::Gone,
        "operator_confirmation_unavailable" => return Outcome::Over(ChangeState::NotVerified),
        "caller_not_allowed" | "principal_denied" => Refused::NotAllowedHere,
        "unknown_action" => Refused::ActionGone,
        "action_unavailable" => Refused::ActionOff,
        "email_rule_required" => Refused::NeedsMailRule,
        "public_mail_domain" => Refused::PublicMailDomain,
        "invalid_target_value" => Refused::BadTarget,
        "invalid_request" if field("field").as_deref() == Some("target.value") => {
            Refused::BadTarget
        }
        "target_kind_not_declared" => Refused::WrongTargetKind,
        "stopped_by_deny" => Refused::StoppedByRule {
            message: message.and_then(|message| TheirWords::of(message, limits::DESCRIPTION)),
            rule: detail.as_ref().and_then(|detail| detail.id("rule_id")),
        },
        "tool_revision_changed" => Refused::ToolChanged {
            tool: field("tool").and_then(|tool| TheirWords::of(&tool, limits::NAME)),
        },
        "unknown_tool" | "tools_not_from_server" => Refused::ToolGone,
        "tool_not_held" | "credential_returning_tool" => Refused::ToolNotApprovable,
        "local_server_needs_this_computer" => Refused::OnlyOnTheComputer,
        other => Refused::Other { code: code(other) },
    };
    Outcome::Over(ChangeState::Refused(refused))
}
