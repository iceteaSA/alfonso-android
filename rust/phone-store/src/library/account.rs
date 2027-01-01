//! The signed-in account, a sign-in that is under way, and the phone's own keys. All of it is sealed.

use cortexkit_fed_client::enrollment::{EnrollmentStore, PairJoinResult, enrollment_account};
use cortexkit_fed_client::{CredentialStore, StoreError};
use fed_core::identity::{DeviceKeypair, PushSealKeypair};
use fed_core::rdv::AccountSigningKeyPin;
use phone_merge::Millis;
use rusqlite::{Connection, OptionalExtension as _, params};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize as _, Zeroizing};

use super::{LibraryStore, failed, noticed, refused};
use crate::error::Error;
use crate::seal::{OpenKey, Place};
use crate::sent::lock;

pub(super) const ACCOUNT: Place<'static> = Place {
    table: "account",
    column: "content",
    row: "1",
};
pub(super) const ADDRESS: Place<'static> = Place {
    table: "account_address",
    column: "content",
    row: "1",
};
pub(super) const SIGN_IN_BEGUN: Place<'static> = Place {
    table: "sign_in_begun",
    column: "content",
    row: "1",
};
pub(super) const DEVICE_KEY: Place<'static> = Place {
    table: "device_key",
    column: "content",
    row: "1",
};
const DEPOSIT_KEY: Place<'static> = Place {
    table: "deposit_key",
    column: "content",
    row: "1",
};

/// The names of the lines in the table `enrollment`.
const PENDING: &str = "pending";
const TRANSITION: &str = "transition";
const PAIR_RESULT: &str = "pair_result";

/// One sign-in, whole. Sealed as one value, so that a token can never stand beside the key of another account.
#[derive(Serialize, Deserialize)]
pub(super) struct Account {
    pub token: String,
    pub account: String,
    pub key_id: String,
    pub public_key: String,
}

/// Whose address is kept, and the address.
#[derive(Serialize, Deserialize)]
struct SignedInAs<T> {
    account: T,
    address: T,
}

impl Drop for Account {
    fn drop(&mut self) {
        self.token.zeroize();
    }
}

impl Account {
    pub fn seal(&self, key: &OpenKey) -> Result<Vec<u8>, Error> {
        // With enough room from the beginning, or parts of the token would stay behind in the memory each time it grows.
        let strings = [&self.token, &self.account, &self.key_id, &self.public_key];
        let room = 256 + strings.iter().map(|text| 2 * text.len()).sum::<usize>();
        let mut bytes = Zeroizing::new(Vec::with_capacity(room));
        serde_json::to_writer(&mut *bytes, self)
            .map_err(|_| Error::System("an account can't be written".into()))?;
        key.seal(&ACCOUNT, &bytes)
    }

    pub(super) fn read(connection: &Connection, key: &OpenKey) -> Result<Option<Self>, Error> {
        let query = "SELECT content FROM account";
        let sealed: Option<Vec<u8>> = connection
            .query_row(query, [], |row| row.get(0))
            .optional()?;
        let Some(sealed) = sealed else {
            return Ok(None);
        };
        let bytes = key.open(&ACCOUNT, &sealed)?;
        // The seal says that these bytes are ours.
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| Error::SealBroken)
    }
}

/// A new token that the service has given and that couldn't be saved. The service may refuse the old one from now on, so
/// losing this one would sign the person out.
pub(super) struct UnsavedRenewal {
    /// The one that is still in the file.
    old: Zeroizing<String>,
    new: Zeroizing<String>,
}

impl LibraryStore {
    /// Puts a new token in the place of `old`, and says whether that was the one in the file.
    fn replace_token(&self, old: &str, new: &str) -> Result<bool, Error> {
        self.sent.with_key(|key| {
            self.sent.write(|transaction| {
                let Some(mut account) = Account::read(transaction, key)? else {
                    return Ok(false);
                };
                if account.token != old {
                    return Ok(false);
                }
                account.token.zeroize();
                account.token = new.into();
                transaction.execute("UPDATE account SET content = ?1", [account.seal(key)?])?;
                Ok(true)
            })
        })
    }

