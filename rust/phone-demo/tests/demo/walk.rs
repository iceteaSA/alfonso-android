//! The core's readers see the same packets on a demo visit as they do with a connected computer.

use std::collections::BTreeSet;

use phone_all::{Input, Open};
use phone_core::phone_documents::{
    Chat, Opening, Source, State as DocumentState, WebState, Within,
};
use phone_core::{
    ComputerKey, Content, FonsoId, Keyed, Kind, NeedsKey, Note, OnCommands, OnDocument, OnFeature,
    OnNotes, OnPermissions, OnQuestion, OnRoom, OnSearch, OnStep, OpenDocument, OpenNotes,
    OpenPage, OpenStep, PageInput, PageNumber, PermissionsForm, RoomId, RoomPageRow, View,
};
use phone_demo::{Player, World};
use phone_wire::parts::{PARTS, Part};

use crate::alfonso::{NOW, QUESTION, ROOM, opens_the_chat};
use crate::app::App;

const ARTIFACTS: [&str; 3] = [
    "art_3660315a9af3df25",
    "art_1e6ed65d77d6364e",
    "art_4c4164b5039c3606",
];

#[test]
fn alfonso_page_walk() {
    let world = World::demo(NOW);
    let computer = world.membership().computers[0].key.clone();
    let mut walk = Walk::new(world);
    let juniper = walk.app.home_by_name()["Juniper"].fonso.clone();
    let maple = walk.app.home_by_name()["Maple"].fonso.clone();
    walk.offered_ways(&computer);
    walk.core_pages(&computer, &juniper);
    walk.feature_pages(&computer, &juniper, &maple);

    // Keep the operation and the thing named in each request. A named reply for one Fonso or document
    // must not excuse a newly missing reply for another.
    let missing: BTreeSet<&str> = walk
        .app
        .player
        .not_offered()
        .iter()
        .map(String::as_str)
        .collect();
    let unreadable = &walk.unreadable;
    let diagnostic = walk.diagnostics.join("\n");
    if std::env::var_os("ALFONSO_DEMO_TRACE").is_some() {
        eprintln!("{diagnostic}");
    }
    let expected = EXPECTED_MISSING.iter().map(|(call, _)| *call).collect();
    assert_eq!(
        (missing, unreadable.as_slice()),
        (expected, &[][..]),
        "{diagnostic}"
    );
    for (call, gap) in EXPECTED_MISSING {
        match gap {
            Gap::Hidden(part) => assert!(
                !walk.computer_has(&computer, *part),
                "{call}: {part:?} is visible"
            ),
            Gap::NoWay(reason) => {
                assert!(!reason.is_empty(), "explain why nothing leads to {call}")
            }
        }
    }
}

enum Gap {
    Hidden(Part),
    NoWay(&'static str),
}

// Forced visits still check fallbacks. Each unanswered call belongs to a hidden entry or has no way to it in this world.
const EXPECTED_MISSING: &[(&str, Gap)] = &[
    ("ability_access.list", Gap::Hidden(Part::MadeOf)),
    ("agent.configuration", Gap::Hidden(Part::MadeOf)),
    ("catalog.installed", Gap::Hidden(Part::Project)),
    ("catalog.installed_watch", Gap::Hidden(Part::Catalog)),
    (
        "context.for_agent",
        Gap::NoWay("optional voice vocabulary, not a way to a page"),
    ),
    ("context.search", Gap::Hidden(Part::Search)),
    ("context.watch", Gap::Hidden(Part::Context)),
    ("enumerate", Gap::Hidden(Part::Project)),
    (
        "page.bundle art_1e6ed65d77d6364e",
        Gap::NoWay("the manifest is only a resource of the published page"),
    ),
    (
        "page.bundle art_4c4164b5039c3606",
        Gap::NoWay("the HTML copy is only a resource of the published page"),
    ),
    ("plugin_access.list", Gap::Hidden(Part::MadeOf)),
    ("project.get_domain", Gap::Hidden(Part::Project)),
    ("project.get_pack", Gap::Hidden(Part::Project)),
    ("project.kinds", Gap::Hidden(Part::Project)),
    ("session_data.read", Gap::Hidden(Part::Context)),
    ("shells.list", Gap::Hidden(Part::Shells)),
    ("shells.watch", Gap::Hidden(Part::Shells)),
    ("usage.cache.steps", Gap::Hidden(Part::Context)),
    ("usage.steps.read", Gap::Hidden(Part::Context)),
    ("usage.steps.subscribe", Gap::Hidden(Part::Context)),
    ("work.graph_watch", Gap::NoWay("no run is linked in Studio")),
    ("worker.roles", Gap::Hidden(Part::MadeOf)),
];

struct Walk {
    app: App,
    missing: BTreeSet<String>,
    unreadable: Vec<String>,
    notes_seen: usize,
    diagnostics: Vec<String>,
}

impl Walk {
    fn new(world: World) -> Self {
        let mut walk = Self {
            app: App::demo_with_features(Player::new(world)),
            missing: BTreeSet::new(),
            unreadable: Vec::new(),
            notes_seen: 0,
            diagnostics: Vec::new(),
        };
        walk.app.run_until(1_000);
        walk.inspect("Home");
        walk
    }

