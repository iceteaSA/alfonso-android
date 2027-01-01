//! The seal: the only place in the app that sees a typed value.
//!
//! Everything else in this crate knows that a field is filled, how long its content is and whether it's allowed. Here are
//! functions of their own, without state. They take the value as bytes and overwrite them, whatever the end.
//!
//! **What holds a value has no `Debug`, can't be copied, and wipes itself.** So no log, no error and no draft can have it.
//! [`Looked`] and [`Sealed`] hold none any more.
//!
//! ```compile_fail,E0277
//! println!("{:?}", phone_secrets::seal::Typed::new(b"a value".to_vec()));
//! ```
//! ```compile_fail,E0599
//! phone_secrets::seal::Values::Sudo(phone_secrets::seal::Typed::new(b"a value".to_vec())).clone();
//! ```
//!
//! The seal is HPKE (RFC 9180) in the mode in which the sender proves who they are: X25519 with HKDF-SHA256, and
//! ChaCha20-Poly1305. Only the vault can open it, not even this phone.

use std::{convert::Infallible, fmt};

use hpke::{
    Deserializable, Kem, OpModeS, Serializable, aead::ChaCha20Poly1305, kdf::HkdfSha256,
    kem::X25519HkdfSha256, rand_core, single_shot_seal_with_rng,
};
use key_edit::Material;
use secret_rules::{Location, MIN_KEY_LEN, MaterialRefusal, check_admissible};
use zeroize::{Zeroize, Zeroizing};

use crate::{
    limits,
    place::Place,
    rows::{Field, FieldName},
};

type Suite = X25519HkdfSha256;

/// The first field of what is sealed for a secret.
const PLAINTEXT: &[u8] = b"ck-secret-deposit-plaintext/v1";

/// What stands in one field, as bytes.
pub struct Typed(Zeroizing<Vec<u8>>);

impl Typed {
    /// Takes the bytes over.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Copies the bytes and overwrites them where they were.
    pub fn take(from: &mut [u8]) -> Self {
        let taken = Self::new(from.to_vec());
        from.zeroize();
        taken
    }
}

/// The content of all fields of a form that are sealed.
pub enum Values {
    /// An API key.
    Key(Typed),
    /// A login for a website.
    Login {
        /// The user name. Nobody but the vault gets it either.
        user: Typed,
        /// The password.
        password: Typed,
        /// The link for one-time codes. Empty if there's none.
        link: Typed,
    },
    /// The password for `sudo`.
    Sudo(Typed),
    /// The fields of a service's key, by their names.
    Fields(Vec<(FieldName, Typed)>),
}

/// What is wrong with what stands in a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueTrouble {
    /// It has fewer characters than a Fonso can use.
    TooShort {
        /// So many are needed.
        least: usize,
    },
    /// It has more bytes than the vault takes.
    TooLong {
        /// So many are taken.
        most: usize,
    },
    /// It holds what a Fonso writes in the place of a secret.
    Placeholder,
    /// It holds a character that can't be sent in the place that the key goes to.
    CantBeSent,
    /// It isn't text, or holds a control character.
    NotText,
    /// The link for one-time codes isn't one.
    Link(LinkTrouble),
}

/// What is wrong with a link for one-time codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTrouble {
    /// It isn't a link that begins with `otpauth://`.
    NotALink,
    /// Its codes don't go by the time.
    NotByTime,
    /// It has the same setting twice.
    Twice,
    /// It has a setting that the vault doesn't know.
    UnknownSetting,
    /// Its seed is missing or isn't one.
    Seed,
    /// Its kind of code is none of SHA1, SHA256 and SHA512.
    Algorithm,
    /// Its codes don't have six or eight digits.
    Digits,
    /// They change faster than every 15 seconds or slower than every 120.
    Period,
}

/// What a form may know of a field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Looked {
    /// How many bytes of it would be sealed. 0: it's empty.
    pub length: usize,
    /// What is wrong with it.
    pub trouble: Option<ValueTrouble>,
    /// It can't go into a header. Whether that matters depends on the place that is chosen for the key.
    pub never_in_a_header: bool,
}

/// Looks at what stands in a field, while somebody types. What is found is all that leaves this function.
pub fn look(value: &Typed, field: &Field) -> Looked {
    let bytes = match field {
        Field::Key | Field::Part(_) => value.0.trim_ascii(),
        _ => &value.0,
    };
    let trouble = trouble(bytes, field);
    Looked {
        length: bytes.len(),
        trouble: trouble.filter(|_| !bytes.is_empty()),
        never_in_a_header: *field == Field::Key && !bytes.iter().all(|b| (b' '..=b'~').contains(b)),
    }
}

