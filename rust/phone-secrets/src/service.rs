//! The key that an automation waits for. The vault says which service it is, where somebody gets the key, and which fields
//! there are. The rest of the way is that of every sealed value.

use std::{fmt, sync::Arc};

use phone_merge::ComputerKey;
use phone_permissions::readable;
use serde::Deserialize;
use serde_json::{json, value::RawValue};

use crate::{
    deposit::Contents,
    limits,
    orders::Params,
    rows::{About, Field, FieldName, SealedField, ServicePage, SheetId},
    saving::Under,
    seal::Looked,
    secrets::{For, Heard, Open, Secrets, Sheet},
    why::Why,
};

#[derive(Debug)]
pub(crate) struct ServiceSheet {
    provider: String,
    connect_ref: String,
    /// `None` until the vault has answered.
    about: Option<Described>,
    trouble: Option<Why>,
    looked: Vec<Looked>,
    /// Why the last saving came to nothing.
    pub why: Option<Why>,
    /// The sign-in id the vault gave back after saving the key.
    pub saved: Option<SavedSignIn>,
}

pub(crate) struct SavedSignIn(pub Option<String>);

impl fmt::Debug for SavedSignIn {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("SavedSignIn(..)")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Described {
    about: About,
    fields: Vec<Part>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    name: FieldName,
    label: Option<Arc<str>>,
    is_a_file: bool,
    is_plain: bool,
}

impl ServiceSheet {
    pub fn looks(&mut self, part: &FieldName, looked: Looked) {
        let fields = self.about.iter().flat_map(|about| &about.fields);
        for (field, its) in fields.zip(&mut self.looked) {
            if field.name == *part {
                *its = looked;
            }
        }
        self.why = None;
    }

    pub fn is_wiped(&mut self) {
        self.looked.fill(Looked::default());
    }

    /// `None` while a field is missing or wrong.
    pub fn contents(&self) -> Option<Contents> {
        let about = self.about.as_ref()?;
        let is_good = |looked: &Looked| looked.length > 0 && looked.trouble.is_none();
        (self.saved.is_none() && self.looked.iter().all(is_good)).then(|| Contents::Service {
            provider: self.provider.clone(),
            connect_ref: Some(self.connect_ref.clone()),
            label: None,
            fields: about.fields.iter().map(|part| part.name.clone()).collect(),
        })
    }
}

impl Secrets {
    /// Opens the sheet for the key that an automation on this computer waits for. `None` if the computer isn't paired, or if
    /// one of the two words can't be one of the vault's.
    pub fn open_service(
        &mut self,
        computer: &ComputerKey,
        provider: &str,
        connect_ref: &str,
    ) -> Option<SheetId> {
        let is_provider = (1..=64).contains(&provider.len())
            && (provider.bytes())
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b));
        let is_ref = (1..=128).contains(&connect_ref.len())
            && (connect_ref.bytes()).all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b));
        if self.lane(computer).is_none() || !is_provider || !is_ref {
            return None;
        }
        let sheet = ServiceSheet {
            provider: provider.to_owned(),
            connect_ref: connect_ref.to_owned(),
            about: None,
            trouble: None,
            looked: Vec::new(),
            why: None,
            saved: None,
        };
        let id = self.opens(computer.clone(), Sheet::Service(Box::new(sheet)));
        self.ask_about(id);
        Some(id)
    }

    /// Asks the vault once more what the service is, after it hasn't answered.
    pub fn ask_about(&mut self, sheet: SheetId) {
        let Some(open) = self.sheet.as_mut().filter(|open| open.id == sheet) else {
            return;
        };
        let Sheet::Service(service) = &mut open.what else {
            return;
        };
        service.trouble = None;
        let (vault, params) = (
            open.vault.clone(),
            json!({"providers": [service.provider]}).to_string(),
        );
        self.call(
            &vault,
            "connect.describe",
            Params(params.into()),
            For::About(sheet),
        );
    }

    pub(crate) fn has_about(&mut self, sheet: SheetId, heard: Heard<'_>) {
        let Some(open) = self.sheet.as_mut().filter(|open| open.id == sheet) else {
            return;
        };
        let Sheet::Service(service) = &mut open.what else {
            return;
        };
        if service.about.is_some() {
            return;
        }
        let about = match &heard {
            Heard::Done(raw) => read(raw, &service.provider).ok_or(Why::NoSuchService),
            _ => Err(heard.why()),
        };
        match about {
            Ok(about) => {
                service.looked = vec![Looked::default(); about.fields.len()];
                service.about = Some(about);
            }
            Err(why) => service.trouble = Some(why),
        }
    }

    pub(crate) fn service_page(&self, open: &Open, service: &ServiceSheet) -> Option<ServicePage> {
        let saving: Option<&Under> = self.saving_of(open.id);
        let fields = service.about.iter().flat_map(|about| &about.fields);
        Some(ServicePage {
            id: open.id,
            computer: self.lane(&open.vault)?.at.clone(),
            about: service.about.as_ref().map(|about| about.about.clone()),
            trouble: service.trouble.clone(),
            sealed: (fields.zip(&service.looked))
                .map(|(part, looked)| SealedField {
                    field: Field::Part(part.name.clone()),
                    is_filled: looked.length > 0,
                    trouble: looked.trouble,
                    label: part.label.clone(),
                    is_a_file: part.is_a_file,
                    is_plain: part.is_plain,
                })
                .collect(),
            can_save: service.contents().is_some() && saving.is_none(),
            saving: self.saving_state(open.id, service.why.as_ref()),
            saving_id: saving.map(|one| one.id.clone()),
            is_saved: service.saved.is_some(),
        })
    }

    /// The exact sign-in identity for looking up what the saved key needs, only while its sheet is open.
    pub fn saved_service(&self) -> Option<(SheetId, &ComputerKey, &str)> {
        let open = self.sheet.as_ref()?;
        let Sheet::Service(service) = &open.what else {
            return None;
        };
        let sign_in = service.saved.as_ref()?.0.as_deref()?;
        (!sign_in.trim().is_empty() && sign_in.len() <= limits::ID).then_some((
            open.id,
            &open.vault,
            sign_in,
        ))
    }
}