    fn inspect(&mut self, label: &str) {
        // Let reads, notices, and retries settle on the core's simulated clock, without sleeping or waiting for a phone.
        self.app.run_until(self.app.now() + 2_000);
        let missing = self.app.player.not_offered();
        let new: Vec<_> = missing.difference(&self.missing).cloned().collect();
        let notes = self.app.notes.lock().expect("no poisoned test log");
        let unreadable: Vec<_> = notes[self.notes_seen..]
            .iter()
            .filter_map(|note| match note {
                Note::Unreadable {
                    part, kind, reason, ..
                } => Some(format!("{part:?} {kind:?}: {reason}")),
                Note::UnreadableRoom { kind, reason, .. } => {
                    Some(format!("room {kind:?}: {reason}"))
                }
                Note::UnreadableBoard { kind, reason, .. } => {
                    Some(format!("board {kind:?}: {reason}"))
                }
                Note::UnreadableHistory { reason, .. } => Some(format!("history: {reason}")),
                _ => None,
            })
            .collect();
        self.diagnostics.push(format!(
            "{label}: no answer {new:?}; refused bodies {unreadable:?}"
        ));
        self.diagnostics.extend(
            notes[self.notes_seen..]
                .iter()
                .filter_map(|note| match note {
                    Note::Feature(feature, line) => Some(format!("  {feature}: {line}")),
                    _ => None,
                }),
        );
        self.unreadable.extend(unreadable);
        self.notes_seen = notes.len();
        self.missing.clone_from(missing);
    }

    fn command(&mut self, label: &str, kind: Kind) -> u64 {
        let label = match &kind {
            Kind::Show(view) => format!("show {}: {label}", view_name(view)),
            Kind::Open(open) => format!("open {}: {label}", page_name(open)),
            _ => label.to_owned(),
        };
        self.app.other.clear();
        let id = self.app.command(None, kind);
        self.inspect(&label);
        id
    }

    fn tap(&mut self, label: &str, page: PageNumber, input: PageInput) {
        self.command(label, Kind::OnPage(page, input));
    }

    fn last_batch(&self, is_page: impl Fn(&Content) -> bool) -> Option<&Content> {
        self.app.other.iter().rev().find(|content| is_page(content))
    }

    fn computer_has(&self, computer: &ComputerKey, part: Part) -> bool {
        let facts = self.app.app.as_ref().expect("there are app facts");
        !facts
            .lacks
            .iter()
            .any(|row| row.computer == *computer && row.parts.contains(&part))
    }

    fn menu_has(&self, part: Part) -> bool {
        let facts = self.app.app.as_ref().expect("there are app facts");
        facts.computers.is_empty()
            || facts
                .computers
                .iter()
                .any(|row| self.computer_has(&row.key, part))
    }

