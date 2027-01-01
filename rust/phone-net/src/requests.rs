//! Requests to the account service, for signing in. What is in them and what an answer means is a matter of `phone-join`.
//!
//! **Each is sent once.** The first arrival uses a code up, so a second one that nobody has asked for would turn a right code into
//! one that is refused. `phone-join` knows when it's worth another try.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use phone_core::{RemovingReport, Report};
use phone_devices::account_removal::DeviceRecordOffer;
use phone_join::{Answer, Event, Millis, ProxyTrouble, Request, Secret};
use reqwest::header::{
    ACCEPT, CONTENT_TYPE, DATE, HeaderMap, HeaderName, HeaderValue, RETRY_AFTER, USER_AGENT,
};
use reqwest::{Client, Method, RequestBuilder, Response, Url, redirect};
use tokio::sync::watch;
use tokio_util::bytes::Bytes;
use zeroize::Zeroizing;

use crate::computer::{Shared, lock};
use crate::proxy::{self, IsKnown};
use crate::record::{JoiningLine, Line};

/// After this time there is no answer. `phone-join` waits as long.
const PATIENCE: Duration = Duration::from_secs(30);
/// No answer of the service is nearly as long.
const LONGEST: usize = 64 * 1024;
/// The header with a proof that the person has signed in just now, for one purpose.
const PROOF: HeaderName = HeaderName::from_static("ck-step-up");

/// The way to the service.
pub(crate) struct Requests {
    /// `None` when the address isn't one, or not a safe one. Then no request is ever answered.
    base: Option<Url>,
    /// Made with the first request. Most runs of the app have none.
    client: OnceLock<Option<Client>>,
    report_client: OnceLock<Option<Client>>,
    /// Until then a request ends as it does without a network, and nothing goes out.
    is_proxy_known: IsKnown,
    agent: Mutex<HeaderValue>,
    reading_offers: Mutex<Option<OfferRead>>,
}

type OfferAnswer = Option<Option<DeviceOffers>>;

#[derive(Clone, Copy)]
pub(crate) struct DeviceOffers {
    pub removal: DeviceRecordOffer,
    /// Only a request that advertised adding can establish its offer for that roster revision.
    pub addition: Option<(u64, bool)>,
}

fn read_features<'a>(
    lines: impl IntoIterator<Item = &'a str>,
    adding: Option<u64>,
) -> DeviceOffers {
    let mut offers = DeviceOffers {
        removal: DeviceRecordOffer::Withdrawn,
        addition: adding.map(|revision| (revision, false)),
    };
    for word in lines
        .into_iter()
        .flat_map(|line| line.split(','))
        .map(str::trim_ascii)
    {
        match word {
            "removals-other" => offers.removal = DeviceRecordOffer::Advertised,
            "add-computer" => offers.addition = adding.map(|revision| (revision, true)),
            _ => {}
        }
    }
    offers
}

#[cfg(test)]
#[test]
fn adding_and_removing_offers_are_distinct_items_of_one_list() {
    let both = read_features(
        ["unknown, removals-other", "\tadd-computer, future-feature "],
        Some(5),
    );
    assert_eq!(both.removal, DeviceRecordOffer::Advertised);
    assert_eq!(both.addition, Some((5, true)));
    let neither = read_features(
        ["removals-other add-computer, add-computer-extra, ADD-COMPUTER"],
        Some(5),
    );
    assert_eq!(neither.removal, DeviceRecordOffer::Withdrawn);
    assert_eq!(neither.addition, Some((5, false)));
    assert_eq!(read_features(["add-computer"], None).addition, None);
}

