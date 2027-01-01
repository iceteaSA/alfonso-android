//! Where joining gets the list of the keys with which CortexKit vouches for the key of an account. CortexKit's root key signs the list.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use async_trait::async_trait;
use cortexkit_fed_client::enrollment::SigningKeyList;
use cortexkit_trust::{
    KeyListState, MAX_ENVELOPE_BYTES, TrustError, TrustRoot, VerifiedKeyList, VerifyingKey,
    check_successor, verify,
};
use phone_store::{LibraryStore, SigningKeyStore};
use reqwest::{Client, StatusCode, Url, redirect};

use crate::{
    computer::lock,
    proxy,
    record::{JoiningLine, Line, Record},
};

const PATH: &str = "/.well-known/cortexkit-keys.json";
const BUILT_IN: &[u8] = include_bytes!("cortexkit-keys.json");
const ROOT_KEY: [u8; 32] = [
    0xb5, 0x5b, 0xb5, 0x10, 0xe0, 0xe1, 0xb5, 0x1d, 0xd5, 0xd2, 0x8d, 0x1e, 0x0d, 0x9b, 0x27, 0x70,
    0xd5, 0x9b, 0x35, 0xda, 0xea, 0x64, 0x1f, 0xb5, 0x2e, 0x3c, 0xd9, 0x0c, 0xb3, 0x97, 0x42, 0xdb,
];

fn fleet_root() -> TrustRoot {
    TrustRoot {
        key_id: "fleet-root-1".into(),
        public_key: VerifyingKey::from_bytes(&ROOT_KEY).expect("valid CortexKit root"),
    }
}

/// A root, the initial signed list, and where this service publishes its successor.
#[derive(Clone)]
pub struct SigningKeys {
    root: TrustRoot,
    bundled: Arc<[u8]>,
    url: Url,
}

impl Default for SigningKeys {
    fn default() -> Self {
        Self {
            root: fleet_root(),
            bundled: Arc::from(BUILT_IN),
            url: Url::parse("https://rdv.cortexkit.io/.well-known/cortexkit-keys.json")
                .expect("valid CortexKit list address"),
        }
    }
}

impl SigningKeys {
    /// CortexKit's enrollment host always uses the built-in root, not an operator-supplied one.
    pub fn is_cortexkit_service(address: &str) -> bool {
        Url::parse(address).is_ok_and(|url| {
            url.host_str()
                .is_some_and(|host| host.trim_end_matches('.') == "rdv.cortexkit.io")
        })
    }

    /// Alternate services have an independently pinned root. Never use one at CortexKit.
    pub fn for_service(
        address: &str,
        root: TrustRoot,
        bundled: Arc<[u8]>,
    ) -> Result<Self, TrustError> {
        let base = Url::parse(address).map_err(|_| TrustError::WrongRoot)?;
        let local =
            base.scheme() == "http" && matches!(base.host_str(), Some("127.0.0.1" | "[::1]"));
        if (!local && base.scheme() != "https")
            || !base.username().is_empty()
            || base.password().is_some()
            || base.host_str().is_none()
            || Self::is_cortexkit_service(address)
            || root.key_id == "fleet-root-1"
            || root.public_key.as_bytes() == &ROOT_KEY
        {
            return Err(TrustError::WrongRoot);
        }
        verify(&bundled, &root)?;
        Ok(Self {
            root,
            bundled,
            url: base.join(PATH).map_err(|_| TrustError::WrongRoot)?,
        })
    }

    pub(crate) fn for_enrollment(
        &self,
        store: &LibraryStore,
        control: &str,
        record: Record,
    ) -> Option<Arc<dyn SigningKeyList>> {
        let config = if Self::is_cortexkit_service(control) {
            Self::default()
        } else if self.root.key_id != "fleet-root-1"
            && Url::parse(control).is_ok_and(|base| base.origin() == self.url.origin())
        {
            self.clone()
        } else {
            return None;
        };
        Some(Arc::new(Source {
            store: store.signing_key_store(config.root.clone()),
            config,
            state: Arc::default(),
            record,
        }))
    }
}