    fn offered_ways(&mut self, computer: &ComputerKey) {
        use Part::*;
        use phone_all as all;

        // Walk these before the forced visits, so an unanswered page read can't be excused by a hidden entry.
        for &(part, _) in PARTS {
            let visible = matches!(
                part,
                Rooms | Flows | SignIns | Secrets | Quotas | Budgets | Permissions
            );
            assert_eq!(
                self.computer_has(computer, part),
                visible,
                "{part:?} on Studio"
            );
            assert_eq!(
                self.menu_has(part),
                visible,
                "{part:?} across the demo computers"
            );
            let open = match part {
                Rooms => {
                    self.command("Rooms from the menu", Kind::Show(View::Rooms));
                    let room = self.app.room_list.iter().find_map(|row| {
                        matches!(&row.room, phone_core::RoomEntry::Room(room) if room.room == RoomId::from(ROOM))
                            .then(|| row.key().clone())
                    }).expect("the list leads to Opening weekend");
                    self.command("Opening weekend", Kind::Show(View::Room(room)));
                    assert!(!self.app.room.is_empty(), "the room has posts");
                    continue;
                }
                Permissions => {
                    self.command(
                        "Permissions from the menu",
                        Kind::Open(OpenPage::Permissions(PermissionsForm::Holders)),
                    );
                    let holders = self
                        .app
                        .other
                        .iter()
                        .rev()
                        .find_map(|news| match news {
                            Content::Permissions(_, facts) => match &facts.shown {
                                phone_core::PermissionsShown::Holders(page) => Some(page),
                                _ => None,
                            },
                            _ => None,
                        })
                        .expect("there is a permissions list");
                    assert!(
                        !holders.holders.is_empty() && holders.notes.is_empty(),
                        "Studio lists permissions"
                    );
                    continue;
                }
                Flows => Open::Automations(phone_automations::View::All {
                    search: String::new(),
                    filter: Default::default(),
                }),
                SignIns => Open::SignIns(all::SignInsAt::List),
                Secrets => Open::Secrets(all::OpenSecrets::List),
                Quotas => Open::Quotas(all::OpenQuotas { account: None }),
                Budgets => Open::Budgets(()),
                Catalog | History | Hiring | MadeOf | Context | Shells | Search | Folders
                | Personalization | Project | Move => continue,
            };
            let (feature, number) = self.feature(open);
            let has_answer = match self.feature_page(feature, number) {
                all::Page::Automations(page) => !page.lines.is_empty(),
                all::Page::SignIns(page) => {
                    !page.list.groups.is_empty() && page.list.notes.is_empty()
                }
                all::Page::Secrets(page) => page.list.as_ref().is_some_and(|page| {
                    page.trouble.is_none()
                        && page.list.as_ref().is_some_and(|read| read.cards.is_empty())
                }),
                all::Page::Quotas(page) => page
                    .list
                    .cards
                    .iter()
                    .any(|card| &*card.provider == "codex"),
                all::Page::Budgets(page) => page
                    .page
                    .shown
                    .as_ref()
                    .is_some_and(|shown| shown.answers && !shown.rows.is_empty()),
                other => panic!("expected the page behind {part:?}, got {other:?}"),
            };
            assert!(has_answer, "{part:?} has no usable answer");
            self.command(feature, Kind::Feature(OnFeature::Close(number)));
        }

        let cedar = self.app.home_by_name()["Cedar"].fonso.clone();
        let (feature, number) = self.feature(Open::Artifacts(all::OpenArtifacts {
            fonso: cedar,
            is_in_front: true,
        }));
        let all::Page::Artifacts(page) = self.feature_page(feature, number) else {
            panic!("expected Cedar's artifact list");
        };
        let [row] = &*page.recent else {
            panic!("only the published artifact is listed")
        };
        let all::ArtifactOpens::WebPage(opening) = &row.opens else {
            panic!("Cedar's published page has a way to the web view");
        };
        assert_eq!(opening.artifact_is_page, Some(true));
        self.document(opening.clone(), ARTIFACTS[0], true);
        self.command(feature, Kind::Feature(OnFeature::Close(number)));
        // The room can ask for optional voice vocabulary; the room's posts do not depend on it.
        assert!(
            self.app
                .player
                .not_offered()
                .iter()
                .all(|call| call == "context.for_agent"),
            "{}",
            self.diagnostics.join("\n")
        );
    }

