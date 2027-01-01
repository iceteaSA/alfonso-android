//! From what is held to what the screen shows. Nothing is read again here.

use std::{collections::HashSet, sync::Arc};

use phone_causes::{Trouble as Explanation, View};
use phone_merge::FonsoId;

use crate::{
    TheirWords,
    audit::Use,
    changes::{Change, Wish},
    connections::{Connections, Held, Lane, Open, Trouble, lives_on, stamp},
    draft::{For, is_for_a_rule},
    history::Item,
    limits,
    overview::Connection,
    policies::{self, EVERY, Entry, Holder, Policy, Rule, Setting, Stop, Subject, Target},
    rows::*,
    tools::{Status, Tool, ToolList},
};

impl Connections {
    /// The list of all connections.
    pub fn list(&self, language: phone_causes::Language) -> ListPage {
        let mut rows = Vec::new();
        let mut notes = Vec::new();
        for lane in &self.lanes {
            let computer = || lane.name.clone();
            match lane.trouble {
                Some(Trouble::NotAnswering) => {
                    notes.push(Note::NotAnswering {
                        computer: computer(),
                    });
                    continue;
                }
                Some(Trouble::CantRead) => {
                    notes.push(Note::CantRead {
                        computer: computer(),
                    });
                    continue;
                }
                None => {}
            }
            let Some(overview) = &lane.overview else {
                continue;
            };
            rows.extend(self.rows_of(lane));
            notes.extend(overview.github_ended.iter().filter_map(|ended| {
                let explanation = phone_causes::github_ended(
                    language,
                    ended.account.as_str(),
                    ended.reason.as_deref(),
                )?;
                Some(Note::GithubEnded {
                    computer: (self.lanes.len() > 1).then(computer),
                    explanation,
                })
            }));
            if overview.is_partial {
                notes.push(Note::CantRead {
                    computer: computer(),
                });
            }
        }
        let is_complete = |lane: &Lane| {
            let is_whole = lane.overview.as_ref().is_some_and(|its| !its.is_partial);
            is_whole && lane.trouble.is_none()
        };
        ListPage {
            nothing: rows.is_empty()
                && notes.is_empty()
                && !self.lanes.is_empty()
                && self.lanes.iter().all(is_complete),
            reading: self.lanes.iter().any(Lane::is_reading),
            rows,
            notes,
        }
    }

    /// Adds links for a credential proved unique by this computer's vault list. The overview's other credential hints
    /// are for connection identity, not proof that a service uses the selected sign-in.
    pub fn linked_services(
        &self,
        computer: &phone_merge::ComputerKey,
        credential: Option<&str>,
        rows: &mut Vec<LinkedService>,
    ) -> LinkedStatus {
        let Some(lane) = self.lane(computer) else {
            return LinkedStatus::Reading;
        };
        if lane.trouble.is_some() {
            return LinkedStatus::Unavailable;
        }
        let Some(overview) = &lane.overview else {
            return LinkedStatus::Reading;
        };
        if let Some(id) = credential {
            let matching = overview
                .connections
                .iter()
                .filter(|connection| connection.identity.named_credential() == Some(id));
            rows.extend(matching.map(|connection| LinkedService {
                key: ConnectionKey {
                    computer: computer.clone(),
                    id: connection.id.clone(),
                },
                seen: connection.seen,
                name: connection.name.clone(),
                computer: lane.name.clone(),
                account: connection.account.clone(),
                state: connection.state,
            }));
        }
        if overview.is_partial
            || overview
                .connections
                .iter()
                .any(|row| row.identity.credential_is_unreadable())
        {
            LinkedStatus::Unavailable
        } else {
            LinkedStatus::Complete
        }
    }

    fn rows_of(&self, lane: &Lane) -> Vec<ListRow> {
        let overview = lane.overview.as_ref();
        let connections = overview.map_or(&[][..], |its| &its.connections);
        let titles = titles(connections);
        let has_several = self.lanes.len() > 1;
        let row = |(connection, title): (&Connection, Title)| ListRow {
            key: ConnectionKey {
                computer: lane.computer.key.clone(),
                id: connection.id.clone(),
            },
            seen: connection.seen,
            title,
            computer: has_several.then(|| lane.name.clone()),
            app: connection.identity.app.clone(),
            site: connection.identity.site(),
            state: connection.state,
            start_error: connection.start_error.clone(),
            waiting_tools: connection.tools.map_or(0, |tools| tools.waiting),
            needs_access: connection.needs_access.is_some(),
        };
        connections.iter().zip(titles).map(row).collect()
    }

