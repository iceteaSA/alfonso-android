use add_computer_page as page;
use cortexkit_add_computer::{Approval, PreparedStatement, Proof, Recipient};

use super::{Adder, Exchanging, UnsignedDelivery, Wait, replies};
use crate::{
    Binding, Bytes, CallError, Challenge, Checked, ConsentPrompt, Destination, Facts, MadeProof,
    SignFor, Work, signing,
};

pub(super) struct Consent {
    page: u64,
    decision: page::Decision,
    pub(super) facts: Facts,
    challenge: Option<Challenge>,
    approval: Approval,
    recipients: Vec<Destination>,
    statement: Option<PreparedStatement>,
    text: Option<Bytes>,
    issued: u64,
}

pub(super) struct Signed {
    pub(super) decision: page::Decision,
    pub(super) facts: Facts,
    pub(super) approval: Approval,
    pub(super) recipients: Vec<Destination>,
    pub(super) statement: Option<PreparedStatement>,
    pub(super) statement_signed: Option<UnsignedDelivery>,
    pub(super) approval_body: Option<Bytes>,
}

impl Adder {
    pub(super) fn paired(&mut self) {
        let computer = self
            .exchange
            .as_ref()
            .and_then(|exchange| exchange.computer.as_ref());
        let actor = self
            .identity
            .as_ref()
            .map(|identity| identity.key_id.as_str());
        let paired = self
            .bindings
            .iter()
            .filter(|binding| {
                self.shown
                    .as_ref()
                    .is_none_or(|shown| shown.iter().any(|old| same(old, binding)))
                    && self.identity.as_ref().is_none_or(|identity| {
                        binding.computer.device_key != identity.phone.device_key
                    })
                    // The new computer itself, which this phone can be paired with already. It replaces nothing and gets no statement about itself:
                    // the exchange refuses an approval that names it in either place.
                    && computer.is_none_or(|target| target.device_key != binding.computer.device_key)
            })
            .map(|binding| page::Computer {
                key: binding.computer.device_key.clone(),
                name: binding.computer.name.clone().into(),
                on_now: binding.connected,
                same_machine: computer
                    .is_some_and(|target| target.machine_id == binding.computer.machine_id),
                takes_yes: actor.is_some() && binding.approval_key.as_deref() == actor,
                asks_there: false,
            })
            .collect();
        if self
            .checking
            .as_ref()
            .is_some_and(|checking| !self.bindings_match(&checking.decision))
        {
            self.abandon_check();
        }
        self.page_event(page::Event::Paired(paired));
    }

    fn binding(&self, key: &str) -> Option<&Binding> {
        let old = self
            .shown
            .as_ref()?
            .iter()
            .find(|binding| binding.computer.device_key == key)?;
        let mut matches = self
            .bindings
            .iter()
            .filter(|binding| binding.computer.device_key == key);
        let current = matches.next()?;
        (matches.next().is_none() && same(old, current)).then_some(current)
    }

    fn bindings_match(&self, decision: &page::Decision) -> bool {
        decision
            .computers
            .iter()
            .all(|key| self.binding(key).is_some())
            && decision
                .replaces
                .as_ref()
                .is_none_or(|key| self.binding(key).is_some())
    }

    fn facts(&self, request: &str, far: bool) -> Option<Facts> {
        let identity = self.identity.as_ref()?;
        let exchange = self
            .exchange
            .as_ref()
            .filter(|exchange| exchange.request == request)?;
        Some(Facts {
            request: request.to_owned(),
            account: identity.account.id.clone(),
            m0: exchange.m0.clone(),
            computer: exchange.computer.clone()?,
            far,
            wait_ms: if far { 600_000 } else { 0 },
            device_id: identity.phone.device_key.clone(),
            key_id: identity.key_id.clone(),
        })
    }

    pub(super) fn prepare(&mut self, number: u64, request: &str, far: bool) {
        self.challenge = None;
        self.abandon_check();
        self.pending
            .retain(|_, wait| !matches!(wait, Wait::Prepare { .. }));
        let Some(facts) = self.facts(request, far) else {
            self.page_event(page::Event::Prepared(
                number,
                page::Prepared::Refused(page::Refusal::Mistake),
            ));
            return;
        };
        if facts.computer.member.is_some() {
            self.page_event(page::Event::Prepared(number, page::Prepared::Ready));
        } else {
            self.order(
                Work::Challenge(facts.clone()),
                Some(Wait::Prepare {
                    page: number,
                    facts: Box::new(facts),
                }),
            );
        }
    }

