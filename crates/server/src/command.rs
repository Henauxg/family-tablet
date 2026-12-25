use std::fs;
use std::io::{self, IsTerminal};

use anyhow::{Context, bail, ensure};
use family_tablet_model::{ContactName, MAX_CONTACTS, NewPassword};
use jiff::{SignedDuration, ZonedDateTime};
use tokio::net::TcpListener;

use crate::app::{App, OutsideServices};
use crate::config::{Config, PUBLIC_URL, Transport};
use crate::firebase::Firebase;
use crate::photo_folder::PhotoFolder;
use crate::relay::Relay;
use crate::secret::{self, SecretHash};
use crate::store::{InvitedAs, Store};
use crate::{password, routes};

const INVITE: &str = "invite";
const CONTACT_FLAG: &str = "--contact";
const ADD_MEMBER: &str = "add-member";
const SET_PASSWORD: &str = "set-password";
const REMOVE_MEMBER: &str = "remove-member";
const DATABASE_FILE: &str = "family-tablet.db";
const PHOTO_FOLDER: &str = "photos";
const MAX_NAME_CHARACTERS: usize = 40;
const INVITATION_HOURS: i64 = 6;
const CODE_GROUP: usize = 4;

/// What the program is asked to do, from its arguments.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Serve,
    Invite { name: String, invited_as: InvitedAs },
    AddMember { name: String },
    SetPassword { name: String },
    RemoveMember { name: String },
}

impl Command {
    pub fn parse(arguments: impl Iterator<Item = String>) -> anyhow::Result<Self> {
        let arguments: Vec<String> = arguments.collect();
        let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
        match words.as_slice() {
            [] => Ok(Self::Serve),
            [INVITE, name] => Ok(Self::Invite {
                name: member_name(name)?,
                invited_as: InvitedAs::Member,
            }),
            [INVITE, name, CONTACT_FLAG] | [INVITE, CONTACT_FLAG, name] => Ok(Self::Invite {
                name: member_name(name)?,
                invited_as: InvitedAs::Contact,
            }),
            [ADD_MEMBER, name] => Ok(Self::AddMember {
                name: member_name(name)?,
            }),
            [SET_PASSWORD, name] => Ok(Self::SetPassword {
                name: member_name(name)?,
            }),
            [REMOVE_MEMBER, name] => Ok(Self::RemoveMember {
                name: member_name(name)?,
            }),
            _ => bail!(
                "expected no argument to start the server, or one of: \
                 `{INVITE} <name> [{CONTACT_FLAG}]`, `{ADD_MEMBER} <name>`, `{SET_PASSWORD} <name>`, `{REMOVE_MEMBER} <name>`"
            ),
        }
    }

    pub async fn run(self, config: Config) -> anyhow::Result<()> {
        fs::create_dir_all(&config.data_folder)
            .with_context(|| format!("cannot create {}", config.data_folder.display()))?;
        let store = Store::open(&config.data_folder.join(DATABASE_FILE)).await?;
        match self {
            Self::Serve => serve(config, store).await,
            Self::Invite { name, invited_as } => invite(&config, &store, name, invited_as).await,
            Self::AddMember { name } => {
                ensure!(
                    store.member(&name).await?.is_none(),
                    "{name} already has an account"
                );
                store
                    .add_member(&name, &password::hash(ask_password()?.as_str())?)
                    .await?;
                println!("{name} can now sign in.");
                Ok(())
            }
            Self::SetPassword { name } => {
                ensure!(
                    store.member(&name).await?.is_some(),
                    "{name} has no account"
                );
                store
                    .set_password(&name, &password::hash(ask_password()?.as_str())?)
                    .await?;
                println!("The password of {name} is changed, and {name} is signed out everywhere.");
                Ok(())
            }
            Self::RemoveMember { name } => {
                let faces = store.remove_member(&name).await?;
                let faces =
                    faces.with_context(|| format!("{name} has no account and no invitation"))?;
                let photo_folder = open_photo_folder(&config).await?;
                for face in faces {
                    photo_folder.remove_or_log(&face).await;
                }
                println!("{name} can no longer sign in.");
                Ok(())
            }
        }
    }
}

