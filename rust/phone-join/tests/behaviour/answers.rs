//! Every recorded answer of the account service that a phone can get: the step before, the answer, the step after.

use std::collections::{BTreeMap, BTreeSet};

use phone_join::{
    Action, AndroidAnswer, Answer, Ask, Event, Page, Request, Route, Secret, SignInWith, Trouble,
    Way,
};
use serde::Deserialize;

use crate::support::{
    BROWSER_CODE, CHALLENGE, CONTEXT, HANDLE, ID_TOKEN, MAILED, NONCE, Phone, VERIFIER, apple,
    asked, at_the_address, email, github, joins, sent, token, trouble_with_the_code, under_way,
    ways,
};

#[test]
fn an_expired_code_does_not_blame_the_clock_after_it_was_corrected() {
    use crate::support::{MINUTE, SECOND, answer, complete, mail_sent};
    use phone_join::{Again, CodeRead, PairingEnd, PhoneClock};

    let mut phone = Phone::new();
    let request = phone.begins(email());
    let mut with_date = answer(200, &mail_sent());
    with_date.clock_ahead = Some(-5 * MINUTE);
    phone.does(Event::Answered(request.number, with_date));
    let request = phone.enters(MAILED);
    let join = joins(&phone.answers(&request, 200, &complete()));
    phone.does(Event::Joined(join));

    phone.passes(SECOND);
    phone.now.real -= 5 * MINUTE;
    let look = phone.scans();
    phone.does(Event::CodeRead(look, CodeRead::Expired));
    assert_eq!(
        phone.page(),
        Page::PairingEnded {
            name: None,
            why: PairingEnd::ExpiredBeforeWords {
                clock: PhoneClock::NotKnown
            },
            again: Again::NewCode,
        },
        "the expired-code page still tells the person to fix a clock they already corrected"
    );
}

#[derive(Deserialize)]
struct Sample {
    name: String,
    request: Asked,
    status: u16,
    headers: BTreeMap<String, String>,
    body: String,
}

#[derive(Deserialize)]
struct Asked {
    method: String,
    path: String,
    body: Option<String>,
}

fn samples() -> Vec<Sample> {
    let read = |json| serde_json::from_str::<Vec<Sample>>(json).expect("recorded samples");
    let mut samples = read(include_str!("../../fixtures/replies.json"));
    samples.extend(read(include_str!("../../fixtures/phone-replies.json")));
    samples
}

impl Sample {
    /// Whether this app can ever get this answer.
    fn is_for_this_phone(&self) -> bool {
        let path = self.request.path.split('?').next().unwrap_or_default();
        // The browser gets the answer when GitHub or Apple returns. The phone only gets the address to which that one
        // redirects.
        let is_a_return = match path {
            "/v1/login/github/app/callback" => self.status == 302,
            "/v1/login/apple/callback" => self.status == 303,
            _ => false,
        };
        let is_posted = self.request.method == "POST" && ROUTES.contains(&path);
        // The app only signs in, so it never says what for. That leaves out signing in to delete the account, and to join two
        // accounts, which begins in a terminal.
        let says_what_for = |body: &str| body.contains("\"intent\"");
        let is_for_more = self.name.contains("deletion") || self.name.contains(" link");
        (is_a_return || is_posted)
            && !is_for_more
            && !self.request.body.as_deref().is_some_and(says_what_for)
    }

    /// The samples have placeholders where the real texts were.
    fn fill(&self, text: &str) -> String {
        let code = if self.name.starts_with("GitHub") || self.name.starts_with("Apple") {
            BROWSER_CODE
        } else {
            MAILED
        };
        text.replace("<login_handle>", HANDLE)
            .replace("<unknown_login_handle>", HANDLE)
            .replace("<account_jwt>", &token())
            .replace("<signin_context>", CONTEXT)
            .replace("<nonce>", NONCE)
            .replace("<id_token>", ID_TOKEN)
            .replace("<code_verifier>", VERIFIER)
            .replace("079nc5FDNF809aI3OtS_VFdMrV_UEBploRWjSkP1ibQ", CHALLENGE)
            .replace("zjPHfi6TPhOP1dihJ1qCWanLbVhsAysTTx-sCdYFebk", CHALLENGE)
            .replace("<email_code>", MAILED)
            .replace("<wrong_code>", MAILED)
            .replace("<code>", code)
    }

