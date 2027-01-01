//! A single device-service call, with neither a record nor a retry.

use std::sync::Arc;

use phone_core::{ContentReport, ContentReportOrder, Report, ReportReason, ReportStatus};
use phone_join::Secret;
use reqwest::Method;
use serde::Serialize;

use crate::computer::Shared;
use crate::requests::CallMode;
use crate::routes::service;

const PATH: &str = "/v1/device/report";

pub(crate) fn send(shared: &Arc<Shared>, order: ContentReportOrder) {
    let shared = shared.clone();
    let tasks = shared.tasks.clone();
    tasks.spawn(async move {
        let status = send_once(&shared, &order)
            .await
            .unwrap_or(ReportStatus::Failed);
        shared
            .outlet
            .tell(Report::ContentReported(order.command, status));
    });
}

async fn send_once(shared: &Shared, order: &ContentReportOrder) -> Option<ReportStatus> {
    if !shared.outlet.permits_content_report() || !order.can_dispatch() {
        return None;
    }
    let address = service(&shared.service.control_url, PATH)?;
    let body = body(&order.report, &order.version, &order.build).ok()?;
    // The device token is looked up only once. The driver cannot be reused for a different account.
    let token = shared.token().await.ok()?;
    let may_send = || shared.outlet.permits_content_report() && order.claim_dispatch();
    let answer = shared
        .requests
        .call_with(
            &Method::POST,
            address,
            &token,
            CallMode::ContentReport(&may_send),
            body,
        )
        .await?;
    shared.was_answered(answer.status == 426);
    if answer.status == 401 {
        shared.note_refusal(token);
    }
    Some(status(
        answer.status,
        answer.retry_after.as_ref().map(Secret::expose),
    ))
}

fn status(code: u16, retry_after: Option<&str>) -> ReportStatus {
    match code {
        204 => ReportStatus::Sent,
        429 if retry_after
            .filter(|text| text.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|seconds| seconds.parse::<u64>().ok())
            .is_some_and(|seconds| seconds >= 3600) =>
        {
            ReportStatus::Limited
        }
        429 | 503 => ReportStatus::Later,
        _ => ReportStatus::Failed,
    }
}

#[derive(Serialize)]
struct Body<'a> {
    id: &'a str,
    reason: &'static str,
    words: &'a str,
    note: &'a str,
    model: &'static str,
    app: App<'a>,
}

#[derive(Serialize)]
struct App<'a> {
    version: &'a str,
    build: &'a str,
}

fn body(report: &ContentReport, version: &str, build: &str) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&Body {
        id: &report.id,
        reason: match report.reason {
            ReportReason::Sexual => "sexual",
            ReportReason::Hate => "hate",
            ReportReason::Violence => "violence",
            ReportReason::Illegal => "illegal",
            ReportReason::Deceptive => "deceptive",
            ReportReason::Other => "other",
        },
        words: &report.words,
        note: &report.note,
        model: report_model(),
        app: App { version, build },
    })
}

fn report_model() -> &'static str {
    // The phone has no trustworthy way to identify a public model for the selected words.
    "own model"
}

#[cfg(test)]
mod tests;
