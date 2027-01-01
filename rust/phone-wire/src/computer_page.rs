//! The pairing evidence in a computer page, independent of anything displayed on it.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::answer::body;

/// A question to Callosum for the computer's device page.
pub const COMPUTER_PAGE_READ: &str = "callosum.computer_page_read";

/// Identifies both sides of the remote pairing. The caller must match the fingerprints to its session.
pub struct PagePairing {
    /// The computer's static-key fingerprint, not its full transport key.
    pub computer: String,
    /// The phone's device fingerprint, as the computer names it.
    pub phone: String,
    /// The remote id from the self row, with its original text.
    pub pairing_id: String,
}

#[derive(Deserialize)]
struct Page<'a> {
    #[serde(borrow)]
    computer: &'a RawValue,
    phone: String,
    #[serde(borrow)]
    devices: Vec<&'a RawValue>,
}

#[derive(Deserialize)]
struct Computer {
    fingerprint: String,
}

#[derive(Deserialize)]
struct Device<'a> {
    fingerprint: String,
    class: String,
    #[serde(borrow)]
    can: &'a RawValue,
    pairing_id: String,
}

#[derive(Deserialize)]
struct Can {
    unpair: String,
}

/// Read from the original JSON: materializing a map would hide repeated identity fields.
pub fn read_page_pairing(bytes: &[u8]) -> Option<PagePairing> {
    let Page {
        computer,
        phone,
        devices,
    } = read_object(body(bytes).ok()?)?;
    let Computer {
        fingerprint: computer,
    } = read_object(computer)?;
    if !is_fingerprint(&computer) || !is_fingerprint(&phone) {
        return None;
    }

    let mut fingerprints = BTreeSet::new();
    let mut self_id = None;
    for row in devices {
        let Device {
            fingerprint,
            class,
            can,
            pairing_id,
        } = read_object(row)?;
        let Can { unpair } = read_object(can)?;
        let is_phone = fingerprint == phone;
        if !is_fingerprint(&fingerprint) || !fingerprints.insert(fingerprint) {
            return None;
        }
        if is_phone != (unpair == "self") || (is_phone && class != "phone") {
            return None;
        }
        if !(1..=128).contains(&pairing_id.len())
            || !pairing_id.bytes().all(|byte| (b' '..=b'~').contains(&byte))
        {
            return None;
        }
        if is_phone {
            self_id = Some(pairing_id);
        }
    }
    Some(PagePairing {
        computer,
        phone,
        pairing_id: self_id?,
    })
}

fn read_object<'a, T: Deserialize<'a>>(raw: &'a RawValue) -> Option<T> {
    // Serde also accepts positional arrays for structs; the page identifies its members by name.
    if !raw.get().starts_with('{') {
        return None;
    }
    serde_json::from_str(raw.get()).ok()
}

