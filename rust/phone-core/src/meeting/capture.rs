//! Evidence from the computer that can identify the phone's remote pairing.

use phone_store::{ExactPairing, PairingBinding, public_key};
use phone_views::ComputerKey;
use phone_wire::{ConsentKey, ConsentKeyState, read_page_pairing};

use super::{Computer, Meeting};
use crate::alerts::From;
use crate::doing::Number;
use crate::driver::{PairingIdentity, SessionId};

#[derive(Default)]
pub(super) struct Capture {
    pub(super) proven: bool,
    status: Status,
    identity: Option<PairingIdentity>,
    page: Page,
}

#[derive(Default, PartialEq, Eq)]
enum Status {
    #[default]
    Unread,
    Readable(String),
    WrongIdentity,
}

#[derive(Default, PartialEq, Eq)]
enum Page {
    #[default]
    Unchecked,
    Checking,
    Missing,
    Unavailable,
    Asked,
}

pub(crate) enum PairingPage {
    Check(From, ExactPairing),
    Look(From),
}

/// A readable reply can rule out a pairing even before proof permits recording it.
pub(crate) struct StatusSource {
    pub(crate) from: From,
    proven_at_start: bool,
}

impl Capture {
    fn read_status<'a>(
        &mut self,
        said: &'a ConsentKey,
        computer: &ComputerKey,
        own_device: Option<&str>,
    ) -> Option<&'a str> {
        if self.status == Status::WrongIdentity {
            return None;
        }
        if said.computer != computer.as_str()
            || matches!(&self.status, Status::Readable(phone) if phone != &said.device_fingerprint)
            || own_device.is_some_and(|own| own != said.device_fingerprint)
            || self
                .identity
                .as_ref()
                .is_some_and(|its| its.phone != said.device_fingerprint)
        {
            // Another device's reply also disqualifies later evidence, even if Android changes the approval key.
            self.status = Status::WrongIdentity;
            return None;
        }
        if self.status == Status::Unread {
            self.status = Status::Readable(said.device_fingerprint.clone());
        }
        let is_ours = own_device.is_some_and(|own| {
            own.len() == 32
                && own
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        });
        (is_ours
            && matches!(
                said.state,
                ConsentKeyState::NoKey | ConsentKeyState::Registered
            ))
        .then_some(said.pairing_id.as_str())
    }

    fn page_identity(&self, own_device: Option<&str>) -> Option<&PairingIdentity> {
        let identity = self.identity.as_ref()?;
        (self.status == Status::Unread && own_device == Some(identity.phone.as_str()))
            .then_some(identity)
    }

    fn can_ask_page(&self, own_device: Option<&str>) -> bool {
        self.proven
            && matches!(self.page, Page::Unchecked | Page::Missing)
            && self.page_identity(own_device).is_some()
    }
}

impl Computer {
    fn proven_pairing(&self) -> Option<From> {
        if !self.capture.proven {
            return None;
        }
        self.active_pairing()
    }

    fn active_pairing(&self) -> Option<From> {
        if self.refuses_phone {
            return None;
        }
        Some(From {
            computer: self.key.clone(),
            number: self.id.0,
            session: self.session?,
            pairing: self.pairing?,
        })
    }
}

impl Meeting {
    /// Storage has removed this pairing, but the driver may not have sent its new roster yet.
    /// A binding check in flight must not authorize a page read in that gap.
    pub(crate) fn pairing_ended(&mut self, pairing: &ExactPairing) {
        if self
            .linked
            .as_ref()
            .is_some_and(|linked| linked.file_name == pairing.file_name)
            && let Some(computer) = self.computers.iter_mut().find(|computer| {
                computer.pairing == Some(pairing.number)
                    && public_key(&computer.key).ok() == Some(pairing.computer)
            })
        {
            computer.pairing = None;
            computer.capture = Capture::default();
        }
    }

    pub(super) fn knows_pairing_identity(&mut self, session: SessionId, identity: PairingIdentity) {
        if let Some(computer) = self
            .computers
            .iter_mut()
            .find(|its| its.session == Some(session))
            && computer.key == identity.peer
        {
            if computer.pairing == Some(identity.pairing) {
                computer.capture.identity.get_or_insert(identity);
            } else {
                computer.capture.status = Status::WrongIdentity;
            }
        }
    }

    pub(crate) fn status_source(&self, number: Number) -> Option<StatusSource> {
        let computer = self.computers.iter().find(|its| its.id.0 == number)?;
        Some(StatusSource {
            from: computer.active_pairing()?,
            proven_at_start: computer.capture.proven,
        })
    }

    pub(crate) fn capture_key_status(
        &mut self,
        StatusSource {
            from,
            proven_at_start,
        }: StatusSource,
        said: &ConsentKey,
        own_device: Option<&str>,
    ) -> Option<(ExactPairing, String)> {
        let file_name = &self.linked.as_ref()?.file_name;
        let computer = self
            .computers
            .iter_mut()
            .find(|its| its.id.0 == from.number)?;
        if computer.active_pairing().as_ref() != Some(&from) {
            return None;
        }
        let pairing = exact_pairing(file_name, &from)?;
        let remote_id = computer
            .capture
            .read_status(said, &from.computer, own_device)?;
        // Proof can arrive or be withdrawn while the request is in flight.
        (proven_at_start && computer.capture.proven).then(|| (pairing, remote_id.to_owned()))
    }

