//! Against a steamclient.so made of Rust functions: its tables have the real layout, with
//! functions only in the slots Valve's headers give them, so a wrong slot is a crash.

use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;

const ME: u64 = 76_561_198_000_000_001;
const APP: u32 = 480;
const CALL: u64 = 99;
const FAST: Patience = Patience {
    interval: Duration::ZERO,
    attempts: 3,
};

/// What the fake client is told and does. Per thread, so tests don't share it.
struct Fake {
    running: bool,
    online: bool,
    received: i32,
    stored: Option<i32>,
    messages: VecDeque<Vec<u8>>,
    log: Vec<String>,
}

thread_local! {
    static FAKE: RefCell<Fake> = const { RefCell::new(Fake {
        running: true,
        online: true,
        received: 1,
        stored: Some(1),
        messages: VecDeque::new(),
        log: Vec::new(),
    }) };
}

fn fake<T>(f: impl FnOnce(&mut Fake) -> T) -> T {
    FAKE.with_borrow_mut(f)
}

fn log(entry: impl Into<String>) {
    fake(|fake| fake.log.push(entry.into()));
}

fn message(kind: c_int, parts: &[&[u8]]) -> Vec<u8> {
    [&kind.to_ne_bytes()[..], &parts.concat()].concat()
}

unsafe extern "C" fn create_pipe(_: *mut Client) -> c_int {
    fake(|fake| c_int::from(fake.running) * 5)
}
unsafe extern "C" fn release_pipe(_: *mut Client, pipe: c_int) -> bool {
    log(format!("release pipe {pipe}"));
    true
}
unsafe extern "C" fn connect(_: *mut Client, pipe: c_int) -> c_int {
    pipe + 1
}
unsafe extern "C" fn release_user(_: *mut Client, pipe: c_int, user: c_int) {
    log(format!("release user {user} of {pipe}"));
}
unsafe extern "C" fn get_user(_: *mut Client, u: c_int, p: c_int, v: *const c_char) -> *mut User {
    // SAFETY: the version is a C string.
    let version = unsafe { CStr::from_ptr(v) };
    assert_eq!((u, p, version), (6, 5, c"SteamUser023"));
    ptr::from_ref(&USER_OBJECT.0).cast_mut()
}
unsafe extern "C" fn get_stats(_: *mut Client, u: c_int, p: c_int, v: *const c_char) -> *mut Stats {
    // SAFETY: the version is a C string.
    let version = unsafe { CStr::from_ptr(v) };
    assert_eq!(
        (u, p, version),
        (6, 5, c"STEAMUSERSTATS_INTERFACE_VERSION013")
    );
    ptr::from_ref(&STATS_OBJECT.0).cast_mut()
}
unsafe extern "C" fn logged_on(_: *mut User) -> bool {
    fake(|fake| fake.online)
}
unsafe extern "C" fn get_steam_id(_: *mut User) -> u64 {
    ME
}
unsafe extern "C" fn set_achievement(_: *mut Stats, name: *const c_char) -> bool {
    // SAFETY: the name is a C string.
    let name = unsafe { CStr::from_ptr(name) }.to_str().unwrap();
    log(format!("set {name}"));
    name != "NOPE"
}
unsafe extern "C" fn store_stats(_: *mut Stats) -> bool {
    log("store");
    fake(|fake| {
        let other_game = (999_u64.to_ne_bytes(), 2_i32.to_ne_bytes());
        fake.messages
            .push_back(message(STATS_STORED, &[&other_game.0, &other_game.1]));
        if let Some(result) = fake.stored {
            let game = u64::from(APP).to_ne_bytes();
            fake.messages
                .push_back(message(STATS_STORED, &[&game, &result.to_ne_bytes()]));
        }
    });
    true
}
unsafe extern "C" fn request_stats(_: *mut Stats, steam_id: u64) -> u64 {
    assert_eq!(steam_id, ME);
    log("request");
    fake(|fake| {
        for call in [CALL + 1, CALL] {
            fake.messages
                .push_back(message(CALL_COMPLETED, &[&call.to_ne_bytes(), &[0; 8]]));
        }
    });
    CALL
}

struct Shared<T>(T);
// SAFETY: the objects are never written to.
unsafe impl<T> Sync for Shared<T> {}

const NO: Unused = ptr::null();
static CLIENT_TABLE: Shared<ClientTable> = Shared(ClientTable {
    create_pipe,
    release_pipe,
    connect_to_global_user: connect,
    create_local_user: NO,
    release_user,
    get_user,
    game_server_to_generic_interface: [NO; 7],
    get_user_stats: get_stats,
});
static USER_TABLE: Shared<UserTable> = Shared(UserTable {
    get_handle: NO,
    logged_on,
    get_steam_id,
});
static STATS_TABLE: Shared<StatsTable> = Shared(StatsTable {
    get_and_set_stats: [NO; 5],
    get_achievement: NO,
    set_achievement,
    clear_achievement: NO,
    get_achievement_and_unlock_time: NO,
    store_stats,
    icon_to_achievement_name: [NO; 5],
    request_user_stats: request_stats,
});
static CLIENT_OBJECT: Shared<Client> = Shared(Interface {
    table: &CLIENT_TABLE.0,
});
static USER_OBJECT: Shared<User> = Shared(Interface {
    table: &USER_TABLE.0,
});
static STATS_OBJECT: Shared<Stats> = Shared(Interface {
    table: &STATS_TABLE.0,
});

