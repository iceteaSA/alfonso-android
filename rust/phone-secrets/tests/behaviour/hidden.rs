//! One value is planted into every field, and then everything that comes out of the crate is searched for it.

use std::fmt::{Debug, Write as _};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::support::*;

const PLANTED: &str = "planted-Value-0123456789";

/// Everything that has come out so far, as text.
#[derive(Default)]
struct Seen(String);

impl Seen {
    fn debug(&mut self, what: &impl Debug) {
        writeln!(self.0, "{what:?}\n{what:#?}").unwrap();
    }

    fn all(&mut self, secrets: &mut Secrets) -> Vec<Order> {
        let orders = secrets.orders();
        for order in &orders {
            self.debug(order);
            match order {
                Order::Ask(call) | Order::Change(call) => self.0.push_str(call.params.as_str()),
                Order::Remember(bytes) => {
                    self.0.push_str(&String::from_utf8_lossy(bytes));
                }
                _ => {}
            }
        }
        self.debug(&secrets.page(NOW));
        self.debug(&secrets.sheet());
        self.debug(&*secrets);
        orders
    }
}

#[test]
fn the_value_is_in_nothing_that_comes_out() {
    let mut seen = Seen::default();
    let kinds: [(SecretKind, &[Field]); 3] = [
        (SecretKind::Key, &[Field::Key]),
        (
            SecretKind::Login,
            &[Field::User, Field::Password, Field::Link],
        ),
        (SecretKind::Sudo, &[Field::Sudo]),
    ];
    let link = format!("otpauth://totp/{PLANTED}?secret=JBSWY3DPEHPK3PXP");
    let mut sent = 0;
    for (kind, fields) in kinds {
        for end in [
            End::NotKnown,
            End::Refused("name_exists"),
            End::Answer(PLANTED.as_bytes()),
        ] {
            let mut all = opened(1, &github(&[], &[]));
            let sheet = all.open_form().unwrap();
            all.edit(sheet, Edit::Kind(kind));
            all.edit(sheet, Edit::Name("new".into()));
            all.edit(sheet, Edit::Address(0, "api.example.com".into()));
            all.edit(sheet, Edit::Site(0, "example.com".into()));
            for field in fields {
                let value = if *field == Field::Link {
                    &link
                } else {
                    PLANTED
                };
                seen.debug(&look(&typed(value), field));
                types(&mut all, sheet, field.clone(), value);
            }
            seen.all(&mut all);
            all.save(sheet, FIRST, NOW);
            let orders = seen.all(&mut all);
            ends(
                &mut all,
                &only_call(&orders, "secret.deposit_keys"),
                &keys(0),
            );
            let orders = seen.all(&mut all);
            let [Order::Seal(id, to_seal)] = &orders[..] else {
                panic!("nothing to seal");
            };
            let values = match kind {
                SecretKind::Key => Values::Key(typed(PLANTED)),
                SecretKind::Login => Values::Login {
                    user: typed(PLANTED),
                    password: typed(PLANTED),
                    link: typed(&link),
                },
                _ => Values::Sudo(typed(PLANTED)),
            };
            let sealed = seals(to_seal, values);
            seen.debug(&sealed);
            all.sealed(id, sealed);
            let orders = seen.all(&mut all);
            // An answer with the value in it: a computer that says it back must not bring it into a log.
            let unexpected = all.ended(only_call(&orders, "secret.deposit").id, end, clocks(NOW));
            seen.debug(&unexpected);
            if let Some(unexpected) = unexpected {
                seen.0.push_str(&unexpected.to_string());
            }
            seen.all(&mut all);
            sent += 1;
        }
    }
    // What can't be sealed says why, and not what it was.
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "new");
    all.save(sheet, FIRST, NOW);
    let (_, to_seal) = to_seal(&mut all, 0);
    for value in [
        format!("{PLANTED}\u{1}"),
        format!("{PLANTED}{{{{ck-secret:x}}}}"),
        PLANTED.repeat(1_000),
    ] {
        seen.debug(&seals(&to_seal, Values::Key(typed(&value))).unwrap_err());
        seen.debug(&seals(&to_seal, Values::Sudo(typed(&value))).unwrap_err());
    }
    assert!(sent == 9 && seen.0.len() > 100_000);
    assert!(seen.0.contains("ciphertext_b64url") && seen.0.contains("api.example.com"));
    let bytes = PLANTED.as_bytes();
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let numbers = format!("{bytes:?}");
    let forms = [
        PLANTED.to_owned(),
        STANDARD.encode(bytes),
        hex,
        numbers.trim_matches(['[', ']']).to_owned(),
    ];
    for form in forms {
        assert!(!seen.0.contains(&form), "{form}");
    }
}

/// The caller's own copy is gone when the seal has its own.
#[test]
fn what_is_taken_is_overwritten() {
    let mut bytes = *b"planted";
    drop(Typed::take(&mut bytes));
    assert_eq!(bytes, [0; 7]);
    let mut key = [5; 32];
    drop(DepositKey::take(&mut key));
    assert_eq!(key, [0; 32]);
}
