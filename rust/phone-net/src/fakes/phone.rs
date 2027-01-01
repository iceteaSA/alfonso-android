//! What the driver needs of a phone: a store with an account and paired computers.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cortexkit_fed_client::{ClientStore as _, CredentialStore as _};
use fed_core::identity::PublicKey;
use fed_core::profile::RendezvousConfig;
use phone_core::ComputerKey;
use phone_store::{
    Error, KeyState, LibraryStore, OpenKey, Opening, Sent, Zeroizing, computer_key, open,
};

use super::computer::FakeComputer;
use super::service::FakeService;
use crate::computer::lock;
use crate::driver::Parts;
use crate::record::Line;

/// The key for the secrets of every phone here.
fn key() -> Result<OpenKey, Error> {
    OpenKey::from_unwrapped(Zeroizing::new((100..132).collect()))
}

/// A folder of its own, deleted at the end.
pub struct Folder(PathBuf);

impl Folder {
    /// A new, empty one inside of this.
    pub fn new(inside: &Path) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = inside.join(format!("phone-net-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("a folder can be made");
        Self(path)
    }

    /// Where it is.
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// Opens the store in it, with a key that every test knows.
    ///
    /// # Errors
    ///
    /// [`Error::InUse`] while another one has it open.
    pub fn open(&self) -> Result<Sent, Error> {
        let sent = self.open_locked()?;
        match sent.key_state() {
            KeyState::None => sent.keep_key(key()?, b"wrapped by the phone")?,
            KeyState::Wrapped(_) => sent.unlock(key()?)?,
            KeyState::Open => {}
        }
        Ok(sent)
    }

    fn open_locked(&self) -> Result<Sent, Error> {
        let opened = open(Opening {
            folder: &self.0,
            app_version: "1.0",
            fresh_cache: false,
        })?;
        Ok(opened.sent)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A day in December 2026.
const TODAY: i64 = 1_798_000_000_000;

fn library(sent: &Arc<Sent>, time: &Arc<AtomicI64>) -> Arc<LibraryStore> {
    let time = time.clone();
    let clock = Arc::new(move || time.load(Ordering::Relaxed));
    Arc::new(LibraryStore::new(sent.clone(), clock))
}

/// The store of a phone.
pub struct FakePhone {
    /// The whole store. The driver only gets the library's part.
    pub sent: Arc<Sent>,
    /// The library's part of its store.
    pub store: Arc<LibraryStore>,
    /// Everything that the driver has written into the record.
    pub record: Arc<Mutex<Vec<Line>>>,
    /// The time of day by its own clock, in Unix milliseconds. It stands still.
    time: Arc<AtomicI64>,
    key: Option<PublicKey>,
    service: RendezvousConfig,
    signing_keys: crate::SigningKeys,
    sign_in: String,
    /// Where the computers on this machine are, each by its key. Neither a code nor a list can name such an address.
    found: Arc<Mutex<BTreeMap<String, String>>>,
    // Last, so that the files are closed when it goes.
    folder: Arc<Folder>,
}

impl FakePhone {
    /// A phone that belongs to the account of this service and is paired with nobody. Its files lie in `inside`.
    pub fn new(service: &FakeService, inside: &Path) -> Self {
        let mut phone = Self::empty(service, inside);
        let keys = phone.store.device_keys_or_new();
        let keys = keys.expect("the store is open");
        phone.key = Some(keys.public());
        service.has(&keys);
        phone.signs_in(service.token(keys.public()), service);
        phone
    }

    /// A phone on which the app was opened for the first time, and which will sign in at this service.
    pub fn empty(service: &FakeService, inside: &Path) -> Self {
        let folder = Arc::new(Folder::new(inside));
        let sent = Arc::new(folder.open().expect("a new store can be opened"));
        let time = Arc::new(AtomicI64::new(TODAY));
        Self {
            store: library(&sent, &time),
            sent,
            record: Arc::default(),
            time,
            key: None,
            service: RendezvousConfig::for_service(&service.url(), true)
                .expect("it's the address of a service"),
            signing_keys: service.signing_keys(),
            sign_in: service.url(),
            found: Arc::default(),
            folder,
        }
    }

    /// The app has ended and is started again. Whoever has used the store has to be gone.
    pub fn starts_again(&mut self) {
        self.opens_again(Folder::open);
    }

    /// The same, and Android hasn't opened the key for the secrets.
    pub fn is_locked(&mut self) {
        self.opens_again(Folder::open_locked);
    }

    fn opens_again(&mut self, open: fn(&Folder) -> Result<Sent, Error>) {
        // The files are free only when nobody has them open any more, this one included.
        let elsewhere = Folder::new(self.folder.0.parent().expect("it's in a folder"));
        for folder in [&elsewhere, &*self.folder] {
            self.store = library(&self.sent, &self.time);
            self.sent = Arc::new(open(folder).expect("the files are free"));
            self.store = library(&self.sent, &self.time);
        }
    }

    /// From now on nothing secret can be read or written, or it can again.
    pub fn is_closed(&self, closed: bool) {
        if closed {
            self.sent.lock_again();
        } else {
            let opened = key().and_then(|key| self.sent.unlock(key));
            opened.expect("it's the right key");
        }
    }

    /// Its clock goes on by so many milliseconds, as over days in a drawer.
    pub fn passes(&self, milliseconds: i64) {
        self.time.fetch_add(milliseconds, Ordering::Relaxed);
    }

    /// Signs in with this token, in place of an earlier one.
    pub fn signs_in(&self, token: String, service: &FakeService) {
        self.store
            .publish_sign_in(token, service.pin())
            .expect("the store is open");
    }

    /// Its key. An empty phone has none before it has begun to join.
    pub fn key(&self) -> PublicKey {
        self.key.unwrap_or_else(|| {
            let keys = self.store.device_keys().expect("the store is open");
            keys.expect("it has begun to join").public()
        })
    }

    /// From the next driver on, it looks for the account's service at this address, for example `https://service.example`. The library asks
    /// no proxy for a service on this machine, so whoever wants to see one needs another address.
    pub fn has_its_service_at(&mut self, address: &str) {
        self.service =
            RendezvousConfig::for_service(address, false).expect("it's the address of a service");
    }

    /// Pairings and links find this computer at the address that it has now. The library doesn't take that address from a code, from
    /// the account's list or from an earlier pairing, because it's on this machine.
    pub fn finds(&self, computer: &FakeComputer) {
        lock(&self.found).insert(computer.key().to_hex(), computer.address());
    }

    /// Where its files are. They stay as long as somebody holds this.
    pub fn folder(&self) -> Arc<Folder> {
        self.folder.clone()
    }

    /// Pairs it with a computer that it can reach at its address.
    pub fn pairs(&self, computer: &FakeComputer) -> ComputerKey {
        let key = self.pairs_without_address(computer);
        self.learns(computer);
        key
    }

    /// Pairs it with a computer of which it knows no address.
    pub fn pairs_without_address(&self, computer: &FakeComputer) -> ComputerKey {
        computer.knows(self.key());
        self.store
            .pin_peer(computer.key())
            .expect("the store is open");
        computer_key(computer.key())
    }

    /// Keeps the address that the computer has now.
    pub fn learns(&self, computer: &FakeComputer) {
        self.store
            .learn_address(computer.key(), &computer.address())
            .expect("the store is open");
        self.finds(computer);
    }

    /// What its driver needs.
    pub fn parts(&self) -> Parts {
        let (record, found) = (self.record.clone(), self.found.clone());
        Parts {
            store: self.store.clone(),
            service: self.service.clone(),
            signing_keys: self.signing_keys.clone(),
            sign_in: self.sign_in.clone(),
            more_addresses: Arc::new(move || lock(&found).values().cloned().collect()),
            record: Arc::new(move |line| lock(&record).push(line)),
            numbered: Arc::new(|_, _| {}),
        }
    }
}