    /// The page of the open connection. `None` if none is open.
    pub fn connection(&self) -> Option<ConnectionPage> {
        let open = self.open.as_ref()?;
        let lane = self.lane(&open.key.computer);
        let shown_uses = open.history.first().take(limits::RECENT);
        Some(ConnectionPage {
            key: open.key.clone(),
            standing: open.standing.clone(),
            reading: !open.is_over() && lane.is_some_and(Lane::is_reading),
            computer: lane.map(|lane| lane.name.clone()),
            names_computer: self.lanes.len() > 1,
            facts: self.facts(open),
            can_change: self.can_change(),
            change: self.change().and_then(shown),
            policies: part(&open.policies, |list| self.policies(open, list)),
            sandbox: self.sandbox(open),
            uses: shown_uses.map(|one| self.use_row(one)).collect(),
            uses_state: self.uses_state(open),
        })
    }

    fn facts(&self, open: &Open) -> Option<Facts> {
        let found = self.connection_facts(open)?;
        // What can be switched there is only said when the computer has just said it.
        let is_here = open.standing == Standing::Here;
        Some(Facts {
            title: self.title(open, found),
            state: found.state,
            start_error: found.start_error.clone(),
            problem: found.problem.clone(),
            app: found.identity.app.clone(),
            site: found.identity.site(),
            tools: found.tools.filter(|_| is_here),
            ask_for_access: found.ask_for_access.filter(|_| is_here),
            needs_access: found.needs_access.clone().filter(|_| is_here),
            lacks_access: found.lacks_access.clone().filter(|_| is_here),
            enabled_for: found.enabled_for.filter(|_| is_here),
        })
    }

    fn connection_facts<'a>(&'a self, open: &'a Open) -> Option<&'a Connection> {
        if open.is_over() {
            return None;
        }
        // While it's being read, the row of the list that was tapped can say the name already.
        let listed = || {
            let found = self.lane(&open.key.computer)?.connection(&open.key.id)?;
            (Some(&found.identity) == open.identity.as_ref()).then_some(found)
        };
        open.facts.as_ref().or_else(listed)
    }

    /// What is in the way of the open connection, when the problem has a translated explanation.
    pub fn problem_explanation(&self, view: &View<'_>) -> Option<Explanation> {
        let found = self.connection_facts(self.open.as_ref()?)?;
        found
            .problem_reasons
            .as_ref()?
            .show_explanation(view, found.problem.as_ref().map(TheirWords::as_str))
    }

    /// Why the last change was refused, for the page or for the draft, respectively.
    pub fn change_explanation(&self, view: &View<'_>, for_draft: bool) -> Option<Explanation> {
        let change = if for_draft {
            self.draft_change()?
        } else {
            self.change()?
        };
        let (reasons, message) = change.explanation.as_ref()?;
        reasons.show_explanation(view, message.as_ref().map(TheirWords::as_str))
    }

    /// The same as in the list.
    fn title(&self, open: &Open, connection: &Connection) -> Title {
        let overview = (self.lane(&open.key.computer)).and_then(|lane| lane.overview.as_ref());
        let all = overview.map_or(&[][..], |its| &its.connections);
        let at = all.iter().position(|its| its.id == connection.id);
        let mut titles = titles(all);
        at.map_or_else(|| titles_of_one(connection), |at| titles.swap_remove(at))
    }

    fn sandbox(&self, open: &Open) -> Option<Part<Sandbox>> {
        let identity = open.identity.as_ref()?;
        if !identity.is_local() || identity.server.is_none() || open.standing != Standing::Here {
            return None;
        }
        Some(match &open.sandbox.content {
            Some(None) => return None,
            Some(Some(sandbox)) => Part::Is(sandbox.clone()),
            None if open.sandbox.cant_read => Part::CantRead,
            None => Part::Reading,
        })
    }