    fn core_pages(&mut self, computer: &ComputerKey, juniper: &FonsoId) {
        for (label, view) in [
            ("App", View::App),
            ("Filter", View::Filter),
            ("Bell", View::Bell),
            ("Rooms", View::Rooms),
            ("Opening weekend", View::Room(RoomId::from(ROOM))),
            (
                "Share",
                View::Share {
                    query: "juniper".into(),
                },
            ),
            ("Record", View::Record),
            ("Storage", View::Storage),
            ("Account", View::Account),
        ] {
            self.command(label, Kind::Show(view));
        }
        self.command("Opening weekend", Kind::Show(View::Room(ROOM.into())));
        let last = self
            .app
            .room
            .iter()
            .filter_map(|row| match row {
                RoomPageRow::There { row, .. } => row.seq,
                RoomPageRow::Waits { .. } => None,
            })
            .max();
        if let Some(last) = last {
            self.command(
                "Room: read to the last post",
                Kind::OnRoom(ROOM.into(), OnRoom::Read(last)),
            );
            self.command(
                "Room: follow a post",
                Kind::OnRoom(ROOM.into(), OnRoom::GoTo(last)),
            );
            self.command(
                "Room: older posts",
                Kind::OnRoom(ROOM.into(), OnRoom::Older(last)),
            );
        }

        for name in ["Juniper", "Cedar", "Maple"] {
            let fonso = self.app.home_by_name()[name].fonso.clone();
            self.command("Board", Kind::Show(View::Fonso(fonso.clone())));
            self.command("Details", Kind::Show(View::Details(fonso)));
            opens_the_chat(&mut self.app, name);
            self.inspect(name);
        }
        opens_the_chat(&mut self.app, "Juniper");
        let chat = self.app.chat_number;
        self.tap(
            "Visible chat links and pictures",
            chat,
            PageInput::Chat(phone_core::OnChat::Near {
                on_screen: self.app.chat.iter().map(|row| row.key.clone()).collect(),
                beside: Vec::new(),
            }),
        );
        self.tap(
            "Chat: slash commands",
            chat,
            PageInput::Commands(OnCommands::Field {
                text: "/".into(),
                has_more: false,
            }),
        );
        self.command("Search", Kind::Open(OpenPage::Search(chat)));
        let Some(Content::Search(search)) =
            self.last_batch(|batch| matches!(batch, Content::Search(_)))
        else {
            panic!("the open chat has a search page");
        };
        self.tap(
            "Search: type",
            search.number,
            PageInput::Search(OnSearch::Types("Porto".into())),
        );
        let Some(Content::Search(news)) =
            self.last_batch(|batch| matches!(batch, Content::Search(_)))
        else {
            panic!("the search page reports what happened to the typed query");
        };
        assert_eq!(news.state, phone_core::phone_chat::Finding::NotAvailable);

        opens_the_chat(&mut self.app, "Cedar");
        let chat = self.app.chat_number;
        self.tap(
            "Chat: show all work",
            chat,
            PageInput::Chat(phone_core::OnChat::Shows(
                phone_core::phone_chat::Level::Everything,
            )),
        );
        let stretches: Vec<_> = self
            .app
            .chat
            .iter()
            .filter(|row| matches!(row.says, phone_core::phone_chat::Says::Stretch(_)))
            .map(|row| row.key.clone())
            .collect();
        for line in stretches {
            self.tap(
                "Chat: unfold work",
                chat,
                PageInput::Chat(phone_core::OnChat::Folds { line, open: true }),
            );
        }
        self.command(
            "Step",
            Kind::Open(OpenPage::Step(OpenStep {
                chat,
                call: self
                    .app
                    .chat
                    .iter()
                    .find_map(|row| match &row.says {
                        phone_core::phone_chat::Says::Call(call) => call.call.clone(),
                        _ => None,
                    })
                    .unwrap_or_else(|| "not-in-the-chat".into()),
            })),
        );
        if let Some(Content::Step(news)) =
            self.last_batch(|batch| matches!(batch, Content::Step(_)))
        {
            let step = news.number;
            self.tap("Step: next", step, PageInput::Step(OnStep::Next));
            self.tap("Step: before", step, PageInput::Step(OnStep::Before));
            self.tap("Step: retry", step, PageInput::Step(OnStep::Again));
        }

        self.command(
            "Question",
            Kind::Open(OpenPage::Question {
                question: QUESTION.into(),
                sender: None,
            }),
        );
        let ask = self
            .app
            .question
            .as_ref()
            .expect("there is a question page")
            .0;
        self.tap("Question: keep", ask, PageInput::Question(OnQuestion::Keep));
        self.tap(
            "Question: take back",
            ask,
            PageInput::Question(OnQuestion::TakeBack),
        );
        self.tap(
            "Question: type a clarification",
            ask,
            PageInput::Question(OnQuestion::Typed {
                field: phone_core::phone_question::Field::Back,
                number: 1,
                text: "Would there be time for the gardens?".into(),
            }),
        );
        if let Some((_, question)) = &self.app.question {
            self.tap(
                "Question: ask back",
                ask,
                PageInput::Question(OnQuestion::AskBack {
                    page: question.number,
                }),
            );
        }
        let approval = self
            .app
            .bell
            .iter()
            .find_map(|row| match &row.key {
                NeedsKey::Approval(key) => Some(key.clone()),
                _ => None,
            })
            .expect("the demo has an approval");
        self.command("Approval", Kind::Open(OpenPage::Approval(approval)));

        let card = phone_core::phone_devices::CardId {
            kind: phone_core::phone_devices::Kind::Device,
            id: "no-device-in-a-demo".into(),
        };
        let card = self.command("No account card", Kind::Open(OpenPage::Card(card)));
        self.diagnostics
            .push(format!("  card: {:?}", self.app.ends.get(&card)));

        self.command(
            "Permissions",
            Kind::Open(OpenPage::Permissions(PermissionsForm::Holders)),
        );
        let Some(Content::Permissions(permissions, _)) =
            self.last_batch(|batch| matches!(batch, Content::Permissions(..)))
        else {
            panic!("there is a permissions page");
        };
        let permissions = *permissions;
        self.tap(
            "Permissions: search",
            permissions,
            PageInput::Permissions(OnPermissions::Look(PermissionsForm::Search(
                "Calendar".into(),
            ))),
        );
        self.tap(
            "Permissions: return",
            permissions,
            PageInput::Permissions(OnPermissions::Look(PermissionsForm::Holders)),
        );
        if let Some(Content::Permissions(_, facts)) =
            self.last_batch(|batch| matches!(batch, Content::Permissions(..)))
            && let phone_core::PermissionsShown::Holders(page) = &facts.shown
        {
            let shown = format!(
                "  permissions: {} holders; empty {}; notes {:?}",
                page.holders.len(),
                page.nothing,
                page.notes
            );
            let holder = page.holders.first().map(|holder| holder.key.clone());
            self.diagnostics.push(shown);
            if let Some(holder) = holder {
                self.tap(
                    "Permissions: open holder",
                    permissions,
                    PageInput::Permissions(OnPermissions::Look(PermissionsForm::Holder(holder))),
                );
            }
        }
        self.tap(
            "Permissions: try again",
            permissions,
            PageInput::Permissions(OnPermissions::Again),
        );

        for id in &ARTIFACTS[1..] {
            self.document(
                Opening {
                    source: Source::Artifact {
                        computer: computer.clone(),
                        id: (*id).into(),
                    },
                    name: None,
                    mime: None,
                    line: None,
                    within: Within::Chat(Chat {
                        computer: computer.clone(),
                        harness: "broca".into(),
                        session: "ses_12362232f6150089307d".into(),
                    }),
                    artifact_is_page: None,
                },
                id,
                false,
            );
        }
        self.command(
            "Notes",
            Kind::Open(OpenPage::Notes(OpenNotes::On(
                phone_core::phone_notes::Document::File {
                    fonso: juniper.clone(),
                    path: "plan.txt".into(),
                },
            ))),
        );
        if let Some(Content::Notes(news)) =
            self.last_batch(|batch| matches!(batch, Content::Notes(_)))
        {
            let number = news.number;
            let shown = format!("  notes: {:?}", news.opened);
            self.diagnostics.push(shown);
            self.tap("Notes: try now", number, PageInput::Notes(OnNotes::TryNow));
        }
        self.command("Version without a note", Kind::Show(View::Version));
    }