#[cfg(test)]
#[tokio::test]
async fn device_record_advertises_adding_only_for_an_eligible_roster() {
    use crate::adding::roster_of;
    use crate::fakes::{FakeHost, HostSays};
    use phone_core::{AddingRoster, can_add_computers_by_code};

    let host = FakeHost::start(&tokio::runtime::Handle::current());
    let address = host.address("/v1/device/record");
    let requests = Requests::for_loopback(&address);
    let address: Url = address.parse().unwrap();
    let phone = ["added-vouch-v1".to_owned()];
    let old = ["fed-serve".to_owned()];
    let new = ["fed-serve".to_owned(), "added-vouch-v1".to_owned()];
    type Case<'a> = (&'a str, bool, Option<&'a [&'a [String]]>, bool);
    let cases: [Case<'_>; 8] = [
        ("empty", true, Some(&[]), true),
        ("old", true, Some(&[&old]), false),
        ("new", true, Some(&[&new]), true),
        ("mixed", true, Some(&[&old, &new]), true),
        ("phone only", true, Some(&[&phone]), true),
        (
            "phone cannot vouch for a computer",
            true,
            Some(&[&phone, &old]),
            false,
        ),
        ("unknown", true, None, false),
        ("switched off", false, Some(&[&new]), false),
    ];
    for (name, enabled, rows, expected) in cases {
        let roster = rows.map_or(AddingRoster::Unknown, |rows| {
            roster_of(rows.iter().copied())
        });
        let revision = can_add_computers_by_code(enabled, roster).then_some(4);
        host.next(HostSays::Answers(
            200,
            "CK-Account-Features: add-computer\r\n",
            Vec::new(),
        ));
        let offer = requests
            .read_device_offers(address.clone(), "fixture-token", revision)
            .await
            .unwrap();
        let arrived = host.arrived();
        let last = arrived.last().unwrap();
        assert_eq!(last.first, "GET /v1/device/record HTTP/1.1", "{name}");
        let features = last
            .headers
            .iter()
            .filter(|(key, _)| key == "ck-device-features")
            .map(|(_, value)| value.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            features,
            if expected {
                vec!["add-computer"]
            } else {
                vec![]
            },
            "{name}"
        );
        assert_eq!(offer.addition, expected.then_some((4, true)), "{name}");
    }
}

struct OfferRead {
    account: String,
    bearer: Zeroizing<String>,
    adding: Option<u64>,
    reply: watch::Receiver<OfferAnswer>,
}

impl Shared {
    /// Two readers of the same credential share a request only while it is under way.
    pub(crate) async fn device_offers(
        self: &Arc<Self>,
        account: &str,
        address: Url,
        bearer: Secret,
    ) -> Option<DeviceOffers> {
        let adding = self.adding.advertisement(Some(account));
        let mut reply = {
            let mut active = lock(&self.requests.reading_offers);
            if let Some(active) = active.as_ref().filter(|read| {
                read.account == account
                    && read.bearer.as_str() == bearer.expose()
                    && read.adding == adding
            }) {
                active.reply.clone()
            } else {
                let (send, reply) = watch::channel(None);
                *active = Some(OfferRead {
                    account: account.to_owned(),
                    bearer: Zeroizing::new(bearer.expose().to_owned()),
                    adding,
                    reply: reply.clone(),
                });
                let pending = reply.clone();
                let shared = self.clone();
                let account = account.to_owned();
                self.tasks.spawn(async move {
                    let offers = shared
                        .requests
                        .read_device_offers(address, bearer.expose(), adding)
                        .await;
                    {
                        let mut active = lock(&shared.requests.reading_offers);
                        if active
                            .as_ref()
                            .is_some_and(|read| read.reply.same_channel(&pending))
                        {
                            *active = None;
                        }
                    }
                    send.send_replace(Some(offers));
                    if let Some(offers) = offers {
                        if let Some((revision, offered)) = offers.addition {
                            crate::adding::Adding::observed_offer(
                                &shared, &account, revision, offered,
                            );
                        }
                        shared
                            .outlet
                            .tell(Report::Removing(RemovingReport::OfferObserved(
                                phone_devices::Private(account),
                                offers.removal,
                            )));
                    }
                });
                reply
            }
        };
        reply
            .wait_for(Option::is_some)
            .await
            .ok()
            .and_then(|seen| (*seen).flatten())
    }
}