    fn policies(&self, open: &Open, list: &policies::Policies) -> Policies {
        let changing = self.change().filter(|change| change.is_open());
        let is_changing = |action: &str| {
            changing.is_some_and(
                |change| matches!(&change.wish, Wish::Set { action: its, .. } if **its == *action),
            )
        };
        let row = |entry: &Entry| match entry {
            Entry::Policy(policy) => setting(list, policy, is_changing(&policy.action)),
            Entry::Unreadable { title } => SettingRow {
                action: None,
                stamp: Stamp(0),
                name: title
                    .clone()
                    .map_or(SettingName::Unnamed, |title| SettingName::Action { title }),
                now: SettingNow::Unknown,
                from: None,
                has_mail_rules: false,
                choices: Vec::new(),
                changing: false,
            },
        };
        let is_other =
            |entry: &&Entry| matches!(entry, Entry::Policy(policy) if *policy.action == *EVERY);
        let each = list.entries.iter().filter(|entry| !is_other(entry));
        let settings = each.chain(list.entries.iter().filter(is_other)).map(row);
        Policies {
            settings: settings.collect(),
            rules: (list.rules.iter())
                .map(|rule| self.rule(open, list, rule))
                .collect(),
            no_rules: list.rules.is_empty() && list.is_complete(),
            unreadable_rules: list.unreadable_rules,
            omitted_rules: list.omitted,
            mail_is_apart: list.mail_is_apart(),
            can_add_rule: can_add_rule(list),
        }
    }

    fn rule(&self, open: &Open, list: &policies::Policies, rule: &Rule) -> RuleRow {
        let stopped_by = rule.stopped_by.as_ref().map(|stop| {
            let its = match stop {
                Stop::Rule(id) => list.rule(id).filter(|its| its.id != rule.id),
                Stop::Unclear => None,
            };
            // What stops that one in turn is said at its own row.
            StoppedBy {
                rule: its.map(|its| Box::new(self.plain_rule(open, list, its))),
            }
        });
        RuleRow {
            stopped_by,
            ..self.plain_rule(open, list, rule)
        }
    }

    fn plain_rule(&self, open: &Open, list: &policies::Policies, rule: &Rule) -> RuleRow {
        let reach = match &rule.subject {
            Subject::WholeAction => Reach::Everything,
            Subject::Target(target) => reach(target),
            Subject::Unreadable => Reach::Unknown,
        };
        // Without knowing for whom or how far, "allowed" and "not allowed" would both say too much.
        let is_clear = rule.holder != Holder::Unknown && reach != Reach::Unknown;
        RuleRow {
            id: rule.id.clone(),
            stamp: stamp(rule),
            who: self.who(&rule.holder),
            action: if *rule.action == *EVERY {
                RuleAction::Every {
                    except_mail: list.mail_is_apart() && rule.effect != Some(RuleEffect::Deny),
                }
            } else {
                RuleAction::One {
                    title: rule.title.clone(),
                }
            },
            reach,
            effect: rule.effect.filter(|_| is_clear),
            stopped_by: None,
            unavailable: !rule.is_available,
            from_a_card: rule.is_from_a_card,
            removal: self.removal(&open.key.computer, &rule.id),
        }
    }

    fn who(&self, holder: &Holder) -> Who {
        match holder {
            Holder::Fonso(id) => self.fonso(id),
            Holder::AnyFonso => Who::AnyFonso,
            Holder::Module => Who::Module,
            Holder::OtherComputer(name) => Who::OtherComputer { name: name.clone() },
            Holder::Unknown => Who::Unknown,
        }
    }

    fn fonso(&self, id: &str) -> Who {
        let known = self.fonsos.iter().find(|fonso| fonso.id.as_str() == id);
        Who::Fonso {
            id: FonsoId::from(id),
            name: known.map(|fonso| fonso.name.clone()),
        }
    }

    /// The tools of the open connection. `None` if none is open, or if it isn't there.
    pub fn tools(&self) -> Option<ToolsPage> {
        let open = self.open.as_ref()?;
        Some(ToolsPage {
            tools: part(&open.tools, |list| self.tool_list(open, list)),
            can_change: self.can_change(),
            change: self.change().and_then(shown),
        })
    }