    fn document(&mut self, opening: Opening, id: &str, published: bool) {
        self.command(
            id,
            Kind::Open(OpenPage::Document(OpenDocument::Named(Box::new(opening)))),
        );
        let Some(Content::Document(news)) =
            self.last_batch(|batch| matches!(batch, Content::Document(_)))
        else {
            panic!("no document page for {id}");
        };
        assert!(
            matches!(news.page.state, DocumentState::Ready { .. }),
            "{id}: {:?}",
            news.page.state
        );
        let page = news.number;
        self.tap(
            "Document: load all",
            page,
            PageInput::Document(OnDocument::LoadAll),
        );
        self.tap(
            "Document: show web",
            page,
            PageInput::Document(OnDocument::ShowWeb),
        );
        let Some(Content::Document(news)) =
            self.last_batch(|batch| matches!(batch, Content::Document(_)))
        else {
            panic!("no web result for {id}");
        };
        let web = &news.page.web.as_ref().expect("there is a web view").state;
        match web {
            WebState::There(site) if published => {
                let resources: Vec<_> = site
                    .files
                    .all()
                    .iter()
                    .map(|file| (file.path.clone(), file.number))
                    .collect();
                assert!(!resources.is_empty());
                for (path, number) in resources {
                    let end = self.app.web_file(page, number);
                    self.inspect(&format!("Page resource {path}"));
                    assert!(
                        matches!(end.try_recv(), Ok(Some(_))),
                        "no resource for {path}"
                    );
                }
            }
            WebState::Refused(_) if !published => {}
            other => panic!("unexpected web state for {id}: {other:?}"),
        }
    }

