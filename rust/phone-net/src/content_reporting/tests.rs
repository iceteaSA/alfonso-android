use std::time::Duration;

use futures_util::FutureExt as _;
use phone_core::{AccountEnd, Reports};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::outlet::Outlet;
use crate::requests::{CallAnswer, Requests};

const ID: &str = "fedcba9876543210fedcba9876543210";
const WORDS: &str = " quote \"one\"\ntrail\\🦔 ";
const NOTE: &str = "\t私事\r\n";
const TOKEN: &str = "fixture-account-token";

fn report(reason: ReportReason) -> ContentReport {
    ContentReport {
        id: ID.into(),
        reason,
        words: WORDS.into(),
        note: NOTE.into(),
    }
}

#[test]
fn content_report_has_only_selected_fields_and_lowercase_reasons() {
    for (reason, word) in [
        (ReportReason::Sexual, "sexual"),
        (ReportReason::Hate, "hate"),
        (ReportReason::Violence, "violence"),
        (ReportReason::Illegal, "illegal"),
        (ReportReason::Deceptive, "deceptive"),
        (ReportReason::Other, "other"),
    ] {
        let report = report(reason);
        let encoded = body(&report, "7.2+beta", "301").unwrap();
        let value: Value = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(
            value,
            json!({
                "id": ID, "reason": word, "words": WORDS, "note": NOTE,
                "model": "own model", "app": { "version": "7.2+beta", "build": "301" },
            })
        );
        assert_eq!(format!("{report:?}"), "ContentReport(..)");
    }
}

#[test]
fn content_report_status_requires_a_whole_unsigned_retry_delay() {
    for retry in [
        None,
        Some(""),
        Some("0"),
        Some("3599"),
        Some("+3600"),
        Some("3600.0"),
        Some("-3600"),
        Some("3600, 3600"),
        Some("18446744073709551616"),
        Some("Wed, 21 Oct 2015 07:28:00 GMT"),
    ] {
        assert_eq!(status(429, retry), ReportStatus::Later);
    }
    for retry in ["3600", "03600", "3601", "18446744073709551615"] {
        assert_eq!(status(429, Some(retry)), ReportStatus::Limited);
    }
    assert_eq!(status(503, Some("7200")), ReportStatus::Later);
    assert_eq!(status(204, None), ReportStatus::Sent);
    for failure in [200, 201, 202, 205, 307, 400, 401, 403, 426, 500, 502, 504] {
        assert_eq!(status(failure, Some("3600")), ReportStatus::Failed);
    }
}

struct Fixture {
    host: TcpListener,
    base: String,
    requests: Requests,
}

impl Fixture {
    async fn new() -> Self {
        crate::driver::has_a_provider();
        let host = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", host.local_addr().unwrap());
        Self {
            host,
            requests: Requests::for_loopback(&base),
            base,
        }
    }

    async fn request(&self, may_send: &(dyn Fn() -> bool + Sync)) -> Option<CallAnswer> {
        let address = service(&self.base, PATH).unwrap();
        let body = body(&report(ReportReason::Other), "7.2+beta", "301").unwrap();
        self.requests
            .call_with(
                &Method::POST,
                address,
                TOKEN,
                CallMode::ContentReport(may_send),
                body,
            )
            .await
    }

    async fn answer(&self, response: &str) {
        let (mut socket, _) = self.host.accept().await.unwrap();
        let mut bytes = Vec::new();
        let (offset, length) = loop {
            assert!(socket.read_buf(&mut bytes).await.unwrap() > 0);
            if let Some(at) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
                let headers = std::str::from_utf8(&bytes[..at])
                    .unwrap()
                    .to_ascii_lowercase();
                assert!(headers.starts_with("post /v1/device/report http/1.1\r\n"));
                assert!(headers.contains("\r\nauthorization: bearer fixture-account-token"));
                assert!(headers.contains("\r\ncontent-type: application/json"));
                assert!(!headers.contains("ck-step-up:"));
                let length: usize = headers
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length: "))
                    .unwrap()
                    .parse()
                    .unwrap();
                break (at + 4, length);
            }
        };
        while bytes.len() < offset + length {
            assert!(socket.read_buf(&mut bytes).await.unwrap() > 0);
        }
        let received: Value = serde_json::from_slice(&bytes[offset..offset + length]).unwrap();
        assert_eq!(
            received,
            json!({
                "id": ID, "reason": "other", "words": WORDS, "note": NOTE,
                "model": "own model", "app": { "version": "7.2+beta", "build": "301" },
            })
        );
        socket.write_all(response.as_bytes()).await.unwrap();
    }

    fn no_more_requests(&self) {
        assert!(self.host.accept().now_or_never().is_none());
    }
}