pub(crate) enum CallMode<'a> {
    WithProof(Option<&'a Secret>),
    /// There is nothing to read in the body. The permission can expire while the request is being prepared.
    ContentReport(&'a (dyn Fn() -> bool + Sync)),
}

#[derive(Debug)]
pub(crate) struct CallAnswer {
    pub status: u16,
    pub retry_after: Option<Secret>,
    /// How far the service's clock is ahead of the phone's.
    pub clock_ahead: Option<Millis>,
    pub body: Secret,
}

pub(crate) enum AddCallError {
    NotSent,
    NoAnswer,
    InvalidReply,
}

impl Requests {
    /// Reads only the feature header. Nothing needs the record itself.
    async fn read_device_offers(
        &self,
        address: Url,
        token: &str,
        adding: Option<u64>,
    ) -> Option<DeviceOffers> {
        if token.is_empty() || proxy::unusable_for(&address) {
            return None;
        }
        let mut request = self
            .account_request(self.client_for(true)?, Method::GET, address)
            .bearer_auth(token);
        if adding.is_some() {
            request = request.header("ck-device-features", "add-computer");
        }
        let response = request.send().await.ok()?;
        if response.status() != 200 {
            return None;
        }
        let features = response.headers().get_all("ck-account-features");
        // A list can be split across header lines. No line is retained or recorded.
        Some(read_features(
            features.iter().filter_map(|line| line.to_str().ok()),
            adding,
        ))
    }

    pub fn new(address: &str) -> Self {
        let base = Url::parse(address).ok();
        Self {
            base: base.filter(is_safe),
            client: OnceLock::new(),
            report_client: OnceLock::new(),
            is_proxy_known: proxy::is_known,
            agent: Mutex::new(user_agent(None)),
            reading_offers: Mutex::default(),
        }
    }

    #[cfg(test)]
    pub(crate) fn for_loopback(address: &str) -> Self {
        let mut requests = Self::new(address);
        assert!(requests.base.as_ref().is_some_and(is_this_computer));
        requests.is_proxy_known = || true;
        requests
    }

    pub(crate) fn app_version(&self, version: Option<&str>) {
        *lock(&self.agent) = user_agent(version);
    }

    fn account_request(&self, client: &Client, method: Method, address: Url) -> RequestBuilder {
        let to_account = self
            .base
            .as_ref()
            .is_some_and(|base| base.origin() == address.origin());
        let request = client.request(method, address);
        if to_account {
            request.header(USER_AGENT, lock(&self.agent).clone())
        } else {
            request
        }
    }

    /// `None` when nothing may be sent now.
    fn client(&self) -> Option<&Client> {
        self.client_for(false)
    }

    fn client_for(&self, report: bool) -> Option<&Client> {
        if !(self.is_proxy_known)() {
            return None;
        }
        let make = || {
            let builder = proxy::over_it(Client::builder())
                .timeout(PATIENCE)
                // Another address could be anybody's.
                .redirect(redirect::Policy::none())
                // Each request makes a connection of its own. Between a mail and its code, minutes pass, and one that is open
                // since then may be dead without anybody having noticed: then the code is sent into nothing.
                .pool_max_idle_per_host(0);
            // Reqwest can retry certain protocol errors by default. A content report must have only one attempt.
            let builder = if report {
                builder.retry(reqwest::retry::never())
            } else {
                builder
            };
            builder.build().ok()
        };
        let client = if report {
            &self.report_client
        } else {
            &self.client
        };
        client.get_or_init(make).as_ref()
    }

    /// Sends something with the phone's own token to another address, once. Returns the HTTP code and the text of the answer, or `None`
    /// when there is none.
    pub async fn call(
        &self,
        method: &Method,
        address: Url,
        token: &str,
        body: Vec<u8>,
    ) -> Option<(u16, Secret)> {
        let answer = self
            .call_with(method, address, token, CallMode::WithProof(None), body)
            .await?;
        Some((answer.status, answer.body))
    }

    /// The same with a fresh proof that it's the person, if there is one, and with the whole answer.
    pub async fn call_with(
        &self,
        method: &Method,
        address: Url,
        token: &str,
        mode: CallMode<'_>,
        body: Vec<u8>,
    ) -> Option<CallAnswer> {
        let report = matches!(mode, CallMode::ContentReport(_));
        if report && proxy::unusable_for(&address) {
            return None;
        }
        let mut request = self
            .account_request(self.client_for(report)?, method.clone(), address)
            .bearer_auth(token)
            .header(CONTENT_TYPE, "application/json")
            .header(ACCEPT, "application/json");
        request = if report {
            request.body(Bytes::from_owner(WipedBytes(Zeroizing::new(body))))
        } else {
            request.body(body)
        };
        if let CallMode::WithProof(Some(proof)) = mode {
            let mut value = HeaderValue::from_str(proof.expose()).ok()?;
            // Nobody who writes the headers down gets to see it.
            value.set_sensitive(true);
            request = request.header(PROOF, value);
        }
        if let CallMode::ContentReport(may_send) = mode
            && !may_send()
        {
            return None;
        }
        let response = request.send().await.ok()?;
        let retry_after = if report && response.headers().get_all(RETRY_AFTER).iter().count() > 1 {
            None
        } else {
            text(response.headers(), RETRY_AFTER).map(Secret::new)
        };
        Some(CallAnswer {
            clock_ahead: None,
            status: response.status().as_u16(),
            retry_after,
            body: if report {
                Secret::new("")
            } else {
                read(response).await?
            },
        })
    }

    pub(crate) async fn call_add(
        &self,
        method: Method,
        address: Url,
        token: &Secret,
        body: &[u8],
        limit: usize,
    ) -> Result<CallAnswer, AddCallError> {
        if token.expose().is_empty() || proxy::unusable_for(&address) {
            return Err(AddCallError::NotSent);
        }
        // A caller decides when to repeat a mutation. The HTTP client must not repeat it first.
        let client = self.client_for(true).ok_or(AddCallError::NotSent)?;
        let is_poll =
            method == Method::GET && address.query_pairs().any(|(key, _)| key == "wait_s");
        let mut request = self
            .account_request(client, method, address)
            .bearer_auth(token.expose())
            .header(ACCEPT, "application/json");
        if !body.is_empty() {
            request = request
                .header(CONTENT_TYPE, "application/json")
                .body(Bytes::from_owner(WipedBytes(Zeroizing::new(body.to_vec()))));
        }
        if is_poll {
            request = request.timeout(Duration::from_secs(35));
        }
        let request = request.build().map_err(|_| AddCallError::NotSent)?;
        let response = client.execute(request).await.map_err(|error| {
            if error.is_connect() {
                AddCallError::NotSent
            } else {
                AddCallError::NoAnswer
            }
        })?;
        let clock_ahead = clock_ahead(response.headers(), SystemTime::now());
        let status = response.status().as_u16();
        let mut headers = response.headers().get_all(RETRY_AFTER).into_iter();
        let retry_after = headers.next().and_then(|value| value.to_str().ok());
        let retry_after = retry_after
            .filter(|_| headers.next().is_none())
            .map(Secret::new);
        let body = read_bounded(response, limit).await?;
        Ok(CallAnswer {
            status,
            retry_after,
            clock_ahead,
            body,
        })
    }

    /// The address of this path at the service where the person signs in.
    pub fn address(&self, path: &str) -> Option<Url> {
        self.base.as_ref()?.join(path).ok()
    }

    /// The answer, or `None` when there is none, when it's too long, or when it's no text.
    async fn ask(&self, request: &Request) -> Result<Option<Answer>, ProxyTrouble> {
        self.ask_at(request.route, &request.body).await
    }

    async fn ask_at(
        &self,
        route: phone_join::Route,
        body: &Secret,
    ) -> Result<Option<Answer>, ProxyTrouble> {
        let (Some(client), Some(address)) = (self.client(), self.address(route.path())) else {
            return Ok(None);
        };
        if proxy::unusable_for(&address) {
            return Err(proxy::trouble_for(
                cortexkit_fed_client::control::Fault::Other,
            ));
        }
        let body = Bytes::from_owner(Wiped(body.clone()));
        let response = self
            .account_request(client, Method::POST, address)
            .header(CONTENT_TYPE, "application/json")
            .header(ACCEPT, "application/json")
            .body(body)
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                return proxy::fault_of(&error)
                    .map_or(Ok(None), |fault| Err(proxy::trouble_for(fault)));
            }
        };
        // At once: the body may take its time, and the service has looked at its clock before that.
        let clock_ahead = clock_ahead(response.headers(), SystemTime::now());
        let status = response.status().as_u16();
        let retry_after = text(response.headers(), RETRY_AFTER).map(str::to_owned);
        Ok(read(response).await.map(|body| Answer {
            status,
            retry_after,
            clock_ahead,
            body,
        }))
    }
}