    pub(super) fn prepared(
        &mut self,
        number: u64,
        facts: Facts,
        result: Result<Challenge, CallError>,
    ) {
        if !self.exchange.as_ref().is_some_and(|exchange| {
            exchange.request == facts.request
                && matches!(exchange.state, Exchanging::WaitingForPerson(_))
        }) {
            return;
        }
        let answer = match result {
            Ok(challenge)
                if signing::checked_challenge(&challenge, &facts)
                    && challenge.expires_at_ms > self.now.wall =>
            {
                self.challenge = Some((facts, challenge));
                page::Prepared::Ready
            }
            Ok(_) => page::Prepared::Refused(page::Refusal::Mistake),
            Err(error) => replies::refused(error, self.now)
                .map_or(page::Prepared::NoAnswer, page::Prepared::Refused),
        };
        self.page_event(page::Event::Prepared(number, answer));
    }

    pub(super) fn check(&mut self, number: u64, decision: page::Decision) {
        self.abandon_check();
        let Some(facts) = self.facts(&decision.request, decision.from_other_network) else {
            return self.check_failed(number, page::Refusal::Mistake);
        };
        let Some(identity) = &self.identity else {
            return self.check_failed(number, page::Refusal::SignedOut);
        };
        if identity.phone.class != cortexkit_add_computer::ApproverClass::Phone
            || decision.name.as_str() != facts.computer.name
            || decision.only_connects
                != facts
                    .computer
                    .member
                    .as_ref()
                    .is_some_and(|member| member.account == facts.account)
            || !self.bindings_match(&decision)
        {
            return self.check_failed(number, page::Refusal::Mistake);
        }
        let challenge = if decision.only_connects {
            None
        } else {
            let Some((prepared, challenge)) = self.challenge.as_ref() else {
                return self.check_failed(number, page::Refusal::ChallengeOver);
            };
            if facts.request != prepared.request
                || facts.far != prepared.far
                || challenge.expires_at_ms <= self.now.wall
            {
                return self.check_failed(number, page::Refusal::ChallengeOver);
            }
            Some(challenge.clone())
        };
        let mut computers = Vec::new();
        let mut recipients = Vec::new();
        for key in &decision.computers {
            let Some(binding) = self
                .binding(key)
                .filter(|binding| binding.approval_key.as_deref() == Some(&identity.key_id))
            else {
                return self.check_failed(number, page::Refusal::Mistake);
            };
            computers.push(binding.computer.clone());
            recipients.push(Destination {
                device_key: key.clone(),
                pairing_id: binding.pairing_id.clone(),
                local_pairing: binding.local_pairing,
            });
        }
        let Some(Exchanging::WaitingForPerson(exchange)) =
            self.exchange.as_ref().map(|exchange| &exchange.state)
        else {
            return self.check_failed(number, page::Refusal::Mistake);
        };
        let proof_challenge = exchange.proof_challenge();
        let device_key = facts.computer.device_key.clone();
        let approval = Approval {
            approval_id: Approval::random_id(),
            account: identity.account.clone(),
            approver: identity.phone.clone(),
            computers,
            replaces: decision.replaces.clone(),
            effective_after_ms: facts.wait_ms,
            proof: None,
        };
        let issued = self.press_at.take().unwrap_or(self.now.wall);
        self.checking = Some(Consent {
            page: number,
            decision,
            facts,
            challenge,
            approval,
            recipients,
            statement: None,
            text: None,
            issued,
        });
        if self.proof_asked {
            self.request_sign(number);
        } else {
            self.order(
                Work::MakeProof {
                    device_key,
                    challenge: proof_challenge,
                },
                Some(Wait::Proof { page: number }),
            );
        }
    }

    pub(super) fn made_proof(&mut self, number: u64, proof: Option<MadeProof>) {
        if self
            .checking
            .as_ref()
            .is_some_and(|checking| checking.page == number)
        {
            self.proof = proof;
            self.proof_asked = true;
            self.request_sign(number);
        } else if let Some(proof) = proof {
            self.order(Work::DropUnusedProof { key: proof.key }, None);
        }
    }

