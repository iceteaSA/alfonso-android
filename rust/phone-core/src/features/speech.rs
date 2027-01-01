//! A feature names its live fields. Only it can put words into the state Android snapshots.

use phone_feature::{Event, PageNumber, Said, SpokenField};

use super::{Does, Features};
use crate::fields::OpenField;
use crate::voicing::Place;

fn place(feature: &str, field: &SpokenField) -> Place {
    Place::Feature {
        feature: feature.into(),
        form: field.form.clone(),
        name: field.name.clone(),
    }
}

impl Features {
    pub(super) fn dictates(&mut self, at: usize, number: PageNumber, fields: Vec<SpokenField>) {
        let page = self.all[at].page.as_mut();
        if let Some(page) = page.filter(|page| page.number == number && !page.is_over) {
            let same_field = |left: &SpokenField, right: &SpokenField| {
                left.form == right.form && left.name == right.name
            };
            let removed = std::mem::replace(&mut page.speech, fields);
            let removed = removed
                .into_iter()
                .filter(|old| !page.speech.iter().any(|new| same_field(old, new)))
                .collect();
            self.drops_speech(at, removed);
        }
    }

    pub(super) fn drops_speech(&mut self, at: usize, fields: Vec<SpokenField>) {
        if !fields.is_empty() {
            let feature = self.all[at].its.name;
            self.does.push(Does::DropSpeech(
                fields.iter().map(|field| place(feature, field)).collect(),
            ));
        }
    }

    pub(crate) fn speech_fields(&self) -> impl Iterator<Item = OpenField> + '_ {
        let on_top = self.on_top;
        self.all.iter().flat_map(move |one| {
            one.page.iter().flat_map(move |page| {
                page.speech.iter().map(move |field| OpenField {
                    place: place(one.its.name, field),
                    edition: Some(field.edition),
                    fonso: field.speaker.as_ref().map(|(_, fonso)| fonso.clone()),
                    computer: field.speaker.as_ref().map(|(computer, _)| computer.clone()),
                    is_free: on_top == Some(page.number),
                })
            })
        })
    }

    pub(crate) fn forms_are_restored(&self) -> bool {
        self.forms_restored && self.has_begun
    }

    pub(crate) fn said(&mut self, place: &Place, said: Said) -> bool {
        let Place::Feature {
            feature,
            form,
            name,
        } = place
        else {
            return false;
        };
        let Some(at) = self.at(feature) else {
            return false;
        };
        let Some(page) = self.all[at].page.as_ref() else {
            return false;
        };
        if !page
            .speech
            .iter()
            .any(|field| &field.form == form && &field.name == name)
        {
            return false;
        }
        // A press that was queued as the words arrived has to see the transcript before it can hire.
        let event = (at, Event::Said(page.number, name.clone(), said));
        let input = self
            .events
            .iter()
            .position(|(its, event)| *its == at && matches!(event, Event::Input(..)));
        self.events
            .insert(input.unwrap_or(self.events.len()), event);
        true
    }
}