fn user_agent(version: Option<&str>) -> HeaderValue {
    let version = version.filter(|version| {
        !version.is_empty()
            && version
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    });
    version
        .and_then(|version| HeaderValue::from_str(&format!("Alfonso-Android/{version}")).ok())
        .unwrap_or_else(|| HeaderValue::from_static("Alfonso-Android"))
}

/// Whether something secret may be sent there.
pub(crate) fn is_safe(address: &Url) -> bool {
    address.scheme() == "https" || is_this_computer(address)
}

/// Plain HTTP is for the tests, whose service is on the same computer.
fn is_this_computer(address: &Url) -> bool {
    address.scheme() == "http" && matches!(address.host_str(), Some("127.0.0.1" | "[::1]"))
}

/// Lends the text to the client and wipes it afterwards.
struct Wiped(Secret);

struct WipedBytes(Zeroizing<Vec<u8>>);

impl AsRef<[u8]> for WipedBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8]> for Wiped {
    fn as_ref(&self) -> &[u8] {
        self.0.expose().as_bytes()
    }
}

/// Sends a request. Its answer, or that there is none, is told once.
pub(crate) fn begin(shared: &Arc<Shared>, request: Request) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let number = request.number;
        its.outlet
            .tell(Report::Joining(match its.sends_sign_in(&request).await {
                Ok(Some(answer)) => Event::Answered(number, answer),
                Ok(None) => Event::NotAnswered(number),
                Err(why) => Event::BlockedByProxy(number, why),
            }));
    });
}

