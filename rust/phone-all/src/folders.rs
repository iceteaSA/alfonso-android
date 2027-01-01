//! Joins [`phone_folders`] to the core: which folders of a computer Fonsos may work in, and approving one.
//!
//! The rules live as long as the app, because an approval can outlive its page: the computer asks the person for a check before it
//! answers.

use std::collections::BTreeMap;
use std::sync::Arc;

use permission_words::folders::{self as shared, Around};
use phone_feature::causes::{self, Language, Reasons, Trouble, Wanted};
use phone_feature::{
    Call, Change, Computer, ComputerKey, ComputerName, Event, Facts, Failure, Feature,
    LONGEST_CHECK, Lane, Millis, Now, Numbers, Offer, Order, PageNumber, Patience, Random, Tap,
    TapEnd,
};
use phone_folders::{
    AskId, CallId, Came, Causes, Computer as Told, End, Event as Its, Folders as Rules, Kind,
    Order as Does, Page, RowKey, Session, Sheet, SheetId, SheetState, TappedState,
    Trouble as NoList, Why,
};
use phone_wire::services::ENTORHINAL;
use sentences::Sentence;

const LIST: &str = "enumerate";
const APPROVE_PROJECT: &str = "approve_root_confirmed";
const APPROVE_WORKSPACE: &str = "approve_workspace_root_confirmed";

type Orders = Vec<Order<ComputerKey, FoldersPage>>;

/// What a number of ours stands for. The ids are the crate's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ordered {
    List(AskId),
    Approval(CallId),
}

/// What the person does on the page.
#[derive(Clone, Debug, PartialEq)]
pub enum OnFolders {
    /// They want the list once more: "Try again".
    Look,
    /// They have tapped "Approve…" on this row, and a sheet opens.
    Press(RowKey),
    /// They say yes on this sheet.
    Approve(SheetId),
    /// They have closed the sheet.
    Dismiss,
}

/// The page "Folder approvals" of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldersPage {
    /// The computer, as the person calls it. The sheet names it, too: a yes is for a folder on this computer.
    pub on: Arc<ComputerName>,
    /// The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then. **So the screen shows
    /// the skeleton of the page for what isn't offered, and never says that the computer is too old.**
    pub is_starting: bool,
    /// Everything else.
    pub its: Arc<Page>,
    /// What the app says about [`its`](Self::its), in the person's language.
    pub words: Arc<FoldersWords>,
    /// Why the computer refused its list, when it has said why. It stands in the place of the general sentence for
    /// [`Refused`](phone_folders::Trouble::Refused).
    pub trouble: Option<Box<Trouble>>,
    /// The same for the last approval on a row, in the place of [`Why::Refused`]. Only the rows that have one, and no row stands here
    /// twice.
    pub row_troubles: Arc<[FolderRowTrouble]>,
    /// The same for the approvals whose folder has no row any more.
    pub tapped_troubles: Arc<[FolderTappedTrouble]>,
}

/// The app's own words on the page. The names of folders and their paths stand on it as they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldersWords {
    /// The title of the page.
    pub title: Sentence,
    /// What a yes means, above the folders.
    pub warning: Sentence,
    /// Above the workspaces.
    pub workspaces: Sentence,
    /// Above the projects.
    pub projects: Sentence,
    /// What has to be said about the list as a whole, one line for each thing. **Without the general sentence for a refusal where
    /// [`FoldersPage::trouble`] takes its place.**
    pub notes: Vec<Sentence>,
    /// The button for reading the list once more. It's here with every trouble, and the page knows with which of them it helps.
    pub retry: Option<Sentence>,
    /// One for each folder of [`Page::workspaces`] and [`Page::projects`].
    pub rows: Vec<FolderRowWords>,
    /// How far each approval of [`Page::tapped`] is, in the same order.
    pub tapped: Vec<Sentence>,
    /// Those of [`Page::sheet`].
    pub sheet: Option<FolderSheetWords>,
}