    pub(super) fn read_account(&self) -> Result<Option<Account>, Error> {
        self.sent.with_key(|key| {
            let read = |connection: &Connection| Account::read(connection, key);
            self.sent.file.read(read)
        })
    }

    /// The id of the account that this phone belongs to.
    pub fn own_account(&self) -> Result<Option<String>, Error> {
        let account = self.read_account()?;
        Ok(account.map(|account| account.account.clone()))
    }

    /// Gets the token and the names the account answered about from the same account row.
    #[allow(clippy::type_complexity)]
    pub fn for_device_rename(
        &self,
    ) -> Result<Option<(Zeroizing<String>, Option<String>, Option<String>)>, Error> {
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                let Some(mut account) = Account::read(connection, key)? else {
                    return Ok(None);
                };
                let (known, refused) = connection.query_row(
                    "SELECT known_name, refused_name FROM account",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                Ok(Some((
                    Zeroizing::new(std::mem::take(&mut account.token)),
                    known,
                    refused,
                )))
            })
        })
    }

    /// An answer from the service counts only for the sign-in that asked for it.
    pub fn keep_device_rename_answer(
        &self,
        token: &str,
        name: &str,
        accepted: bool,
    ) -> Result<(), Error> {
        self.sent.with_key(|key| {
            self.sent.write(|transaction| {
                if Account::read(transaction, key)?.is_some_and(|account| account.token == token) {
                    let sql = if accepted {
                        "UPDATE account SET known_name = ?1, refused_name = NULL"
                    } else {
                        "UPDATE account SET refused_name = ?1"
                    };
                    transaction.execute(sql, [name])?;
                }
                Ok(())
            })
        })
    }

    /// Changing the name lets the phone try the old name again, if the person later changes back.
    pub fn forget_refused_device_name(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute(
                "UPDATE account SET refused_name = NULL WHERE refused_name IS NOT NULL",
                [],
            )?;
            Ok(())
        })
    }

    fn read_enrollment(&self, name: &str) -> Result<Option<Zeroizing<Vec<u8>>>, StoreError> {
        let read = self.sent.with_key(|key| {
            let sealed = self.sent.file.read(|connection| {
                let query = "SELECT content FROM enrollment WHERE name = ?1";
                let sealed = connection.query_row(query, [name], |row| row.get::<_, Vec<u8>>(0));
                Ok(sealed.optional()?)
            })?;
            sealed
                .map(|sealed| key.open(&enrollment(name), &sealed))
                .transpose()
        });
        read.map_err(failed)
    }

    fn write_enrollment(&self, name: &str, bytes: &[u8]) -> Result<(), StoreError> {
        let written = self
            .sent
            .with_key(|key| key.seal(&enrollment(name), bytes))
            .and_then(|sealed| {
                self.sent.write(|transaction| {
                    transaction.execute(
                        "REPLACE INTO enrollment (name, content) VALUES (?1, ?2)",
                        params![name, sealed],
                    )?;
                    Ok(())
                })
            });
        written.map_err(failed)
    }

    /// It needs no key, so what can't be opened any more can still be thrown away.
    fn delete_enrollment(&self, name: &str) -> Result<(), StoreError> {
        let deleted = self.sent.write(|transaction| {
            transaction.execute("DELETE FROM enrollment WHERE name = ?1", [name])?;
            Ok(())
        });
        deleted.map_err(failed)
    }

    /// Keeps a sign-in for which the person still has to type a code, in place of an earlier one. They leave the app to find
    /// the code in their mail, and Android may end the app meanwhile. What is in `content` is the caller's own business; it
    /// is sealed. From `good_until` on, in Unix milliseconds, it's worth nothing any more.
    ///
    /// The library knows nothing of this. Its `EnrollmentStore` begins only after the code.
    pub fn keep_sign_in_begun(&self, content: &[u8], good_until: Millis) -> Result<(), Error> {
        let sealed = self
            .sent
            .with_key(|key| key.seal(&SIGN_IN_BEGUN, content))?;
        self.sent.write(|transaction| {
            transaction.execute(
                "REPLACE INTO sign_in_begun (id, content, good_until) VALUES (1, ?1, ?2)",
                params![sealed, good_until],
            )?;
            Ok(())
        })
    }

    /// What [`keep_sign_in_begun`](Self::keep_sign_in_begun) has kept, while it's still good.
    pub fn sign_in_begun(&self) -> Result<Option<Zeroizing<Vec<u8>>>, Error> {
        self.sent.with_key(|key| {
            let sealed = self.sent.file.read(|connection| {
                let query = "SELECT content FROM sign_in_begun WHERE good_until > ?1";
                let sealed =
                    connection.query_row(query, [self.now()], |row| row.get::<_, Vec<u8>>(0));
                Ok(sealed.optional()?)
            })?;
            sealed
                .map(|sealed| key.open(&SIGN_IN_BEGUN, &sealed))
                .transpose()
        })
    }

    /// Deletes it: the code was right, or the person has given up. It needs no key.
    pub fn forget_sign_in_begun(&self) -> Result<(), Error> {
        self.sent.write(|transaction| {
            transaction.execute("DELETE FROM sign_in_begun", [])?;
            Ok(())
        })
    }

    /// Keeps the address of the last sign-in, sealed, beside the account that it was for. Without one, that of an earlier sign-in goes.
    /// The phone may not belong to that account yet, or never will.
    pub fn keep_account_address(&self, account: &str, address: Option<&str>) -> Result<(), Error> {
        let Some(address) = address else {
            return self.sent.write(|transaction| {
                transaction.execute("DELETE FROM account_address", [])?;
                Ok(())
            });
        };
        let bytes = serde_json::to_vec(&SignedInAs { account, address })
            .map_err(|_| Error::System("an address can't be written".into()))?;
        let bytes = Zeroizing::new(bytes);
        let sealed = self.sent.with_key(|key| key.seal(&ADDRESS, &bytes))?;
        self.sent.write(|transaction| {
            let query = "REPLACE INTO account_address (id, content) VALUES (1, ?1)";
            transaction.execute(query, [&sealed])?;
            Ok(())
        })
    }

    /// The address with which the person has signed in to the account that the phone belongs to. `None` when it isn't known: they have
    /// signed in without a mail, or another request has brought the phone into another account.
    pub fn account_address(&self) -> Result<Option<String>, Error> {
        self.sent.with_key(|key| {
            self.sent.file.read(|connection| {
                let query = "SELECT content FROM account_address";
                let sealed: Option<Vec<u8>> = connection
                    .query_row(query, [], |row| row.get(0))
                    .optional()?;
                let (Some(sealed), Some(account)) = (sealed, Account::read(connection, key)?)
                else {
                    return Ok(None);
                };
                let bytes = key.open(&ADDRESS, &sealed)?;
                let its: SignedInAs<String> =
                    serde_json::from_slice(&bytes).map_err(|_| Error::SealBroken)?;
                Ok((its.account == account.account).then_some(its.address))
            })
        })
    }

    /// The phone's own keys. `None` before the first sign-in.
    ///
    /// [`Error::Locked`] and [`Error::SealBroken`] never mean that there are none. After the second one, the keys are lost
    /// for good, and [`Sent::start_over`](crate::Sent::start_over) is the only way on: new keys need a new file.
    pub fn device_keys(&self) -> Result<Option<DeviceKeypair>, Error> {
        self.sent.with_key(|key| {
            let read = |connection: &Connection| read_device_keys(connection, key);
            self.sent.file.read(read)
        })
    }

    /// This phone's fingerprint, by which computers name it. `None` before the first sign-in.
    pub fn own_fingerprint(&self) -> Result<Option<String>, Error> {
        let keys = self.device_keys()?;
        Ok(keys.map(|keys| keys.public().fingerprint()))
    }

    /// A demo account opens without enrollment, so its phone needs an identity before the driver starts.
    pub fn opening_fingerprint(&self) -> Result<Option<String>, Error> {
        if self.is_of_a_demo
            && let Ok(keys) = self.device_keys_or_new()
        {
            return Ok(Some(keys.public().fingerprint()));
        }
        self.own_fingerprint()
    }

    /// The id by which the account names this phone: its X25519 key in small hex digits. `None` before the first sign-in.
    pub fn own_device_id(&self) -> Result<Option<String>, Error> {
        let keys = self.device_keys()?;
        Ok(keys.map(|keys| keys.public().to_hex()))
    }

    /// The phone's own keys, made and saved now if there are none yet. For the beginning of a sign-in. They stay the same
    /// until [`Sent::start_over`](crate::Sent::start_over).
    ///
    /// The [key for deposits](Self::deposit_key) is made in the same step.
    pub fn device_keys_or_new(&self) -> Result<DeviceKeypair, Error> {
        if let Some(keys) = self.device_keys()? {
            return Ok(keys);
        }
        // An app's own kind of key. It sorts below every computer's, and only the lower one of two devices may open the
        // way over the relay, which a phone always has to do itself.
        let new = DeviceKeypair::generate_for_app()
            .map_err(|_| Error::System("the system has no random numbers".into()))?;
        let bytes = new
            .secret_bytes()
            .map_err(|_| Error::System("the new keys can't be written".into()))?;
        self.sent.with_key(|key| {
            let sealed = key.seal(&DEVICE_KEY, &bytes)?;
            let deposits = PushSealKeypair::generate();
            let deposits = key.seal(&DEPOSIT_KEY, &deposits.secret_bytes())?;
            self.sent.write(|transaction| {
                // Another thread may have been first. Then its keys count.
                if let Some(keys) = read_device_keys(transaction, key)? {
                    return Ok(keys);
                }
                transaction.execute(
                    "INSERT INTO device_key (id, content) VALUES (1, ?1)",
                    [&sealed],
                )?;
                transaction.execute(
                    "INSERT INTO deposit_key (id, content) VALUES (1, ?1)",
                    [&deposits],
                )?;
                Ok(new.clone())
            })
        })
    }

    /// The private half of the [key for deposits](Self::deposit_key), as its 32 raw bytes: with it the phone seals what the person types for
    /// a vault. `None` before the first sign-in.
    pub fn deposit_secret(&self) -> Result<Option<Zeroizing<[u8; 32]>>, Error> {
        /// The library gives a private key only in the form of its file. The text is borrowed, so it lies in no second place.
        #[derive(Deserialize)]
        struct KeyFile<'a> {
            private_key_hex: &'a str,
        }
        let Some(pair) = self.deposit_key()? else {
            return Ok(None);
        };
        let file = pair.secret_bytes();
        let file: KeyFile<'_> = serde_json::from_slice(&file).map_err(|_| Error::SealBroken)?;
        let digits = file.private_key_hex.as_bytes();
        let mut key = Zeroizing::new([0; 32]);
        let digit = |sign: u8| char::from(sign).to_digit(16);
        let pairs = digits.as_chunks::<2>().0;
        if digits.len() != 64 {
            return Err(Error::SealBroken);
        }
        for (byte, [high, low]) in key.iter_mut().zip(pairs) {
            let both = digit(*high).zip(digit(*low)).ok_or(Error::SealBroken)?;
            *byte = u8::try_from(both.0 << 4 | both.1).map_err(|_| Error::SealBroken)?;
        }
        Ok(Some(key))
    }

    /// The key with which a vault seals something that only this phone may read. A vault hears its public half together with
    /// the key by which it knows the person's signed yes. `None` before the first sign-in.
    ///
    /// It's a key on X25519 like those for alerts, and has their type for that reason alone.
    pub fn deposit_key(&self) -> Result<Option<PushSealKeypair>, Error> {
        self.sent.with_key(|key| {
            let sealed: Option<Vec<u8>> = self.sent.file.read(|connection| {
                let query = "SELECT content FROM deposit_key";
                Ok(connection
                    .query_row(query, [], |row| row.get(0))
                    .optional()?)
            })?;
            let Some(sealed) = sealed else {
                return Ok(None);
            };
            PushSealKeypair::from_secret_bytes(&key.open(&DEPOSIT_KEY, &sealed)?)
                .map(Some)
                .map_err(|_| Error::SealBroken)
        })
    }
}

