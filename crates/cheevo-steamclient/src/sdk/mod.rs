//! The part of Valve's `steamclient.so` that unlocking needs. Its interfaces are C++ objects:
//! a pointer to a table of functions, whose order is fixed by the interface's version.

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;
use std::ptr;
use std::time::Duration;

use libloading::Library;

use crate::Error;

#[cfg(test)]
mod tests;

const CLIENT: &CStr = c"SteamClient020";
const USER: &CStr = c"SteamUser023";
const USER_STATS: &CStr = c"STEAMUSERSTATS_INTERFACE_VERSION013";

/// Steam's `k_EResultOK`.
const OK: i32 = 1;

/// `SteamAPICallCompleted_t`: an asynchronous call's result can be fetched.
const CALL_COMPLETED: c_int = 703;
/// `UserStatsReceived_t`: what `RequestUserStats` comes to.
const STATS_RECEIVED: c_int = 1101;
/// `UserStatsStored_t`: what `StoreStats` comes to.
const STATS_STORED: c_int = 1102;

/// The start of an interface object: its function table.
#[repr(C)]
struct Interface<T> {
    table: *const T,
}

type Client = Interface<ClientTable>;
type User = Interface<UserTable>;
type Stats = Interface<StatsTable>;
/// A function of a table that is never called here.
type Unused = *const c_void;
/// `ISteamClient::GetISteam…`: an interface for a user and a pipe, by its version.
type GetInterface<T> = unsafe extern "C" fn(*mut Client, c_int, c_int, *const c_char) -> *mut T;

/// `ISteamClient`, up to the last function used.
#[repr(C)]
struct ClientTable {
    create_pipe: unsafe extern "C" fn(*mut Client) -> c_int,
    release_pipe: unsafe extern "C" fn(*mut Client, c_int) -> bool,
    connect_to_global_user: unsafe extern "C" fn(*mut Client, c_int) -> c_int,
    create_local_user: Unused,
    release_user: unsafe extern "C" fn(*mut Client, c_int, c_int),
    get_user: GetInterface<User>,
    game_server_to_generic_interface: [Unused; 7],
    get_user_stats: GetInterface<Stats>,
}

/// `ISteamUser`, up to the last function used.
#[repr(C)]
struct UserTable {
    get_handle: Unused,
    logged_on: unsafe extern "C" fn(*mut User) -> bool,
    get_steam_id: unsafe extern "C" fn(*mut User) -> u64,
}

/// `ISteamUserStats`, up to the last function used.
#[repr(C)]
struct StatsTable {
    get_and_set_stats: [Unused; 5],
    get_achievement: Unused,
    set_achievement: unsafe extern "C" fn(*mut Stats, *const c_char) -> bool,
    clear_achievement: Unused,
    get_achievement_and_unlock_time: Unused,
    store_stats: unsafe extern "C" fn(*mut Stats) -> bool,
    icon_to_achievement_name: [Unused; 5],
    request_user_stats: unsafe extern "C" fn(*mut Stats, u64) -> u64,
}

/// `CallbackMsg_t`.
#[repr(C)]
struct Message {
    user: c_int,
    kind: c_int,
    data: *const u8,
    size: c_int,
}

type CreateInterface = unsafe extern "C" fn(*const c_char, *mut c_int) -> *mut c_void;
type GetCallback = unsafe extern "C" fn(c_int, *mut Message, *mut c_int) -> bool;
type FreeCallback = unsafe extern "C" fn(c_int) -> bool;
type GetCallResult = unsafe extern "C" fn(c_int, u64, *mut c_void, c_int, c_int, *mut bool) -> bool;

/// The library's functions.
#[derive(Clone, Copy)]
struct Exports {
    create_interface: CreateInterface,
    get_callback: GetCallback,
    free_callback: FreeCallback,
    get_call_result: GetCallResult,
}

/// How often and how long to look for an answer.
#[derive(Debug, Clone, Copy)]
struct Patience {
    interval: Duration,
    attempts: u32,
}

const PATIENCE: Patience = Patience {
    interval: Duration::from_millis(20),
    attempts: 1000,
};