/// Looks at a value that is to take the place of a saved one, by the rules that all apps share for it.
pub fn look_at_new(value: &Typed, kind: key_edit::Kind) -> key_edit::Looked {
    key_edit::look(&value.0, kind)
}

fn trouble(bytes: &[u8], field: &Field) -> Option<ValueTrouble> {
    let most = match field {
        Field::Key => limits::KEY,
        Field::User => limits::USER,
        Field::Password | Field::Sudo => limits::PASSWORD,
        Field::Link => limits::CIPHERTEXT,
        Field::Part(part) => part.most,
    };
    if bytes.len() > most {
        return Some(ValueTrouble::TooLong { most });
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Some(ValueTrouble::NotText);
    };
    match field {
        Field::Key if secret_rules::key_contains_placeholder_prefix(bytes) => {
            Some(ValueTrouble::Placeholder)
        }
        Field::Key if bytes.len() < MIN_KEY_LEN => {
            Some(ValueTrouble::TooShort { least: MIN_KEY_LEN })
        }
        Field::Sudo if text.chars().any(char::is_control) => Some(ValueTrouble::NotText),
        Field::Link => link(bytes).err().map(ValueTrouble::Link),
        _ => None,
    }
}

/// The rules of the vault for `otpauth://totp/…`. Nothing of the link is copied.
fn link(link: &[u8]) -> Result<(), LinkTrouble> {
    let begins = |text: &[u8], with: &[u8]| {
        (text.get(..with.len())).is_some_and(|start| start.eq_ignore_ascii_case(with))
    };
    if !begins(link, b"otpauth://") || !link.iter().all(u8::is_ascii_graphic) {
        return Err(LinkTrouble::NotALink);
    }
    let rest = &link[b"otpauth://".len()..];
    if !begins(rest, b"totp/") {
        return Err(LinkTrouble::NotByTime);
    }
    let rest = &rest[b"totp/".len()..];
    let end = rest.iter().position(|b| *b == b'?').unwrap_or(rest.len());
    let (label, settings) = rest.split_at(end);
    if label.is_empty() || link.contains(&b'#') {
        return Err(LinkTrouble::NotALink);
    }
    let settings = settings.get(1..).unwrap_or_default();
    let names: [&[u8]; 5] = [b"secret", b"algorithm", b"digits", b"period", b"issuer"];
    let mut found = [false; 5];
    for setting in settings.split(|b| *b == b'&').filter(|one| !one.is_empty()) {
        let equals = (setting.iter())
            .position(|b| *b == b'=')
            .unwrap_or(setting.len());
        let (name, value) = (
            &setting[..equals],
            setting.get(equals + 1..).unwrap_or_default(),
        );
        let which = (names.iter())
            .position(|one| *one == name)
            .ok_or(LinkTrouble::UnknownSetting)?;
        if std::mem::replace(&mut found[which], true) {
            return Err(LinkTrouble::Twice);
        }
        match which {
            0 if !is_seed(value) => return Err(LinkTrouble::Seed),
            1 if !matches!(value, b"SHA1" | b"SHA256" | b"SHA512") => {
                return Err(LinkTrouble::Algorithm);
            }
            2 if !matches!(value, b"6" | b"8") => return Err(LinkTrouble::Digits),
            3 => {
                let period = (std::str::from_utf8(value).ok())
                    .filter(|text| text.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(|text| text.parse::<u32>().ok());
                if !period.is_some_and(|seconds| (15..=120).contains(&seconds)) {
                    return Err(LinkTrouble::Period);
                }
            }
            _ => {}
        }
    }
    if found[0] {
        Ok(())
    } else {
        Err(LinkTrouble::Seed)
    }
}

/// Base32, with or without its padding, that gives whole bytes.
fn is_seed(value: &[u8]) -> bool {
    let end = (value.iter())
        .rposition(|b| *b != b'=')
        .map_or(0, |at| at + 1);
    let seed = &value[..end];
    !seed.is_empty()
        && (seed.iter()).all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(b))
        && matches!(seed.len() % 8, 0 | 2 | 4 | 5 | 7)
}

/// The private half of the key that this phone seals with.
pub struct DepositKey(Zeroizing<[u8; 32]>);

impl DepositKey {
    /// Takes the raw X25519 key, and overwrites it where it was.
    pub fn take(from: &mut [u8; 32]) -> Self {
        let taken = Self(Zeroizing::new(*from));
        from.zeroize();
        taken
    }
}

/// What is to be sealed, for whom, and what it's bound to. It comes in [`Order::Seal`](crate::Order::Seal).
#[derive(Clone, PartialEq, Eq)]
pub struct ToSeal {
    /// The vault's key.
    pub(crate) recipient: [u8; 32],
    pub(crate) info: &'static [u8],
    pub(crate) bound_to: Vec<u8>,
    pub(crate) what: What,
}

