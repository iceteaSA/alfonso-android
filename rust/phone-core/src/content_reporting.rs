//! A private order that expires with the foreground visit or account that made it.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use crate::shared::Shared;
use crate::work::Work;
use crate::{Command, CommandId, ContentReport, End, Kind, Order, ReportStatus};

/// A validated report. The driver must check the permit again after looking up its token.
#[derive(Clone, PartialEq)]
pub struct ContentReportOrder {
    /// The command that will get the status, not the identifier sent to the service.
    pub command: CommandId,
    /// The content approved by the person.
    pub report: ContentReport,
    /// The version name reported by the app.
    pub version: String,
    /// The build code reported by the app.
    pub build: String,
    permit: Arc<Permit>,
}

struct Permit {
    core: Weak<Shared>,
    epoch: u64,
    used: AtomicBool,
}

impl PartialEq for Permit {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl fmt::Debug for ContentReportOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ContentReportOrder(..)")
    }
}

impl ContentReportOrder {
    /// Whether preparing to send is still worthwhile. Check again with [`Self::claim_dispatch`] before sending.
    pub fn can_dispatch(&self) -> bool {
        !self.permit.used.load(Ordering::Relaxed)
            && self
                .permit
                .core
                .upgrade()
                .is_some_and(|core| core.permits_content_report(self.permit.epoch))
    }

    /// Only one copy of the order can send it, even if a driver has copied it internally.
    pub fn claim_dispatch(&self) -> bool {
        !self.permit.used.swap(true, Ordering::Relaxed)
            && self
                .permit
                .core
                .upgrade()
                .is_some_and(|core| core.permits_content_report(self.permit.epoch))
    }
}

impl Work {
    /// Do not queue a report for the store, the account, or another foreground visit.
    pub(crate) fn report_content(&mut self, command: Command, epoch: Option<u64>) {
        let Kind::ReportContent(report) = command.kind else {
            return;
        };
        let fail = |this: &Self| this.reply(command.id, End::ContentReported(ReportStatus::Failed));
        if command.again
            || command.seen_revision.is_some()
            || command.computer.is_some()
            || self.is_a_demo()
            || !self.membership.signed_in
            || self.is_leaving()
            || !self.has_driver()
            || !self.can_report_content()
        {
            return fail(self);
        }
        let Some(epoch) = epoch.filter(|epoch| self.shared.permits_content_report(*epoch)) else {
            return fail(self);
        };
        let Some((version, build)) = app_parts(&self.app_version).filter(|_| valid_report(&report))
        else {
            return fail(self);
        };
        self.order(Order::ReportContent(ContentReportOrder {
            command: command.id,
            report,
            version: version.to_owned(),
            build: build.to_owned(),
            permit: Arc::new(Permit {
                core: Arc::downgrade(&self.shared),
                epoch,
                used: AtomicBool::new(false),
            }),
        }));
    }
}

fn valid_report(report: &ContentReport) -> bool {
    report.id.len() == 32
        && report
            .id
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && report.words.chars().take(2001).count() <= 2000
        && !report.words.trim().is_empty()
        && report.note.chars().take(1001).count() <= 1000
}

fn app_parts(app_version: &str) -> Option<(&str, &str)> {
    let (version, build) = app_version.strip_suffix(')')?.split_once(" (")?;
    (valid_app_part(version) && valid_app_part(build)).then_some((version, build))
}

fn valid_app_part(part: &str) -> bool {
    (1..=32).contains(&part.len())
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ReportReason;

    #[test]
    fn content_report_counts_unicode_scalars_and_does_not_trim() {
        let mut report = ContentReport {
            id: "fedcba9876543210fedcba9876543210".into(),
            reason: ReportReason::Deceptive,
            words: format!(" {}", "🦔".repeat(1999)),
            note: "é".repeat(1000),
        };
        assert!(valid_report(&report));
        report.words.push(' ');
        assert!(!valid_report(&report));
        report.words = "\t\u{2003}\n".into();
        assert!(!valid_report(&report));
        report.words.clear();
        assert!(!valid_report(&report));
        report.words = "a".into();
        report.note.push('a');
        assert!(!valid_report(&report));
        report.note.clear();
        assert!(valid_report(&report));
        report.id.make_ascii_uppercase();
        assert!(!valid_report(&report));
        report.id.pop();
        report.id.make_ascii_lowercase();
        assert!(!valid_report(&report));
    }

    #[test]
    fn content_report_version_must_match_the_build_format() {
        let maximum = "0123456789abcdefghijklmnopqr.+_-";
        assert_eq!(maximum.len(), 32);
        assert_eq!(
            app_parts(&format!("{maximum} ({maximum})")),
            Some((maximum, maximum))
        );
        assert_eq!(app_parts("1 (1)"), Some(("1", "1")));
        for invalid in [
            "1", "1(2)", "1 ()", " (2)", "1 (é)", "é (2)", "1 (/)", "1 (2 )", "1 (2)\n",
        ] {
            assert!(app_parts(invalid).is_none(), "{invalid:?}");
        }
        assert!(app_parts(&format!("{maximum}x (1)")).is_none());
        assert!(app_parts(&format!("1 ({maximum}x)")).is_none());
    }
}
