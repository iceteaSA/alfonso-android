//! The account service: where a request goes, what is in it, and what an answer means.
//!
//! The word `status` in an answer decides, and not the HTTP code: a wrong code, for example, comes with 200. Only the
//! known words mean something. Nothing else of an answer is ever shown, logged or handed on, because a text of the
//! service could repeat a token that was sent to it.

use std::borrow::Cow;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::events::{Millis, RequestId};
use crate::limits::{LIMIT, LONGEST_SIGN_IN, LONGEST_WAIT, MINUTE, SECOND, SIGN_IN_LIFE};
use crate::page::{AccountWays, ProxyTrouble, Trouble, Way};
use crate::secret::{Address, RandomBytes, Secret, secret_body};

/// Where the browser returns to. The app claims this address, but any app can open it with anything behind it.
const RETURN_ADDRESS: &str = "https://account.cortexkit.io/v1/login/app-return?";

/// A place of the account service. All of them take a `POST` with JSON, and want `Accept: application/json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Send a code by mail.
    EmailStart,
    /// Exchange a code for the finished sign-in.
    Verify,
    /// Begin with a passkey.
    PasskeyStart,
    /// Give the passkey's answer.
    PasskeyCallback,
    /// Begin at GitHub.
    GitHubStart,
    /// Begin with Google.
    GoogleStart,
    /// Give Google's ID token.
    GoogleComplete,
    /// Begin at Apple.
    AppleStart,
}

impl Route {
    /// The path below the service's address.
    pub fn path(self) -> &'static str {
        match self {
            Self::EmailStart => "/v1/login/email/start",
            Self::Verify => "/v1/login/verify",
            Self::PasskeyStart => "/v1/login/passkey/start",
            Self::PasskeyCallback => "/v1/login/passkey/callback",
            Self::GitHubStart => "/v1/login/github/app/start",
            Self::GoogleStart => "/v1/login/google/native/start",
            Self::GoogleComplete => "/v1/login/google/native/complete",
            Self::AppleStart => "/v1/login/apple/app/start",
        }
    }
}

/// What a sign-in is for. The service writes it into what comes out, and nothing else can be done with that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// The phone joins the account.
    SignIn,
    /// The person asks for the deletion of the account. Besides the token there's a proof, which is good once and for five minutes.
    DeleteAccount,
}

impl Purpose {
    /// The service's word for it. An ordinary sign-in has none.
    fn intent(self) -> Option<&'static str> {
        match self {
            Self::SignIn => None,
            Self::DeleteAccount => Some("account_delete"),
        }
    }
}

/// A request to the account service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// Its number, which the answer has to carry.
    pub number: RequestId,
    /// Where it goes.
    pub route: Route,
    /// Its body, as JSON.
    pub body: Secret,
}

/// An answer of the account service, as it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The HTTP code.
    pub status: u16,
    /// The header `retry-after`, if there is one.
    pub retry_after: Option<String>,
    /// How far the service's clock, from the header `date`, is ahead of the phone's. `None` if it isn't known.
    pub clock_ahead: Option<Millis>,
    /// The body.
    pub body: Secret,
}

/// What an answer means.
#[derive(Debug)]
pub(crate) enum Reply {
    /// The first request of a way was taken.
    Begun(Begun),
    /// The passkey was right. This code finishes the sign-in.
    CodeReady(Secret),
    Complete(Pass),
    Invalid,
    TooManyTries,
    Expired,
    TooManyRequests {
        minutes: u32,
    },
    /// The provider, or the passkey, was refused.
    ProviderRefused,
    NotThere,
    /// The address has an account already, and these ways lead to it. The handle or the code is used up.
    AddressHasAccount(AccountWays),
    /// No mail can ever reach this address.
    Undeliverable,
    AppTooOld,
    DidntWork,
    /// Nothing came that says anything, so it may have worked.
    Unanswered,
    Proxy(ProxyTrouble),
}

/// What the first request of a way brings.
#[derive(Debug)]
pub(crate) struct Begun {
    pub handle: Secret,
    pub life: Millis,
    /// The passkey's options, Google's nonce, or the address of GitHub's or Apple's page. Nothing for a mail.
    pub what: Option<Secret>,
}

/// A finished sign-in. It's never written down.
#[derive(Debug)]
pub(crate) struct Pass {
    pub token: Secret,
    pub account_id: String,
    pub context: Option<Secret>,
    /// The proof for what the sign-in was for. An ordinary one has none.
    pub proof: Option<Secret>,
}

/// A text that is only copied when it has to be.
#[derive(Deserialize)]
struct Text<'a>(#[serde(borrow)] Cow<'a, str>);

impl Text<'_> {
    fn secret(self) -> Option<Secret> {
        (!self.0.is_empty()).then(|| Secret::new(self.0.into_owned()))
    }
}