pub(super) fn read_device_keys(
    connection: &Connection,
    key: &OpenKey,
) -> Result<Option<DeviceKeypair>, Error> {
    let query = "SELECT content FROM device_key";
    let sealed: Option<Vec<u8>> = connection
        .query_row(query, [], |row| row.get(0))
        .optional()?;
    let Some(sealed) = sealed else {
        return Ok(None);
    };
    DeviceKeypair::from_secret_bytes(&key.open(&DEVICE_KEY, &sealed)?)
        .map(Some)
        .map_err(|_| Error::SealBroken)
}

pub(super) fn enrollment(name: &str) -> Place<'_> {
    Place {
        table: "enrollment",
        column: "content",
        row: name,
    }
}

impl CredentialStore for LibraryStore {
    fn renewal_blocked(&self) -> Result<bool, StoreError> {
        // Only a sign-in that waits. One that was interrupted while it was put in place doesn't count: if nobody finished
        // that, the token would never be renewed again, and the person would be signed out.
        let waits = self.sent.file.read(|connection| {
            let query = "SELECT EXISTS (SELECT 1 FROM enrollment WHERE name = ?1)";
            Ok(connection.query_row(query, [PENDING], |row| row.get(0))?)
        });
        waits.map_err(failed)
    }

    fn renewal_token(&self) -> Result<String, StoreError> {
        match self.read_account().map_err(failed)? {
            Some(mut account) => Ok(std::mem::take(&mut account.token)),
            None => Err(refused("nobody is signed in")),
        }
    }

