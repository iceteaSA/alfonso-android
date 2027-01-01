//! Replays catalog and project replies through a feature and writes the page Android actually draws.

use std::collections::VecDeque;
use std::sync::Arc;

use package_words::{
    App, Device, catalog as catalog_words, install as install_words, project as project_words,
};
use phone_all::{Catalog, CatalogPage, OnCatalog, OpenCatalog, OpenProject, Page, Projects};
use phone_catalog::{Button, ComputerName, Filter, NoButton, PackageId, View as CatalogView};
use phone_core::{Batch, Content, Given, Next, View};
use phone_feature::world::computer;
use phone_feature::{Event, Facts, Failure, Feature, Fetched, Now, Number, Order, Random};
use phone_install::{Asked, Here, PackageKind, Refusal, Saved, State, What};
use serde_json::{Value, json};

use crate::{Down, OfFeature, Sent};

const PAGE: u64 = 1;
const NOW: Now = Now {
    steady: 86_400_000,
    real: 1_798_034_760_000,
};
const INSTALL: &str =
    include_str!("../../../phone-all/fixtures/catalog-review-v2.20/sections.json");
const PLUGIN: &str = include_str!(
    "../../../phone-all/fixtures/catalog-review-v2.20/plugin-update-picks-preselected.json"
);
const ACCESS: &str =
    include_str!("../../../phone-all/fixtures/persona-update-more-access-1225/review.json");

struct Replay<F: Feature> {
    feature: F,
    facts: Arc<Facts>,
    page: Option<F::Page>,
    orders: Vec<Order<F::Open, F::Page>>,
}

impl<F: Feature> Replay<F> {
    fn new() -> Self {
        Self {
            feature: F::new(Random::system()),
            facts: Arc::new(Facts {
                check_by: package_words::CheckBy::Icon,
                on_top: Some(PAGE),
                in_front: true,
                has_network: true,
                computers: [computer(1, "studio", Some(1))].into(),
                ..Facts::default()
            }),
            page: None,
            orders: Vec::new(),
        }
    }

    fn hear(&mut self, event: Event<F::Open, F::Input>) {
        let mut events = VecDeque::from([event]);
        while let Some(event) = events.pop_front() {
            for order in self.feature.hears(event, &self.facts, NOW) {
                match order {
                    Order::Shows(_, page) => self.page = Some(page),
                    Order::Find(key) => events.push_back(Event::Found(key, None.into())),
                    other => self.orders.push(other),
                }
            }
        }
    }

    fn ask(&self, operation: &str) -> Option<Number> {
        self.orders.iter().rev().find_map(|order| match order {
            Order::Ask { number, call, .. } if call.operation == operation => Some(*number),
            _ => None,
        })
    }

    fn answer(&mut self, operation: &str, result: &Value) -> Option<()> {
        let number = self.ask(operation)?;
        self.hear(Event::Answered(
            number,
            Ok(json!({ "result": result }).to_string().into()),
        ));
        Some(())
    }
}

fn app(facts: &Facts) -> App<'_> {
    App {
        language: facts.language,
        check: facts.check_by,
        device: Device::AndroidPhone,
        computer: &|_| None,
        fonso: &|_| None,
        project: &|_| None,
        workspace: &|_| None,
        provider: &|_| None,
        saved: &|_| None,
    }
}

fn recorded(file: &str, case: &str) -> Option<Value> {
    let rows: Vec<Value> = serde_json::from_str(file).ok()?;
    let row = rows.iter().find(|row| row["case"] == case)?;
    let reply: Value = match row["reply_bytes"].as_str() {
        Some(bytes) => serde_json::from_str(bytes).ok()?,
        None => row["reply"].clone(),
    };
    Some(reply["result"].clone())
}