    pub(crate) fn pairing_pages(
        &mut self,
        own_device: Option<&str>,
        mut eligible: impl FnMut(Number, SessionId) -> bool,
    ) -> Vec<PairingPage> {
        let Some(linked) = &self.linked else {
            return Vec::new();
        };
        self.computers
            .iter_mut()
            .filter_map(|computer| {
                if !computer.capture.can_ask_page(own_device) {
                    return None;
                }
                let from = computer.active_pairing()?;
                if !eligible(from.number, from.session) {
                    return None;
                }
                if computer.capture.page == Page::Missing {
                    // A failed call still uses this session's one opportunity.
                    computer.capture.page = Page::Asked;
                    return Some(PairingPage::Look(from));
                }
                let pairing = exact_pairing(&linked.file_name, &from)?;
                computer.capture.page = Page::Checking;
                Some(PairingPage::Check(from, pairing))
            })
            .collect()
    }

    pub(crate) fn page_binding_checked(
        &mut self,
        from: From,
        pairing: ExactPairing,
        binding: Option<PairingBinding>,
    ) {
        if self
            .linked
            .as_ref()
            .is_some_and(|linked| linked.file_name == pairing.file_name)
            && let Some(computer) = self
                .computers
                .iter_mut()
                .find(|its| its.id.0 == from.number)
            && computer.session == Some(from.session)
            && computer.pairing == Some(from.pairing)
            && computer.key == from.computer
            && computer.capture.page == Page::Checking
        {
            computer.capture.page = if binding == Some(PairingBinding::Missing) {
                Page::Missing
            } else {
                Page::Unavailable
            };
        }
    }

    pub(crate) fn capture_pairing_page(
        &self,
        from: From,
        bytes: &[u8],
        own_device: Option<&str>,
    ) -> Option<(ExactPairing, String)> {
        let linked = self.linked.as_ref()?;
        let computer = self.computers.iter().find(|its| its.id.0 == from.number)?;
        if computer.capture.page != Page::Asked || computer.proven_pairing().as_ref() != Some(&from)
        {
            return None;
        }
        let identity = computer.capture.page_identity(own_device)?;
        let page = read_page_pairing(bytes)?;
        if page.computer != identity.computer || page.phone != identity.phone {
            return None;
        }
        Some((exact_pairing(&linked.file_name, &from)?, page.pairing_id))
    }
}

fn exact_pairing(file_name: &str, from: &From) -> Option<ExactPairing> {
    Some(ExactPairing {
        file_name: file_name.to_owned(),
        computer: public_key(&from.computer).ok()?,
        number: from.pairing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_without_a_known_own_fingerprint_cannot_bind() {
        let computer: ComputerKey = "8".repeat(64).as_str().into();
        let said = ConsentKey {
            state: ConsentKeyState::Registered,
            fingerprint: Some("7".repeat(64)),
            computer: computer.as_str().to_owned(),
            device_fingerprint: "1".repeat(32),
            pairing_id: "a pairing".to_owned(),
        };
        let mut capture = Capture::default();
        assert_eq!(capture.read_status(&said, &computer, None), None);
        assert!(capture.status == Status::Readable(said.device_fingerprint.clone()));
        assert_eq!(
            capture.read_status(&said, &computer, Some(&said.device_fingerprint)),
            Some("a pairing"),
        );
    }

    #[test]
    fn a_status_seen_before_the_phone_is_known_still_has_to_match_it() {
        let computer: ComputerKey = "8".repeat(64).as_str().into();
        let mut said = ConsentKey {
            state: ConsentKeyState::NoKey,
            fingerprint: None,
            computer: computer.as_str().to_owned(),
            device_fingerprint: "1".repeat(32),
            pairing_id: "old".to_owned(),
        };
        let mut capture = Capture::default();
        assert_eq!(capture.read_status(&said, &computer, None), None);
        said.device_fingerprint = "2".repeat(32);
        said.pairing_id = "new".to_owned();
        assert_eq!(
            capture.read_status(&said, &computer, Some(&said.device_fingerprint)),
            None
        );
        assert!(capture.status == Status::WrongIdentity);
    }

    #[test]
    fn renewed_proof_does_not_restore_the_sessions_page_opportunity() {
        let phone = "1".repeat(32);
        let mut capture = Capture {
            proven: true,
            page: Page::Missing,
            identity: Some(PairingIdentity {
                peer: "8".repeat(64).as_str().into(),
                pairing: 1,
                computer: "2".repeat(32),
                phone: phone.clone(),
            }),
            ..Capture::default()
        };
        assert!(capture.can_ask_page(Some(&phone)));
        assert!(!capture.can_ask_page(None));
        capture.page = Page::Asked;
        capture.proven = false;
        assert!(!capture.can_ask_page(Some(&phone)));
        capture.proven = true;
        assert!(!capture.can_ask_page(Some(&phone)));
    }
}