/// It names the kind only. The rest is no secret, but nobody needs it in a log.
impl fmt::Debug for ToSeal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match &self.what {
            What::Key { .. } => "a key",
            What::Login => "a login",
            What::Sudo => "a password for sudo",
            What::Fields(_) => "the key of a service",
            What::New(_) => "a new value for a saved key",
        };
        write!(f, "ToSeal({what})")
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum What {
    /// The vault's rules for a key ask for its name and its place.
    Key {
        name: String,
        place: Place,
    },
    Login,
    Sudo,
    Fields(Vec<FieldName>),
    /// It takes the place of a saved value. The shared rules have looked at it, and say how it's laid out.
    New(Material),
}

/// What is sealed. Nobody but the vault can open it.
#[derive(Clone, PartialEq, Eq)]
pub struct Sealed {
    pub(crate) enc: Vec<u8>,
    pub(crate) ciphertext: Vec<u8>,
}

impl fmt::Debug for Sealed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sealed({} bytes)", self.ciphertext.len())
    }
}

/// Why nothing was sealed. It says nothing about the value but what a form says, too.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CantSeal {
    /// This field can't be used as it is.
    Field(Field, ValueTrouble),
    /// This field is empty.
    Empty(Field),
    /// All of it together is more than the vault takes.
    TooLong,
    /// These are the values of another form.
    OtherForm,
    /// The vault's key isn't one.
    NoKey,
}

/// Seals the values for one vault, once.
///
/// `random` has to be 32 new bytes from Android's own source each time. **The same ones twice would give both values away.**
/// `values` and `random` are overwritten, whatever the end.
///
/// The result belongs into [`Secrets::sealed`](crate::Secrets::sealed). A second seal for the same saving would be another
/// secret to the vault, so there's only one.
pub fn seal(
    to_seal: &ToSeal,
    values: Values,
    phone: &DepositKey,
    random: [u8; 32],
) -> Result<Sealed, CantSeal> {
    let mut random = Once(Some(Zeroizing::new(random)));
    let plain = plain(&to_seal.what, &values)?;
    drop(values);
    let recipient =
        <Suite as Kem>::PublicKey::from_bytes(&to_seal.recipient).map_err(|_| CantSeal::NoKey)?;
    let own = <Suite as Kem>::PrivateKey::from_bytes(&*phone.0).map_err(|_| CantSeal::NoKey)?;
    let public = Suite::sk_to_pk(&own);
    let (enc, ciphertext) = single_shot_seal_with_rng::<ChaCha20Poly1305, HkdfSha256, Suite>(
        &OpModeS::Auth((own, public)),
        &recipient,
        to_seal.info,
        &plain,
        &to_seal.bound_to,
        &mut random,
    )
    .map_err(|_| CantSeal::NoKey)?;
    if ciphertext.len() > limits::CIPHERTEXT {
        return Err(CantSeal::TooLong);
    }
    Ok(Sealed {
        enc: enc.to_bytes().to_vec(),
        ciphertext,
    })
}

/// The bytes that are sealed. Their room is made once, because a list that grows leaves its content behind in memory.
fn plain(what: &What, values: &Values) -> Result<Zeroizing<Vec<u8>>, CantSeal> {
    match (what, values) {
        (What::Key { name, place }, Values::Key(key)) => {
            let key = checked(key, Field::Key)?;
            // The last word: with the name and the place, by the rules that the computers use it by.
            check_admissible(key, name, &place_of(place)).map_err(|why| {
                let trouble = match why {
                    MaterialRefusal::Empty => return CantSeal::Empty(Field::Key),
                    MaterialRefusal::TooShort => ValueTrouble::TooShort { least: MIN_KEY_LEN },
                    MaterialRefusal::SubstringOfPlaceholder => ValueTrouble::Placeholder,
                    MaterialRefusal::NonVisibleHeaderByte => ValueTrouble::CantBeSent,
                };
                CantSeal::Field(Field::Key, trouble)
            })?;
            Ok(framed(&[key]))
        }
        (
            What::Login,
            Values::Login {
                user,
                password,
                link,
            },
        ) => {
            if user.0.is_empty() && password.0.is_empty() {
                return Err(CantSeal::Empty(Field::Password));
            }
            let optional = |value, field| match checked(value, field) {
                Err(CantSeal::Empty(_)) => Ok(&[][..]),
                other => other,
            };
            Ok(framed(&[
                optional(user, Field::User)?,
                optional(password, Field::Password)?,
                optional(link, Field::Link)?,
            ]))
        }
        (What::New(Material::ApiKeyTrimAscii), Values::Key(key)) => {
            Ok(framed(&[filled(key.0.trim_ascii(), Field::Key)?]))
        }
        (
            What::New(Material::Login {
                username,
                codes_address,
            }),
            Values::Login { password, .. },
        ) => Ok(framed(&[
            username.as_bytes(),
            filled(&password.0, Field::Password)?,
            codes_address.as_bytes(),
        ])),
        (What::Sudo, Values::Sudo(password)) => Ok(framed(&[checked(password, Field::Sudo)?])),
        (What::Fields(names), Values::Fields(all)) => {
            if !names.iter().eq(all.iter().map(|(name, _)| name)) {
                return Err(CantSeal::OtherForm);
            }
            fields(all)
        }
        _ => Err(CantSeal::OtherForm),
    }
}

