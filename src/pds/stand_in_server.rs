//! A data server for the tests of a whole save (#2068): one account's
//! records and its commit, on a local port, answering what a save asks -
//! `getLatestCommit`, `getRecord`, `listRecords`, `applyWrites` - the way the
//! reference server does, `swapCommit` and the all-or-nothing batch included.
//!
//! What another session does in the meantime is a [`Server::before_write`]:
//! a change made to the account when the n-th batch arrives, before that
//! batch is judged.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use bevy_symbios_multiuser::auth::AtprotoSession;
use serde_json::{Value, json};

use crate::oauth::OauthRefreshCtx;

/// (collection, rkey) -> value.
pub(crate) type Records = BTreeMap<(String, String), Value>;

type Meanwhile = Box<dyn FnOnce(&mut Records) + Send>;

#[derive(Default)]
struct Account {
    records: Records,
    /// How many commits were made: the latest one's name.
    commits: usize,
    /// How many batches arrived, landed or not.
    batches: usize,
    meanwhile: BTreeMap<usize, Meanwhile>,
    /// Batches whose answer is lost: they land, and the client is told 502.
    lose_answer: Vec<usize>,
}

impl Account {
    fn head(&self) -> String {
        format!("commit-{}", self.commits)
    }
}

pub(crate) struct Server {
    account: Arc<Mutex<Account>>,
    pub client: reqwest::Client,
    pub session: AtprotoSession,
    pub refresh: OauthRefreshCtx,
}

impl Server {
    /// A server for the account `did`, found through the DID cache as a real
    /// one is found through its document. Each test names a DID of its own:
    /// the cache is the process's.
    pub fn start(did: &str) -> Self {
        let account = Arc::new(Mutex::new(Account::default()));
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}", listener.local_addr().expect("addr"));
        let (served, owner) = (Arc::clone(&account), did.to_owned());
        std::thread::spawn(move || {
            for sock in listener.incoming() {
                let Ok(mut sock) = sock else { return };
                let Some((target, body)) = read_request(&mut sock) else {
                    continue;
                };
                let (status, answer) = answer(&served, &owner, &target, &body);
                let _ = sock.write_all(
                    format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                         Content-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                        answer.len()
                    )
                    .as_bytes(),
                );
            }
        });
        crate::pds::xrpc::remember_pds(did, &url);
        Self {
            account,
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .expect("client"),
            session: crate::oauth::stand_in::stand_in_session(did, "owner.test")
                .expect("a session"),
            refresh: crate::oauth::stand_in::stand_in_refresh_ctx().expect("a context"),
        }
    }

    pub fn records(&self) -> Records {
        self.account.lock().expect("unpoisoned").records.clone()
    }

    pub fn batches(&self) -> usize {
        self.account.lock().expect("unpoisoned").batches
    }

    /// Change the account as another session's commit does.
    pub fn edit(&self, change: impl FnOnce(&mut Records)) {
        let mut account = self.account.lock().expect("unpoisoned");
        change(&mut account.records);
        account.commits += 1;
    }

    /// Have `change` land just before the `nth` batch (from 1, over the
    /// server's life) is judged.
    pub fn before_write(&self, nth: usize, change: impl FnOnce(&mut Records) + Send + 'static) {
        let mut account = self.account.lock().expect("unpoisoned");
        account.meanwhile.insert(nth, Box::new(change));
    }

    /// Land the `nth` batch and answer as if it had not.
    pub fn lose_answer(&self, nth: usize) {
        let mut account = self.account.lock().expect("unpoisoned");
        account.lose_answer.push(nth);
    }
}

