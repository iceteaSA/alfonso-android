//! What the screen has of the search in a chat.

use std::sync::Arc;

use phone_chat::{Chats, Hit, Search, SearchGap};
use phone_feature::Facts;
use phone_feature::causes::{KnownNames, Quoted};
use phone_wire::services::MAGIC_CONTEXT;
use sentences::Language;

use super::{SearchGapWords, SearchNews};
use crate::pages::PageNumber;

pub(in crate::chatting) struct SearchPage {
    pub number: PageNumber,
    /// The person has gone to a hit, and the chat lies over the search.
    pub at_a_hit: bool,
    /// Something lies over it, and it asks for nothing.
    pub is_covered: bool,
    /// The screen has nothing of it.
    is_new: bool,
    last: Option<Search>,
    language: Option<Language>,
    /// The hits that the screen has. The rules make each hit once, so the same one is the same memory.
    shown: Vec<Arc<Hit>>,
}

impl SearchPage {
    pub fn new(number: PageNumber) -> Self {
        Self {
            number,
            at_a_hit: false,
            is_covered: false,
            is_new: true,
            last: None,
            language: None,
            shown: Vec::new(),
        }
    }

    pub fn starts_over(&mut self) {
        self.is_new = true;
    }

    /// While it's covered nobody looks, and what is new comes when it's shown again.
    pub fn has_news(&self, chats: &Chats, language: Language) -> bool {
        let reword = self.language != Some(language)
            && self
                .last
                .as_ref()
                .is_some_and(|search| search.gap.is_some());
        !self.is_covered && (self.is_new || chats.has_news_of_search() || reword)
    }

    pub fn take(
        &mut self,
        chats: &mut Chats,
        facts: &Facts,
        language: Language,
    ) -> Option<SearchNews> {
        self.last = chats.search().or(self.last.take());
        let Search {
            state,
            hits,
            has_more,
            gap,
        } = self.last.clone()?;
        let same = |(shown, hit): (&Arc<Hit>, &Arc<Hit>)| Arc::ptr_eq(shown, hit);
        let goes_on = !std::mem::take(&mut self.is_new)
            && self.shown.len() <= hits.len()
            && self.shown.iter().zip(&hits).all(same);
        let new = if goes_on { self.shown.len() } else { 0 };
        let news = SearchNews {
            number: self.number,
            is_whole: !goes_on,
            state,
            hits: hits[new..].to_vec(),
            has_more,
            gap: gap
                .as_deref()
                .map(|gap| gap_words(gap, chats, facts, language)),
        };
        self.language = Some(language);
        self.shown = hits;
        Some(news)
    }
}

fn gap_words(gap: &SearchGap, chats: &Chats, facts: &Facts, language: Language) -> SearchGapWords {
    let known = || {
        let reasons = gap.reasons.as_ref()?;
        let computer = facts.computer(chats.drawn_at()?.computer?)?;
        let names = KnownNames::new(facts, &computer.key);
        let mut view = names.view(MAGIC_CONTEXT);
        view.language = language;
        reasons.known_sentence(&view)
    };
    if let Some(sentence) = known() {
        SearchGapWords::Explained(sentence)
    } else if let Some(text) = &gap.message {
        SearchGapWords::Quoted(Quoted {
            text: text.clone(),
            from: None,
        })
    } else {
        SearchGapWords::Unexplained
    }
}