    fn tool_list(&self, open: &Open, list: &ToolList) -> Tools {
        let changing: HashSet<&str> = (self.change().filter(|change| change.is_open()))
            .map(|change| match &change.wish {
                Wish::Approve(tools) => tools.iter().map(|tool| &*tool.name).collect(),
                Wish::Switch { tool, .. } => HashSet::from([&*tool.name]),
                _ => HashSet::new(),
            })
            .unwrap_or_default();
        let is_blocked = open.needs_the_computer();
        let row = |tool: &Tool| {
            let key = tool.key();
            let approvable = list.approvable(tool).filter(|_| !is_blocked);
            let is_in = |set: &HashSet<ToolKey>| key.as_ref().is_some_and(|key| set.contains(key));
            ToolRow {
                title: tool.title.clone(),
                description: tool.description.clone(),
                label: tool.label,
                standing: match tool.status {
                    Status::Active => ToolStanding::Usable,
                    Status::Off => ToolStanding::SwitchedOff,
                    Status::Held(because) => ToolStanding::Waits {
                        because,
                        can_be_approved: approvable.is_some(),
                        chosen: approvable.is_some() && is_in(&open.choice.chosen),
                        is_new_here: is_in(&open.choice.new_here),
                    },
                    Status::Unknown => ToolStanding::Unknown,
                },
                not_offered: tool.not_offered,
                switch: match tool.status {
                    _ if key.is_none() => None,
                    Status::Active => Some(ToolSwitch::Off),
                    Status::Off => Some(ToolSwitch::On),
                    Status::Held(_) | Status::Unknown => None,
                },
                changing: changing.contains(&*tool.name),
                key,
            }
        };
        let (waiting, others) = (list.tools.iter())
            .map(row)
            .partition(|row| matches!(row.standing, ToolStanding::Waits { .. }));
        let batch = if is_blocked {
            Vec::new()
        } else {
            open.choice.batch(list)
        };
        let is_chosen = |tool: &&Tool| {
            (list.approvable(tool)).is_some_and(|key| open.choice.chosen.contains(&key))
        };
        Tools {
            listing: list.listing,
            waiting,
            others,
            unreadable: list.unreadable,
            approve: Approve {
                stamp: stamp(&batch),
                chosen: if is_blocked {
                    0
                } else {
                    list.tools.iter().filter(is_chosen).count()
                },
                goes: batch.len(),
                only_on_the_computer: is_blocked,
            },
        }
    }

    /// The draft of a rule. `None` if there's none.
    pub fn draft(&self) -> Option<DraftPage> {
        let open = self.open.as_ref()?;
        let draft = open.draft.as_ref()?;
        // While the computer is silent nobody knows its actions, and the draft waits with what was typed.
        let nothing;
        let list = match &open.policies.content {
            Some(list) => list,
            None => {
                nothing = policies::Policies {
                    entries: Vec::new(),
                    rules: Vec::new(),
                    unreadable_rules: 0,
                    omitted: 0,
                };
                &nothing
            }
        };
        let except_mail = draft.effect == RuleEffect::Allow && list.mail_is_apart();
        let choice = |policy: &Policy| ActionChoice {
            id: policy.action.clone(),
            action: action(policy, except_mail),
        };
        let policy = draft.policy(list);
        let rule = draft.rule(list);
        let kind_choices = policy.map_or_else(Vec::new, |policy| policy.kinds.clone());
        let sentence = policy
            .zip(rule.as_ref())
            .map(|(policy, rule)| RuleSentence {
                who: self.for_whom(&rule.who),
                effect: rule.effect,
                action: action(policy, except_mail),
                to: policy.to.clone(),
                reach: rule.target.as_ref().map_or(Reach::Everything, reach),
            });
        Some(DraftPage {
            stamp: rule
                .as_ref()
                .map_or(Stamp(0), |rule| open.stamp_of(draft, rule)),
            title: (self.facts(open)).map_or_else(Title::default, |facts| facts.title),
            effect: draft.effect,
            who: draft.who.as_ref().map(|who| self.for_whom(who)),
            who_choices: self.who_choices(open),
            action: policy.map(choice),
            action_choices: (list.all())
                .filter(|policy| is_for_a_rule(policy))
                .map(choice)
                .collect(),
            kind: draft.kind,
            kind_choices,
            text: draft.text.as_str().into(),
            whole_domain: draft.whole_domain,
            can_be_whole_domain: draft.can_be_whole_domain(),
            clear_first: draft.clear_first,
            missing: draft.missing(list),
            rule: sentence,
            asks_the_person: draft.effect == RuleEffect::Allow,
            can_add: self.can_add(),
            state: self.draft_state(),
        })
    }

