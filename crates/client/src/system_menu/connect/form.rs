//! What Connect's presses do, and what it starts with each time it opens.

use bevy::prelude::*;
use shared::protocol::ServerAddress;

use super::super::refusal::TriedServer;
use super::super::{Action, SystemMenu};
use super::check::AddressCheck;
use super::keys::{PastedKey, keys_to_try};
use super::popups::CertificateBox;
use super::{AddressBox, SUGGESTED_SERVER};
use crate::common::{ChosenServer, LoginChoice, PlayFor, Preferences, SavedServer, Session};
use crate::connection::PortAndKey;
use crate::dom::Dom;
use crate::widgets::{ButtonPressed, TextBox, TextFocus};

/// What Connect has been told since it opened.
#[derive(Resource, Default)]
pub(in crate::system_menu) struct ConnectForm {
    /// A certificate's key pasted in, or cleared.
    pasted: Option<PastedKey>,
    /// The server the requester asks about forgetting.
    forgetting: Option<String>,
}

impl ConnectForm {
    /// The ports to try for what was typed, each with the key kept for it
    /// (`keys::keys_to_try`).
    pub(super) fn keys_to_try(&self, text: &str, saved: &[SavedServer]) -> Vec<PortAndKey> {
        keys_to_try(text, self.pasted.as_ref(), saved)
    }
}

/// The address in a box, as it is shown and saved, if it is one.
pub(super) fn address_in(text: &str) -> Option<String> {
    ServerAddress::parse(text).map(|address| address.to_string())
}

/// Each time Connect opens: the box holds the server that just refused, or the
/// latest one joined, or else `SUGGESTED_SERVER`, and has the keyboard; nothing
/// pasted is kept from before, but for the key just refused.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::system_menu) fn open_connect(
    menu: Res<SystemMenu>,
    tried: Res<TriedServer>,
    preferences: Res<Preferences>,
    mut form: ResMut<ConnectForm>,
    mut focus: ResMut<TextFocus>,
    mut address: Single<(Entity, &mut TextBox), (With<AddressBox>, Without<CertificateBox>)>,
    mut certificate: Single<&mut TextBox, (With<CertificateBox>, Without<AddressBox>)>,
    mut last: Local<SystemMenu>,
) {
    let before = std::mem::replace(&mut *last, *menu);
    if *menu == SystemMenu::Connect && !before.in_connect() {
        *form = ConnectForm::default();
        // Back from a refusal: the key just tried is still in the padlock.
        let tried = tried.0.as_ref().filter(|_| before == SystemMenu::Refused);
        if let Some(server) = tried {
            let key = server.key.clone();
            form.pasted = key.and_then(|key| PastedKey::new(&server.address, Some(key)));
        }
        let latest = tried.or(preferences.servers.first());
        // With no server known yet, the game's own is suggested.
        address.1.text = latest
            .map(|server| server.address.clone())
            .unwrap_or_else(|| SUGGESTED_SERVER.to_owned());
        focus.0 = Some(address.0);
    }
    if *menu == SystemMenu::Certificate && before == SystemMenu::Connect {
        certificate.text.clear();
        focus.0 = None;
    }
}

/// The remembered servers, drawn again whenever they change.
pub(in crate::system_menu) fn fill_server_list(
    preferences: Res<Preferences>,
    mut shown: Local<Option<Vec<String>>>,
    mut dom: Dom,
) {
    let addresses: Vec<String> = preferences
        .servers
        .iter()
        .map(|server| server.address.clone())
        .collect();
    if shown.as_ref() == Some(&addresses) {
        return;
    }
    // A row each, copied from the template and named by its place.
    dom.empty("connect/servers");
    for (place, address) in addresses.iter().enumerate() {
        dom.copy_template("connect/row", "connect/servers", place);
        dom.set_text(&format!("connect/server.{place}"), address.clone());
    }
    *shown = Some(addresses);
}

/// Connect's presses: picking and forgetting servers, keeping a certificate, and
/// connecting.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(in crate::system_menu) fn use_connect(
    mut pressed: MessageReader<ButtonPressed>,
    actions: Query<&Action>,
    mut menu: ResMut<SystemMenu>,
    mut session: ResMut<Session>,
    mut chosen: ResMut<ChosenServer>,
    mut play_for: ResMut<PlayFor>,
    mut login: MessageWriter<LoginChoice>,
    mut preferences: ResMut<Preferences>,
    mut form: ResMut<ConnectForm>,
    check: Res<AddressCheck>,
    mut address: Single<&mut TextBox, (With<AddressBox>, Without<CertificateBox>)>,
    certificate: Single<&TextBox, (With<CertificateBox>, Without<AddressBox>)>,
    mut dom: Dom,
) {
    let action = pressed
        .read()
        .filter_map(|press| actions.get(press.0).ok())
        .last()
        .copied();
    let (Some(action), true) = (action, menu.in_connect()) else {
        return;
    };
    let in_box = address_in(&address.text);
    match (action, *menu) {
        (Action::PickServer(index), SystemMenu::Connect) => {
            if let Some(server) = preferences.servers.get(index) {
                address.text = server.address.clone();
            }
        }
        (Action::ForgetServer(index), SystemMenu::Connect) => {
            if let Some(server) = preferences.servers.get(index) {
                let words = format!("Forget {}?", server.address);
                dom.set_text("connect.forget/words", words);
                form.forgetting = Some(server.address.clone());
                *menu = SystemMenu::Forgetting;
            }
        }
        (Action::ReallyForget, SystemMenu::Forgetting) => {
            if let Some(forgotten) = form.forgetting.take() {
                preferences.forget_server(&forgotten);
                // Its login too, so joining it again asks how to log in.
                login.write(LoginChoice::ForgetServer(forgotten));
            }
            *menu = SystemMenu::Connect;
        }
        (Action::Certificate, SystemMenu::Connect) if in_box.is_some() => {
            *menu = SystemMenu::Certificate;
        }
        (Action::KeepCertificate, SystemMenu::Certificate) => {
            if let (Some(_), Some(key)) = (in_box, pasted_key(&certificate.text)) {
                form.pasted = PastedKey::new(&address.text, Some(key));
                *menu = SystemMenu::Connect;
            }
        }
        (Action::ClearCertificate, SystemMenu::Certificate) => {
            if let Some(cleared) = PastedKey::new(&address.text, None) {
                preferences.forget_keys(|server| cleared.is_for(server));
                form.pasted = Some(cleared);
            }
            *menu = SystemMenu::Connect;
        }
        (Action::ConnectNow, SystemMenu::Connect) => {
            // The port that answered is always kept with the server (owner).
            let found = check
                .ready_for(&address.text)
                .map(|(found, version)| (found.clone(), version.name.clone()));
            if let Some((found, name)) = found {
                let keys = form.keys_to_try(&address.text, &preferences.servers);
                let key = keys.into_iter().find(|(port, _)| *port == found.port);
                let key = key.and_then(|(_, key)| key);
                let found = found.with_port();
                address.text.clone_from(&found);
                chosen.0 = Some(SavedServer {
                    address: found,
                    key,
                    name,
                });
                // Straight to Character Select, guests too (owner,
                // 2026-11-13: `connection`).
                *play_for = PlayFor::Choose;
                *session = Session::Playing;
                *menu = SystemMenu::Closed;
            }
        }
        _ => {}
    }
}

/// The key in what was pasted, if it holds one (native only: in a browser, the
/// browser checks certificates).
pub(super) fn pasted_key(text: &str) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::connection::server_key(text);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = text;
        None
    }
}