    fn feature_pages(&mut self, computer: &ComputerKey, juniper: &FonsoId, maple: &FonsoId) {
        use phone_all as all;

        let cedar = self.app.home_by_name()["Cedar"].fonso.clone();

        let calendar = all::OpenConnection {
            key: phone_connections::ConnectionKey {
                computer: computer.clone(),
                id: "calendar".into(),
            },
            seen: None,
        };
        let pages = [
            Open::Programs(all::OpenPrograms::default()),
            Open::ComputerDevices(all::OpenComputerDevices {
                computer: computer.clone(),
            }),
            Open::Run(all::OpenRun {
                computer: computer.clone(),
                run: "not-in-the-world".into(),
                fonso: Some(juniper.clone()),
                text: 100,
            }),
            Open::Budgets(()),
            Open::SignIns(all::SignInsAt::List),
            Open::Secrets(all::OpenSecrets::List),
            Open::Shells(all::shells::OpenShells {
                fonso: juniper.clone(),
            }),
            Open::Verify(all::verify::OpenVerify::ByItself),
            Open::Folders(computer.clone()),
            Open::History(all::OpenHistory { fonso: None }),
            Open::Profile(all::OpenProfile { shows_known: true }),
            Open::Reach(all::OpenReach {
                computer: computer.clone(),
                at: all::ReachAt::Services,
            }),
            Open::Hiring(all::OpenHiring::New(None)),
            Open::Setup(all::OpenSetup {
                fonso: juniper.clone(),
                place: phone_setup::Place::Setup,
                zone: phone_setup::Zone {
                    offset: 0,
                    changes: Vec::new(),
                },
            }),
            Open::Journey(all::OpenJourney {
                fonso: juniper.clone(),
            }),
            Open::Automations(phone_automations::View::All {
                search: String::new(),
                filter: Default::default(),
            }),
            Open::Project(all::OpenProject {
                computer: computer.clone(),
                project: "pj-3948cfc2".into(),
            }),
            Open::Makeup(all::OpenMakeup {
                fonso: juniper.clone(),
                tab: Some(phone_makeup::Tab::Tools),
                draft: None,
            }),
            Open::MakeupPreview(all::OpenMakeupPreview {
                computer: computer.clone(),
                persona: phone_hiring::PersonaPreview {
                    selector: "not-in-the-world".into(),
                    info: None,
                },
                tab: Default::default(),
            }),
            Open::Context(all::OpenContext {
                fonso: juniper.clone(),
                view: all::ContextView::Tab,
            }),
            Open::Notices(all::OpenNotices::List),
            Open::AllComputers(()),
            Open::Quotas(all::OpenQuotas { account: None }),
            Open::Panel(all::OpenPanel {
                fonso: juniper.clone(),
            }),
            Open::Catalog(all::OpenCatalog::default()),
            Open::Connections(all::ConnectionsAt::List),
            Open::Recovery(all::OpenRecovery::File),
            Open::Threads(all::OpenThread {
                fonso: juniper.clone(),
                other: maple.clone(),
                computer: computer.clone(),
                message: None,
            }),
            Open::Artifacts(all::OpenArtifacts {
                fonso: cedar,
                is_in_front: true,
            }),
            Open::Members(phone_members::Open::Room(RoomId::from(ROOM))),
            Open::Worker(all::worker::OpenWorker {
                fonso: juniper.clone(),
                work: phone_core::phone_details::WorkKey {
                    kind: phone_core::phone_details::WorkKind::Mason,
                    id: "wi_demo_lower_loop".into(),
                },
            }),
            Open::Restore(all::OpenRestore {
                computer: computer.clone(),
            }),
            Open::Mail(all::OpenMail {
                fonso: juniper.clone(),
                place: all::MailPlace::Page,
            }),
        ];

        let mut visited = BTreeSet::new();
        for open in pages {
            let (feature, page) = self.feature(open);
            assert!(visited.insert(feature), "duplicate feature {feature}");
            match feature {
                "artifacts" => {
                    self.feature_tap(feature, page, Input::Artifacts(all::OnArtifacts::Older))
                }
                "context" => {
                    self.feature_tap(feature, page, Input::Context(all::OnContext::NearTheEnd))
                }
                "computer-devices" => {
                    let all::Page::ComputerDevices(devices) = self.feature_page(feature, page)
                    else {
                        panic!("expected the computer's Devices section");
                    };
                    assert_eq!(&devices.computer, computer);
                    assert_eq!(devices.status, all::DevicesStatus::Current);
                    let section = devices.section.expect("Studio lists its devices");
                    let [phone] = section.rows.as_slice() else {
                        panic!("only the demo phone is paired to Studio");
                    };
                    assert_eq!(phone.icon, all::DevicesIcon::Phone);
                    assert!(phone.button.is_none(), "the demo can't unpair its phone");
                }
                "notices" => self.notice_taps(page),
                "restore" => {
                    let phone_all::Page::Restore(restore) = self.feature_page(feature, page) else {
                        panic!("the page of a restore didn't open");
                    };
                    // This computer was never lost, and its world comes from the iPhone's app and isn't changed here.
                    assert!(restore.run.is_none() && restore.checklist.is_none());
                }
                "makeup" => {
                    for tab in [
                        phone_makeup::Tab::Flows,
                        phone_makeup::Tab::Skills,
                        phone_makeup::Tab::Workers,
                        phone_makeup::Tab::Plugins,
                        phone_makeup::Tab::Abilities,
                        phone_makeup::Tab::Memory,
                    ] {
                        self.feature_tap(feature, page, Input::Makeup(all::OnMakeup::Shows(tab)));
                    }
                }
                "setup" => {
                    for kind in [
                        phone_setup::QuietKind::DoNotDisturb,
                        phone_setup::QuietKind::Sleep,
                    ] {
                        self.feature_tap(
                            "Setup: quieten",
                            page,
                            Input::Setup(all::OnSetup::Quieten(kind, phone_setup::Until::OneHour)),
                        );
                        self.feature_tap(
                            "Setup: end quiet",
                            page,
                            Input::Setup(all::OnSetup::EndQuiet(kind)),
                        );
                    }
                    for place in [
                        phone_setup::Place::Team,
                        phone_setup::Place::Context,
                        phone_setup::Place::Chat,
                    ] {
                        self.feature_tap(feature, page, Input::Setup(all::OnSetup::Turn(place)));
                    }
                }
                _ => {}
            }
            self.command(feature, Kind::Feature(OnFeature::Close(page)));
        }
        assert_eq!(
            visited,
            // "small" is a feature for the tests of the other crates. It's among them when all are built together.
            (all::all().into_iter())
                .map(|feature| feature.name)
                .filter(|name| *name != "small")
                .collect()
        );

        for open in [
            Open::Connections(all::ConnectionsAt::One(calendar.clone())),
            Open::Connections(all::ConnectionsAt::Tools(calendar.clone())),
            Open::Connections(all::ConnectionsAt::History(calendar)),
            Open::Automations(phone_automations::View::Kind {
                id: "morning-note".into(),
                filter: Default::default(),
            }),
            Open::Automations(phone_automations::View::Templates {
                search: String::new(),
            }),
            Open::Automations(phone_automations::View::Removed),
        ] {
            let (feature, page) = self.feature(open);
            self.command(feature, Kind::Feature(OnFeature::Close(page)));
        }
    }

