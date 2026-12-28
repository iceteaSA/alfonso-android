//! The deletion of the account in the work loop: hearing of it, the row, the badge and the page, stopping it, and the end.

use cortexkit_fed_client::approvals::ApprovalError;
use fed_core::rdv::{
    AccountDeletionPending, AccountDeletionResolved, DecimalString, SignedPayload,
};
use phone_core::phone_deletion::{
    Action as Asks, Apple, Event as Told, For, HoldId, Line, Page, Step,
};
use phone_core::phone_devices::{
    AppleRevocation, DeletionReadReply, DeletionRequestReply, DeletionRequestStatus,
};
use phone_core::phone_devices::{
    Cancelled, CardId, Deletion, DeletionError, DeletionStands, DeletionView, Event, Kind as Card,
    Mark, Notice, Place, Row,
};
use phone_core::phone_join::{
    Address, AgainPage, Answer as Reply, RandomBytes, Secret, SignInWith, Way,
};
use phone_core::{
    AccountEnd, Kind, OnAccount, OnDeleting, OnJoining, OpenPage, Report, Stage, View, WhySignedOut,
};
use serde_json::json;

use crate::entrance::sealed;
use crate::support::{MINUTE, SECOND};
use crate::world::{World, at_rest};

/// Where the numbers of the account's own time begin. It's never compared with the phone's.
const ASKED: i64 = 1_798_020_000_000;
const HOUR: i64 = 3_600_000;

fn ulid(number: u32) -> String {
    format!("01ARZ3NDEKTSV4RRFFQ{number:07}")
}

fn id(number: u32) -> CardId {
    CardId {
        kind: Card::Deletion,
        id: ulid(number),
    }
}

pub fn pending(number: u32) -> DeletionView {
    let view = json!({
        "deletion_id": ulid(number), "account": ulid(1), "state": "pending", "state_version": "1",
        "created_at_ms": ASKED.to_string(), "execute_after_ms": (ASKED + 48 * HOUR).to_string(),
        "automatic_hold": null, "requested_method": "github", "cancel_reason": null,
    });
    serde_json::from_value(view).expect("it's a deletion")
}

fn asked_for(number: u32) -> Notice {
    let notice = AccountDeletionPending::new(
        ulid(100 + number),
        DecimalString::from(1_u64),
        pending(number),
    );
    let notice = SignedPayload::AccountDeletionPending(notice.expect("a good one"));
    Notice::read(&notice).expect("it's about the deletion")
}

fn cancelled(number: u32) -> Notice {
    let notice = AccountDeletionResolved::new(
        ulid(200 + number),
        DecimalString::from(2_u64),
        ulid(number),
        "cancelled".to_owned(),
        "2".to_owned(),
    );
    let notice = SignedPayload::AccountDeletionResolved(notice.expect("a good one"));
    Notice::read(&notice).expect("it's about the deletion")
}

impl World {
    /// The account's service cancels the one that waits, as the real one does.
    pub fn cancels_the_deletion(&mut self) -> Result<DeletionView, DeletionError> {
        let its = self.deletion.as_mut();
        let its = its.filter(|its| its.cancel_reason.is_none());
        let its = its.ok_or(DeletionError::DeletionNotFound)?;
        let mut view = serde_json::to_value(&*its).expect("it can be written");
        view["state"] = json!("cancelled");
        view["state_version"] = json!("2");
        view["cancel_reason"] = json!("requested");
        *its = serde_json::from_value(view).expect("it's a deletion");
        Ok(its.clone())
    }

    fn is_deleted_by_somebody(&mut self) {
        self.deletion = Some(pending(2));
        self.report(Report::Devices(Event::Notice(asked_for(2))));
        self.settle();
    }

    fn deletion_shown(&self) -> Option<Deletion> {
        self.screens.account.as_ref()?.deletion.clone()
    }

    fn deletion_stands(&self) -> DeletionStands {
        self.deletion_shown().expect("it's shown").stands
    }