#[derive(Default, Deserialize)]
struct Wire<'a> {
    #[serde(borrow, default)]
    status: Option<Text<'a>>,
    #[serde(borrow, default)]
    error: Option<Text<'a>>,
    #[serde(borrow, default)]
    login_handle: Option<Text<'a>>,
    #[serde(borrow, default)]
    code: Option<Text<'a>>,
    #[serde(borrow, default)]
    nonce: Option<Text<'a>>,
    #[serde(borrow, default)]
    authorize_url: Option<Text<'a>>,
    #[serde(borrow, default)]
    account_jwt: Option<Text<'a>>,
    #[serde(borrow, default)]
    signin_context: Option<Text<'a>>,
    #[serde(borrow, default)]
    attestation: Option<Text<'a>>,
    #[serde(borrow, default)]
    options: Option<&'a RawValue>,
    #[serde(borrow, default)]
    methods: Option<&'a RawValue>,
    #[serde(default)]
    expires_in: Option<u64>,
}

/// Reads the answer to a request that went to this route.
pub(crate) fn read(route: Route, answer: &Answer) -> Reply {
    if answer.status == 426 {
        // The one case in which the code alone decides, so that every later service can say it, whatever else its answers look like.
        return Reply::AppTooOld;
    }
    // What can't be read is taken as an answer without any word in it.
    let mut wire = serde_json::from_str::<Wire<'_>>(answer.body.expose()).unwrap_or_default();
    if let Some(status) = wire.status.take() {
        return match (status.0.as_ref(), route) {
            ("sent", Route::EmailStart) => begun(route, wire),
            ("code_ready", Route::PasskeyCallback) => code_ready(wire),
            ("complete", Route::Verify | Route::GoogleComplete) => complete(wire),
            ("invalid", _) => Reply::Invalid,
            ("too_many_attempts", _) => Reply::TooManyTries,
            ("expired", _) => Reply::Expired,
            ("rate_limited", _) => too_many(answer),
            _ => Reply::DidntWork,
        };
    }
    let error = wire.error.take();
    match (answer.status, error.as_ref().map(|error| error.0.as_ref())) {
        (429, _) | (_, Some("rate_limited")) => too_many(answer),
        (404, _) => Reply::NotThere,
        (500.., _) => Reply::Unanswered,
        (401, Some("provider_error")) => Reply::ProviderRefused,
        (_, Some("email_undeliverable")) if route == Route::EmailStart => Reply::Undeliverable,
        (_, Some("address_has_account")) if route.finishes() => {
            Reply::AddressHasAccount(account_ways(wire.methods))
        }
        (_, Some(_)) => Reply::DidntWork,
        (200..300, None) if route.begins_without_a_word() => begun(route, wire),
        _ => Reply::Unanswered,
    }
}

/// The ways that the service names. What this app doesn't know is left out, whatever it is: the answer itself is clear without them.
fn account_ways(methods: Option<&RawValue>) -> AccountWays {
    let methods = methods.and_then(|its| serde_json::from_str::<Vec<&RawValue>>(its.get()).ok());
    let mut ways = Vec::new();
    for method in methods.unwrap_or_default() {
        let way = match method.get() {
            r#""github""# => Way::GitHub,
            r#""google""# => Way::Google,
            r#""apple""# => Way::Apple,
            r#""passkey""# => Way::Passkey,
            r#""email""# => Way::Email,
            _ => continue,
        };
        if !ways.contains(&way) {
            ways.push(way);
        }
    }
    AccountWays(ways)
}

impl Route {
    /// These can end a sign-in with an account.
    fn finishes(self) -> bool {
        matches!(self, Self::Verify | Self::GoogleComplete)
    }

    /// These answer without a `status` when all is well.
    fn begins_without_a_word(self) -> bool {
        matches!(
            self,
            Self::PasskeyStart | Self::GitHubStart | Self::GoogleStart | Self::AppleStart
        )
    }
}

fn begun(route: Route, wire: Wire<'_>) -> Reply {
    let what = match route {
        Route::PasskeyStart => wire.options.map(|options| Secret::new(options.get())),
        Route::GoogleStart => wire.nonce.and_then(Text::secret),
        Route::GitHubStart | Route::AppleStart => wire
            .authorize_url
            .and_then(Text::secret)
            .filter(|url| url.expose().starts_with("https://")),
        _ => None,
    };
    let Some(handle) = wire.login_handle.and_then(Text::secret) else {
        return Reply::Unanswered;
    };
    if what.is_none() && route.begins_without_a_word() {
        return Reply::Unanswered;
    }
    let life = wire.expires_in.map_or(SIGN_IN_LIFE, seconds);
    Reply::Begun(Begun {
        handle,
        life: life.clamp(SECOND, LONGEST_SIGN_IN),
        what,
    })
}