    fn feature(&mut self, open: Open) -> (&'static str, PageNumber) {
        let label = format!("{open:?}");
        let (feature, what) = open.addressed();
        let page = self.command(&label, Kind::Feature(OnFeature::Open { feature, what }));
        self.command(feature, Kind::Feature(OnFeature::OnTop(Some(page))));
        assert!(
            self.app.ends.contains_key(&page),
            "{feature} did not finish opening"
        );
        if std::env::var_os("ALFONSO_DEMO_TRACE").is_some() {
            let shown = self
                .app
                .features
                .get(&page)
                .cloned()
                .and_then(|parcel| phone_all::Page::of(feature, parcel));
            let shown: String = format!("{shown:?}").chars().take(1_200).collect();
            self.diagnostics
                .push(format!("  {feature}: {:?}; {shown}", self.app.ends[&page]));
        }
        (feature, page)
    }

    fn feature_page(&self, feature: &str, page: PageNumber) -> phone_all::Page {
        self.app
            .features
            .get(&page)
            .cloned()
            .and_then(|parcel| phone_all::Page::of(feature, parcel))
            .unwrap_or_else(|| panic!("{feature} gave no page"))
    }

    fn feature_tap(&mut self, feature: &str, page: PageNumber, input: Input) {
        self.command(
            feature,
            Kind::Feature(OnFeature::Input(page, input.parcel())),
        );
    }