    fn does_on_account(&mut self, input: OnAccount) {
        self.command(Kind::Account(input));
        self.settle();
    }

    fn badge(&self) -> u32 {
        let bell = self.screens.bell.facts.clone().expect("it's there");
        bell.account
    }

    fn is_kept(&self) -> bool {
        let all = sealed(self.folder.path()).into_iter();
        { all }.any(|(name, key)| name == "account" && key == "deletion")
    }
}

#[test]
fn a_notice_makes_a_row_and_counts_in_the_badge() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    let mark = |notice: &Notice| -> Mark { notice.mark().clone() };
    assert_eq!(world.words, [(mark(&asked_for(2)), true)]);
    let its = world.deletion_shown().expect("it's shown");
    assert_eq!((its.id, its.asked), (id(2), ASKED));
    assert_eq!(its.starts.map(|starts| starts.at), Some(ASKED + 48 * HOUR));
    let section = world.screens.account.clone().unwrap().section;
    assert_eq!(section.rows, [Row::Deletion]);
    assert_eq!(world.badge(), 1);
    // It's cancelled on another device. Nobody looks at it, so there's nothing left to say.
    world.cancels_the_deletion().unwrap();
    world.report(Report::Devices(Event::Notice(cancelled(2))));
    world.settle();
    assert_eq!(world.badge(), 0);
    world.show(View::Bell);
    world.settle();
    assert_eq!(world.deletion_shown(), None);
    // Nobody says that nothing waits before the lists were read after the notice.
    world.run(MINUTE);
    world.check_pages();
}

#[test]
fn one_tap_in_the_bell_cancels_it_and_the_bell_says_so() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.show(View::Bell);
    world.does_on_account(OnAccount::CancelDeletion(id(1)));
    assert_eq!(world.cancellings, 0, "that's another one");
    world.does_on_account(OnAccount::CancelDeletion(id(2)));
    assert_eq!(world.cancellings, 1);
    assert_eq!(world.badge(), 0);
    let here = DeletionStands::Cancelled(Cancelled::ByThisPhone);
    assert_eq!(world.deletion_stands(), here);
    world.show(View::Account);
    world.settle();
    assert_eq!(world.deletion_stands(), here);
    world.show(View::Home);
    world.settle();
    assert_eq!(world.deletion_shown(), None);
}

#[test]
fn a_lost_answer_is_looked_at_and_two_at_once_are_no_mistake() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.show(View::Account);
    world.loses_cancellings = true;
    world.does_on_account(OnAccount::CancelDeletion(id(2)));
    let here = DeletionStands::Cancelled(Cancelled::ByThisPhone);
    assert_eq!(world.deletion_stands(), here);
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.show(View::Account);
    // Another device was faster, and its notice is still on the way.
    world.cancels_the_deletion().unwrap();
    world.does_on_account(OnAccount::CancelDeletion(id(2)));
    let already = DeletionStands::Cancelled(Cancelled::Already);
    assert_eq!(world.deletion_stands(), already);
}

#[test]
fn it_ends_elsewhere_while_its_page_is_open() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.command(Kind::Open(OpenPage::Card(id(2))));
    world.settle();
    world.cancels_the_deletion().unwrap();
    world.report(Report::Devices(Event::Notice(cancelled(2))));
    world.settle();
    let elsewhere = DeletionStands::Cancelled(Cancelled::Elsewhere);
    assert_eq!(world.deletion_stands(), elsewhere);
}

#[test]
fn a_tapped_alert_opens_its_page() {
    let mut world = at_rest(1);
    world.deletion = Some(pending(2));
    world.show(View::Account);
    world.does_on_account(OnAccount::AlertTapped);
    assert_eq!(world.screens.places, [Place::Page(id(2))]);
}