    fn account_pin(&self) -> Result<Option<(String, AccountSigningKeyPin)>, StoreError> {
        let account = match self.read_account() {
            // The right key is there, and this can't be opened with it: it is damaged for good. The library calls that
            // "no readable account". It asks this at each sign-in, so an error would keep the person out forever.
            Err(Error::SealBroken) => None,
            account => account.map_err(failed)?,
        };
        Ok(account.map(|mut account| {
            let pin = AccountSigningKeyPin {
                key_id: std::mem::take(&mut account.key_id),
                ed25519_pubkey_hex: std::mem::take(&mut account.public_key),
            };
            (std::mem::take(&mut account.account), pin)
        }))
    }

    fn publish_sign_in(&self, token: String, pin: AccountSigningKeyPin) -> Result<(), StoreError> {
        // The readable part of a token names its account.
        let account =
            enrollment_account(&token).map_err(|_| refused("the token doesn't name an account"))?;
        let account = Account {
            token,
            account,
            key_id: pin.key_id,
            public_key: pin.ed25519_pubkey_hex,
        };
        // Held until the end, so that no renewal of the earlier sign-in comes in between.
        let mut unsaved = lock(&self.unsaved_renewal);
        let sealed = self.sent.with_key(|key| account.seal(key));
        let published = sealed.and_then(|sealed| {
            self.sent.write(|transaction| {
                let query = "REPLACE INTO account (id, content) VALUES (1, ?1)";
                transaction.execute(query, [&sealed])?;
                // A later sign-in to the old account must not revive its saved work.
                // Compare the rows directly: the previous account can be unreadable.
                transaction.execute(
                    "UPDATE departures SET state = 'unknown' WHERE account <> ?1 AND state <> 'unknown'",
                    [&account.account],
                )?;
                transaction.execute(
                    "DELETE FROM checklists WHERE account <> ?1",
                    [&account.account],
                )?;
                transaction.execute(
                    "DELETE FROM current_add WHERE account <> ?1",
                    [&account.account],
                )?;
                noticed::joins(transaction, &account.account, self.now())?;
                Ok(())
            })
        });
        published.map_err(failed)?;
        *unsaved = None;
        Ok(())
    }