fn is_fingerprint(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMPUTER: &str = "8cc5e76e360c2208d19ea6a490354c2f";
    const PHONE: &str = "fbb9909c372069e8fb2edcbd4ef1f17a";
    const OTHER: &str = "00000000000000000000000000000000";
    const PAIRING: &str = "00000000-0000-4000-8000-000000000022:0";

    fn page(rows: &str) -> String {
        format!(
            r#"{{"computer":{{"fingerprint":"{COMPUTER}"}},"phone":"{PHONE}","devices":[{rows}]}}"#
        )
    }

    fn row(fingerprint: &str, class: &str, unpair: &str) -> String {
        row_with_id(fingerprint, class, unpair, PAIRING)
    }

    fn row_with_id(fingerprint: &str, class: &str, unpair: &str, pairing_id: &str) -> String {
        let pairing_id = serde_json::to_string(pairing_id).expect("encode pairing id");
        format!(
            r#"{{"fingerprint":"{fingerprint}","class":"{class}","can":{{"unpair":"{unpair}"}},"pairing_id":{pairing_id}}}"#
        )
    }

    fn page_forms(bare: String) -> [String; 2] {
        let envelope = format!(r#"{{"result":{bare}}}"#);
        [bare, envelope]
    }

    #[test]
    fn page_pairing_reads_only_the_identity() {
        let own = row(PHONE, "phone", "self");
        let other = row_with_id(OTHER, "computer", "yes", "other-pairing");
        for rows in [format!("{own},{other}"), format!("{other},{own}")] {
            for input in page_forms(page(&rows)) {
                let evidence = read_page_pairing(input.as_bytes()).expect("valid identity");
                assert_eq!(evidence.computer, COMPUTER);
                assert_eq!(evidence.phone, PHONE);
                assert_eq!(evidence.pairing_id, PAIRING, "{input}");
            }
        }
    }

    #[test]
    fn page_pairing_preserves_spaces_around_the_self_id() {
        let padded = format!(" {PAIRING} ");
        for input in page_forms(page(&row_with_id(PHONE, "phone", "self", &padded))) {
            let evidence = read_page_pairing(input.as_bytes()).expect("valid padded id");
            assert_eq!(evidence.pairing_id, padded);
        }
    }

    #[test]
    fn page_pairing_refuses_absent_or_conflicting_self_markers() {
        let own = row(PHONE, "phone", "self");
        for rows in [
            String::new(),
            row(OTHER, "phone", "yes"),
            row(PHONE, "phone", "yes"),
            row(PHONE, "computer", "self"),
            row(OTHER, "phone", "self"),
            format!("{own},{own}"),
            format!("{own},{}", row(OTHER, "phone", "self")),
            format!("{own},{0},{0}", row(OTHER, "computer", "yes")),
        ] {
            assert!(
                read_page_pairing(page(&rows).as_bytes()).is_none(),
                "{rows}"
            );
        }
    }

    #[test]
    fn page_pairing_refuses_malformed_or_repeated_identity_members() {
        let valid = page(&row(PHONE, "phone", "self"));
        for (from, to) in [
            (r#""computer":"#, r#""computer":{},"computer":"#),
            (r#""phone":"#, r#""phone":"ignored","phone":"#),
            (r#""devices":"#, r#""devices":[],"devices":"#),
            (
                r#""fingerprint":"#,
                r#""fingerprint":"ignored","fingerprint":"#,
            ),
            (r#""class":"#, r#""class":"ignored","class":"#),
            (r#""can":"#, r#""can":{},"can":"#),
            (r#""unpair":"#, r#""unpair":"ignored","unpair":"#),
            (
                r#""pairing_id":"#,
                r#""pairing_id":"ignored","pairing_id":"#,
            ),
            (r#"{"unpair":"self"}"#, r#"["self"]"#),
            (r#""class":"phone""#, r#""class":true"#),
            (COMPUTER, "8CC5E76E360C2208D19EA6A490354C2F"),
            (PHONE, "not-a-fingerprint"),
        ] {
            let bad = valid.replacen(from, to, 1);
            assert_ne!(bad, valid);
            assert!(read_page_pairing(bad.as_bytes()).is_none(), "{bad}");
        }
        let bad_device =
            valid.replace(&format!(r#""fingerprint":"{PHONE}""#), r#""fingerprint":9"#);
        assert!(read_page_pairing(bad_device.as_bytes()).is_none());
    }

    #[test]
    fn page_pairing_refuses_a_repeated_fingerprint_in_the_device_row() {
        let own = row(PHONE, "phone", "self");
        let fingerprint = format!(r#""fingerprint":"{PHONE}""#);
        let repeated = own.replacen(&fingerprint, &format!("{fingerprint},{fingerprint}"), 1);
        assert_ne!(repeated, own);
        for input in page_forms(page(&repeated)) {
            assert!(read_page_pairing(input.as_bytes()).is_none(), "{input}");
        }
    }

    #[test]
    fn page_pairing_refuses_a_repeated_result_in_the_envelope() {
        let bare = page(&row(PHONE, "phone", "self"));
        let envelope = format!(r#"{{"result":{bare},"result":{bare}}}"#);
        assert!(
            read_page_pairing(envelope.as_bytes()).is_none(),
            "{envelope}"
        );
    }

    #[test]
    fn page_pairing_enforces_printable_id_boundaries() {
        let max = "~".repeat(128);
        for id in [" ", &max] {
            for input in page_forms(page(&row_with_id(PHONE, "phone", "self", id))) {
                let evidence = read_page_pairing(input.as_bytes()).expect("valid printable id");
                assert_eq!(evidence.pairing_id, id);
            }
        }

        let too_long = "~".repeat(129);
        for id in ["", "\n", "\u{7f}", &too_long] {
            for input in page_forms(page(&row_with_id(PHONE, "phone", "self", id))) {
                assert!(read_page_pairing(input.as_bytes()).is_none(), "{input}");
            }
        }
    }
}