/// The app is started again without a connection to the account.
#[test]
fn it_is_known_after_a_start_and_goes_when_the_account_says_so() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.end_core();
    assert!(world.is_kept());
    world.refuses = Some(ApprovalError::Transport);
    world.open();
    world.run(SECOND);
    assert_eq!(world.deletion_stands(), DeletionStands::Waits);
    assert_eq!(world.badge(), 1);
    world.end_core();
    // Meanwhile somebody has cancelled it, and the notice about that never came.
    world.cancels_the_deletion().unwrap();
    world.refuses = None;
    world.open();
    world.run(SECOND);
    assert_eq!(world.badge(), 0);
    world.end_core();
    assert!(!world.is_kept());
}

/// It has begun while the app was closed. The first that a new process hears from the account is that there's none any more.
#[test]
fn the_end_comes_while_the_app_is_closed() {
    let mut world = at_rest(1);
    world.is_deleted_by_somebody();
    world.end_core();
    world.refuses = Some(ApprovalError::Transport);
    world.open();
    world.run(SECOND);
    assert_eq!(world.deletion_stands(), DeletionStands::Waits);
    world.report(Report::AccountEnded(AccountEnd::AccountDeleted));
    world.run(MINUTE);
    assert_eq!(world.started_over, 1);
    let app = world.screens.app.clone().expect("the first page");
    let why = app.signed_out.map(|its| its.why);
    assert_eq!(why, Some(WhySignedOut::AccountDeleted));
    assert_eq!(world.deletion_shown(), None);
    world.end_core();
    assert!(!world.is_kept(), "it goes with everything else");
}

// Asking for it here

/// What the account's service sees of it, and how it answers.
#[derive(Default)]
pub struct Deleting {
    /// The proofs of the requests that have arrived, in their order.
    pub asked: Vec<String>,
    proofs: u32,
    /// The person signs in to another account.
    signs_in_elsewhere: bool,
    loses_answers: bool,
    begins_at_once: bool,
    has_apple: bool,
}

impl World {
    pub fn asks_to_delete(&mut self, action: Asks) {
        let event = match action {
            Asks::Send(request) => {
                let text = request.body.expose();
                let is_first = request.route.path().ends_with("start");
                assert!(
                    !is_first || text.contains("account_delete"),
                    "it's for something else"
                );
                match self.serves(&request) {
                    None => Told::NotAnswered(request.number),
                    Some(mut body) => {
                        if body["status"] == "complete" {
                            body = self.gives_a_proof();
                        }
                        let answer = Reply {
                            status: 200,
                            retry_after: None,
                            clock_ahead: None,
                            body: Secret::new(body.to_string()),
                        };
                        Told::Answered(request.number, answer)
                    }
                }
            }
            Asks::Request(call, pass) => {
                self.deleting.asked.push(pass.proof.expose().to_owned());
                let waits = |its: &&DeletionView| its.cancel_reason.is_none();
                if let phone_deletion::Target::Apple(id) = &pass.target
                    && self
                        .deletion
                        .as_ref()
                        .filter(waits)
                        .is_none_or(|view| &view.deletion_id != id)
                {
                    return self.report(Report::Deleting(Told::Requested(
                        call,
                        Err(DeletionError::DeletionNotPending),
                    )));
                }
                if self.deletion.as_ref().filter(waits).is_none() {
                    self.deletion = Some(pending(2));
                }
                let status = match self.deleting.begins_at_once {
                    true => DeletionRequestStatus::Erasing,
                    false => DeletionRequestStatus::Pending,
                };
                let end = match self.deleting.loses_answers {
                    true => Err(DeletionError::Transport),
                    false => Ok(DeletionRequestReply {
                        status,
                        deletion: self.deletion.clone().expect("it was made"),
                        apple_revocation: if self.deleting.has_apple {
                            AppleRevocation::Offered
                        } else {
                            AppleRevocation::None
                        },
                    }),
                };
                Told::Requested(call, end)
            }
            Asks::Look(call, _) => {
                let end = DeletionReadReply {
                    deletion: self.deletion.clone(),
                    apple_revocation: AppleRevocation::None,
                };
                Told::Looked(call, Ok(end))
            }
            other => panic!("{other:?} isn't for a driver"),
        };
        self.report(Report::Deleting(event));
    }