/// Unlocks `names` in the app this process was started for, on the account `steam_id`, through
/// the library at `path`. All of them are sent at once, or none.
///
/// # Errors
///
/// Every [`Error`] but those of the child process.
pub fn unlock(path: &Path, app_id: u32, steam_id: u64, names: &[String]) -> Result<(), Error> {
    let failed = |e: libloading::Error| Error::Load {
        path: path.into(),
        reason: e.to_string(),
    };
    // SAFETY: loading runs the library's initialisers; it is the Steam client's own library,
    // from the directory the user has Steam in, and this process exists only to load it.
    let library = unsafe { Library::new(path) }.map_err(failed)?;
    // SAFETY: the types are those of these functions, which haven't changed since the library
    // has had them.
    let exports = unsafe {
        Exports {
            create_interface: *library.get(b"CreateInterface\0").map_err(failed)?,
            get_callback: *library.get(b"Steam_BGetCallback\0").map_err(failed)?,
            free_callback: *library.get(b"Steam_FreeLastCallback\0").map_err(failed)?,
            get_call_result: *library.get(b"Steam_GetAPICallResult\0").map_err(failed)?,
        }
    };
    // Its threads outlive any use of it, so it must stay loaded until the process ends.
    std::mem::forget(library);
    // SAFETY: the functions are the library's, which is never unloaded.
    unsafe { unlock_with(exports, PATIENCE, app_id, steam_id, names) }
}

/// # Safety
///
/// `exports` must behave as steamclient.so's functions do, for as long as this runs.
unsafe fn unlock_with(
    exports: Exports,
    patience: Patience,
    app_id: u32,
    steam_id: u64,
    names: &[String],
) -> Result<(), Error> {
    let mut code = 0;
    // SAFETY: a version string and a place for the return code, as it wants.
    let client = unsafe { (exports.create_interface)(CLIENT.as_ptr(), &mut code) }.cast::<Client>();
    if client.is_null() {
        return Err(Error::NoInterface("SteamClient020"));
    }
    // SAFETY: a non-null result is an object of the version asked for, which is `ClientTable`'s.
    let connection = unsafe { Connection::open(exports, patience, client) }?;
    connection.unlock(app_id, steam_id, names)
}

/// A pipe to the running client and its user, given back when dropped.
struct Connection {
    exports: Exports,
    patience: Patience,
    client: *mut Client,
    pipe: c_int,
    user: c_int,
}

impl Connection {
    /// # Safety
    ///
    /// `client` must be a valid `ISteamClient` for as long as this lives.
    unsafe fn open(
        exports: Exports,
        patience: Patience,
        client: *mut Client,
    ) -> Result<Self, Error> {
        // SAFETY: `client` is valid, and so is its table.
        unsafe {
            let table = &*(*client).table;
            let pipe = (table.create_pipe)(client);
            if pipe == 0 {
                return Err(Error::NotRunning);
            }
            let user = (table.connect_to_global_user)(client, pipe);
            if user == 0 {
                (table.release_pipe)(client, pipe);
                return Err(Error::NotRunning);
            }
            Ok(Self {
                exports,
                patience,
                client,
                pipe,
                user,
            })
        }
    }

    fn unlock(&self, app_id: u32, steam_id: u64, names: &[String]) -> Result<(), Error> {
        self.check_account(steam_id)?;
        // SAFETY: `client` is valid while `self` is; the object returned lives as long as the
        // user and pipe it was asked for with.
        let stats = unsafe {
            let table = &*(*self.client).table;
            (table.get_user_stats)(self.client, self.user, self.pipe, USER_STATS.as_ptr())
        };
        if stats.is_null() {
            return Err(Error::NoInterface("STEAMUSERSTATS_INTERFACE_VERSION013"));
        }
        // SAFETY: a non-null result is an object of the version asked for.
        let table = unsafe { &*(*stats).table };

        // Steam refuses any change before it has loaded the account's stats.
        // SAFETY: `stats` is valid, here and below.
        let call = unsafe { (table.request_user_stats)(stats, steam_id) };
        let received = self.wait("the request for the account's stats", |message| {
            self.stats_received(message, call)
        })?;
        check("the request for the account's stats", received)?;

        for name in names {
            let c_name = CString::new(name.as_str())
                .map_err(|_| Error::Achievement(name.escape_default().to_string()))?;
            // Nothing is sent before `store_stats`, so stopping here changes nothing.
            // SAFETY: the name is a C string that outlives the call.
            if !unsafe { (table.set_achievement)(stats, c_name.as_ptr()) } {
                return Err(Error::Achievement(name.clone()));
            }
        }
        // SAFETY: as above.
        if !unsafe { (table.store_stats)(stats) } {
            return Err(Error::Refused {
                what: "to store the achievements",
                result: 0,
            });
        }
        let stored = self.wait("to storing the achievements", |message| {
            let (game, result) = game_and_result(message, STATS_STORED)?;
            // The low 24 bits of a game ID are its app ID.
            (game & 0xff_ffff == u64::from(app_id)).then_some(result)
        })?;
        check("to store the achievements", stored)
    }

