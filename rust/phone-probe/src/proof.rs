use std::{fs::File, io::Read as _, path::Path, sync::Arc};

use cortexkit_trust::{MAX_ENVELOPE_BYTES, TrustRoot, VerifyingKey, verify};
use phone_net::SigningKeys;
use serde::Deserialize;

pub(crate) struct AlternateTrust {
    root: TrustRoot,
    list: Arc<[u8]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RootFile {
    key_id: String,
    public_key: String,
}

impl AlternateTrust {
    pub fn read(root: &Path, list: &Path) -> Option<Self> {
        let file: RootFile = serde_json::from_slice(&read(root, 1024)?).ok()?;
        let root = TrustRoot {
            key_id: file.key_id,
            public_key: VerifyingKey::from_bytes(&public_key(&file.public_key)?).ok()?,
        };
        let list = read(list, MAX_ENVELOPE_BYTES)?;
        verify(&list, &root).ok()?;
        Some(Self {
            root,
            list: list.into(),
        })
    }

    pub fn for_service(&self, address: &str) -> Option<SigningKeys> {
        SigningKeys::for_service(address, self.root.clone(), self.list.clone()).ok()
    }
}

fn read(path: &Path, limit: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= limit).then_some(bytes)
}

fn public_key(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64
        || !text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return None;
    }
    let mut key = [0; 32];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(key)
}