/// What stands beside a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRowWords {
    /// The folder.
    pub row: RowKey,
    /// How it stands, or the button that opens the sheet. `None` when nobody can say it yet.
    pub state: Option<Sentence>,
    /// What became of the last approval. [`FolderRowTrouble`] takes the place of a refusal.
    pub why: Option<Sentence>,
}

/// What stands on the sheet before a folder is approved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderSheetWords {
    /// What kind of folder it is, and on which computer.
    pub title: Sentence,
    /// What a yes means.
    pub warning: Sentence,
    /// Why there's no yes now. It can be missing although the sheet isn't [ready](SheetState::Ready).
    pub status: Option<Sentence>,
    /// What stands on the button for the yes, also while it can't be pressed.
    pub approve: Sentence,
}

impl FoldersWords {
    /// The words for this page. `is_explained` says that [`FoldersPage::trouble`] has the reason for a refused list.
    pub fn new(
        page: &Page,
        on: &ComputerName,
        is_starting: bool,
        is_explained: bool,
        language: Language,
    ) -> Self {
        let computer = phone_history::ComputerName {
            key: page.computer.clone(),
            name: on.name.clone(),
            mark: on.mark.clone(),
        };
        let around = Around {
            language,
            computer: Some(&computer),
            is_starting,
        };
        let says = shared::page(page, &around);
        let mut notes = says.notes.lines;
        if is_explained && !notes.is_empty() {
            // The shared words begin with the trouble of the whole list, and a refusal always has some.
            notes.remove(0);
        }
        let row = |kind| {
            let around = &around;
            move |its: &phone_folders::Row| {
                let says = shared::row(its, kind, around);
                FolderRowWords {
                    row: its.key.clone(),
                    state: says.status.or(says.button),
                    why: says.why,
                }
            }
        };
        let workspaces = page.workspaces.iter().map(row(Kind::Workspace));
        let projects = page.projects.iter().map(row(Kind::Project));
        let tapped = page.tapped.iter();
        Self {
            title: says.title,
            warning: says.warning,
            workspaces: says.workspaces,
            projects: says.projects,
            notes,
            retry: says.notes.retry,
            rows: workspaces.chain(projects).collect(),
            tapped: tapped
                .filter_map(|its| shared::tapped(its, &around).status)
                .collect(),
            sheet: page
                .sheet
                .as_ref()
                .and_then(|its| sheet_words(its, &around)),
        }
    }
}

/// The button stands on the sheet all the time, and the shared words only have it when it can be pressed.
fn sheet_words(sheet: &Sheet, around: &Around<'_>) -> Option<FolderSheetWords> {
    let says = shared::sheet(sheet, around);
    let ready = || Sheet {
        state: SheetState::Ready,
        ..sheet.clone()
    };
    Some(FolderSheetWords {
        title: says.title,
        warning: says.warning,
        status: says.status,
        approve: says
            .approve
            .or_else(|| shared::sheet(&ready(), around).approve)?,
    })
}

/// Why the computer refused to approve the folder of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRowTrouble {
    /// Which row of [`FoldersPage::its`].
    pub row: RowKey,
    /// Why.
    pub trouble: Trouble,
}

/// Why the computer refused to approve a folder that has no row any more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderTappedTrouble {
    /// The place in [`Page::tapped`], counted from 0. **It's only right for the page beside it:** the next one can have others.
    pub at: usize,
    /// Why.
    pub trouble: Trouble,
}

/// The rules, and what they needn't know: numbers, the computers as the core has them, and which page is open.
#[derive(Debug, Default)]
pub struct Folders {
    rules: Rules,
    numbers: Numbers<Ordered>,
    /// The questions that are out, and since when.
    out: BTreeMap<AskId, Millis>,
    patience: Patience,
    page: Option<(PageNumber, ComputerKey)>,
    /// The computers as the rules were told of them last.
    told: Vec<Told>,
    was_in_front: bool,
    /// What stands around the rules' own page, and the language of its words.
    around: Option<(Arc<ComputerName>, bool, Language)>,
    /// Reasons can name other things than the computer, and then the page needs new words when such a name changes.
    has_reasons: bool,
    shown: Option<FoldersPage>,
    /// Something has happened that can have changed the page.
    is_news: bool,
}