    fn answer(&self) -> Answer {
        Answer {
            status: self.status,
            retry_after: self.headers.get("retry-after").cloned(),
            clock_ahead: None,
            body: Secret::new(self.fill(&self.body)),
        }
    }
}

const ROUTES: [&str; 8] = [
    "/v1/login/email/start",
    "/v1/login/verify",
    "/v1/login/passkey/start",
    "/v1/login/passkey/callback",
    "/v1/login/github/app/start",
    "/v1/login/google/native/start",
    "/v1/login/google/native/complete",
    "/v1/login/apple/app/start",
];

/// The step before.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Before {
    /// The way was chosen, and its first request is with the service.
    Chosen(Way),
    /// The code from the mail is with the service.
    MailedCode,
    /// What Android's sheet gave is with the service.
    SheetDone(Way),
    /// The browser shows the page of GitHub or of Apple.
    InBrowser(Way),
    /// The last code of a way without a page of its own is with the service.
    LastCode(Way),
}

/// The step after.
#[derive(Clone, Debug)]
enum After {
    /// The page with the ways, and why.
    Ways(Option<Trouble>),
    /// The same with the address still in its field.
    Address(Trouble),
    /// The page with the code, and why if it was there before.
    Code(Option<Trouble>),
    /// Android is asked for this way.
    Android(Way),
    /// The last code goes to the service.
    LastCodeSent(Way),
    /// The phone joins the account.
    Joins,
}

/// Whether the recorded request is the one that this app sends. If not, the service was shown a mistake on purpose.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sent {
    Same,
    Other,
}

use After as A;
use Before as B;
use Sent::{Other, Same};
use Trouble as T;
use Way::{Apple, Email, GitHub, Google, Passkey};

const LIMITED: Trouble = T::TooManyRequests { minutes: 15 };