impl Shared {
    /// Sends a request of a sign-in, whichever one it is, and notes that.
    pub async fn sends(&self, request: &Request) -> Option<Answer> {
        self.sends_sign_in(request).await.ok().flatten()
    }

    async fn sends_sign_in(&self, request: &Request) -> Result<Option<Answer>, ProxyTrouble> {
        let answer = self.requests.ask(request).await;
        let status = answer
            .as_ref()
            .ok()
            .and_then(Option::as_ref)
            .map(|answer| answer.status);
        let line = JoiningLine::Asked(request.route.path(), status);
        self.note(Line::Joining(line));
        answer
    }
}

async fn read(mut response: Response) -> Option<Secret> {
    // Its whole length at once, so that no copy is left behind by growing.
    let mut body = Zeroizing::new(Vec::with_capacity(LONGEST));
    while let Some(part) = response.chunk().await.ok()? {
        if part.len() > LONGEST - body.len() {
            return None;
        }
        body.extend_from_slice(&part);
    }
    // The bytes are moved and not copied. Those of a text that is none are lost here, and hold nothing that counts.
    String::from_utf8(std::mem::take(&mut *body))
        .ok()
        .map(Secret::new)
}

async fn read_bounded(mut response: Response, limit: usize) -> Result<Secret, AddCallError> {
    let length = response
        .content_length()
        .and_then(|size| usize::try_from(size).ok());
    if length.is_some_and(|size| size > limit) {
        return Err(AddCallError::InvalidReply);
    }
    let mut body = Zeroizing::new(Vec::with_capacity(length.unwrap_or(limit)));
    while let Some(part) = response.chunk().await.map_err(|_| AddCallError::NoAnswer)? {
        if part.len() > limit - body.len() {
            return Err(AddCallError::InvalidReply);
        }
        body.extend_from_slice(&part);
    }
    match String::from_utf8(std::mem::take(&mut *body)) {
        Ok(text) => Ok(Secret::new(text)),
        Err(error) => {
            let _bytes = Zeroizing::new(error.into_bytes());
            Err(AddCallError::InvalidReply)
        }
    }
}

fn text(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}

/// How far the service's clock is ahead of the phone's. It says whole seconds, which is more than enough here.
fn clock_ahead(headers: &HeaderMap, now: SystemTime) -> Option<Millis> {
    let there = moment(text(headers, DATE)?)?;
    let here = now.duration_since(UNIX_EPOCH).ok()?.as_millis();
    Some(there.saturating_sub(Millis::try_from(here).ok()?))
}