    fn check_account(&self, expected: u64) -> Result<(), Error> {
        // SAFETY: as in `unlock`.
        let user = unsafe {
            let table = &*(*self.client).table;
            (table.get_user)(self.client, self.user, self.pipe, USER.as_ptr())
        };
        if user.is_null() {
            return Err(Error::NoInterface("SteamUser023"));
        }
        // SAFETY: a non-null result is an object of the version asked for.
        let (client, online) = unsafe {
            let table = &*(*user).table;
            ((table.get_steam_id)(user), (table.logged_on)(user))
        };
        if client != expected {
            return Err(Error::OtherAccount { client, expected });
        }
        if online { Ok(()) } else { Err(Error::Offline) }
    }

    /// The result of the call `call` in `message`: announced there and fetched, or, from older
    /// clients, the message itself.
    fn stats_received(&self, message: &[u8], call: u64) -> Option<i32> {
        if let Some((_, result)) = game_and_result(message, STATS_RECEIVED) {
            return Some(result);
        }
        let data = payload(message, CALL_COMPLETED)?;
        if u64::from_ne_bytes(data.get(..8)?.try_into().ok()?) != call {
            return None;
        }
        // `UserStatsReceived_t`, packed: the game ID, the result, the account.
        let mut result = [0_u8; 20];
        let mut failed = false;
        // SAFETY: the buffer is as long as the length says.
        let fetched = unsafe {
            (self.exports.get_call_result)(
                self.pipe,
                call,
                result.as_mut_ptr().cast(),
                20,
                STATS_RECEIVED,
                &mut failed,
            )
        };
        if !fetched || failed {
            return Some(0);
        }
        Some(i32::from_ne_bytes(result.get(8..12)?.try_into().ok()?))
    }

    /// Reads the pipe's messages until `answer` finds its own among them.
    fn wait(
        &self,
        what: &'static str,
        mut answer: impl FnMut(&[u8]) -> Option<i32>,
    ) -> Result<i32, Error> {
        for _ in 0..self.patience.attempts {
            while let Some(message) = self.next_message() {
                if let Some(result) = answer(&message) {
                    return Ok(result);
                }
            }
            std::thread::sleep(self.patience.interval);
        }
        Err(Error::Timeout(what))
    }

    /// The next message, copied: its kind, then its data.
    fn next_message(&self) -> Option<Vec<u8>> {
        let mut message = Message {
            user: 0,
            kind: 0,
            data: ptr::null(),
            size: 0,
        };
        let mut call = 0;
        // SAFETY: both point to values of the types it fills in.
        if !unsafe { (self.exports.get_callback)(self.pipe, &mut message, &mut call) } {
            return None;
        }
        let mut copy = message.kind.to_ne_bytes().to_vec();
        if let Ok(size) = usize::try_from(message.size)
            && !message.data.is_null()
        {
            // SAFETY: the data is `size` bytes, and stays until the message is freed below.
            copy.extend_from_slice(unsafe { std::slice::from_raw_parts(message.data, size) });
        }
        // SAFETY: frees the message just read.
        unsafe { (self.exports.free_callback)(self.pipe) };
        Some(copy)
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: `client` is valid, and the user and pipe were opened with it.
        unsafe {
            let table = &*(*self.client).table;
            (table.release_user)(self.client, self.pipe, self.user);
            (table.release_pipe)(self.client, self.pipe);
        }
    }
}

fn check(what: &'static str, result: i32) -> Result<(), Error> {
    if result == OK {
        Ok(())
    } else {
        Err(Error::Refused { what, result })
    }
}

/// The data of `message`, if it is of `kind`.
fn payload(message: &[u8], kind: c_int) -> Option<&[u8]> {
    message.strip_prefix(&kind.to_ne_bytes())
}

/// The game ID and result a message of `kind` starts with.
fn game_and_result(message: &[u8], kind: c_int) -> Option<(u64, i32)> {
    let data = payload(message, kind)?;
    Some((
        u64::from_ne_bytes(data.get(..8)?.try_into().ok()?),
        i32::from_ne_bytes(data.get(8..12)?.try_into().ok()?),
    ))
}
