/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.652954
+ Revised: 	2026/12/28 18:44:23.397515
*/

//! A licence server in memory and the computer that asks it. It answers as Clavren does, with
//! tokens signed by a test key, and can be told to refuse, to fail or to be out of reach. Ported
//! from Clavren's own fake (`crates/clavren-client/tests`).
//!
//! What it cannot do is a broken test, so it panics.

use crate::PRODUCT;
use clavren_client::clock::{Clock, ManualClock};
use clavren_client::store::{MemoryStore, SecretStore, StoreError};
use clavren_client::transport::{Answer, Transport};
use clavren_client::{Client, Config};
use clavren_protocol::check::{check_message, device_hash};
use clavren_protocol::encoding::{decode_array, encode};
use clavren_protocol::token::{self, Claims, TrustedKeys};
use clavren_protocol::trial::{GrantClaims, sign_grant};
use ed25519_dalek::{Signature, SigningKey, VerifyingKey};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use uuid::Uuid;

/// A well-formed key; the server takes any. It opens nothing real.
pub const KEY: &str = "BRN-79YN-44XQ-W025-377Z";

const ACTIVATION: Uuid = Uuid::from_u128(2);
const NONCE: [u8; 32] = [7; 32];

/// What the server does with the next requests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    /// Refuses with this code and HTTP status, such as `invalid_key` and 404.
    Refuse(&'static str, u16),
    /// Never answers.
    Offline,
}

pub struct Server {
    clock: Arc<ManualClock>,
    mode: Mutex<Mode>,
    calls: AtomicU32,
    ends: Mutex<Option<Timestamp>>,
    /// How long the product may be tried, in seconds, when it may be at all.
    trial: Option<i64>,
    device: Mutex<[u8; 32]>,
}

fn held<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    it.lock().unwrap_or_else(PoisonError::into_inner)
}

fn signing() -> SigningKey {
    SigningKey::from_bytes(&[42; 32])
}

fn trusted() -> TrustedKeys {
    TrustedKeys::from([("v1".to_owned(), signing().verifying_key())])
}

impl Server {
    pub fn set(&self, mode: Mode) {
        *held(&self.mode) = mode;
    }

    /// From now on the licence ends then.
    pub fn end_at(&self, at: Timestamp) {
        *held(&self.ends) = Some(at);
    }

    /// Requests that came so far.
    pub fn calls(&self) -> u32 {
        self.calls.load(Ordering::SeqCst)
    }

    fn licence(&self) -> Value {
        let now = self.clock.now();
        let month = now + SignedDuration::from_hours(30 * 24);
        let ends = *held(&self.ends);
        let until = ends.map_or(month, |ends| ends.min(month));
        let claims = Claims {
            iss: "https://licences.example.com".into(),
            aud: PRODUCT.into(),
            sub: Uuid::from_u128(1),
            act: ACTIVATION,
            dev: device_hash(&held(&self.device)),
            lic_exp: ends.map(Timestamp::as_second),
            test: false,
            iat: now.as_second(),
            exp: until.as_second(),
            jti: Uuid::from_u128(3),
        };
        json!({
            "activation": ACTIVATION,
            "token": token::sign(&claims, "v1", &signing()),
            "token_expires_at": until,
            "licence_expires_at": ends,
            "server_time": now,
        })
    }

    /// The whole trial, to the only computer there is.
    fn trial(&self, body: &Value) -> Answer {
        let now = self.clock.now();
        let Some(limit) = self.trial else {
            let body = json!({ "error": "trial_unavailable", "message": "no", "server_time": now });
            return answer(403, body);
        };
        let used = body["used_seconds"].as_i64().expect("the time used").min(limit);
        let claims = GrantClaims {
            iss: "https://licences.example.com".into(),
            aud: PRODUCT.into(),
            cmp: text(body, "computer").to_owned(),
            used,
            limit,
            iat: now.as_second(),
            jti: Uuid::from_u128(9),
        };
        let grant = sign_grant(&claims, "v1", &signing());
        let body = json!({
            "grant": grant, "used_seconds": used, "limit_seconds": limit, "server_time": now
        });
        answer(200, body)
    }

    /// A check counts only when the computer that was activated signed it.
    fn verify(&self, body: &Value) {
        let challenge = Uuid::parse_str(text(body, "challenge")).expect("a challenge");
        let signature = decode_array::<64>(text(body, "signature")).expect("a signature");
        let message = check_message(ACTIVATION, challenge, &NONCE);
        VerifyingKey::from_bytes(&held(&self.device))
            .expect("an activated computer")
            .verify_strict(message.as_bytes(), &Signature::from_bytes(&signature))
            .expect("signed by that computer");
    }
}