fn code_ready(wire: Wire<'_>) -> Reply {
    match wire.code.and_then(Text::secret) {
        Some(code) => Reply::CodeReady(code),
        None => Reply::Unanswered,
    }
}

fn complete(wire: Wire<'_>) -> Reply {
    let token = wire.account_jwt.and_then(Text::secret);
    let Some((token, account_id)) = token.and_then(|token| {
        let account_id = account_of(&token)?;
        Some((token, account_id))
    }) else {
        return Reply::Unanswered;
    };
    Reply::Complete(Pass {
        token,
        account_id,
        context: wire.signin_context.and_then(Text::secret),
        proof: wire.attestation.and_then(Text::secret),
    })
}

/// The account that a token is for.
///
/// The signature isn't checked. The token came straight from the service, and whoever takes it checks it.
fn account_of(token: &Secret) -> Option<String> {
    #[derive(Deserialize)]
    struct Claims {
        account_id: String,
    }
    let claims = token.expose().split('.').nth(1)?;
    let claims = Zeroizing::new(URL_SAFE_NO_PAD.decode(claims).ok()?);
    let claims: Claims = serde_json::from_slice(&claims).ok()?;
    (!claims.account_id.is_empty()).then_some(claims.account_id)
}

fn too_many(answer: &Answer) -> Reply {
    let wait = answer
        .retry_after
        .as_ref()
        .and_then(|wait| wait.trim().parse().ok())
        .map_or(LIMIT, seconds);
    let minutes = (wait + MINUTE - 1) / MINUTE;
    Reply::TooManyRequests {
        minutes: minutes.max(1) as u32,
    }
}

/// So many seconds as a wait. No wait is longer than a day, so nothing that is added to it can overflow.
pub(crate) fn seconds(count: u64) -> Millis {
    Millis::try_from(count).map_or(LONGEST_WAIT, |count| {
        count.saturating_mul(SECOND).min(LONGEST_WAIT)
    })
}

impl Reply {
    /// What to tell the person about an answer that ends a sign-in this way.
    pub fn trouble(&self, way: Way) -> Trouble {
        match self {
            Self::Invalid if way == Way::Email => Trouble::WrongCode,
            Self::TooManyTries => Trouble::TooManyTries,
            Self::Expired => Trouble::Expired,
            Self::TooManyRequests { minutes } => Trouble::TooManyRequests { minutes: *minutes },
            Self::ProviderRefused if way == Way::Passkey => Trouble::NoSuchPasskey,
            Self::NotThere => Trouble::WayNotThere(way),
            // A passkey belongs to an account or to none, so the service never says it there, and a second account couldn't follow.
            Self::AddressHasAccount(ways) if way != Way::Passkey => {
                Trouble::AddressHasAccount(ways.clone())
            }
            Self::Undeliverable => Trouble::NoMailReachesIt,
            Self::AppTooOld => Trouble::AppTooOld,
            Self::Unanswered => Trouble::NoConnection,
            Self::Proxy(why) => Trouble::Proxy(*why),
            // The good ones are here for the case that one comes where it makes no sense.
            Self::Invalid
            | Self::ProviderRefused
            | Self::AddressHasAccount(_)
            | Self::DidntWork
            | Self::Begun(_)
            | Self::CodeReady(_)
            | Self::Complete(_) => Trouble::DidntWork,
        }
    }
}

pub(crate) fn email_start(
    address: &Address,
    purpose: Purpose,
    lang: Option<crate::Language>,
) -> Secret {
    #[derive(Serialize)]
    struct Body<'a> {
        email: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        intent: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        lang: Option<&'a str>,
    }
    secret_body(&Body {
        email: address.as_str(),
        intent: purpose.intent(),
        lang: lang.map(crate::Language::tag),
    })
}

/// The first request for a passkey or Google.
pub(crate) fn start(purpose: Purpose, lang: Option<crate::Language>) -> Secret {
    #[derive(Serialize)]
    struct Body<'a> {
        #[serde(skip_serializing_if = "Option::is_none")]
        intent: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        lang: Option<&'a str>,
    }
    secret_body(&Body {
        intent: purpose.intent(),
        lang: lang.map(crate::Language::tag),
    })
}

/// The first request for GitHub's or Apple's page.
pub(crate) fn browser_start(
    verifier: &Secret,
    purpose: Purpose,
    lang: Option<crate::Language>,
) -> Secret {
    #[derive(Serialize)]
    struct Body<'a> {
        code_challenge: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        intent: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        lang: Option<&'a str>,
    }
    secret_body(&Body {
        code_challenge: &challenge(verifier),
        intent: purpose.intent(),
        lang: lang.map(crate::Language::tag),
    })
}