/// The time of day in Unix milliseconds from the only form that a server may send, for example `Sun, 06 Nov 1994 08:49:37 GMT`
/// (RFC 9110, section 5.6.7).
fn moment(date: &str) -> Option<Millis> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (_, date) = date.split_once(", ")?;
    let parts: Vec<&str> = date.strip_suffix(" GMT")?.split([' ', ':']).collect();
    let [day, month, year, hour, minute, second] = parts[..] else {
        return None;
    };
    let number = |text: &str, most: i64| {
        let is_one = text.bytes().all(|letter| letter.is_ascii_digit());
        let number = is_one.then(|| text.parse::<i64>().ok())??;
        (number <= most).then_some(number)
    };
    let month = MONTHS.iter().position(|name| *name == month)? as i64;
    let (day, year) = (number(day, 31)?, number(year, 9999)?);
    // A leap second counts as 60.
    let (hour, minute, second) = (number(hour, 23)?, number(minute, 59)?, number(second, 60)?);
    // The days since 1970, counted in years that begin in March, so that the leap day is the last one of a year.
    let (year, month) = if month < 2 {
        (year - 1, month + 10)
    } else {
        (year, month - 2)
    };
    let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 1;
    let days = days - 719_468;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_servers_date_is_read() {
        for (date, seconds) in [
            ("Thu, 01 Jan 1970 00:00:00 GMT", 0),
            ("Sun, 06 Nov 1994 08:49:37 GMT", 784_111_777),
            ("Tue, 29 Feb 2000 23:59:59 GMT", 951_868_799),
            ("Wed, 01 Mar 2000 00:00:00 GMT", 951_868_800),
            ("Wed, 23 Dec 2026 10:00:00 GMT", 1_798_020_000),
        ] {
            assert_eq!(moment(date), Some(seconds * 1_000), "{date}");
        }
        for date in [
            "",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "Sun Nov  6 08:49:37 1994",
            "Sun, 06 Nov 1994 08:49:37",
            "Sun, 06 Nov 1994 25:49:37 GMT",
            "Sun, 06 Nov 1994 08:49:37 1 GMT",
            "Sun, 06 Now 1994 08:49:37 GMT",
            "Sun, -6 Nov 1994 08:49:37 GMT",
        ] {
            assert_eq!(moment(date), None, "{date}");
        }
    }

    /// Only a phone waits for that word, so the test plays one that hasn't said it.
    #[test]
    fn sign_in_does_not_begin_before_the_phone_has_said_which_proxy_there_is() {
        crate::driver::has_a_provider();
        let mut runtime = tokio::runtime::Builder::new_current_thread();
        let runtime = runtime.enable_all().build().expect("a runtime");
        runtime.block_on(async {
            let host = tokio::net::TcpListener::bind("127.0.0.1:0").await;
            let host = host.expect("a port");
            let address = host.local_addr().expect("it has one");
            let mut requests = Requests::new(&format!("http://{address}"));
            let route = phone_join::Route::PasskeyStart;
            let body = Secret::new("{}");
            requests.is_proxy_known = || false;
            assert!(requests.ask_at(route, &body).await.unwrap().is_none());
            let nobody = tokio::time::timeout(Duration::from_millis(50), host.accept());
            assert!(nobody.await.is_err(), "somebody came");
            // With the word it goes. The host hangs up at once.
            requests.is_proxy_known = || true;
            let (answer, came) = tokio::join!(requests.ask_at(route, &body), async {
                host.accept().await.map(|_| ())
            });
            assert!(answer.unwrap().is_none() && came.is_ok());
        });
    }

    #[test]
    fn account_user_agent_names_only_the_app_and_only_to_the_account_origin() {
        crate::driver::has_a_provider();
        let requests = Requests::new("https://account.example.test");
        let client = Client::builder().build().unwrap();
        let sent = |url: &str| {
            requests
                .account_request(&client, Method::POST, Url::parse(url).unwrap())
                .build()
                .unwrap()
                .headers()
                .get(USER_AGENT)
                .cloned()
        };
        let home = "https://account.example.test/v1/sign-in";
        assert_eq!(sent(home).unwrap(), "Alfonso-Android");
        requests.app_version(Some("0.42.1-rc2"));
        assert_eq!(sent(home).unwrap(), "Alfonso-Android/0.42.1-rc2");
        for away in [
            "https://account.example.test:8443/v1",
            "http://account.example.test/v1",
            "https://account.example.test.other/v1",
        ] {
            assert!(sent(away).is_none());
        }
        for invalid in ["", "3.4 (200)", "1.0+build", "1\r\nprivate"] {
            requests.app_version(Some(invalid));
            assert_eq!(sent(home).unwrap(), "Alfonso-Android");
        }
    }

    #[test]
    fn only_a_safe_address_is_asked() {
        let may = |address: &str| Requests::new(address).base.is_some();
        assert!(may("https://account.example.test"));
        assert!(may("http://127.0.0.1:4711"));
        for address in [
            "http://account.example.test",
            "http://127.0.0.1.example.test",
            "http://192.0.2.1",
            "ftp://127.0.0.1",
            "",
        ] {
            assert!(!may(address), "{address}");
        }
    }
}