    fn gives_a_proof(&mut self) -> serde_json::Value {
        use base64::Engine as _;
        let library = self.net.library().expect("there is a driver");
        let own = library
            .own_account()
            .expect("it can be read")
            .expect("it has one");
        let account = match self.deleting.signs_in_elsewhere {
            true => "another account".to_owned(),
            false => own,
        };
        let claims = json!({ "account_id": account }).to_string();
        let claims = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(claims);
        self.deleting.proofs += 1;
        json!({
            "status": "complete", "account_jwt": format!("head.{claims}.signature"),
            "attestation": format!("proof-{}", self.deleting.proofs),
        })
    }

    fn deletes(&mut self, input: OnDeleting) {
        self.does_on_account(OnAccount::Delete(input));
    }

    fn asking(&self) -> Option<Page> {
        self.screens.account.as_ref()?.asking.clone()
    }

    fn asking_step(&self) -> Step {
        self.asking().expect("its page is open").step
    }

    /// From the settings to the field for the code from the mail.
    fn wants_a_mail(&mut self) {
        self.show(View::Account);
        self.deletes(OnDeleting::Open);
        assert_eq!(self.asking_step(), Step::Overview);
        self.deletes(OnDeleting::Continue);
        let with = SignInWith::Email(Address::new("somebody@example.test"));
        self.deletes(OnDeleting::SignIn(with));
    }

    fn types_the_code(&mut self) {
        let code = Secret::new(crate::entrance::MAILED);
        self.deletes(OnDeleting::EnterCode(code));
    }

    fn hold(&self) -> HoldId {
        match self.asking_step() {
            Step::Hold { hold, .. } => hold,
            other => panic!("{other:?} has no button"),
        }
    }
}

fn is_a_code(step: &Step) -> bool {
    let page = match step {
        Step::SignIn { page, .. } => page,
        _ => return false,
    };
    matches!(page, AgainPage::EmailCode { .. })
}

#[test]
fn it_is_asked_for_and_cancelled_here() {
    let mut world = at_rest(1);
    let before = world.membership.clone();
    let joining = world.entrance.orders.len();
    world.wants_a_mail();
    assert!(is_a_code(&world.asking_step()));
    world.types_the_code();
    let hold = world.hold();
    world.run(MINUTE);
    assert!(
        world.deleting.asked.is_empty(),
        "nobody has held the button"
    );
    world.deletes(OnDeleting::Held(hold));
    assert_eq!(world.deleting.asked, ["proof-1"]);
    let asked = Step::Asked {
        apple: Apple::Nothing,
    };
    assert_eq!(world.asking_step(), asked);
    // It's a deletion like any other from now on, before any notice about it has come.
    assert_eq!(world.deletion_stands(), DeletionStands::Waits);
    assert_eq!(world.badge(), 1);
    world.report(Report::Devices(Event::Notice(asked_for(2))));
    world.settle();
    assert_eq!(world.badge(), 1);
    world.does_on_account(OnAccount::CancelDeletion(id(2)));
    assert_eq!(world.badge(), 0);
    assert_eq!(world.asking(), None);
    let here = DeletionStands::Cancelled(Cancelled::ByThisPhone);
    assert_eq!(world.deletion_stands(), here);
    // The phone's own sign-in has heard nothing of all this.
    assert_eq!(world.membership, before);
    assert_eq!(world.entrance.orders.len(), joining);
    assert_eq!(world.started_over, 0);
    world.end_core();
    assert_eq!(sealed(world.folder.path()), []);
}