    fn request_sign(&mut self, number: u64) {
        let Some(checking) = self.checking.as_mut() else {
            return;
        };
        if let Some(proof) = self.proof.as_ref().filter(|proof| !proof.chain.is_empty()) {
            checking.approval.proof = Some(Proof::AndroidKeyAttestation {
                chain: proof
                    .chain
                    .iter()
                    .map(|certificate| certificate.encoded().to_string())
                    .collect(),
            });
        }
        if !checking.recipients.is_empty() {
            let Some(Exchanging::WaitingForPerson(exchange)) =
                self.exchange.as_ref().map(|x| &x.state)
            else {
                return self.check_failed(number, page::Refusal::Mistake);
            };
            let recipients = checking
                .recipients
                .iter()
                .map(|destination| Recipient {
                    device_key: destination.device_key.clone(),
                    pairing_id: destination.pairing_id.clone(),
                })
                .collect();
            let Some(expires) = checking.issued.checked_add(7 * 86_400_000) else {
                return self.check_failed(number, page::Refusal::Mistake);
            };
            let Ok(prepared) = exchange.prepare_statement(
                &checking.approval,
                recipients,
                checking.issued,
                expires,
            ) else {
                return self.check_failed(number, page::Refusal::Mistake);
            };
            checking.statement = Some(prepared);
        }
        checking.text = signing::to_sign(checking.challenge.as_ref(), checking.statement.as_ref());
        let prompt = ConsentPrompt {
            name: checking.decision.name.clone(),
            from_other_network: checking.decision.from_other_network,
            only_connects: checking.decision.only_connects,
        };
        let work = match &checking.text {
            Some(text) => Work::Sign {
                key_id: checking.facts.key_id.clone(),
                text: text.clone(),
                prompt: SignFor::Consent(prompt),
            },
            None => Work::CheckPerson(prompt),
        };
        self.order(work, Some(Wait::Check { page: number }));
    }

    pub(super) fn checked(&mut self, number: u64, answer: Checked) {
        if !self
            .checking
            .as_ref()
            .is_some_and(|checking| checking.page == number)
        {
            return;
        }
        let Some(checking) = self.checking.take() else {
            return;
        };
        let der = match answer {
            Checked::Passed(signature) => signature,
            Checked::Cancelled | Checked::Interrupted => {
                return self.page_event(page::Event::Checked(number, page::Checked::Cancelled));
            }
            Checked::NoScreenLock => {
                return self.page_event(page::Event::Checked(number, page::Checked::NoScreenLock));
            }
        };
        if !self.bindings_match(&checking.decision) {
            return self.page_event(page::Event::Checked(number, page::Checked::Cancelled));
        }
        if checking
            .challenge
            .as_ref()
            .is_some_and(|challenge| challenge.expires_at_ms <= self.now.wall)
        {
            return self.check_failed(number, page::Refusal::ChallengeOver);
        }
        let mut signed = Signed {
            decision: checking.decision,
            facts: checking.facts,
            approval: checking.approval,
            recipients: checking.recipients,
            statement: checking.statement,
            statement_signed: None,
            approval_body: None,
        };
        match (checking.text, der) {
            (Some(text), Some(der)) => {
                let signature = self
                    .identity
                    .as_ref()
                    .and_then(|identity| signing::verify(&identity.public_key, &text, &der));
                let Some(signature) = signature else {
                    return self.check_failed(number, page::Refusal::Mistake);
                };
                if let Some(challenge) = &checking.challenge {
                    signed.approval_body =
                        signing::signature_body(challenge, &signature, signed.statement.as_ref());
                    if signed.approval_body.is_none() {
                        return self.check_failed(number, page::Refusal::Mistake);
                    }
                }
                signed.statement_signed = signed.statement.as_ref().map(|statement| {
                    signing::before_receipt(statement, checking.challenge.as_ref(), &signature)
                });
            }
            (None, None) => {}
            _ => return self.check_failed(number, page::Refusal::Mistake),
        }
        self.signed = Some(signed);
        self.page_event(page::Event::Checked(number, page::Checked::Passed));
    }

    fn check_failed(&mut self, number: u64, refusal: page::Refusal) {
        self.abandon_check();
        self.page_event(page::Event::Checked(
            number,
            page::Checked::Refused(refusal),
        ));
    }

    pub(super) fn abandon_check(&mut self) {
        self.checking = None;
        self.pending
            .retain(|_, wait| !matches!(wait, Wait::Check { .. }));
    }

    pub(super) fn drop_proof(&mut self) {
        self.proof_asked = false;
        if let Some(proof) = self.proof.take() {
            self.order(Work::DropUnusedProof { key: proof.key }, None);
        }
    }
}

fn same(old: &Binding, new: &Binding) -> bool {
    old.computer == new.computer
        && old.pairing_id == new.pairing_id
        && old.local_pairing == new.local_pairing
        && old.approval_key == new.approval_key
}