fn browse(which: &str, plugins: &[u8], no_packages: &[u8]) -> Option<CatalogPage> {
    let mut replay = Replay::<Catalog>::new();
    let view = CatalogView {
        filter: Filter::Plugins,
        search: if which == "search" {
            "counted".to_owned()
        } else {
            String::new()
        },
        top: None,
    };
    replay.hear(Event::Opened(
        PAGE,
        OpenCatalog {
            view,
            ..OpenCatalog::default()
        },
    ));
    let recording: Value = serde_json::from_slice(plugins).ok()?;
    let response = recording["filtered"]["body"].as_str()?;
    let mut payload: Value = serde_json::from_str(response).ok()?;
    if which == "empty" {
        payload["packages"] = json!([]);
    }
    if which == "categories" {
        payload["packages"][0]["category"] = json!("tasks");
    }
    let number = replay.orders.iter().find_map(|order| match order {
        Order::Fetch { number, path, .. } if path.starts_with("/v1/browse") => Some(*number),
        _ => None,
    })?;
    replay.hear(Event::Fetched(
        number,
        Ok(Fetched {
            status: 200,
            body: payload.to_string().into_bytes(),
        }),
    ));
    if which == "partial" {
        let number = replay.ask("catalog.installed")?;
        replay.hear(Event::Answered(number, Err(Failure::TooSlow)));
    } else {
        let empty: Vec<Value> = serde_json::from_slice(no_packages).ok()?;
        replay.answer("catalog.installed", &empty.first()?["reply"]["result"])?;
    }
    if matches!(which, "own" | "outside" | "not-usable") {
        let row = replay.page.as_ref()?.list.rows.iter().find(|row| {
            row.publisher
                .as_ref()
                .is_some_and(|by| by.is_certified == (which == "own"))
        })?;
        let id: PackageId = row.id.clone();
        replay.hear(Event::Input(PAGE, OnCatalog::OpenPackage(id)));
    }
    let mut page = replay.page?;
    if which == "not-usable" {
        let package = Arc::make_mut(page.package.as_mut()?).its.as_mut()?;
        package.button = Button::None(NoButton::NoComputerAnswers);
        Arc::make_mut(&mut page.words).package = Some(Arc::new(catalog_words::package(
            package,
            &app(&replay.facts),
        )));
    }
    Some(page)
}

fn installation(which: &str, notes: &[u8]) -> Option<CatalogPage> {
    let (review, what, kind) = match which {
        "new-access" | "erased" => (
            serde_json::from_str::<Value>(ACCESS).ok()?["result"].clone(),
            What::Update { from: None },
            PackageKind::Persona,
        ),
        "no-new-access" => (
            recorded(
                PLUGIN,
                "phone-plugin-update-picks-preselected-one_of_three-prepare",
            )?,
            What::Update { from: None },
            PackageKind::Plugin,
        ),
        "notes" => (
            recorded(
                std::str::from_utf8(notes).ok()?,
                "prepare-install-with-changelog",
            )?,
            What::Add,
            PackageKind::Skill,
        ),
        "install" => (
            recorded(INSTALL, "phone-plugin-from-server")?,
            What::Add,
            PackageKind::Plugin,
        ),
        _ => (
            recorded(INSTALL, "phone-install-with-picks")?,
            What::Add,
            PackageKind::from_word("flow"),
        ),
    };
    let mut review = review;
    // Recorded digests can be replaced by placeholders during redaction. No application request is sent during the replay.
    if review["review_digest"].as_str()?.starts_with('<') {
        review["review_digest"] = json!("0".repeat(64));
    }
    review["expires_at_ms"] = json!(NOW.real + 600_000);
    if which == "erased" {
        let fact = review["sections"]
            .as_array_mut()?
            .iter_mut()
            .flat_map(|section| section["facts"].as_array_mut().into_iter().flatten())
            .find(|fact| fact["package"] == "@cortexkit/flow-github-repo-events")?;
        fact["flow"]["update"]["access"]["clears_values"] = json!(true);
    }
    let mut replay = Replay::<Catalog>::new();
    let asked = Asked {
        computer: replay.facts.computers.first()?.key.as_str().to_owned(),
        what,
        kind,
        name: review["subject"]["name"].as_str()?.to_owned(),
        version: review["subject"]["version"].as_str()?.to_owned(),
        title: None,
        content: None,
    };
    replay.hear(Event::Opened(
        PAGE,
        OpenCatalog {
            sheet: Some(asked),
            ..OpenCatalog::default()
        },
    ));
    replay.answer("catalog.review_prepare", &review)?;
    let mut page = replay.page?;
    let sheet = Arc::make_mut(page.sheet.as_mut()?);
    let review = sheet.review.as_ref()?;
    let words = Arc::make_mut(&mut page.words);
    let second = computer(2, "studio", None);
    let computer_names = |id: &str| {
        for (one, mark) in [(replay.facts.computers.first()?, "01"), (&second, "02")] {
            if id == one.key.as_str() && which == "saved" {
                return Some(Arc::new(ComputerName {
                    key: one.key.clone(),
                    name: one.name.name.clone(),
                    mark: Some(mark.into()),
                }));
            }
        }
        None
    };
    let app = app(&replay.facts);
    let around = install_words::Around {
        app: &app,
        computer: &computer_names,
    };
    // Keep the recorded review while changing how the sheet stands or what it discloses.
    match which {
        "second-check" => sheet.asks_twice = true,
        "refused" => {
            sheet.state = State::Refused(Refusal::NotAllowed);
            sheet.can_check_again = false;
        }
        "no-reply" => sheet.state = State::NoReply { is_asking: false },
        "saved" => {
            sheet.state = State::Saved(Saved {
                version: review.subject.version.clone(),
                computers: vec![
                    (sheet.computer.clone(), Here::Ready),
                    (
                        phone_install::Computer {
                            id: second.key.as_str().to_owned(),
                            name: "studio".to_owned(),
                            shares_its_name: true,
                        },
                        Here::Offline,
                    ),
                ],
            });
            sheet.can_check_again = false;
        }
        "no-new-access" => {
            Arc::make_mut(sheet.review.as_mut()?)
                .update
                .as_mut()?
                .adds_no_access = true;
            words.review = Some(Arc::new(install_words::review(sheet, &around)?));
        }
        _ => {}
    }
    words.install = Some(Arc::new(install_words::page(sheet, &around)));
    Some(page)
}