#[test]
fn before_pairing_deletion_can_be_requested_and_cancelled_from_setup() {
    let mut world = World::with_an_empty_phone(1);
    world.joins();
    assert_eq!(world.stage(), Stage::NoComputer);
    world.wants_a_mail();
    world.types_the_code();
    world.deletes(OnDeleting::Held(world.hold()));
    assert_eq!(world.deleting.asked, ["proof-1"]);
    assert_eq!(world.deletion_stands(), DeletionStands::Waits);

    world.show(View::Home);
    world.settle();
    world.does_on_account(OnAccount::CancelDeletion(id(2)));
    assert_eq!(world.cancellings, 1);
    assert_eq!(
        world.deletion_stands(),
        DeletionStands::Cancelled(Cancelled::ByThisPhone)
    );

    world.show(View::Storage);
    world.settle();
    assert_eq!(world.deletion_shown(), None);
    assert_eq!(world.stage(), Stage::NoComputer);
}

/// The row isn't in this version of the app.
#[test]
fn the_settings_dont_offer_it() {
    let mut world = at_rest(1);
    world.show(View::Account);
    world.does_on_account(OnAccount::LookAgain);
    assert!(!world.screens.account.as_ref().unwrap().offers_deletion);
}

#[test]
fn the_cancelled_deletion_ends_the_apple_page_and_clears_the_account_badge() {
    let mut world = at_rest(1);
    world.deleting.has_apple = true;
    world.wants_a_mail();
    world.types_the_code();
    world.deletes(OnDeleting::Held(world.hold()));
    assert_eq!(
        world.asking_step(),
        Step::Asked {
            apple: Apple::Offered
        }
    );
    assert_eq!(world.badge(), 1);
    world.deletes(OnDeleting::SignIn(SignInWith::Apple(RandomBytes::new(
        [7; 32],
    ))));
    let (_, ask) = world.screens.sheets.first().cloned().expect("the browser");
    let phone_core::phone_join::Ask::OpenBrowser { url } = ask else {
        panic!("{ask:?}")
    };
    let handle = url
        .expose()
        .split("state=")
        .nth(1)
        .expect("the sign-in handle");
    let address = format!(
        "https://account.cortexkit.io/v1/login/app-return?login_handle={handle}&code=code-Cc2code-Cc2code-Cc2code-Cc2code-Cc2cod"
    );
    world.command(Kind::Joining(OnJoining::Returned(Secret::new(address))));
    world.run(SECOND);
    let mut cancelled = pending(2);
    cancelled.state = phone_devices::DeletionState::Cancelled;
    cancelled.state_version = "2".to_owned();
    cancelled.cancel_reason = Some("requested".to_owned());
    world.deletion = Some(cancelled);
    world.deletes(OnDeleting::Held(world.hold()));
    assert_eq!(
        world.asking(),
        Some(Page {
            step: Step::Finished,
            line: Some(Line::CancelledMeanwhile)
        })
    );
    assert_eq!(
        world.deletion_stands(),
        DeletionStands::Cancelled(Cancelled::Elsewhere)
    );
    assert_eq!(world.badge(), 0);
    assert!(!world.screens.account.as_ref().unwrap().offers_deletion);
    assert_eq!(world.deleting.asked.len(), 2);
}

#[test]
fn somebody_who_signs_in_to_another_account_deletes_neither() {
    let mut world = at_rest(1);
    world.deleting.signs_in_elsewhere = true;
    world.wants_a_mail();
    world.types_the_code();
    let page = world.asking().unwrap();
    assert_eq!(page.line, Some(Line::OtherAccount));
    assert!(matches!(page.step, Step::SignIn { .. }));
    assert!(world.deleting.asked.is_empty());
    world.run(MINUTE);
    assert!(world.membership.signed_in);
    assert_eq!(world.started_over, 0);
}

/// The proof is in memory only. The person signs in once more, and nothing was asked for.
#[test]
fn an_end_of_the_app_before_the_hold_asks_for_nothing() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.types_the_code();
    let hold = world.hold();
    world.end_core();
    let kept = sealed(world.folder.path());
    assert_eq!(kept, [], "nothing of it is on the storage");
    world.open();
    world.run(SECOND);
    assert_eq!(world.asking(), None);
    world.deletes(OnDeleting::Held(hold));
    world.run(MINUTE);
    assert!(world.deleting.asked.is_empty());
    assert_eq!(world.deletion_shown(), None);
}