type State = KeyListState<SigningKeyStore>;

struct Source {
    config: SigningKeys,
    store: SigningKeyStore,
    state: Arc<Mutex<Option<State>>>,
    record: Record,
}

#[async_trait]
impl SigningKeyList for Source {
    async fn stored(&self) -> Option<VerifiedKeyList> {
        self.noted("kept", self.read_with(None).await)
    }

    async fn refreshed(&self) -> Option<VerifiedKeyList> {
        let list = match fetch(&self.config.url).await {
            Some(bytes) => self.read_with(Some(bytes)).await,
            None => None,
        };
        self.noted("newest", list)
    }
}

impl Source {
    fn noted(&self, which: &'static str, list: Option<VerifiedKeyList>) -> Option<VerifiedKeyList> {
        let number = list.as_ref().map(VerifiedKeyList::seq);
        (self.record)(Line::Joining(JoiningLine::KeyList(which, number)));
        list
    }

    async fn read_with(&self, bytes: Option<Vec<u8>>) -> Option<VerifiedKeyList> {
        let config = self.config.clone();
        let store = self.store.clone();
        let state = self.state.clone();
        tokio::task::spawn_blocking(move || {
            let mut slot = lock(&state);
            let state = match slot.as_mut() {
                Some(state) => state,
                None => {
                    let opened =
                        match State::open(config.root.clone(), store.clone(), &[&config.bundled]) {
                            Err(TrustError::LocalStateDamaged) => {
                                let mut state =
                                    State::open_for_repair(config.root.clone(), store).ok()?;
                                // The second read may have recovered without repair. It still
                                // has to take the bundled list into account before use.
                                if state.current().is_ok() {
                                    match state.accept(&config.bundled) {
                                        Ok(_) | Err(TrustError::OlderList) => (),
                                        Err(_) => return None,
                                    }
                                }
                                Ok(state)
                            }
                            opened => opened,
                        };
                    slot.insert(opened.ok()?)
                }
            };
            let status = state.reload();
            if let Some(bytes) = bytes {
                let accepted = status.and_then(|_| state.accept(&bytes));
                if accepted == Err(TrustError::LocalStateDamaged) {
                    // Acceptance reads the whole record, even when reloading only compared the
                    // digest. If that read finds damage, repair uses the bundled list's sequence as the minimum.
                    let bundled = verify(&config.bundled, &config.root).ok()?;
                    let newest = verify(&bytes, &config.root).ok()?;
                    check_successor(&bundled, &newest).ok()?;
                    state.repair(&bytes, bundled.seq()).ok()?;
                } else {
                    accepted.ok()?;
                }
            } else {
                status.ok()?;
            }
            state.current().ok()?.cloned()
        })
        .await
        .ok()
        .flatten()
    }
}

async fn fetch(url: &Url) -> Option<Vec<u8>> {
    if !proxy::is_known() || proxy::unusable_for(url) {
        return None;
    }
    let client = proxy::over_it(Client::builder())
        .timeout(Duration::from_secs(15))
        .redirect(redirect::Policy::none())
        .build()
        .ok()?;
    // The list is public; no account or phone headers belong on this request.
    let mut response = client.get(url.clone()).send().await.ok()?;
    if response.status() != StatusCode::OK
        || response
            .content_length()
            .is_some_and(|size| size > MAX_ENVELOPE_BYTES as u64)
    {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if chunk.len() > MAX_ENVELOPE_BYTES - bytes.len() {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use cortexkit_trust::Purpose;
    use sha2::{Digest, Sha256};

    use super::*;

    #[test]
    fn account_key_builtin_list_verifies_and_has_an_active_certifier() {
        assert_eq!(BUILT_IN.len(), 1437);
        assert_eq!(
            hex::encode(Sha256::digest(BUILT_IN)),
            "d6cf82d31191cde31e969f7f35c1c349fcb7834647a27d589f9dc7a7085690d6"
        );
        let list = verify(BUILT_IN, &fleet_root()).unwrap();
        assert!(list.active(&Purpose::AccountKey).next().is_some());
    }
}