/// The answer of Android's sheet goes on as it is. `None` if it isn't a JSON object.
pub(crate) fn passkey_callback(handle: &Secret, response: &Secret) -> Option<Secret> {
    #[derive(Serialize)]
    struct Body<'a> {
        login_handle: &'a str,
        response: &'a RawValue,
    }
    let response: &RawValue = serde_json::from_str(response.expose()).ok()?;
    response.get().starts_with('{').then(|| {
        secret_body(&Body {
            login_handle: handle.expose(),
            response,
        })
    })
}

/// `second_account`: the person has said that it may open another account although their address has one. It stands in the request only
/// then.
pub(crate) fn google_complete(handle: &Secret, id_token: &Secret, second_account: bool) -> Secret {
    #[derive(Serialize)]
    struct Body<'a> {
        login_handle: &'a str,
        id_token: &'a str,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        second_account: bool,
    }
    secret_body(&Body {
        login_handle: handle.expose(),
        id_token: id_token.expose(),
        second_account,
    })
}

/// The verifier belongs to a sign-in in the browser, and only there: with any other code the service refuses it. `second_account` is as in
/// [`google_complete`].
pub(crate) fn verify(
    handle: &Secret,
    code: &Secret,
    verifier: Option<&Secret>,
    second_account: bool,
) -> Secret {
    #[derive(Serialize)]
    struct Body<'a> {
        login_handle: &'a str,
        code: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        code_verifier: Option<&'a str>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        second_account: bool,
    }
    secret_body(&Body {
        login_handle: handle.expose(),
        code: code.expose(),
        code_verifier: verifier.map(Secret::expose),
        second_account,
    })
}

/// The secret that stays on the phone while the person is in the browser (RFC 7636, 43 letters).
///
/// The service only gets its hash first. So nobody who sees the code come back can finish the sign-in with it.
pub(crate) fn verifier(random: &RandomBytes) -> Secret {
    Secret::new(URL_SAFE_NO_PAD.encode(random.expose()))
}

/// The SHA-256 hash of the verifier in base64url. RFC 7636 calls this form `S256`.
fn challenge(verifier: &Secret) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.expose()))
}

/// What the browser brought back.
#[derive(Debug, PartialEq)]
pub(crate) enum Returned {
    Code(Secret),
    Cancelled,
    Expired,
    DidntWork,
}

/// Reads an address that somebody opened for the sign-in with this handle.
///
/// Any app can do that, so everything that the service never makes is `None`, as if it had never come: another address,
/// a foreign handle or none, a name twice, a code together with an error, or neither of them. The values need no
/// decoding, because the service's own are letters, digits, `-` and `_`.
pub(crate) fn returned(address: &Secret, open: &Secret) -> Option<Returned> {
    let (handle, returned) = read_return(address)?;
    (handle == *open).then_some(returned)
}

/// The same for whoever has no open sign-in to compare it with: the handle that the address names, and what it brings.
pub(crate) fn read_return(address: &Secret) -> Option<(Secret, Returned)> {
    let query = address.expose().strip_prefix(RETURN_ADDRESS)?;
    let query = query.split('#').next()?;
    let (mut handle, mut code, mut error) = (None, None, None);
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let place = match name {
            "login_handle" => &mut handle,
            "code" => &mut code,
            "error" => &mut error,
            _ => continue,
        };
        if place.replace(value).is_some() {
            return None;
        }
    }
    let handle = handle.filter(|handle| !handle.is_empty())?;
    let returned = match (code, error) {
        (Some(code), None) if !code.is_empty() => Returned::Code(Secret::new(code)),
        (None, Some("cancelled")) => Returned::Cancelled,
        (None, Some("expired")) => Returned::Expired,
        (None, Some(_)) => Returned::DidntWork,
        _ => return None,
    };
    Some((Secret::new(handle), returned))
}

/// The eight digits of a code from a mail, or `None` if it can't be one.
pub(crate) fn digits(typed: &Secret) -> Option<Secret> {
    // Its whole length at once, so that no copy is left behind by growing.
    let mut code = String::with_capacity(typed.expose().len());
    code.extend(
        typed
            .expose()
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-'),
    );
    let code = Secret::new(code);
    let is_one = code.expose().len() == 8 && code.expose().bytes().all(|c| c.is_ascii_digit());
    is_one.then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of RFC 7636, appendix B.
    #[test]
    fn the_verifier_and_its_challenge_have_the_form_of_the_standard() {
        let random = RandomBytes::new([
            116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212,
            37, 77, 105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
        ]);
        let verifier = verifier(&random);
        assert_eq!(
            verifier.expose(),
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"
        );
        assert_eq!(
            browser_start(&verifier, Purpose::SignIn, None).expose(),
            r#"{"code_challenge":"E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"}"#
        );
    }
}