fn text<'a>(body: &'a Value, name: &str) -> &'a str {
    body[name].as_str().unwrap_or_else(|| panic!("{name} is missing"))
}

fn answer(status: u16, body: Value) -> Answer {
    Answer { status, body, retry_after: (status == 429).then_some(120) }
}

impl Transport for Server {
    fn page_url(&self, path: &str) -> String {
        format!("https://licences.example.com{path}")
    }

    fn post(&self, path: &str, body: &Value) -> Result<Answer, String> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        let now = self.clock.now();
        match *held(&self.mode) {
            Mode::Offline => return Err("connection refused".to_owned()),
            Mode::Refuse(code, status) => {
                let body = json!({ "error": code, "message": "no", "server_time": now });
                return Ok(answer(status, body));
            }
            Mode::Normal => {}
        }
        if path == "/api/v1/trials" {
            return Ok(self.trial(body));
        }
        if path == "/api/v1/activations" {
            assert_eq!(text(body, "product"), PRODUCT);
            let device = decode_array(text(body, "device_public_key")).expect("a device key");
            *held(&self.device) = device;
            return Ok(answer(201, self.licence()));
        }
        if path.ends_with("/challenges") {
            let challenge = Uuid::from_u128(1000 + u128::from(call));
            let nonce = encode(&NONCE);
            let body = json!({
                "challenge": challenge, "nonce": nonce, "expires_at": now, "server_time": now
            });
            return Ok(answer(200, body));
        }
        self.verify(body);
        Ok(answer(200, self.licence()))
    }
}

/// A computer with its clock and what it saved, and the server it asks.
pub struct Computer {
    pub server: Arc<Server>,
    pub clock: Arc<ManualClock>,
    store: Arc<MemoryStore>,
    /// Whether the program asks for a trial.
    tries: bool,
}

impl Computer {
    /// One that never had a licence, at the real time, where the program asks for no trial.
    #[must_use]
    pub fn new() -> Self {
        Self { tries: false, ..Self::that_tries(None) }
    }

    /// One that never had a licence, where the program asks for the trial of the product: this
    /// long, or none.
    #[must_use]
    pub fn that_tries(trial: Option<Duration>) -> Self {
        let clock = Arc::new(ManualClock::new(Timestamp::now()));
        let server = Server {
            clock: clock.clone(),
            mode: Mutex::default(),
            calls: AtomicU32::new(0),
            ends: Mutex::default(),
            trial: trial.map(|trial| trial.as_secs().cast_signed()),
            device: Mutex::default(),
        };
        Self { server: Arc::new(server), clock, store: Arc::default(), tries: true }
    }

    /// One whose key was activated.
    #[must_use]
    pub fn activated() -> Self {
        let computer = Self::new();
        let done = computer.client().activate(KEY).expect("room in memory");
        assert!(done.is_licensed(), "{done:?}");
        computer
    }

    pub fn wait(&self, days: i64) {
        self.clock.set(self.clock.now() + SignedDuration::from_hours(days * 24));
    }

    /// The program starting on this computer.
    #[must_use]
    pub fn client(&self) -> Arc<Client> {
        self.client_on(Box::new(self.store.clone()))
    }

    /// A program that can't save anything.
    #[must_use]
    pub fn client_on_a_full_disk(&self) -> Arc<Client> {
        self.client_on(Box::new(FullDisk))
    }

    fn client_on(&self, store: Box<dyn SecretStore>) -> Arc<Client> {
        let config = Config::new(PRODUCT, trusted(), "1.0.0");
        let config = if self.tries { config.with_trial_on("a computer") } else { config };
        let transport = Box::new(self.server.clone());
        Arc::new(Client::new(config, store, transport, Box::new(self.clock.clone())))
    }
}

impl Default for Computer {
    fn default() -> Self {
        Self::new()
    }
}

struct FullDisk;

impl SecretStore for FullDisk {
    fn load(&self) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(None)
    }

    fn save(&self, _plain: &[u8]) -> Result<(), StoreError> {
        let source = std::io::Error::from(std::io::ErrorKind::StorageFull);
        Err(StoreError::Io { path: "licence.dat".into(), source })
    }
}