/// A request's target and body, whole.
fn read_request(sock: &mut std::net::TcpStream) -> Option<(String, String)> {
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 16 * 1024];
    loop {
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if let Some((head, _)) = text.split_once("\r\n\r\n") {
            let wanted: usize = head
                .lines()
                .filter_map(|line| line.split_once(':'))
                .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, len)| len.trim().parse().ok())
                .unwrap_or(0);
            let from = head.len() + 4;
            if bytes.len() >= from + wanted {
                let target = head.split_whitespace().nth(1)?.to_owned();
                let body = String::from_utf8_lossy(&bytes[from..from + wanted]).into_owned();
                return Some((target, body));
            }
        }
        match sock.read(&mut chunk) {
            Ok(0) | Err(_) => return None,
            Ok(read) => bytes.extend_from_slice(&chunk[..read]),
        }
    }
}

fn param(target: &str, name: &str) -> String {
    let url = url::Url::parse(&format!("http://local{target}")).expect("a url");
    url.query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
        .unwrap_or_default()
}

/// The name a version of a record goes by: the same content, the same CID.
fn cid(value: &Value) -> String {
    format!("bafy{:016x}", crate::pds::save_guard::print_of(value))
}

fn answer(account: &Mutex<Account>, did: &str, target: &str, body: &str) -> (&'static str, String) {
    let mut account = account.lock().expect("unpoisoned");
    let key = (param(target, "collection"), param(target, "rkey"));
    if target.contains("sync.getLatestCommit") {
        ("200 OK", json!({ "cid": account.head() }).to_string())
    } else if target.contains("repo.getRecord") {
        match account.records.get(&key) {
            Some(value) => (
                "200 OK",
                json!({ "cid": cid(value), "value": value }).to_string(),
            ),
            None => (
                "400 Bad Request",
                json!({ "error": "RecordNotFound", "message": "" }).to_string(),
            ),
        }
    } else if target.contains("repo.listRecords") {
        let after = param(target, "cursor");
        let page: Vec<Value> = account
            .records
            .iter()
            .filter(|((collection, rkey), _)| *collection == key.0 && *rkey > after)
            .take(100)
            .map(|((collection, rkey), value)| {
                json!({
                    "uri": format!("at://{did}/{collection}/{rkey}"),
                    "cid": cid(value),
                    "value": value,
                })
            })
            .collect();
        let cursor = page
            .last()
            .and_then(|last| last["uri"].as_str())
            .and_then(|uri| uri.rsplit('/').next())
            .map(str::to_owned);
        (
            "200 OK",
            json!({ "records": page, "cursor": cursor }).to_string(),
        )
    } else if target.contains("repo.applyWrites") {
        apply(&mut account, &serde_json::from_str(body).expect("json"))
    } else {
        ("404 Not Found", String::from("{}"))
    }
}

fn apply(account: &mut Account, request: &Value) -> (&'static str, String) {
    account.batches += 1;
    let nth = account.batches;
    if let Some(change) = account.meanwhile.remove(&nth) {
        change(&mut account.records);
        account.commits += 1;
    }
    if let Some(swap) = request["swapCommit"].as_str()
        && swap != account.head()
    {
        return (
            "400 Bad Request",
            json!({ "error": "InvalidSwap", "message": "Commit was at another" }).to_string(),
        );
    }
    let mut after = account.records.clone();
    for write in request["writes"].as_array().expect("writes") {
        let field = |name: &str| write[name].as_str().unwrap_or_default().to_owned();
        let key = (field("collection"), field("rkey"));
        let there = after.contains_key(&key);
        let verb = field("$type");
        // As the reference server: a create over a record, or an update or a
        // delete of none, fails the whole batch.
        if verb.ends_with("#create") == there {
            return (
                "500 Internal Server Error",
                json!({ "error": "InternalServerError", "message": format!("{verb} {key:?}") })
                    .to_string(),
            );
        }
        if verb.ends_with("#delete") {
            after.remove(&key);
        } else {
            after.insert(key, write["value"].clone());
        }
    }
    account.records = after;
    account.commits += 1;
    if account.lose_answer.contains(&nth) {
        return ("502 Bad Gateway", String::from("{}"));
    }
    (
        "200 OK",
        json!({ "commit": { "cid": account.head(), "rev": "r" }, "results": [] }).to_string(),
    )
}