fn filled(value: &[u8], field: Field) -> Result<&[u8], CantSeal> {
    match value {
        [] => Err(CantSeal::Empty(field)),
        value => Ok(value),
    }
}

/// The part of a value that is sealed, if it can be.
fn checked(value: &Typed, field: Field) -> Result<&[u8], CantSeal> {
    let bytes = match field {
        // A line break that came along with a pasted key can't be sent. In a password it may be meant.
        Field::Key => value.0.trim_ascii(),
        _ => &value.0,
    };
    if bytes.is_empty() {
        return Err(CantSeal::Empty(field));
    }
    match trouble(bytes, &field) {
        Some(trouble) => Err(CantSeal::Field(field, trouble)),
        None => Ok(bytes),
    }
}

/// The place in the words of the library. It doesn't know "Sign in with this token", where the key is encoded before it goes
/// into a header. So any character can be in it, as in a query.
fn place_of(place: &Place) -> Location {
    match place {
        Place::Bearer => Location::Bearer,
        Place::Header(name) => Location::Header(name.clone()),
        Place::SignIn(name) | Place::Query(name) => Location::Query(name.clone()),
        Place::Json(pointer) => Location::Json(pointer.clone()),
    }
}

fn framed(values: &[&[u8]]) -> Zeroizing<Vec<u8>> {
    let length: usize = values.iter().map(|value| 8 + value.len()).sum();
    let mut all = Zeroizing::new(Vec::with_capacity(8 + PLAINTEXT.len() + length));
    push(&mut all, PLAINTEXT);
    values.iter().for_each(|value| push(&mut all, value));
    all
}

/// One field: its length in eight bytes, the smallest first, and then itself.
pub(crate) fn push(all: &mut Vec<u8>, field: &[u8]) {
    all.extend_from_slice(&(field.len() as u64).to_le_bytes());
    all.extend_from_slice(field);
}

/// The fields of a service's key, as the JSON that the vault wants: their names and what stands in them, as it was typed.
fn fields(all: &[(FieldName, Typed)]) -> Result<Zeroizing<Vec<u8>>, CantSeal> {
    // An escaped character takes at most six bytes for one.
    let length: usize = (all.iter())
        .map(|(name, value)| 6 * (name.name.len() + value.0.len()) + 6)
        .sum();
    let mut json = Zeroizing::new(Vec::with_capacity(length + 2));
    json.push(b'{');
    for (place, (name, value)) in all.iter().enumerate() {
        let field = || Field::Part(name.clone());
        if value.0.trim_ascii().is_empty() {
            return Err(CantSeal::Empty(field()));
        }
        let text = (std::str::from_utf8(&value.0))
            .map_err(|_| CantSeal::Field(field(), ValueTrouble::NotText))?;
        if let Some(trouble) = trouble(value.0.trim_ascii(), &field()) {
            return Err(CantSeal::Field(field(), trouble));
        }
        if place > 0 {
            json.push(b',');
        }
        // Writing into the room that is there makes no copy, and a text can always be written.
        let _ = serde_json::to_writer(&mut *json, &*name.name);
        json.push(b':');
        let _ = serde_json::to_writer(&mut *json, text);
    }
    json.push(b'}');
    Ok(json)
}

/// Randomness for exactly one seal.
struct Once(Option<Zeroizing<[u8; 32]>>);

impl rand_core::TryRng for Once {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        let mut four = [0; 4];
        self.try_fill_bytes(&mut four)?;
        Ok(u32::from_le_bytes(four))
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        let mut eight = [0; 8];
        self.try_fill_bytes(&mut eight)?;
        Ok(u64::from_le_bytes(eight))
    }

    fn try_fill_bytes(&mut self, to: &mut [u8]) -> Result<(), Infallible> {
        let random = self.0.take();
        // The library asks once, for the 32 bytes that its new key is made from. If a later version asked for more, going on
        // with bytes that aren't random would open the seal to everybody.
        let random = random.filter(|random| random.len() == to.len());
        to.copy_from_slice(&*random.expect("one seal takes 32 random bytes, once"));
        Ok(())
    }
}

impl rand_core::TryCryptoRng for Once {}