/// Prints a link that gives a new account, or a new password to a member.
async fn invite(
    config: &Config,
    store: &Store,
    name: String,
    invited_as: InvitedAs,
) -> anyhow::Result<()> {
    let address = config.public_address.as_ref().with_context(|| {
        format!("set `{PUBLIC_URL}` to the address that the family opens, such as https://famille.example")
    })?;
    let member = store.member(&name).await?;
    let name = member.as_ref().map_or(name, |member| member.name.clone());
    if invited_as == InvitedAs::Contact {
        let contact = ContactName::try_new(&name);
        contact.with_context(|| format!("{name} cannot be a contact"))?;
        let contacts = store.contacts().await?;
        let has_contact = member.as_ref().is_some_and(|member| {
            contacts
                .iter()
                .any(|contact| contact.draft.member == member.id)
        });
        ensure!(
            has_contact || contacts.len() < MAX_CONTACTS,
            "the tablet already has {MAX_CONTACTS} contacts: remove one first, or invite {name} without `{CONTACT_FLAG}`"
        );
    }
    let code = secret::random_invitation_code()?;
    let expires_at = ZonedDateTime::now() + SignedDuration::from_hours(INVITATION_HOURS);
    store
        .set_invitation(
            &name,
            &SecretHash::of(&code),
            invited_as,
            expires_at.timestamp(),
        )
        .await?;

    let until = expires_at.strftime("%H:%M %Z");
    println!(
        "Send this link to {name}. It works once, until {until} ({INVITATION_HOURS} hours):\n"
    );
    println!("{}\n", address.invitation_link(&grouped(&code)));
    if member.is_some() {
        println!("{name} already has an account: this link gives a new password.");
        println!("The old one works until then.");
    }
    if invited_as == InvitedAs::Contact {
        println!("{name} will be a contact on the tablet once the password is chosen.");
    }
    Ok(())
}

/// The code as `7K3M-QXWP-94TD-H2RV`.
fn grouped(code: &str) -> String {
    let letters: Vec<char> = code.chars().collect();
    let groups: Vec<String> = letters.chunks(CODE_GROUP).map(String::from_iter).collect();
    groups.join("-")
}

async fn serve(mut config: Config, store: Store) -> anyhow::Result<()> {
    let services = OutsideServices {
        relay: config.relay.take().map(Relay::try_new).transpose()?,
        firebase: config
            .firebase
            .take()
            .map(|files| Firebase::try_new(&files.account, &files.android_app))
            .transpose()?,
    };
    if services.relay.is_none() {
        tracing::warn!("no relay is set: calls connect within one network only");
    }
    if services.firebase.is_none() {
        tracing::warn!("no Firebase project is set: calls ring on the open pages only");
    }
    if config.transport == Transport::HttpAllowed {
        tracing::warn!("passwords and photos can be read on the network: use HTTP for tests only");
    }
    if store.has_no_member().await? {
        tracing::warn!("nobody can sign in yet: invite someone with `{INVITE} <name>`");
    }
    let address = config.address;
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    tracing::info!("listening on http://{address}");
    let photo_folder = open_photo_folder(&config).await?;
    let app = App::try_new(
        store,
        photo_folder,
        config.phone_app_file,
        config.transport,
        services,
    )?;
    axum::serve(listener, routes::router(app, &config.web_folder))
        .await
        .context("the server stopped")
}

async fn open_photo_folder(config: &Config) -> anyhow::Result<PhotoFolder> {
    Ok(PhotoFolder::open(&config.data_folder.join(PHOTO_FOLDER)).await?)
}

fn member_name(text: &str) -> anyhow::Result<String> {
    let name = text.trim();
    ensure!(!name.is_empty(), "the name is empty");
    ensure!(!name.starts_with('-'), "`{name}` is no name");
    ensure!(
        name.chars().count() <= MAX_NAME_CHARACTERS,
        "the name is too long"
    );
    Ok(name.to_owned())
}

/// Asks for a new password, without showing it. Never an argument, which other programs can read.
fn ask_password() -> anyhow::Result<NewPassword> {
    let password = if io::stdin().is_terminal() {
        let password = rpassword::prompt_password("Password: ")?;
        ensure!(
            password == rpassword::prompt_password("Again: ")?,
            "the two passwords differ"
        );
        password
    } else {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        line.trim_end_matches(['\r', '\n']).to_owned()
    };
    Ok(NewPassword::try_new(password)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(words: &[&str]) -> anyhow::Result<Command> {
        Command::parse(words.iter().map(|&word| word.to_owned()))
    }

    #[test]
    fn commands_are_read_from_the_arguments() {
        assert_eq!(parse(&[]).unwrap(), Command::Serve);
        let add = Command::AddMember {
            name: "Marie".to_owned(),
        };
        assert_eq!(parse(&["add-member", " Marie "]).unwrap(), add);
        for (words, invited_as) in [
            (vec!["invite", "Paul"], InvitedAs::Member),
            (vec!["invite", "Paul", "--contact"], InvitedAs::Contact),
            (vec!["invite", "--contact", "Paul"], InvitedAs::Contact),
        ] {
            let invite = Command::Invite {
                name: "Paul".to_owned(),
                invited_as,
            };
            assert_eq!(parse(&words).unwrap(), invite);
        }
        for words in [
            vec!["invite", "--contact"],
            vec!["invite", "Paul", "--contacts"],
        ] {
            assert!(parse(&words).is_err(), "{words:?}");
        }
        assert!(parse(&["add-member"]).is_err());
        assert!(parse(&["add-member", " "]).is_err());
        assert!(parse(&["unknown"]).is_err());
    }
}
