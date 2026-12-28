//! From what is known to what the screen shows, and only what is another thing than before.

mod bar;
mod build;
mod refusals;
mod rows;

pub use refusals::{RefusedAt, UnknownRefusal, unknown_refusals};
pub use rows::*;

use crate::{makeup::Makeup, sharing::SignSheet};

/// What the screen has.
#[derive(Debug, Default)]
pub(crate) struct Shown {
    summary: Option<Summary>,
    frame: Option<Frame>,
    page: Option<Page>,
    tool: Option<Option<ToolPage>>,
    bar: Option<Bar>,
    sheet: Option<SignSheet>,
}

impl Shown {
    /// The page has just been opened, and the screen has nothing of it.
    pub fn forget(&mut self) {
        *self = Self {
            summary: self.summary,
            ..Self::default()
        };
    }

    /// Brings it to how things are now, and says what the screen has to change for that.
    pub fn follow(&mut self, now: &Makeup) -> Vec<Update> {
        let mut updates = Vec::new();
        let summary = now.summary();
        if summary.is_some() && summary != self.summary {
            self.summary = summary;
            updates.extend(summary.map(Update::Summary));
        }
        if !now.is_open {
            return updates;
        }
        let frame = now.frame();
        if self.frame.as_ref() != Some(&frame) {
            updates.push(Update::Frame(frame.clone()));
            self.frame = Some(frame);
        }
        let page = now.page();
        match &self.page {
            Some(before) if have_the_same_rows(before, &page) => {
                let lines = before.lines.iter().zip(&page.lines);
                let other = lines.filter(|(before, line)| before != line);
                let other: Vec<Line> = other.map(|(_, line)| line.clone()).collect();
                if !other.is_empty() {
                    updates.push(Update::Rows(other));
                }
            }
            _ => updates.push(Update::Page(page.clone())),
        }
        self.page = Some(page);
        match &now.tool {
            Some(tag) => {
                let tool = now.tool_page(tag);
                if self.tool.as_ref() != Some(&tool) {
                    updates.push(Update::Tool(tool.clone()));
                    self.tool = Some(tool);
                }
            }
            None => self.tool = None,
        }
        let bar = now.bar();
        if self.bar.as_ref() != Some(&bar) {
            updates.push(Update::Bar(bar.clone()));
            self.bar = Some(bar);
        }
        let sheet = now.sheet();
        if self.sheet.as_ref() != sheet {
            self.sheet = sheet.cloned();
            updates.push(Update::Sheet(self.sheet.clone()));
        }
        updates
    }
}

fn have_the_same_rows(one: &Page, other: &Page) -> bool {
    let keys = |page: &'_ Page| {
        page.lines
            .iter()
            .map(|line| line.key.clone())
            .collect::<Vec<_>>()
    };
    one.tab == other.tab && one.lines.len() == other.lines.len() && keys(one) == keys(other)
}