fn project(which: &str) -> Option<phone_all::ProjectPage> {
    const LIST: &str = include_str!("../../../phone-all/fixtures/projects-place-v1/list.json");
    let mut replay = Replay::<Projects>::new();
    let computer = replay.facts.computers.first()?.key.clone();
    replay.hear(Event::Opened(
        PAGE,
        OpenProject {
            computer,
            project: "pj-atlas".into(),
        },
    ));
    for (operation, file) in [
        ("enumerate", LIST),
        (
            "project.kinds",
            include_str!("../../../phone-all/fixtures/project-kinds-v1/both.json"),
        ),
        (
            "catalog.installed",
            include_str!("../../../phone-all/fixtures/catalog-installed-v1/memory-profiles.json"),
        ),
    ] {
        let rows: Vec<Value> = serde_json::from_str(file).ok()?;
        replay.answer(operation, &rows.first()?["reply"]["result"])?;
    }
    let domain = recorded(LIST, "domain")?;
    let kind = json!({"project_id": domain["project_id"], "domain": domain["domain"]});
    replay.answer("project.get_domain", &kind)?;
    replay.answer("project.get_pack", &recorded(LIST, "memory-pack")?)?;
    let mut page = replay.page?;
    if which == "project-sheet" {
        let known = Arc::make_mut(&mut page.page);
        let choice = known
            .kinds
            .as_ref()?
            .iter()
            .find(|it| !it.is_current)?
            .subject
            .clone();
        let step = phone_project::Step::Ask(phone_project::Question {
            id: phone_project::QuestionId(1),
            subject: choice,
            meaning: phone_project::Meaning::NotKnown,
        });
        known.step = Some(step.clone());
        let app = app(&replay.facts);
        let around = project_words::Around {
            app: &app,
            computer: None,
        };
        Arc::make_mut(&mut page.words).sheet = Some(project_words::sheet(&step, known, &around));
    }
    Some(page)
}

/// A fresh page, with no preceding batch needed by the reader.
pub fn page(which: &str, plugins: &[u8], no_packages: &[u8], notes: &[u8]) -> Option<Vec<u8>> {
    let (name, page) = match which {
        "project" | "project-sheet" => ("project", Page::Project(project(which)?)),
        "categories" | "search" | "empty" | "partial" | "own" | "outside" | "not-usable" => (
            "catalog",
            Page::Catalog(browse(which, plugins, no_packages)?),
        ),
        _ => ("catalog", Page::Catalog(installation(which, notes)?)),
    };
    let next = Next {
        given: Given::Batch(Batch {
            view: View::Feature(name),
            revision: 1,
            content: Content::Feature {
                number: PAGE,
                page: None,
                is_over: false,
            },
        }),
        loop_ran: 0,
    };
    Some(
        Sent::default()
            .writes(Down {
                next,
                ahead: 0,
                feature: Some(OfFeature::Page {
                    follows: None,
                    page: Box::new(page),
                }),
            })
            .to_vec(),
    )
}
