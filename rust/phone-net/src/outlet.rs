//! The way to the work loop, with an end that is certain.

use std::sync::{Mutex, MutexGuard, PoisonError};

use phone_core::{Report, Reports};

/// Where all reports go through.
///
/// The work loop hears that the driver has died when the last copy of [`Reports`] is gone. The library keeps parts of this
/// crate alive in places that nobody here can see, for example on a thread that waits for the name of a computer. So there
/// is only one copy, in here, and the driver's thread [takes it out](Self::shut) as the last thing it does.
pub(crate) struct Outlet(Mutex<Way>);

struct Way {
    /// The work loop has dropped the driver and must hear nothing any more.
    is_silent: bool,
    content_reports_stopped: bool,
    reports: Option<Reports>,
}

impl Outlet {
    pub fn new(reports: Reports) -> Self {
        Self(Mutex::new(Way {
            is_silent: false,
            content_reports_stopped: false,
            reports: Some(reports),
        }))
    }

    /// Tells the work loop. It never waits: the other side is a list without an end.
    pub fn tell(&self, report: Report) {
        let mut way = self.way();
        if matches!(report, Report::AccountEnded(_)) {
            way.content_reports_stopped = true;
        }
        if let (false, Some(reports)) = (way.is_silent, &way.reports) {
            reports.send(report);
        }
    }

    /// No report comes after this has returned.
    pub fn silence(&self) {
        self.way().is_silent = true;
    }

    pub fn stop_content_reports(&self) {
        self.way().content_reports_stopped = true;
    }

    pub fn permits_content_report(&self) -> bool {
        let way = self.way();
        !way.is_silent && !way.content_reports_stopped
    }

    /// Gives up the only copy of the way.
    pub fn shut(&self) {
        let reports = self.way().reports.take();
        drop(reports);
    }

    fn way(&self) -> MutexGuard<'_, Way> {
        // Nothing in here can panic halfway.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