fn told_of(computer: &Computer) -> Told {
    let offers = |operation| computer.offers.of(ENTORHINAL, operation) == Offer::Yes;
    let session = computer.session.map(|number| Session {
        number,
        lists: offers(LIST),
        approves_projects: offers(APPROVE_PROJECT),
        approves_workspaces: offers(APPROVE_WORKSPACE),
    });
    let key = computer.key.clone();
    Told { key, session }
}

fn causes_in(detail: Option<&[u8]>) -> Option<Causes> {
    Causes::of_detail(detail?)
}

/// Whether the page says only that the computer has refused something, and the computer has said why.
fn has_reasons(page: &Page) -> bool {
    list_causes(page).is_some()
        || row_causes(page).next().is_some()
        || tapped_causes(page).next().is_some()
}

/// **Causes only take the place of the general sentence for a refusal.** Every other sentence says more than they do: that the folder
/// has changed, that the person has declined, or that nobody knows what became of it.
fn list_causes(page: &Page) -> Option<&Causes> {
    page.causes
        .as_ref()
        .filter(|_| page.trouble == Some(NoList::Refused))
}

/// See [`list_causes`].
fn row_causes(page: &Page) -> impl Iterator<Item = (&RowKey, &Causes)> {
    let rows = page.workspaces.iter().chain(&page.projects);
    let refused = rows.filter(|row| row.why == Some(Why::Refused));
    refused.filter_map(|row| Some((&row.key, row.causes.as_ref()?)))
}

/// See [`list_causes`].
fn tapped_causes(page: &Page) -> impl Iterator<Item = (usize, &Causes)> {
    let refused = |state| state == TappedState::Ended(Why::Refused);
    let tapped = page.tapped.iter().enumerate();
    let tapped = tapped.filter(move |(_, its)| refused(its.state));
    tapped.filter_map(|(at, its)| Some((at, its.causes.as_ref()?)))
}

/// Puts causes into words. `None` when they can't be read, and then the general sentence stays.
fn explained(
    facts: &Facts,
    computer: &ComputerKey,
    wanted: Wanted,
    causes: &Causes,
) -> Option<Trouble> {
    let reasons = Reasons::in_list(&serde_json::from_str(causes.json()).ok()?)?;
    causes::say(facts, computer, ENTORHINAL, wanted, &reasons)
}

fn is_starting(computer: &Computer) -> bool {
    let mut all = [LIST, APPROVE_PROJECT, APPROVE_WORKSPACE].into_iter();
    let is_open = |operation| computer.offers.of(ENTORHINAL, operation) == Offer::NotKnownYet;
    computer.session.is_some() && all.any(is_open)
}

impl Folders {
    /// Gives an event to the rules, and puts what they want into orders of the core.
    fn tells(&mut self, event: Its<'_>, facts: &Facts, now: Now) -> Orders {
        self.is_news = true;
        let does = self.rules.handle(event).into_iter();
        does.filter_map(|its| self.order(its, facts, now)).collect()
    }