    fn for_whom(&self, who: &For) -> Who {
        match who {
            For::AnyFonso => Who::AnyFonso,
            For::Fonso(id) => self.fonso(id),
        }
    }

    fn who_choices(&self, open: &Open) -> Vec<Who> {
        let here = (self.fonsos.iter())
            .filter(|fonso| lives_on(&self.fonsos, fonso.id.as_str(), &open.key.computer))
            .map(|fonso| self.fonso(fonso.id.as_str()));
        std::iter::once(Who::AnyFonso).chain(here).collect()
    }

    /// Everything that was done with the open connection. `None` if none is open.
    pub fn history(&self) -> Option<HistoryPage> {
        let open = self.open.as_ref()?;
        let items = open.history.items().map(|item| match item {
            Item::Use(one) => HistoryItem::Use(self.use_row(one)),
            Item::More(after, state) => HistoryItem::More { after, state },
        });
        Some(HistoryPage {
            items: items.collect(),
            state: self.uses_state(open),
        })
    }

    fn uses_state(&self, open: &Open) -> UsesState {
        let has_followed = open.history.is_read || open.newest_failed;
        UsesState {
            reading: open.newest.is_some()
                || !has_followed && matches!(open.standing, Standing::Reading | Standing::Here),
            cant_read: open.newest_failed,
            some_unreadable: open.history.some_unreadable,
            nothing: open.history.is_nothing() && !open.newest_failed,
        }
    }

    fn use_row(&self, one: &Use) -> UseRow {
        UseRow {
            id: one.id,
            action: one.action.clone(),
            reached: one.reached(),
            who: self.who(&one.holder),
            at: one.at,
            verdict: one.verdict,
            because: one.because(),
            reason: one.reason.clone(),
        }
    }

    /// One use whole. `None` if it isn't among those that were read.
    pub fn one_use(&self, id: UseId) -> Option<UsePage> {
        let open = self.open.as_ref()?;
        let one = open.history.find(id)?;
        let by_rule = |rule: &Option<Arc<str>>| {
            let id = rule.clone()?;
            let list = open.policies.content.as_ref();
            let now = list.and_then(|list| Some(self.rule(open, list, list.rule(&id)?)));
            Some(ByRule {
                id,
                now: now.map(Box::new),
            })
        };
        let targets = one.targets.iter().map(|target| UseTarget {
            kind: target.kind,
            value: target.value.clone(),
            by_rule: by_rule(&target.rule),
        });
        let code = one
            .code
            .as_deref()
            .filter(|_| one.verdict == Verdict::Refused);
        Some(UsePage {
            row: self.use_row(one),
            targets: targets.collect(),
            by_rule: by_rule(&one.rule),
            ending: one.ending,
            code: code.and_then(|code| crate::words::TheirWords::of(code, limits::NAME)),
        })
    }
}

fn part<T, S>(held: &Held<T>, show: impl FnOnce(&T) -> S) -> Part<S> {
    match &held.content {
        Some(content) => Part::Is(show(content)),
        None if held.cant_read => Part::CantRead,
        None => Part::Reading,
    }
}

fn shown(change: &Change) -> Option<ChangeShown> {
    Some(ChangeShown {
        kind: change.wish.kind(),
        state: change.state()?,
    })
}

fn reach(target: &Target) -> Reach {
    // What was typed or stored is never empty, and a value of nothing but unseen characters can't be read.
    let Some(value) = crate::words::TheirWords::of(&target.value, limits::ID) else {
        return Reach::Unknown;
    };
    match (target.kind, target.whole_domain) {
        (TargetKind::Address, false) => Reach::Address { address: value },
        (TargetKind::Address, true) => Reach::AnyoneAt { domain: value },
        (TargetKind::Site, false) => Reach::Site { site: value },
        (TargetKind::Site, true) => Reach::SiteAndBelow { site: value },
    }
}

fn action(policy: &Policy, except_mail: bool) -> RuleAction {
    if *policy.action == *EVERY {
        RuleAction::Every { except_mail }
    } else {
        RuleAction::One {
            title: policy.title.clone(),
        }
    }
}

/// Whether there's an action for a new rule.
pub(crate) fn can_add_rule(list: &policies::Policies) -> bool {
    list.all().any(is_for_a_rule)
}

