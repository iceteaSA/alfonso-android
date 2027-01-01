use std::collections::HashSet;

use crate::System;

/// Both public keys of a row in the signed device roster. The X25519 key is also its device id.
#[derive(Clone, PartialEq, Eq)]
pub struct RosterIdentity {
    x25519_pubkey_hex: String,
    ed25519_pubkey_hex: String,
    enrollment_id: String,
}

impl RosterIdentity {
    /// Accepts canonical registry keys and the exact nonempty enrollment id verified by the SDK.
    pub fn new(
        x25519_pubkey_hex: &str,
        ed25519_pubkey_hex: &str,
        enrollment_id: &str,
    ) -> Option<Self> {
        (is_device_id(x25519_pubkey_hex)
            && is_device_id(ed25519_pubkey_hex)
            && !enrollment_id.is_empty())
        .then(|| Self {
            x25519_pubkey_hex: x25519_pubkey_hex.to_owned(),
            ed25519_pubkey_hex: ed25519_pubkey_hex.to_owned(),
            enrollment_id: enrollment_id.to_owned(),
        })
    }

    /// The full device id, never a display mark.
    pub fn x25519_pubkey_hex(&self) -> &str {
        &self.x25519_pubkey_hex
    }

    /// The signing public key that belongs to the reviewed row.
    pub fn ed25519_pubkey_hex(&self) -> &str {
        &self.ed25519_pubkey_hex
    }

    /// The SDK's opaque identifier for this enrollment, not used as a display mark.
    pub fn enrollment_id(&self) -> &str {
        &self.enrollment_id
    }
}

pub(super) fn is_device_id(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The registry's platform spelling. Unknown platforms are kept but are never removal targets.
#[derive(Clone, PartialEq, Eq)]
pub struct RosterPlatform(String);

impl RosterPlatform {
    /// Keeps the spelling exactly as the registry gave it.
    pub fn from_registry(platform: &str) -> Self {
        Self(platform.to_owned())
    }

    /// The platform as given by the registry.
    pub fn as_registry(&self) -> &str {
        &self.0
    }

    pub(super) fn desktop(&self) -> Option<System> {
        match self.as_registry() {
            "macos" => Some(System::MacOs),
            "linux" => Some(System::Linux),
            "windows" => Some(System::Windows),
            _ => None,
        }
    }
}

/// One verified registry row, kept entirely on the Rust side.
#[derive(Clone, PartialEq, Eq)]
pub struct RosterDevice {
    /// The identity to review with the account service.
    pub identity: RosterIdentity,
    /// The exact signed account label, which may be empty.
    pub name: String,
    /// The platform declared in the registry.
    pub platform: RosterPlatform,
    /// Whether other devices can connect to this row (`fed-serve`).
    pub serves: bool,
    last_seen_ms: i64,
}

impl RosterDevice {
    /// Takes the registry's exact decimal Unix milliseconds. The service requires a nonnegative
    /// canonical decimal string, and the time must fit in Android's signed millisecond field.
    pub fn new(
        identity: RosterIdentity,
        name: &str,
        platform: RosterPlatform,
        last_seen_ms: &str,
        serves: bool,
    ) -> Option<Self> {
        if last_seen_ms.is_empty()
            || (last_seen_ms.len() > 1 && last_seen_ms.starts_with('0'))
            || !last_seen_ms.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        Some(Self {
            identity,
            name: name.to_owned(),
            platform,
            serves,
            last_seen_ms: last_seen_ms.parse().ok()?,
        })
    }

    /// Unix milliseconds reported by the service, not a measure of app use.
    pub fn last_seen_ms(&self) -> i64 {
        self.last_seen_ms
    }

    pub(super) fn id(&self) -> &str {
        self.identity.x25519_pubkey_hex()
    }
}

/// A reading of the signed device roster for a single account, before the pairing filter.
#[derive(Clone, PartialEq, Eq)]
pub struct AccountRoster {
    pub(super) account_id: String,
    pub(super) revision: u64,
    pub(super) devices: Vec<RosterDevice>,
}

impl AccountRoster {
    /// Takes the exact, verified service account id (not a token or proof). The caller advances
    /// the per-visit `revision` when it installs a newer reading, including after reconnecting.
    pub fn new(account_id: &str, revision: u64, devices: Vec<RosterDevice>) -> Option<Self> {
        if account_id.is_empty()
            || account_id.contains(|c: char| c.is_whitespace() || c.is_control())
        {
            return None;
        }
        let mut device_ids = HashSet::new();
        let mut signing_keys = HashSet::new();
        let mut enrollments = HashSet::new();
        for row in &devices {
            if !device_ids.insert(row.id())
                || !signing_keys.insert(row.identity.ed25519_pubkey_hex())
                || !enrollments.insert(row.identity.enrollment_id())
            {
                return None;
            }
        }
        Some(Self {
            account_id: account_id.to_owned(),
            revision,
            devices,
        })
    }

    /// The rows that can be removed from a phone at all.
    pub(crate) fn desktops(&self) -> impl Iterator<Item = &RosterDevice> {
        self.devices
            .iter()
            .filter(|row| row.platform.desktop().is_some())
    }

    pub(super) fn find(&self, identity: &RosterIdentity) -> Option<&RosterDevice> {
        self.devices.iter().find(|row| row.identity == *identity)
    }
}
