//! Steam behind cheevo's [`Steam`] port, on gaki's protocol crates: cheevo's own login
//! (`gaki-steam-session`), the library and achievements (`gaki-steam-stats`), and unlocking
//! by the way the settings pick.

mod convert;
mod unlock;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use cheevo_app::{Error, Password, QrEvent, Steam};
use cheevo_config::{Settings, UnlockVia};
use cheevo_core::{Achievement, Game};
use gaki_steam_session as session;
use gaki_steam_session::{
    AccountStore, App, Connector, GuardInput, Keyring, SecretStore, SignedIn, StoredAccount,
};
use gaki_steam_vent::{Connection, ConnectionTrait};
use gaki_steam_vent_proto::steammessages_player_steamclient::{
    CPlayer_GetOwnedGames_Request, CPlayer_GetOwnedGames_Response,
};

#[cfg(test)]
mod tests;

pub use cheevo_steamclient::run_if_worker;

/// cheevo, as the keyring and Steam's list of authorized devices know it.
const APP: App = App {
    name: "cheevo",
    login_command: "cheevo login",
    keyring_hint: "cheevo keeps its Steam token only there, never in a file; start a Secret \
                   Service keyring (e.g. gnome-keyring or KeePassXC)",
};

/// The language of achievement names, by Steam's name for it.
const LANGUAGE: &str = "english";

/// How long a QR code is shown and renewed before giving up.
const QR_TIMEOUT: Duration = Duration::from_secs(600);

/// How long signing out waits for Steam to revoke the token.
const REVOKE_TIMEOUT: Duration = Duration::from_secs(15);

/// Where cheevo keeps its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    /// Who is signed in: `$XDG_STATE_HOME/cheevo`.
    pub state: PathBuf,
    /// Steam Guard's machine tokens: `$XDG_CACHE_HOME/cheevo`.
    pub cache: PathBuf,
    /// The home directory, to look for Steam in.
    pub home: Option<PathBuf>,
}

impl Paths {
    /// The user's own, where the platform keeps them; `None` without a home directory.
    pub fn of_user() -> Option<Self> {
        Some(Self {
            state: dirs::state_dir()?.join("cheevo"),
            cache: dirs::cache_dir()?.join("cheevo"),
            home: dirs::home_dir(),
        })
    }
}

/// Steam over the network. Connects when first asked for something, and again when the
/// connection was dropped.
pub struct Network {
    runtime: tokio::runtime::Runtime,
    connector: Connector,
    store: AccountStore,
    connection: Option<Connection>,
    settings: Settings,
    paths: Paths,
}

impl Network {
    /// Steam for the account stored under `paths`, its token in the OS keyring. Asks Steam
    /// and the keyring nothing yet.
    ///
    /// # Errors
    ///
    /// The system's, when the network's threads can't be started.
    pub fn new(paths: Paths, settings: Settings) -> std::io::Result<Self> {
        Self::with_secrets(paths, settings, Arc::new(Keyring::new(APP)))
    }

    fn with_secrets(
        paths: Paths,
        settings: Settings,
        secrets: Arc<dyn SecretStore>,
    ) -> std::io::Result<Self> {
        Ok(Self {
            runtime: tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()?,
            connector: Connector::new(APP),
            store: AccountStore::new(APP, paths.state.join("account.toml"), secrets),
            connection: None,
            settings,
            paths,
        })
    }

    fn connect(&mut self) -> Result<Connection, Error> {
        if let Some(connection) = &self.connection {
            return Ok(connection.clone());
        }
        let signed_in = self
            .runtime
            .block_on(self.connector.resume(&self.store))
            .map_err(convert::session_error)?;
        self.connection = Some(signed_in.connection.clone());
        Ok(signed_in.connection)
    }

    /// Runs `request` on the connection; once more on a new one if this one was dropped.
    /// Every request here can be repeated without harm.
    fn request<T, F>(&mut self, request: impl Fn(Connection) -> F) -> Result<T, Error>
    where
        F: Future<Output = Result<T, Error>>,
    {
        let connection = self.connect()?;
        match self.runtime.block_on(request(connection)) {
            Err(Error::Steam(reason)) if session::is_closed_connection(&reason) => {
                tracing::warn!("Steam dropped the connection; signing in again");
                self.connection = None;
                let connection = self.connect()?;
                self.runtime.block_on(request(connection))
            }
            result => result,
        }
    }