    /// The rules know these facts, see [`looks_around`](Self::looks_around). So a computer that they name is there, and has a session
    /// when they ask it something.
    fn order(
        &mut self,
        its: Does,
        facts: &Facts,
        now: Now,
    ) -> Option<Order<ComputerKey, FoldersPage>> {
        Some(match its {
            Does::Ask { id, computer } => {
                let session = facts.computer_with_key(&computer)?.session?;
                self.out.insert(id, now.steady);
                Order::Ask {
                    number: self.numbers.give(Ordered::List(id)),
                    session,
                    call: Call {
                        service: ENTORHINAL,
                        operation: LIST,
                        params: "{}".to_owned(),
                    },
                    patience: self.patience.millis(),
                }
            }
            Does::Approve(call) => Order::Tap(Tap {
                computer: facts.computer_with_key(&call.computer)?.id,
                number: self.numbers.give(Ordered::Approval(call.id)),
                change: Change::Call {
                    expects: &[],
                    call: Call {
                        service: ENTORHINAL,
                        operation: call.operation(),
                        params: call.params,
                    },
                    // A computer has one check open at a time, and would refuse a second one.
                    lane: Lane::InTurn("folders".to_owned()),
                    check: Some(LONGEST_CHECK),
                },
                until: None,
            }),
        })
    }

    /// Tells the rules what is new in the facts. It comes before everything else, because facts can be newer than their last event.
    fn looks_around(&mut self, facts: &Facts, now: Now) -> Orders {
        let mut orders = Vec::new();
        let computers: Vec<Told> = facts.computers.iter().map(told_of).collect();
        if computers != self.told {
            self.told.clone_from(&computers);
            orders.extend(self.tells(Its::Computers(computers), facts, now));
        }
        let comes_to_front = facts.in_front && !self.was_in_front;
        self.was_in_front = facts.in_front;
        if comes_to_front && self.page.is_some() {
            orders.extend(self.tells(Its::Look, facts, now));
        }
        orders
    }

    /// The whole page goes behind the other orders, and only when it differs from the one that was shown last. A reason is put into words
    /// each time, because the language of the app and the names in it can change without any event for the rules.
    fn with_the_page(&mut self, mut orders: Orders, facts: &Facts) -> Orders {
        let Some((number, computer)) = &self.page else {
            return orders;
        };
        let its = facts.computer_with_key(computer);
        let around = its.map(|its| (its.name.clone(), is_starting(its), facts.language));
        let current = if self.is_news || around != self.around {
            self.is_news = false;
            self.around.clone_from(&around);
            let page = self.rules.page();
            self.has_reasons = page.as_ref().is_some_and(has_reasons);
            page.map(Arc::new)
        } else if self.has_reasons {
            self.shown.as_ref().map(|shown| shown.its.clone())
        } else {
            return orders;
        };
        let page = current.zip(around);
        let page = page.map(|(its, (on, is_starting, language))| {
            let says = |wanted, causes| explained(facts, computer, wanted, causes);
            let rows = row_causes(&its).filter_map(|(row, causes)| {
                let trouble = says(Wanted::Change, causes)?;
                let row = row.clone();
                Some(FolderRowTrouble { row, trouble })
            });
            let tapped = tapped_causes(&its).filter_map(|(at, causes)| {
                let trouble = says(Wanted::Change, causes)?;
                Some(FolderTappedTrouble { at, trouble })
            });
            let list = list_causes(&its).and_then(|causes| says(Wanted::Reading, causes));
            let words = FoldersWords::new(&its, &on, is_starting, list.is_some(), language);
            FoldersPage {
                on,
                is_starting,
                words: Arc::new(words),
                trouble: list.map(Box::new),
                row_troubles: rows.collect(),
                tapped_troubles: tapped.collect(),
                its,
            }
        });
        match page {
            Some(page) if self.shown.as_ref() == Some(&page) => {}
            Some(page) => {
                orders.push(Order::Shows(*number, page.clone()));
                self.shown = Some(page);
            }
            // The computer isn't paired any more, and there is nothing left to say about its folders.
            None => {
                orders.push(Order::Ends(*number, None));
                self.page = None;
                self.shown = None;
            }
        }
        orders
    }
}