#[tokio::test]
async fn content_report_reads_every_recorded_reply_without_retaining_its_text() {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../fixtures/device-report-v1/vectors.json")).unwrap();
    assert_eq!(rows.len(), 18);
    let fixture = Fixture::new().await;
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let reply = &row["reply"];
        let code = reply["status"].as_u64().unwrap();
        let text = reply["body"].as_str().unwrap();
        let mut response = format!("HTTP/1.1 {code} Test\r\nConnection: close\r\n");
        if let Some(after) = reply["retry_after"].as_str() {
            response.push_str(&format!("Retry-After: {after}\r\n"));
        }
        if code != 204 {
            response.push_str(&format!("Content-Length: {}\r\n", text.len()));
        }
        response.push_str("\r\n");
        response.push_str(text);
        let (answer, ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(fixture.request(&|| true), fixture.answer(&response))
        })
        .await
        .unwrap();
        let answer = answer.unwrap();
        assert_eq!(u64::from(answer.status), code, "{name}");
        assert!(answer.body.expose().is_empty(), "{name}");
        let expected = match name {
            "plain" | "emoji-line-break-quotes" | "repeat" => ReportStatus::Sent,
            "daily-limit" => ReportStatus::Limited,
            "store-unavailable" => ReportStatus::Later,
            _ => ReportStatus::Failed,
        };
        assert_eq!(
            status(
                answer.status,
                answer.retry_after.as_ref().map(Secret::expose)
            ),
            expected,
            "{name}"
        );
        fixture.no_more_requests();
    }
}

#[tokio::test]
async fn content_report_uses_one_request_without_redirect_or_retry() {
    let fixture = Fixture::new().await;
    for (line, status) in [
        ("204 No Content\r\n", Some(204)),
        ("204 No Content\r\n", Some(204)), // An explicit call with the same id can get the same acknowledgement.
        (
            "307 Temporary Redirect\r\nLocation: /wrong\r\nContent-Length: 0\r\n",
            Some(307),
        ),
        ("401 Unauthorized\r\nContent-Length: 0\r\n", Some(401)),
        ("426 Upgrade Required\r\nContent-Length: 0\r\n", Some(426)),
        (
            "503 Service Unavailable\r\nContent-Length: 0\r\n",
            Some(503),
        ),
        ("", None), // The service saw the request but disconnected before answering.
    ] {
        let response = if line.is_empty() {
            String::new()
        } else {
            format!("HTTP/1.1 {line}Connection: close\r\n\r\n")
        };
        let (answer, ()) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(fixture.request(&|| true), fixture.answer(&response))
        })
        .await
        .unwrap();
        assert_eq!(answer.map(|answer| answer.status), status);
        fixture.no_more_requests();
    }
}

#[tokio::test]
async fn content_report_drops_the_response_text_and_checks_permission_at_send() {
    let fixture = Fixture::new().await;
    let (reports, _heard) = Reports::heard();
    let outlet = Outlet::new(reports);
    assert!(outlet.permits_content_report());
    outlet.tell(Report::AccountEnded(AccountEnd::DeviceRemoved));
    assert!(
        fixture
            .request(&|| outlet.permits_content_report())
            .await
            .is_none()
    );
    fixture.no_more_requests();
    let response = "HTTP/1.1 429 Too Many Requests\r\nRetry-After: private response\r\nContent-Length: 14\r\n\r\nprivate reply!";
    let (answer, ()) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(fixture.request(&|| true), fixture.answer(response))
    })
    .await
    .unwrap();
    let answer = answer.unwrap();
    assert_eq!(
        status(
            answer.status,
            answer.retry_after.as_ref().map(Secret::expose)
        ),
        ReportStatus::Later
    );
    assert!(answer.body.expose().is_empty());
    assert!(!format!("{answer:?}").contains("private"));
    fixture.no_more_requests();
}