    fn accept(&mut self, signed_in: SignedIn) -> Result<String, Error> {
        self.runtime
            .block_on(self.store.save(&signed_in.session))
            .map_err(convert::session_error)?;
        self.connection = Some(signed_in.connection);
        Ok(signed_in.session.account_name.unwrap_or_default())
    }

    async fn revoke(&self) -> Result<(), session::Error> {
        let stored = self.store.load().await?;
        let Some(token) = stored.refresh_token.clone() else {
            return Ok(());
        };
        let connection = match &self.connection {
            Some(connection) => connection.clone(),
            None => self.connector.resume_with(stored).await?.connection,
        };
        session::revoke(&connection, &token).await
    }
}

impl Steam for Network {
    fn account(&self) -> Option<String> {
        match self.store.stored() {
            StoredAccount::None => None,
            StoredAccount::Unknown => Some("an unknown account".into()),
            StoredAccount::Account(name) => Some(name),
        }
    }

    fn login(&mut self, password: Password) -> Result<String, Error> {
        let machine_tokens = self.paths.cache.join("machine_tokens.json");
        let signed_in = self
            .runtime
            .block_on(self.connector.login(
                password.account,
                &password.password.into(),
                GuardInput::Terminal,
                &machine_tokens,
            ))
            .map_err(convert::session_error)?;
        self.accept(signed_in)
    }

    fn login_qr(&mut self, on_event: &mut dyn FnMut(QrEvent)) -> Result<String, Error> {
        let signed_in = self
            .runtime
            .block_on(self.connector.login_qr(QR_TIMEOUT, |event| {
                on_event(match event {
                    session::QrEvent::Challenge(address) => QrEvent::Code(address.to_owned()),
                    session::QrEvent::Scanned => QrEvent::Scanned,
                });
            }))
            .map_err(convert::session_error)?;
        self.accept(signed_in)
    }

    fn logout(&mut self) -> Result<Option<String>, Error> {
        let revoked = self
            .runtime
            .block_on(async { tokio::time::timeout(REVOKE_TIMEOUT, self.revoke()).await });
        let failure = match revoked {
            Ok(Ok(())) => None,
            Ok(Err(e)) => Some(convert::chain(&e)),
            Err(_) => Some("Steam didn't answer".to_owned()),
        };
        self.connection = None;
        self.runtime
            .block_on(self.store.delete())
            .map_err(convert::session_error)?;
        Ok(failure)
    }

    fn games(&mut self) -> Result<Vec<Game>, Error> {
        self.request(|connection| async move {
            let request = CPlayer_GetOwnedGames_Request {
                steamid: Some(u64::from(connection.steam_id())),
                include_appinfo: Some(true),
                include_played_free_games: Some(true),
                skip_unvetted_apps: Some(false),
                ..Default::default()
            };
            let response: CPlayer_GetOwnedGames_Response = connection
                .service_method(request)
                .await
                .map_err(|e| convert::failed("listing the games", &e))?;
            Ok(convert::games(&response))
        })
    }

    fn achievements(&mut self, app_id: u32) -> Result<Vec<Achievement>, Error> {
        self.request(|connection| async move {
            let failed = |e| convert::failed("reading the achievements", &e);
            // Its texts and percentages; the names in the schema do without.
            let rarities = gaki_steam_stats::rarities(&connection, app_id, LANGUAGE)
                .await
                .unwrap_or_else(|e| {
                    tracing::warn!("no global percentages: {}", convert::chain(&e));
                    Vec::new()
                });
            let stats = gaki_steam_stats::fetch(&connection, app_id)
                .await
                .map_err(failed)?;
            Ok(convert::achievements(&stats, &rarities, LANGUAGE))
        })
    }

    fn unlock(&mut self, app_id: u32, names: &[String]) -> Result<(), Error> {
        match self.settings.unlock_via {
            UnlockVia::Network => {
                self.request(|connection| unlock::over_network(connection, app_id, names))
            }
            UnlockVia::SteamClient => {
                // The account the achievements were read on, which the client must be on too.
                let steam_id = u64::from(self.connect()?.steam_id());
                cheevo_steamclient::find_library(
                    self.settings.steam_dir.as_deref(),
                    self.paths.home.as_deref(),
                )
                .and_then(|library| cheevo_steamclient::unlock(&library, app_id, steam_id, names))
                .map_err(|e| Error::Steam(e.to_string()))
            }
        }
    }
}