impl Feature for Folders {
    const NAME: &'static str = "folders";
    const CHANGES: &'static [(&'static str, &'static str)] = &[
        (ENTORHINAL, APPROVE_PROJECT),
        (ENTORHINAL, APPROVE_WORKSPACE),
    ];
    // An old "Approved" might not be true any more, so no list is kept.
    const KEEPS: usize = 0;
    type Open = ComputerKey;
    type Input = OnFolders;
    type Page = FoldersPage;

    // It needs no chance: the same approval twice does no harm, and the list says how a folder stands.
    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, OnFolders>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Orders {
        let mut orders = self.looks_around(facts, now);
        match event {
            Event::Opened(number, computer) => {
                self.page = Some((number, computer.clone()));
                self.shown = None;
                orders.extend(self.tells(Its::Open(computer), facts, now));
            }
            Event::Closed(_) => {
                self.page = None;
                self.shown = None;
                orders.extend(self.tells(Its::Close, facts, now));
                // The rules wait for one end of each question, and nobody else ends one that is forgotten.
                for (id, _) in std::mem::take(&mut self.out) {
                    let number = self.numbers.take_its(&Ordered::List(id));
                    orders.extend(number.map(Order::Forget));
                    orders.extend(self.tells(Its::Heard(id, Came::NoAnswer), facts, now));
                }
            }
            Event::Input(_, did) => {
                let its = match did {
                    OnFolders::Look => Its::Look,
                    OnFolders::Press(row) => Its::Press(row),
                    OnFolders::Approve(sheet) => Its::Approve(sheet),
                    OnFolders::Dismiss => Its::Dismiss,
                };
                orders.extend(self.tells(its, facts, now));
            }
            Event::Answered(number, result) => {
                if let Some(Ordered::List(id)) = self.numbers.take(number) {
                    let asked = self.out.remove(&id).unwrap_or(now.steady);
                    let causes = match &result {
                        Err(Failure::Refused { detail, .. }) => causes_in(detail.as_deref()),
                        _ => None,
                    };
                    let came = match &result {
                        Ok(body) => Came::Answer(body),
                        Err(Failure::Refused { code, .. }) => Came::Refused(code, causes.as_ref()),
                        Err(
                            Failure::TooSlow
                            | Failure::Lost
                            | Failure::NotThere(_)
                            | Failure::NotSent,
                        ) => Came::NoAnswer,
                    };
                    match &result {
                        Ok(_) | Err(Failure::Refused { .. }) => {
                            self.patience.learn(asked, now.steady);
                        }
                        Err(Failure::TooSlow) => self.patience.was_too_short(),
                        Err(Failure::Lost | Failure::NotThere(_) | Failure::NotSent) => {}
                    }
                    orders.extend(self.tells(Its::Heard(id, came), facts, now));
                }
            }
            Event::Tapped(number, end) => {
                if let Some(Ordered::Approval(id)) = self.numbers.take(number) {
                    let causes = match &end {
                        TapEnd::Refused { detail, .. } => causes_in(detail.as_deref()),
                        _ => None,
                    };
                    let end = match &end {
                        TapEnd::Done(body) => End::Answer(body),
                        TapEnd::Refused { code, .. } => End::Refused(code, causes.as_ref()),
                        TapEnd::NotSent | TapEnd::NotStored { .. } => End::NotSent,
                        TapEnd::MayHaveRun => End::NotKnown,
                    };
                    // One that doesn't know the member `expected_root` has refused it before it asked anybody. The rules send the same yes
                    // once more without it then, and that is a tap with a number of its own.
                    orders.extend(self.tells(Its::Ended(id, end), facts, now));
                }
            }
            // The rules have seen the facts already. Nothing typed is held here, and a yes leaves in the moment in which it's given.
            Event::Facts
            | Event::Locked
            | Event::Wakes
            | Event::WatchStands(_)
            | Event::Frame(..)
            | Event::WatchEnded(..)
            | Event::Signed(..)
            | Event::Found(..)
            | Event::Checked(..)
            | Event::Android(..)
            | Event::Registered(..)
            | Event::Expects(..)
            | Event::ExpectsNoMore(..)
            | Event::DepositKey(..)
            | Event::Said(..)
            | Event::Fetched(..) => {}
        }
        self.with_the_page(orders, facts)
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}