/// The person reads their mail, and Android closes the app meanwhile.
#[test]
fn the_sign_in_goes_on_in_a_new_process() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.end_core();
    let its = ("account".to_owned(), "deletion-sign-in".to_owned());
    assert_eq!(sealed(world.folder.path()), [its]);
    world.open();
    world.run(SECOND);
    assert!(is_a_code(&world.asking_step()));
    world.types_the_code();
    world.deletes(OnDeleting::Held(world.hold()));
    assert_eq!(world.deleting.asked.len(), 1);
}

/// The browser brings the person back to a new process, before anything is open there.
#[test]
fn the_return_from_the_browser_finds_the_right_sign_in() {
    let mut world = at_rest(1);
    world.show(View::Account);
    world.deletes(OnDeleting::Open);
    world.deletes(OnDeleting::Continue);
    let github = SignInWith::GitHub(RandomBytes::new([7; 32]));
    world.deletes(OnDeleting::SignIn(github));
    let (_, ask) = world.screens.sheets.first().cloned().expect("the browser");
    let phone_core::phone_join::Ask::OpenBrowser { url } = ask else {
        panic!("{ask:?}");
    };
    let handle = url.expose().split("state=").nth(1).expect("it's there");
    let address = format!(
        "https://account.cortexkit.io/v1/login/app-return?login_handle={handle}&code=code-Cc2code-Cc2code-Cc2code-Cc2code-Cc2cod"
    );
    world.end_core();
    world.screens.sheets.clear();
    world.open();
    world.command(Kind::Joining(OnJoining::Returned(Secret::new(address))));
    world.run(SECOND);
    let Step::Hold { way, what, .. } = world.asking_step() else {
        panic!("{:?}", world.asking_step());
    };
    assert_eq!((way, what), (Way::GitHub, For::Deletion));
    assert!(world.membership.signed_in);
}

#[test]
fn leaving_the_page_forgets_it() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.show(View::Home);
    world.settle();
    assert_eq!(world.asking(), None);
    world.end_core();
    assert_eq!(sealed(world.folder.path()), []);
}

#[test]
fn a_lost_answer_is_never_told_as_a_failure() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.types_the_code();
    world.deleting.loses_answers = true;
    world.deletes(OnDeleting::Held(world.hold()));
    world.run(MINUTE);
    // Once more with the same proof, and then a look.
    assert_eq!(world.deleting.asked, ["proof-1", "proof-1"]);
    assert!(matches!(world.asking_step(), Step::Asked { .. }));
    assert_eq!(world.deletion_stands(), DeletionStands::Waits);
}

/// An account that has never had a device is gone at once.
#[test]
fn a_deletion_that_begins_at_once_signs_the_phone_out() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.types_the_code();
    world.deleting.begins_at_once = true;
    world.deletes(OnDeleting::Held(world.hold()));
    world.run(MINUTE);
    assert_eq!(world.started_over, 1);
    let app = world.screens.app.clone().expect("the first page");
    let why = app.signed_out.map(|its| its.why);
    assert_eq!(why, Some(WhySignedOut::AccountDeleted));
    assert_eq!(world.asking(), None);
}

/// Somebody else asks for it while the button is on the screen here.
#[test]
fn a_deletion_from_elsewhere_closes_the_button() {
    let mut world = at_rest(1);
    world.wants_a_mail();
    world.types_the_code();
    let hold = world.hold();
    world.is_deleted_by_somebody();
    assert_eq!(world.asking(), None);
    world.deletes(OnDeleting::Held(hold));
    assert!(world.deleting.asked.is_empty());
}

#[test]
fn no_secret_of_it_is_in_a_debug_text() {
    let code = Secret::new("a secret");
    let text = format!(
        "{:?}",
        Kind::Account(OnAccount::Delete(OnDeleting::EnterCode(code)))
    );
    assert!(!text.contains("a secret"), "{text}");
}