    fn renew(&self, expected: &str, replacement: String) -> Result<bool, StoreError> {
        let new = Zeroizing::new(replacement);
        let mut unsaved = lock(&self.unsaved_renewal);
        // A token that couldn't be saved can be renewed again. The one in the file is still the one before it.
        let old = match &*unsaved {
            Some(held) if *held.new == expected => held.old.clone(),
            _ => Zeroizing::new(expected.to_owned()),
        };
        match self.replace_token(&old, &new) {
            Ok(replaced) => {
                if replaced {
                    *unsaved = None;
                }
                Ok(replaced)
            }
            Err(error) => {
                // A renewal of some other token must not push out the one that is still needed.
                if unsaved.as_ref().is_none_or(|held| held.old == old) {
                    *unsaved = Some(UnsavedRenewal { old, new });
                }
                Err(failed(error))
            }
        }
    }

    fn persist_renewal(&self) -> Result<(), StoreError> {
        let mut unsaved = lock(&self.unsaved_renewal);
        if let Some(held) = &*unsaved {
            // If the old token isn't in the file any more, somebody has signed in since, and that counts.
            self.replace_token(&held.old, &held.new).map_err(failed)?;
            *unsaved = None;
        }
        Ok(())
    }
}

/// A record that can't be opened with the right key is an error here and stays one. The core can throw it away with
/// `delete_pending` and `delete_transition`, which need no key.
impl EnrollmentStore for LibraryStore {
    fn read_pending(&self) -> Result<Option<Vec<u8>>, StoreError> {
        let bytes = self.read_enrollment(PENDING)?;
        Ok(bytes.map(|mut bytes| std::mem::take(&mut *bytes)))
    }