/// What a vault says about one service. `None` if it doesn't know it, or signs in to it in another way than with a key.
fn read(raw: &RawValue, provider: &str) -> Option<Described> {
    #[derive(Deserialize)]
    struct Wire {
        providers: serde_json::Map<String, serde_json::Value>,
    }
    #[derive(Deserialize)]
    struct One {
        display_name: String,
        mode: String,
        key_url: Option<String>,
        note: Option<String>,
        media_choice: Option<serde_json::Value>,
        fields: Option<Vec<FieldWire>>,
    }
    #[derive(Deserialize)]
    struct FieldWire {
        name: String,
        label: Option<String>,
        kind: Option<String>,
        max_bytes: Option<usize>,
    }
    let mut wire: Wire = serde_json::from_str(raw.get()).ok()?;
    let one: One = serde_json::from_value(wire.providers.remove(provider)?).ok()?;
    if one.mode != "key" {
        return None;
    }
    let fields = match one.fields {
        // A service with one field has none of its own, and the vault calls it so.
        None => vec![Part {
            name: FieldName {
                name: "key".into(),
                most: limits::KEY,
            },
            label: None,
            is_a_file: false,
            is_plain: false,
        }],
        Some(fields) => (fields.into_iter())
            .map(|field| {
                let is_a_name = (1..=limits::NAME).contains(&field.name.len())
                    && field.name.bytes().all(|b| b.is_ascii_graphic());
                is_a_name.then(|| Part {
                    label: field.label.and_then(|label| text(&label, limits::TEXT)),
                    is_a_file: field.kind.as_deref() == Some("file"),
                    is_plain: field.kind.as_deref() == Some("text"),
                    name: FieldName {
                        name: field.name.into(),
                        most: field.max_bytes.unwrap_or(limits::KEY).min(limits::KEY),
                    },
                })
            })
            .collect::<Option<_>>()?,
    };
    if fields.is_empty() {
        return None;
    }
    Some(Described {
        about: About {
            name: text(&one.display_name, limits::TEXT)?,
            key_page: (one.key_url)
                .filter(|url| {
                    url.starts_with("https://") && url.bytes().all(|b| b.is_ascii_graphic())
                })
                .map(Into::into),
            // It's never cut: half a sentence about what happens to somebody's data can say the opposite.
            note: one.note.and_then(|note| text(&note, usize::MAX)),
            media_choice: one
                .media_choice
                .as_ref()
                .and_then(serde_json::Value::as_bool)
                == Some(true),
        },
        fields,
    })
}

fn text(text: &str, most: usize) -> Option<Arc<str>> {
    readable(text, most).map(Into::into)
}