unsafe extern "C" fn create_interface(version: *const c_char, _: *mut c_int) -> *mut c_void {
    // SAFETY: the version is a C string.
    assert_eq!(unsafe { CStr::from_ptr(version) }, c"SteamClient020");
    ptr::from_ref(&CLIENT_OBJECT.0).cast_mut().cast()
}
unsafe extern "C" fn get_callback(pipe: c_int, out: *mut Message, _: *mut c_int) -> bool {
    assert_eq!(pipe, 5);
    fake(|fake| {
        let Some(message) = fake.messages.front() else {
            return false;
        };
        let (kind, data) = message.split_at(4);
        // SAFETY: `out` is the caller's; the data stays until `free_callback`.
        unsafe {
            *out = Message {
                user: 6,
                kind: c_int::from_ne_bytes(kind.try_into().unwrap()),
                data: data.as_ptr(),
                size: data.len().try_into().unwrap(),
            };
        }
        true
    })
}
unsafe extern "C" fn free_callback(_: c_int) -> bool {
    fake(|fake| fake.messages.pop_front().is_some())
}
unsafe extern "C" fn get_call_result(
    _: c_int,
    call: u64,
    out: *mut c_void,
    size: c_int,
    kind: c_int,
    failed: *mut bool,
) -> bool {
    assert_eq!((call, size, kind), (CALL, 20, STATS_RECEIVED));
    let result = fake(|fake| fake.received);
    // SAFETY: the buffer is 20 bytes, checked above.
    unsafe {
        out.cast::<u8>()
            .add(8)
            .cast::<[u8; 4]>()
            .write(result.to_ne_bytes());
        *failed = false;
    }
    true
}

fn unlock(steam_id: u64, names: &[&str]) -> (Result<(), Error>, Vec<String>) {
    let exports = Exports {
        create_interface,
        get_callback,
        free_callback,
        get_call_result,
    };
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();
    // SAFETY: the functions above behave as the library's.
    let result = unsafe { unlock_with(exports, FAST, APP, steam_id, &names) };
    (result, fake(|fake| std::mem::take(&mut fake.log)))
}

#[test]
fn unlocks_after_the_stats_have_loaded_and_waits_until_they_are_stored() {
    let (result, log) = unlock(ME, &["A", "B"]);
    result.unwrap();
    let released = ["release user 6 of 5", "release pipe 5"];
    assert_eq!(log[..4], ["request", "set A", "set B", "store"]);
    assert_eq!(log[4..], released);
}

#[test]
fn another_account_or_an_offline_client_is_left_alone() {
    let (result, log) = unlock(ME + 1, &["A"]);
    assert!(matches!(
        result,
        Err(Error::OtherAccount { client: ME, .. })
    ));
    assert_eq!(log.len(), 2, "only released: {log:?}");

    fake(|fake| fake.online = false);
    let (result, log) = unlock(ME, &["A"]);
    assert!(matches!(result, Err(Error::Offline)));
    assert_eq!(log.len(), 2, "only released: {log:?}");
}

#[test]
fn one_bad_name_stores_nothing() {
    let (result, log) = unlock(ME, &["A", "NOPE", "B"]);
    assert!(matches!(result, Err(Error::Achievement(name)) if name == "NOPE"));
    assert!(!log.iter().any(|entry| entry == "store"), "{log:?}");
    let (result, _) = unlock(ME, &["A\0B"]);
    assert!(matches!(result, Err(Error::Achievement(_))));
}

#[test]
fn a_client_that_isnt_running_is_said_so() {
    fake(|fake| fake.running = false);
    assert!(matches!(unlock(ME, &["A"]).0, Err(Error::NotRunning)));
}

#[test]
fn refusals_and_silence_are_errors() {
    fake(|fake| fake.stored = Some(8));
    let (result, _) = unlock(ME, &["A"]);
    assert!(matches!(result, Err(Error::Refused { result: 8, .. })));

    fake(|fake| fake.stored = None);
    let (result, _) = unlock(ME, &["A"]);
    assert!(matches!(result, Err(Error::Timeout(_))));

    fake(|fake| fake.received = 2);
    let (result, log) = unlock(ME, &["A"]);
    assert!(matches!(result, Err(Error::Refused { result: 2, .. })));
    assert!(!log.iter().any(|entry| entry.starts_with("set")), "{log:?}");
}