    fn write_pending(&self, bytes: &[u8]) -> Result<(), StoreError> {
        self.write_enrollment(PENDING, bytes)
    }

    fn delete_pending(&self) -> Result<(), StoreError> {
        self.delete_enrollment(PENDING)
    }

    fn read_transition(&self) -> Result<Option<Vec<u8>>, StoreError> {
        let bytes = self.read_enrollment(TRANSITION)?;
        Ok(bytes.map(|mut bytes| std::mem::take(&mut *bytes)))
    }

    fn write_transition(&self, bytes: &[u8]) -> Result<(), StoreError> {
        self.write_enrollment(TRANSITION, bytes)
    }

    fn delete_transition(&self) -> Result<(), StoreError> {
        self.delete_enrollment(TRANSITION)
    }

    fn mark_enrollment_submission(&self, public_hex: &str) -> Result<(), StoreError> {
        self.mark_challenged_enrollment_submission(public_hex, UNNAMED)
            .map(|_| ())
    }

    fn mark_challenged_enrollment_submission(
        &self,
        public_hex: &str,
        challenge_id: &str,
    ) -> Result<bool, StoreError> {
        let earlier = self.sent.write(|transaction| {
            // One without a name may have been any question. The same key with the same question counts, too: then it's
            // the second attempt, and the first may have arrived.
            let query = "SELECT EXISTS (
                             SELECT 1 FROM enrollment_submissions WHERE challenge IN (?1, ?2))";
            let earlier =
                transaction.query_row(query, [challenge_id, UNNAMED], |row| row.get(0))?;
            transaction.execute(
                "INSERT INTO enrollment_submissions (key, challenge) VALUES (?1, ?2)
                 ON CONFLICT DO NOTHING",
                [public_hex, challenge_id],
            )?;
            Ok(earlier)
        });
        earlier.map_err(failed)
    }

    fn clear_enrollment_submission(&self, public_hex: &str) -> Result<(), StoreError> {
        let cleared = self.sent.write(|transaction| {
            let query = "DELETE FROM enrollment_submissions WHERE key = ?1";
            transaction.execute(query, [public_hex])?;
            Ok(())
        });
        cleared.map_err(failed)
    }

    fn uncertain_enrollment_keys(&self) -> Result<Vec<String>, StoreError> {
        let keys = self.sent.file.read(|connection| {
            let query = "SELECT DISTINCT key FROM enrollment_submissions ORDER BY key";
            let mut statement = connection.prepare(query)?;
            let keys = statement.query_map([], |row| row.get(0))?;
            Ok(keys.collect::<Result<_, _>>()?)
        });
        keys.map_err(failed)
    }

    fn write_pair_join_result(&self, result: &PairJoinResult) -> Result<(), StoreError> {
        let bytes =
            serde_json::to_vec(result).map_err(|error| StoreError::Backend(error.into()))?;
        self.write_enrollment(PAIR_RESULT, &bytes)
    }

    fn read_pair_join_result(&self) -> Result<Option<PairJoinResult>, StoreError> {
        let bytes = self.read_enrollment(PAIR_RESULT)?;
        let result = bytes.map(|bytes| serde_json::from_slice(&bytes));
        result
            .transpose()
            .map_err(|error| StoreError::Backend(error.into()))
    }
}

/// Stands for a question that nobody has named.
const UNNAMED: &str = "";