#[rustfmt::skip]
const TABLE: &[(&str, Before, Sent, After)] = &[
    // The mail and its code.
    ("email-start", B::Chosen(Email), Same, A::Code(None)),
    ("email-address-rate-limited", B::Chosen(Email), Same, A::Address(LIMITED)),
    ("email-ip-rate-limited", B::Chosen(Email), Same, A::Address(LIMITED)),
    ("email-invalid-address", B::Chosen(Email), Other, A::Address(T::DidntWork)),
    ("verify-wrong-code", B::MailedCode, Same, A::Code(Some(T::WrongCode))),
    ("verify-complete", B::MailedCode, Same, A::Joins),
    ("verify-too-many-attempts", B::MailedCode, Same, A::Address(T::TooManyTries)),
    ("verify-expired-handle", B::MailedCode, Same, A::Address(T::Expired)),
    ("verify-ip-rate-limited", B::MailedCode, Same, A::Code(Some(LIMITED))),
    ("verify-missing-code", B::MailedCode, Other, A::Code(Some(T::DidntWork))),
    // Google.
    ("off /v1/login/google/native/start", B::Chosen(Google), Same, A::Ways(Some(T::WayNotThere(Google)))),
    ("rate limit /v1/login/google/native/start", B::Chosen(Google), Same, A::Ways(Some(LIMITED))),
    ("Google start before audience refusal", B::Chosen(Google), Same, A::Android(Google)),
    ("Google start before nonce refusal", B::Chosen(Google), Same, A::Android(Google)),
    ("Google start before issuer refusal", B::Chosen(Google), Same, A::Android(Google)),
    ("Google start before expiry refusal", B::Chosen(Google), Same, A::Android(Google)),
    ("Google native start", B::Chosen(Google), Same, A::Android(Google)),
    ("Google start without verified address", B::Chosen(Google), Same, A::Android(Google)),
    ("Google expiring start", B::Chosen(Google), Same, A::Android(Google)),
    ("off /v1/login/google/native/complete", B::SheetDone(Google), Other, A::Ways(Some(T::WayNotThere(Google)))),
    ("rate limit /v1/login/google/native/complete", B::SheetDone(Google), Other, A::Ways(Some(LIMITED))),
    ("Google malformed complete", B::SheetDone(Google), Other, A::Ways(Some(T::DidntWork))),
    ("Google wrong audience", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google wrong nonce", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google wrong issuer", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google wrong expiry", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google phone sign-in", B::SheetDone(Google), Same, A::Joins),
    ("Google phone sign-in without a verified address", B::SheetDone(Google), Same, A::Joins),
    ("Google consumed handle", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google expired handle", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token without azp", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token without azp", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token with the browser client as azp", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token with the browser client as azp", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token with the iPhone client as azp", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token with the iPhone client as azp", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token of the iPhone client with the Android client as azp", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token of the iPhone client with the Android client as azp", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token with the Android client as audience", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token with the Android client as audience", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token from another issuer", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token from another issuer", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token after its expiry", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token after its expiry", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token while the Android client is not configured", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token while the Android client is not configured", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before a token of the iPhone client while only Android is configured", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token of the iPhone client while only Android is configured", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google start before an Android token with another nonce", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android token with another nonce", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    ("Google Android start", B::Chosen(Google), Same, A::Android(Google)),
    ("Google Android sign-in", B::SheetDone(Google), Same, A::Joins),
    ("Google Android consumed handle", B::SheetDone(Google), Same, A::Ways(Some(T::DidntWork))),
    // GitHub.
    ("off /v1/login/github/app/start", B::Chosen(GitHub), Other, A::Ways(Some(T::WayNotThere(GitHub)))),
    ("rate limit /v1/login/github/app/start", B::Chosen(GitHub), Other, A::Ways(Some(LIMITED))),
    ("GitHub requires S256 challenge", B::Chosen(GitHub), Other, A::Ways(Some(T::DidntWork))),
    ("GitHub start before cancellation", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub expiring start", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub start before missing upstream code", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub start before failed exchange", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub phone start", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub start with expiring return code", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub start before verifier attempts are exhausted", B::Chosen(GitHub), Same, A::Android(GitHub)),
    ("GitHub cancelled return", B::InBrowser(GitHub), Other, A::Ways(None)),
    ("GitHub unknown handle return", B::InBrowser(GitHub), Other, A::Ways(Some(T::Expired))),
    ("GitHub expired handle return", B::InBrowser(GitHub), Other, A::Ways(Some(T::Expired))),
    ("GitHub callback missing code", B::InBrowser(GitHub), Other, A::Ways(Some(T::DidntWork))),
    ("GitHub refused return", B::InBrowser(GitHub), Other, A::Ways(Some(T::DidntWork))),
    ("GitHub success return", B::InBrowser(GitHub), Other, A::LastCodeSent(GitHub)),
    ("GitHub consumed callback", B::InBrowser(GitHub), Other, A::Ways(Some(T::Expired))),
    ("GitHub expiring code return", B::InBrowser(GitHub), Other, A::LastCodeSent(GitHub)),
    ("GitHub return before verifier attempts are exhausted", B::InBrowser(GitHub), Other, A::LastCodeSent(GitHub)),
    ("GitHub missing verifier", B::LastCode(GitHub), Other, A::Ways(Some(T::DidntWork))),
    ("GitHub wrong verifier", B::LastCode(GitHub), Same, A::Ways(Some(T::DidntWork))),
    ("GitHub verifier outside RFC 7636 grammar", B::LastCode(GitHub), Same, A::Ways(Some(T::DidntWork))),
    ("GitHub phone sign-in", B::LastCode(GitHub), Same, A::Joins),
    ("GitHub consumed code", B::LastCode(GitHub), Same, A::Ways(Some(T::Expired))),
    ("GitHub expired code", B::LastCode(GitHub), Same, A::Ways(Some(T::Expired))),
    ("GitHub fifth failed attempt", B::LastCode(GitHub), Same, A::Ways(Some(T::TooManyTries))),
    ("GitHub exhausted code", B::LastCode(GitHub), Same, A::Ways(Some(T::Expired))),
    // Apple.
    ("off /v1/login/apple/app/start", B::Chosen(Apple), Other, A::Ways(Some(T::WayNotThere(Apple)))),
    ("rate limit /v1/login/apple/app/start", B::Chosen(Apple), Other, A::Ways(Some(LIMITED))),
    ("Apple app requires S256 challenge", B::Chosen(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before cancellation", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app cancelled return", B::InBrowser(Apple), Other, A::Ways(None)),
    ("Apple app unknown handle return", B::InBrowser(Apple), Other, A::Ways(Some(T::Expired))),
    ("Apple app expiring start", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app expired handle return", B::InBrowser(Apple), Other, A::Ways(Some(T::Expired))),
    ("Apple app start before another Apple error", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for another Apple error", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before no identity token", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for no identity token", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before a token for the iPhone app", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for a token for the iPhone app", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before a token with another nonce", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for a token with another nonce", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before a token from another issuer", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for a token from another issuer", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start before an expired token", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app refused return for an expired token", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app start", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app return while switched off", B::InBrowser(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app success return", B::InBrowser(Apple), Other, A::LastCodeSent(Apple)),
    ("Apple app consumed callback", B::InBrowser(Apple), Other, A::Ways(Some(T::Expired))),
    ("Apple app missing verifier", B::LastCode(Apple), Other, A::Ways(Some(T::DidntWork))),
    ("Apple app wrong verifier", B::LastCode(Apple), Same, A::Ways(Some(T::DidntWork))),
    ("Apple app sign-in", B::LastCode(Apple), Same, A::Joins),
    ("Apple app consumed code", B::LastCode(Apple), Same, A::Ways(Some(T::Expired))),
    ("Apple app start with expiring return code", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app expiring code return", B::InBrowser(Apple), Other, A::LastCodeSent(Apple)),
    ("Apple app expired code", B::LastCode(Apple), Same, A::Ways(Some(T::Expired))),
    ("Apple app start without an address in the token", B::Chosen(Apple), Same, A::Android(Apple)),
    ("Apple app return with an address only in the unsigned user field", B::InBrowser(Apple), Other, A::LastCodeSent(Apple)),
    ("Apple app sign-in without an address", B::LastCode(Apple), Same, A::Joins),
    ("Apple app return with a terminal's handle", B::InBrowser(Apple), Other, A::Ways(Some(T::Expired))),
    // A passkey.
    ("Passkey start without an app origin configured", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey start before unlisted origin refusal", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey phone start", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey app origin not configured", B::SheetDone(Passkey), Same, A::Ways(Some(T::NoSuchPasskey))),
    ("Passkey app origin not listed", B::SheetDone(Passkey), Same, A::Ways(Some(T::NoSuchPasskey))),
    ("Passkey phone callback", B::SheetDone(Passkey), Same, A::LastCodeSent(Passkey)),
    ("Passkey start before a callback without an Accept header", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey phone callback without an Accept header", B::SheetDone(Passkey), Same, A::LastCodeSent(Passkey)),
    ("Passkey consumed ceremony", B::SheetDone(Passkey), Same, A::Ways(Some(T::DidntWork))),
    ("Unexpected verifier on a passkey code", B::LastCode(Passkey), Other, A::Ways(Some(T::DidntWork))),
    ("Passkey phone sign-in", B::LastCode(Passkey), Same, A::Joins),
    ("Passkey consumed code", B::LastCode(Passkey), Same, A::Ways(Some(T::Expired))),
    ("Passkey start before an Android origin switched off", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey Android origin switched off", B::SheetDone(Passkey), Same, A::Ways(Some(T::NoSuchPasskey))),
    ("Passkey start before an Android origin switched on without its apps", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey Android origin switched on without its apps", B::SheetDone(Passkey), Same, A::Ways(Some(T::NoSuchPasskey))),
    ("Passkey start before an unlisted Android origin", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey Android origin not listed", B::SheetDone(Passkey), Same, A::Ways(Some(T::NoSuchPasskey))),
    ("Passkey Android start", B::Chosen(Passkey), Same, A::Android(Passkey)),
    ("Passkey Android callback", B::SheetDone(Passkey), Same, A::LastCodeSent(Passkey)),
    ("Passkey Android sign-in", B::LastCode(Passkey), Same, A::Joins),
];

/// Brings a phone to the step before. The request is the one that the service answers next.
fn bring(before: Before, sample: &Sample) -> (Phone, Option<Request>) {
    let mut phone = Phone::new();
    let request = match before {
        B::Chosen(Email) => Some(phone.begins(email())),
        B::Chosen(Passkey) => Some(phone.begins(SignInWith::Passkey)),
        B::Chosen(GitHub) => Some(phone.begins(github())),
        B::Chosen(Google) => Some(phone.begins(SignInWith::Google)),
        B::Chosen(Apple) => Some(phone.begins(apple())),
        B::MailedCode => {
            phone.has_mail();
            Some(phone.enters(MAILED))
        }
        B::SheetDone(way) => Some(sheet_done(&mut phone, way, sample)),
        B::InBrowser(way) => {
            phone.is_in_the_browser(way);
            None
        }
        B::LastCode(Passkey) => {
            let request = sheet_done(&mut phone, Passkey, sample);
            let body =
                format!(r#"{{"status":"code_ready","login_handle":"{HANDLE}","code":"{MAILED}"}}"#);
            Some(sent(&phone.answers(&request, 200, &body)))
        }
        B::LastCode(way) => {
            phone.is_in_the_browser(way);
            let query = format!("login_handle={HANDLE}&code={BROWSER_CODE}");
            Some(sent(&phone.returns_with(&query)))
        }
    };
    (phone, request)
}

fn sheet_done(phone: &mut Phone, way: Way, sample: &Sample) -> Request {
    let (ask, answer) = if way == Google {
        (
            phone.is_at_google(),
            AndroidAnswer::Google(Secret::new(ID_TOKEN)),
        )
    } else {
        // What Android gives goes into the request unchanged, so the recorded request says what it was.
        let recorded = sample.request.body.as_deref().unwrap_or_default();
        let response = recorded
            .split_once(r#""response":"#)
            .map_or("{}", |(_, response)| response.trim_end_matches('}'));
        let open = response.matches('{').count();
        let response = format!(
            "{response}{}",
            "}".repeat(open - response.matches('}').count())
        );
        (
            phone.is_at_the_passkey(),
            AndroidAnswer::Passkey(Secret::new(response)),
        )
    };
    sent(&phone.does(Event::Android(ask, answer)))
}

#[test]
fn each_recorded_answer_leads_to_its_step() {
    let samples = samples();
    for (name, before, is_same, after) in TABLE {
        let sample = samples
            .iter()
            .find(|sample| sample.name == *name)
            .unwrap_or_else(|| panic!("there is no sample {name}"));
        let (mut phone, request) = bring(*before, sample);
        let actions = match &request {
            Some(request) => {
                assert_eq!(request.route.path(), sample.request.path, "{name}");
                if *is_same == Same {
                    let recorded = sample.request.body.as_deref().map(|body| sample.fill(body));
                    assert_eq!(Some(request.body.expose()), recorded.as_deref(), "{name}");
                }
                phone.does(Event::Answered(request.number, sample.answer()))
            }
            None => {
                let address = sample.fill(&sample.headers["location"]);
                phone.does(Event::Returned(Secret::new(address)))
            }
        };
        let page = phone.page();
        match after {
            A::Ways(trouble) => assert_eq!(page, ways(trouble.clone()), "{name}"),
            A::Address(trouble) => {
                assert_eq!(page, at_the_address(Some(trouble.clone())), "{name}")
            }
            A::Code(trouble) => assert_eq!(trouble_with_the_code(&page), *trouble, "{name}"),
            A::Android(way) => {
                assert_eq!(page, under_way(*way), "{name}");
                is_asked_for(*way, &asked(&actions).1, sample);
                continue;
            }
            A::LastCodeSent(way) => {
                assert_eq!(page, under_way(*way), "{name}");
                assert_eq!(sent(&actions).route, Route::Verify, "{name}");
                continue;
            }
            A::Joins => {
                assert_eq!(page, Page::Joining { trouble: None }, "{name}");
                joins(&actions);
                continue;
            }
        }
        assert_eq!(actions, [], "{name}");
    }
}

/// Android gets what the service wrote, letter by letter.
fn is_asked_for(way: Way, ask: &Ask, sample: &Sample) {
    let (said, by) = match (way, ask) {
        (Passkey, Ask::Passkey { options }) => (options, "options"),
        (Google, Ask::Google { nonce }) => (nonce, "nonce"),
        (GitHub | Apple, Ask::OpenBrowser { url }) => (url, "authorize_url"),
        (way, ask) => panic!("{way:?} asks for {ask:?}"),
    };
    let body = sample.fill(&sample.body);
    let quote = if way == Passkey { "" } else { "\"" };
    let expected = format!("\"{by}\":{quote}{}{quote}", said.expose());
    assert!(body.contains(&expected), "{expected} isn't in {body}");
}

#[test]
fn no_recorded_answer_is_missing_in_the_table() {
    let recorded: BTreeSet<_> = samples()
        .into_iter()
        .filter(Sample::is_for_this_phone)
        .map(|sample| sample.name)
        .collect();
    let in_table: BTreeSet<_> = TABLE.iter().map(|row| row.0.to_owned()).collect();
    assert_eq!(in_table.len(), TABLE.len(), "a line is there twice");
    assert_eq!(recorded, in_table);
}

/// What was never recorded, because the service doesn't do it on purpose, or because it's no answer of the service.
#[test]
fn anything_else_leads_somewhere_too() {
    let unanswered = || Some(T::NoConnection);
    let didnt_work = || Some(T::DidntWork);
    for (status, body, trouble) in [
        (200, "", unanswered()),
        (200, "<html>Sign in to this network</html>", unanswered()),
        (200, "[]", unanswered()),
        (200, "{}", unanswered()),
        (200, r#"{"login_handle":7}"#, unanswered()),
        (200, r#"{"login_handle":"x"}"#, unanswered()),
        (200, r#"{"login_handle":"","nonce":"x"}"#, unanswered()),
        (302, "", unanswered()),
        (502, r#"{"error":"provider_error"}"#, unanswered()),
        (503, "", unanswered()),
        (200, r#"{"status":"complete"}"#, didnt_work()),
        (200, r#"{"status":"Something new"}"#, didnt_work()),
        (500, r#"{"status":"expired"}"#, Some(T::Expired)),
        (
            403,
            r#"{"error":"enrollment_method_unsupported"}"#,
            didnt_work(),
        ),
        (200, r#"{"error":"Something new"}"#, didnt_work()),
        (404, "", Some(T::WayNotThere(Google))),
        (426, r#"{"error":"client_too_old"}"#, Some(T::AppTooOld)),
        // The code alone decides.
        (426, r#"{"status":"complete"}"#, Some(T::AppTooOld)),
        (429, "", Some(LIMITED)),
        (200, r#"{"status":"rate_limited"}"#, Some(LIMITED)),
    ] {
        let mut phone = Phone::new();
        let request = phone.begins(SignInWith::Google);
        assert_eq!(phone.answers(&request, status, body), []);
        assert_eq!(phone.page(), ways(trouble), "{status} {body}");
    }
}

#[test]
fn the_wait_after_too_many_requests_is_told_in_whole_minutes() {
    for (header, minutes) in [
        (None, 15),
        (Some("900"), 15),
        (Some("901"), 16),
        (Some(" 60 "), 1),
        (Some("1"), 1),
        (Some("0"), 1),
        (Some("Wed, 23 Dec 2026 10:00:00 GMT"), 15),
        (Some("99999999999999999999999"), 15),
        (Some("18446744073709551615"), 24 * 60),
    ] {
        let mut phone = Phone::new();
        let request = phone.begins(SignInWith::Passkey);
        let mut answer = crate::support::answer(429, "");
        answer.retry_after = header.map(str::to_owned);
        let actions: Vec<Action> = phone.does(Event::Answered(request.number, answer));
        assert_eq!(actions, []);
        let trouble = T::TooManyRequests { minutes };
        assert_eq!(phone.page(), ways(Some(trouble)), "{header:?}");
    }
}