/// What an action can be set to.
pub(crate) fn choices(policy: &Policy) -> Vec<SettingChoice> {
    let effects: &[Effect] = if !policy.is_available {
        // It can't run, so there's nothing to allow. A saved "Allow" would count again when the service brings it back.
        match policy.setting {
            Setting::Own(Effect::Allow) => &[Effect::AskFirst, Effect::Block],
            _ => &[],
        }
    } else if policy.sends_mail {
        &[Effect::AskFirst, Effect::Block]
    } else {
        &[Effect::AskFirst, Effect::Allow, Effect::Block]
    };
    let choice = |effect: &Effect| SettingChoice {
        effect: *effect,
        is_set: policy.setting == Setting::Own(*effect),
        asks_the_person: policy.is_lifted_by(*effect) == Some(true),
    };
    effects.iter().map(choice).collect()
}

fn setting(list: &policies::Policies, policy: &Policy, changing: bool) -> SettingRow {
    let is_other = *policy.action == *EVERY;
    let now = match policy.setting {
        setting if !policy.is_available => SettingNow::Unavailable {
            saved: match setting {
                Setting::Own(effect) => Some(effect),
                Setting::Inherited | Setting::Unknown => None,
            },
        },
        Setting::Unknown => SettingNow::Unknown,
        Setting::Own(effect) if is_other => SettingNow::Is(effect),
        Setting::Inherited if is_other => SettingNow::Default,
        // "Allow" for all actions never lets mail out, and an older computer says it all the same.
        _ if policy.sends_mail && policy.in_force == Some(Effect::Allow) => {
            SettingNow::Is(Effect::AskFirst)
        }
        _ => policy.in_force.map_or(SettingNow::Unknown, SettingNow::Is),
    };
    SettingRow {
        action: Some(policy.action.clone()),
        stamp: stamp(policy),
        name: if is_other {
            SettingName::OtherActions
        } else {
            SettingName::Action {
                title: policy.title.clone(),
            }
        },
        from: if policy.sends_mail || is_other || !matches!(now, SettingNow::Is(_)) {
            None
        } else {
            from(list, policy)
        },
        now,
        has_mail_rules: policy.sends_mail,
        choices: choices(policy),
        changing,
    }
}

fn from(list: &policies::Policies, policy: &Policy) -> Option<SettingFrom> {
    if policy.setting != Setting::Inherited {
        return None;
    }
    match list.of(EVERY).map(|others| others.setting) {
        // "Same as other actions" beside another word would be wrong, whichever of the two is.
        Some(Setting::Own(effect)) => {
            (policy.in_force == Some(effect)).then_some(SettingFrom::OtherActions)
        }
        Some(Setting::Unknown) => Some(SettingFrom::Unknown),
        Some(Setting::Inherited) => Some(SettingFrom::Default),
        // A computer leaves the row out when nobody has set it. One that can't be read may be that row.
        None if list.has_unreadable() => Some(SettingFrom::Unknown),
        None => Some(SettingFrom::Default),
    }
}

fn titles_of_one(connection: &Connection) -> Title {
    let mut titles = titles(std::slice::from_ref(connection));
    titles.remove(0)
}

/// The names of the connections of one computer, so that a person can tell them apart.
///
/// Several plugins can have one name. Then the name says nothing, and the row says what the connection is for.
pub(crate) fn titles(connections: &[Connection]) -> Vec<Title> {
    let plugin = |connection: &Connection| connection.identity.plugin_or_app().to_owned();
    let is_one_plugin = |connection: &Connection| {
        (connections.iter())
            .filter(|other| other.raw_name == connection.raw_name)
            .all(|other| plugin(other) == plugin(connection))
    };
    let title = |connection: &Connection| {
        let has_name = connection.purpose.is_none() || is_one_plugin(connection);
        Title {
            name: has_name.then(|| connection.name.clone()),
            purpose: connection.purpose.clone(),
            account: connection.account.clone(),
            address: None,
        }
    };
    let mut titles: Vec<Title> = connections.iter().map(title).collect();
    let plain = titles.clone();
    for ((at, title), connection) in titles.iter_mut().enumerate().zip(connections) {
        let is_same = |(other, its): (usize, &Title)| other != at && *its == plain[at];
        if plain.iter().enumerate().any(is_same) {
            let address =
                (connection.identity.url.as_ref()).or(connection.identity.server.as_ref());
            title.address =
                address.and_then(|address| crate::words::TheirWords::of(address, limits::NAME));
        }
    }
    titles
}