    fn notice_taps(&mut self, page: PageNumber) {
        use phone_notices::{Does, MuteScope, MuteTime};

        let state = |walk: &Self| match walk
            .app
            .features
            .get(&page)
            .cloned()
            .and_then(|parcel| phone_all::Page::of("notices", parcel))
        {
            Some(phone_all::Page::Notices(page)) => Some(page.its),
            _ => None,
        };
        let key = state(self).and_then(|page| page.rows.first().map(|row| row.key.clone()));
        if let Some(key) = key {
            self.feature_tap(
                "notice: open",
                page,
                Input::Notices(Does::Open(key.clone())),
            );
            for time in [MuteTime::Day, MuteTime::Week, MuteTime::Forever] {
                self.feature_tap(
                    "notice: mute",
                    page,
                    Input::Notices(Does::Mute {
                        notice: key.clone(),
                        scope: MuteScope::Kind,
                        time,
                    }),
                );
                if let Some(mute) =
                    state(self).and_then(|page| page.muted.first().map(|mute| mute.key.clone()))
                {
                    self.feature_tap("notice: unmute", page, Input::Notices(Does::Unmute(mute)));
                }
            }
            self.feature_tap("notice: dismiss", page, Input::Notices(Does::Dismiss(key)));
        }
    }
}

// Match exhaustively so that a new entry point can't be added without deciding how it fits into the walk.
fn view_name(view: &View) -> &'static str {
    match view {
        View::App => "App",
        View::Home => "Home",
        View::Bell => "Bell",
        View::Filter => "Filter",
        View::Rooms => "Rooms",
        View::Room(_) => "Room",
        View::Fonso(_) => "Fonso",
        View::Details(_) => "Details",
        View::Question => "Question",
        View::Approval => "Approval",
        View::Notes => "Notes",
        View::Version => "Version",
        View::Document => "Document",
        View::Account => "Account",
        View::Chat => "Chat",
        View::Commands => "Commands",
        View::Step => "Step",
        View::Search => "Search",
        View::Permissions => "Permissions",
        View::Share { .. } => "Share",
        View::Fields => "Fields",
        View::Calls => "Calls",
        View::Shortcuts => "Shortcuts",
        View::Record => "Record",
        View::Storage => "Storage",
        View::Feature(name) => name,
    }
}

fn page_name(page: &OpenPage) -> &'static str {
    match page {
        OpenPage::Question { .. } => "Question",
        OpenPage::Approval(_) => "Approval",
        OpenPage::Notes(_) => "Notes",
        OpenPage::Document(_) => "Document",
        OpenPage::Card(_) => "Card",
        OpenPage::Chat(_) => "Chat",
        OpenPage::Transcript(_) => "Transcript",
        OpenPage::Step(_) => "Step",
        OpenPage::Search(_) => "Search",
        OpenPage::Permissions(_) => "Permissions",
        OpenPage::SetupRequest(_) => "SetupRequest",
    }
}
