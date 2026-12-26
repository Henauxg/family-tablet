use std::path::Path;

use family_tablet_model::{
    AppVersion, AppVersionError, CallEnding, Caption, CaptionTooLong, Contact, ContactDraft,
    ContactId, ContactName, ContactNameError, DisplayPeriod, DisplayPeriodError, Event, EventDraft,
    EventId, EventText, EventTextError, FaceFrame, FaceFrameError, FaceVersion, FamilyPhone,
    Invitation, InvitedContact, MAX_CONTACTS, Member, MemberId, NightCalls, PastCall, PhoneId,
    Photo, PhotoId, PhotoInterval, PhotoIntervalError, SettingsChange, Tablet, TabletHangUp,
    TabletId, TabletLanguage, TabletName, TabletNameError, TabletReport, TabletSettings, Welcome,
};
use jiff::{SignedDuration, Timestamp, civil};
use jiff_sqlx::{Date, DateTime, ToSqlx};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use thiserror::Error;

use crate::secret::SecretHash;

const PAST_CALLS_LIFETIME: SignedDuration = SignedDuration::from_hours(24 * 366);
const SHOWN_PAST_CALLS: u32 = 50;

/// The database.
#[derive(Debug, Clone)]
pub struct Store {
    pool: SqlitePool,
}

pub struct StoredMember {
    pub id: MemberId,
    pub name: String,
    pub password_hash: String,
}

/// The names of the files that a contact has.
#[derive(Debug, Default)]
pub struct ContactFiles {
    /// The whole photo that the face comes from.
    pub photo: Option<String>,
    pub face: Option<String>,
}

impl ContactFiles {
    pub fn into_names(self) -> impl Iterator<Item = String> {
        [self.photo, self.face].into_iter().flatten()
    }
}

/// A session, with what is known of the phone app that uses it.
pub struct StoredSession {
    pub member: Member,
    /// Calls ring there.
    pub is_phone: bool,
    pub app_version: Option<AppVersion>,
    pub last_contact: Option<Timestamp>,
}

pub struct StoredTablet {
    pub id: TabletId,
    pub app_version: Option<AppVersion>,
}

/// What an invitation makes of someone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvitedAs {
    Member,
    /// A member that the tablet can also call.
    Contact,
}

/// How a sign-in code reaches the phone app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeCarrier {
    /// The link that opens the app.
    Link,
    /// The file that installs the app.
    File,
}

/// A tablet, with its last report.
pub struct ReportingTablet {
    pub id: TabletId,
    pub name: Option<TabletName>,
    pub last: Option<LastReport>,
}

/// What a tablet reported last.
pub struct LastReport {
    pub report: TabletReport,
    pub received_at: Timestamp,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("the database failed: {0}")]
    Database(#[from] sqlx::Error),
    #[error("the database cannot be updated: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("the database holds an ID out of range: {0}")]
    Id(#[from] std::num::TryFromIntError),
    #[error("the database holds a time out of range: {0}")]
    Time(#[from] jiff::Error),
    #[error("the database holds a bad text: {0}")]
    Text(#[from] EventTextError),
    #[error("the database holds a bad period: {0}")]
    Period(#[from] DisplayPeriodError),
    #[error("the database holds a bad caption: {0}")]
    Caption(#[from] CaptionTooLong),
    #[error("the database holds a bad setting: {0}")]
    PhotoInterval(#[from] PhotoIntervalError),
    #[error("the database holds a bad contact: {0}")]
    ContactName(#[from] ContactNameError),
    #[error("the database holds a bad face: {0}")]
    FaceFrame(#[from] FaceFrameError),
    #[error("the database holds a bad tablet name: {0}")]
    TabletName(#[from] TabletNameError),
    #[error("the database holds a bad version: {0}")]
    AppVersion(#[from] AppVersionError),
    #[error("the database holds a bad call: {0}")]
    CallEnding(String),
    #[error("the database holds an unknown language: {0}")]
    Language(String),
    #[error("a report cannot be written: {0}")]
    Report(#[from] serde_json::Error),
}

struct EventRow {
    id: i64,
    author: String,
    text: String,
    day: Date,
    appears_at: DateTime,
    disappears_at: DateTime,
}

impl TryFrom<EventRow> for Event {
    type Error = StoreError;

    fn try_from(row: EventRow) -> Result<Self, StoreError> {
        Ok(Self {
            id: EventId::new(u32::try_from(row.id)?),
            author: row.author,
            draft: EventDraft {
                text: EventText::try_new(&row.text)?,
                day: row.day.to_jiff(),
                display: DisplayPeriod::try_new(
                    row.appears_at.to_jiff(),
                    row.disappears_at.to_jiff(),
                )?,
            },
        })
    }
}

/// A message's times, as the database keeps them.
struct StoredTimes {
    day: Date,
    appears_at: DateTime,
    disappears_at: DateTime,
}

impl StoredTimes {
    fn of(draft: &EventDraft) -> Self {
        Self {
            day: draft.day.to_sqlx(),
            appears_at: draft.display.appears_at().to_sqlx(),
            disappears_at: draft.display.disappears_at().to_sqlx(),
        }
    }
}

impl Store {
    pub async fn open(path: &Path) -> Result<Self, StoreError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal);
        let pool = SqlitePool::connect_with(options).await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn has_no_member(&self) -> Result<bool, StoreError> {
        let count = sqlx::query_scalar!("SELECT COUNT(*) FROM members").fetch_one(&self.pool);
        Ok(count.await? == 0)
    }

    pub async fn member(&self, name: &str) -> Result<Option<StoredMember>, StoreError> {
        let row = sqlx::query!(
            "SELECT id, name, password_hash FROM members WHERE name = $1",
            name
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| {
            Ok(StoredMember {
                id: MemberId::new(u32::try_from(row.id)?),
                name: row.name,
                password_hash: row.password_hash,
            })
        })
        .transpose()
    }

    pub async fn members(&self) -> Result<Vec<Member>, StoreError> {
        let rows = sqlx::query!("SELECT id, name FROM members ORDER BY name")
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(Member {
                    id: MemberId::new(u32::try_from(row.id)?),
                    name: row.name,
                })
            })
            .collect()
    }

    pub async fn add_member(&self, name: &str, password_hash: &str) -> Result<(), StoreError> {
        sqlx::query!(
            "INSERT INTO members (name, password_hash) VALUES ($1, $2)",
            name,
            password_hash
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Changes the password, and ends every session opened with the old one.
    pub async fn set_password(&self, name: &str, password_hash: &str) -> Result<(), StoreError> {
        let mut transaction = self.pool.begin().await?;
        sqlx::query!(
            "UPDATE members SET password_hash = $1 WHERE name = $2",
            password_hash,
            name
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query!(
            "DELETE FROM sessions WHERE member_id IN (SELECT id FROM members WHERE name = $1)",
            name
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Removes the member, their invitation and the contacts that call them. It returns the files of
    /// these contacts, or `None` when there is neither a member nor an invitation.
    pub async fn remove_member(&self, name: &str) -> Result<Option<Vec<String>>, StoreError> {
        let mut transaction = self.pool.begin().await?;
        let files = sqlx::query_as!(
            ContactFiles,
            "SELECT photo_file_name AS photo, face_file_name AS face FROM contacts
             WHERE member_id IN (SELECT id FROM members WHERE name = $1)",
            name
        )
        .fetch_all(&mut *transaction)
        .await?;
        let deletion = sqlx::query!("DELETE FROM members WHERE name = $1", name)
            .execute(&mut *transaction)
            .await?;
        let cancellation = sqlx::query!("DELETE FROM invitations WHERE name = $1", name)
            .execute(&mut *transaction)
            .await?;
        transaction.commit().await?;
        let is_known = deletion.rows_affected() + cancellation.rows_affected() > 0;
        Ok(is_known.then(|| {
            files
                .into_iter()
                .flat_map(ContactFiles::into_names)
                .collect()
        }))
    }

    /// Makes `code` the only one that invites `name`.
    pub async fn set_invitation(
        &self,
        name: &str,
        code: &SecretHash,
        invited_as: InvitedAs,
        expires_at: Timestamp,
    ) -> Result<(), StoreError> {
        let (code, expires_at) = (code.as_bytes(), expires_at.as_second());
        let adds_contact = invited_as == InvitedAs::Contact;
        sqlx::query!(
            "INSERT OR REPLACE INTO invitations (name, code_hash, adds_contact, expires_at_seconds)
             VALUES ($1, $2, $3, $4)",
            name,
            code,
            adds_contact,
            expires_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn invitation(
        &self,
        code: &SecretHash,
        now: Timestamp,
    ) -> Result<Option<Invitation>, StoreError> {
        let (code, now) = (code.as_bytes(), now.as_second());
        let name = sqlx::query_scalar!(
            "SELECT name FROM invitations WHERE code_hash = $1 AND expires_at_seconds > $2",
            code,
            now
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(name.map(|name| Invitation { name }))
    }

    /// Uses up the invitation, gives its member this password, and opens a session. The member's
    /// other sessions end. It returns `None` when the code is not valid.
    pub async fn accept_invitation(
        &self,
        code: &SecretHash,
        password_hash: &str,
        session: &SecretHash,
        now: Timestamp,
        session_expires_at: Timestamp,
    ) -> Result<Option<Welcome>, StoreError> {
        let (code, now) = (code.as_bytes(), now.as_second());
        let (session, session_expires_at) = (session.as_bytes(), session_expires_at.as_second());
        let mut transaction = self.pool.begin().await?;
        let invitation = sqlx::query!(
            r#"DELETE FROM invitations WHERE code_hash = $1 AND expires_at_seconds > $2
               RETURNING name, adds_contact AS "adds_contact: bool""#,
            code,
            now
        )
        .fetch_optional(&mut *transaction)
        .await?;
        let Some(invitation) = invitation else {
            return Ok(None);
        };
        let member = sqlx::query!(
            "INSERT INTO members (name, password_hash) VALUES ($1, $2)
             ON CONFLICT (name) DO UPDATE SET password_hash = excluded.password_hash
             RETURNING id, name",
            invitation.name,
            password_hash
        )
        .fetch_one(&mut *transaction)
        .await?;
        let member = Member {
            id: MemberId::new(u32::try_from(member.id)?),
            name: member.name,
        };
        let member_id = member.id.get();
        sqlx::query!("DELETE FROM sessions WHERE member_id = $1", member_id)
            .execute(&mut *transaction)
            .await?;
        sqlx::query!(
            "INSERT INTO sessions (token_hash, member_id, expires_at_seconds) VALUES ($1, $2, $3)",
            session,
            member_id,
            session_expires_at
        )
        .execute(&mut *transaction)
        .await?;
        let contact = if invitation.adds_contact {
            let name = ContactName::try_new(&member.name)?;
            let (name, max) = (name.as_str(), i64::try_from(MAX_CONTACTS)?);
            sqlx::query!(
                "INSERT INTO contacts (name, member_id)
                 SELECT $1, $2 WHERE (SELECT COUNT(*) FROM contacts) < $3
                     AND NOT EXISTS (SELECT 1 FROM contacts WHERE member_id = $2)",
                name,
                member_id,
                max
            )
            .execute(&mut *transaction)
            .await?;
            let contacts = sqlx::query_scalar!(
                "SELECT COUNT(*) FROM contacts WHERE member_id = $1",
                member_id
            );
            if contacts.fetch_one(&mut *transaction).await? > 0 {
                InvitedContact::OnTablet
            } else {
                InvitedContact::NoPlaceLeft
            }
        } else {
            InvitedContact::NotAsked
        };
        transaction.commit().await?;
        Ok(Some(Welcome { member, contact }))
    }

    /// Makes `code` the only one that this carrier brings to the phone app from `session`.
    pub async fn set_sign_in_code(
        &self,
        session: &SecretHash,
        carrier: CodeCarrier,
        code: &SecretHash,
        expires_at: Timestamp,
    ) -> Result<(), StoreError> {
        let (session, code) = (session.as_bytes(), code.as_bytes());
        let is_in_file = carrier == CodeCarrier::File;
        let expires_at = expires_at.as_second();
        sqlx::query!(
            "INSERT INTO sign_in_codes
                 (session_token_hash, is_in_file, code_hash, expires_at_seconds)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (session_token_hash, is_in_file) DO UPDATE SET
                 code_hash = excluded.code_hash,
                 expires_at_seconds = excluded.expires_at_seconds",
            session,
            is_in_file,
            code,
            expires_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Uses up the code, and opens another session for its member. It returns `None` when the code
    /// is not valid.
    pub async fn use_sign_in_code(
        &self,
        code: &SecretHash,
        session: &SecretHash,
        now: Timestamp,
        session_expires_at: Timestamp,
    ) -> Result<Option<Member>, StoreError> {
        let (code, session, now) = (code.as_bytes(), session.as_bytes(), now.as_second());
        let session_expires_at = session_expires_at.as_second();
        let mut transaction = self.pool.begin().await?;
        let origin = sqlx::query_scalar!(
            "DELETE FROM sign_in_codes WHERE code_hash = $1 AND expires_at_seconds > $2
             RETURNING session_token_hash",
            code,
            now
        )
        .fetch_optional(&mut *transaction)
        .await?;
        let member = sqlx::query!(
            "SELECT members.id, members.name
             FROM sessions JOIN members ON members.id = sessions.member_id
             WHERE token_hash = $1 AND expires_at_seconds > $2",
            origin,
            now
        )
        .fetch_optional(&mut *transaction)
        .await?;
        let Some(member) = member else {
            return Ok(None);
        };
        sqlx::query!(
            "INSERT INTO sessions (token_hash, member_id, expires_at_seconds) VALUES ($1, $2, $3)",
            session,
            member.id,
            session_expires_at
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(Some(Member {
            id: MemberId::new(u32::try_from(member.id)?),
            name: member.name,
        }))
    }

    pub async fn add_session(
        &self,
        member: MemberId,
        token: &SecretHash,
        now: Timestamp,
        expires_at: Timestamp,
    ) -> Result<(), StoreError> {
        let now = now.as_second();
        sqlx::query!("DELETE FROM sessions WHERE expires_at_seconds <= $1", now)
            .execute(&self.pool)
            .await?;
        let (token, member) = (token.as_bytes(), member.get());
        let expires_at = expires_at.as_second();
        sqlx::query!(
            "INSERT INTO sessions (token_hash, member_id, expires_at_seconds) VALUES ($1, $2, $3)",
            token,
            member,
            expires_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The member whose session it is.
    pub async fn session(
        &self,
        token: &SecretHash,
        now: Timestamp,
    ) -> Result<Option<StoredSession>, StoreError> {
        let (token, now) = (token.as_bytes(), now.as_second());
        let row = sqlx::query!(
            "SELECT members.id, members.name, app_version, last_contact_seconds,
                 EXISTS (SELECT 1 FROM phones WHERE session_token_hash = token_hash)
                     AS \"is_phone: bool\"
             FROM sessions JOIN members ON members.id = sessions.member_id
             WHERE token_hash = $1 AND expires_at_seconds > $2",
            token,
            now
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| {
            Ok(StoredSession {
                member: Member {
                    id: MemberId::new(u32::try_from(row.id)?),
                    name: row.name,
                },
                is_phone: row.is_phone,
                app_version: app_version(row.app_version.as_deref())?,
                last_contact: last_contact(row.last_contact_seconds)?,
            })
        })
        .transpose()
    }

    /// Keeps when the phone app of this session spoke to the server. Without a version, the last one
    /// stays.
    pub async fn set_phone_contact(
        &self,
        session: &SecretHash,
        version: Option<AppVersion>,
        now: Timestamp,
    ) -> Result<(), StoreError> {
        let version = version.map(|version| version.to_string());
        let (session, now) = (session.as_bytes(), now.as_second());
        sqlx::query!(
            "UPDATE sessions
             SET app_version = COALESCE($1, app_version), last_contact_seconds = $2
             WHERE token_hash = $3",
            version,
            now,
            session
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The phones that ring, by owner.
    pub async fn phones(&self, now: Timestamp) -> Result<Vec<FamilyPhone>, StoreError> {
        let now = now.as_second();
        let rows = sqlx::query!(
            "SELECT hex(token_hash) AS \"id!: String\", members.name, app_version,
                    last_contact_seconds
             FROM phones
             JOIN sessions ON token_hash = session_token_hash
             JOIN members ON members.id = member_id
             WHERE expires_at_seconds > $1
             ORDER BY members.name, last_contact_seconds DESC",
            now
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                Ok(FamilyPhone {
                    id: PhoneId(row.id),
                    owner: row.name,
                    app_version: app_version(row.app_version.as_deref())?,
                    last_contact: last_contact(row.last_contact_seconds)?,
                })
            })
            .collect()
    }

    /// Ends the session of a phone that has not spoken to the server after `gone_since`. It returns
    /// `false` when there is no such phone.
    pub async fn remove_gone_phone(
        &self,
        id: &PhoneId,
        gone_since: Timestamp,
    ) -> Result<bool, StoreError> {
        let gone_since = gone_since.as_second();
        let deletion = sqlx::query!(
            "DELETE FROM sessions
             WHERE hex(token_hash) = $1
               AND token_hash IN (SELECT session_token_hash FROM phones)
               AND COALESCE(last_contact_seconds < $2, TRUE)",
            id.0,
            gone_since
        )
        .execute(&self.pool)
        .await?;
        Ok(deletion.rows_affected() > 0)
    }

    /// Rings on the phone of this session from now on, and makes the session last until then.
    pub async fn add_phone(
        &self,
        session: &SecretHash,
        installation_id: &str,
        expires_at: Timestamp,
    ) -> Result<(), StoreError> {
        let (session, expires_at) = (session.as_bytes(), expires_at.as_second());
        let mut transaction = self.pool.begin().await?;
        sqlx::query!(
            "UPDATE sessions SET expires_at_seconds = $1 WHERE token_hash = $2",
            expires_at,
            session
        )
        .execute(&mut *transaction)
        .await?;
        // The same phone may have signed in again.
        sqlx::query!(
            "DELETE FROM phones WHERE installation_id = $1 OR session_token_hash = $2",
            installation_id,
            session
        )
        .execute(&mut *transaction)
        .await?;
        sqlx::query!(
            "INSERT INTO phones (session_token_hash, installation_id) VALUES ($1, $2)",
            session,
            installation_id
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Where Firebase reaches the phones on which the member is signed in.
    pub async fn installation_ids(
        &self,
        member: MemberId,
        now: Timestamp,
    ) -> Result<Vec<String>, StoreError> {
        let (member, now) = (member.get(), now.as_second());
        let tokens = sqlx::query_scalar!(
            "SELECT installation_id
             FROM phones JOIN sessions ON token_hash = session_token_hash
             WHERE member_id = $1 AND expires_at_seconds > $2",
            member,
            now
        );
        Ok(tokens.fetch_all(&self.pool).await?)
    }

    /// Where Firebase reaches the phone of this session.
    pub async fn installation_id(
        &self,
        session: &SecretHash,
    ) -> Result<Option<String>, StoreError> {
        let session = session.as_bytes();
        let id = sqlx::query_scalar!(
            "SELECT installation_id FROM phones WHERE session_token_hash = $1",
            session
        );
        Ok(id.fetch_optional(&self.pool).await?)
    }

    pub async fn remove_phone(&self, installation_id: &str) -> Result<(), StoreError> {
        sqlx::query!(
            "DELETE FROM phones WHERE installation_id = $1",
            installation_id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Keeps a call that is over, and forgets those of more than a year ago.
    pub async fn add_past_call(&self, call: &PastCall) -> Result<(), StoreError> {
        let (tablet, tablet_name) = (
            call.tablet.get(),
            call.tablet_name.as_ref().map(TabletName::as_str),
        );
        let (contact, rang_at) = (call.contact.as_str(), call.rang_at.as_second());
        let ending = ending_text(call.ending);
        let oldest = (call.rang_at - PAST_CALLS_LIFETIME).as_second();
        let mut transaction = self.pool.begin().await?;
        sqlx::query!("DELETE FROM past_calls WHERE rang_at_seconds < $1", oldest)
            .execute(&mut *transaction)
            .await?;
        sqlx::query!(
            "INSERT INTO past_calls
             (tablet_id, tablet_name, contact_name, rang_at_seconds, talk_seconds, ending)
             VALUES ($1, $2, $3, $4, $5, $6)",
            tablet,
            tablet_name,
            contact,
            rang_at,
            call.talk_seconds,
            ending
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    /// The last calls, from the most recent.
    pub async fn past_calls(&self) -> Result<Vec<PastCall>, StoreError> {
        let rows = sqlx::query!(
            "SELECT tablet_id, tablet_name, contact_name, rang_at_seconds, talk_seconds, ending
             FROM past_calls ORDER BY id DESC LIMIT $1",
            SHOWN_PAST_CALLS
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let tablet_name = row.tablet_name.as_deref();
                let mut endings = CallEnding::ALL.into_iter();
                let ending = endings.find(|ending| ending_text(*ending) == row.ending);
                Ok(PastCall {
                    tablet: TabletId::new(u32::try_from(row.tablet_id)?),
                    tablet_name: tablet_name.map(TabletName::try_new).transpose()?,
                    contact: ContactName::try_new(&row.contact_name)?,
                    rang_at: Timestamp::from_second(row.rang_at_seconds)?,
                    talk_seconds: row.talk_seconds.map(u32::try_from).transpose()?,
                    ending: ending.ok_or(StoreError::CallEnding(row.ending))?,
                })
            })
            .collect()
    }

    pub async fn remove_session(&self, token: &SecretHash) -> Result<(), StoreError> {
        let token = token.as_bytes();
        sqlx::query!("DELETE FROM sessions WHERE token_hash = $1", token)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The events, by day, that were still on screen or to come after `since`.
    pub async fn events_since(&self, since: civil::DateTime) -> Result<Vec<Event>, StoreError> {
        let since = since.to_sqlx();
        let rows = sqlx::query_file_as!(EventRow, "src/store_events_since.sql", since)
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter().map(Event::try_from).collect()
    }

    pub async fn add_event(&self, author: &str, draft: &EventDraft) -> Result<(), StoreError> {
        let text = draft.text.as_str();
        let times = StoredTimes::of(draft);
        sqlx::query!(
            "INSERT INTO events (author, text, day, appears_at, disappears_at)
             VALUES ($1, $2, $3, $4, $5)",
            author,
            text,
            times.day,
            times.appears_at,
            times.disappears_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_event(&self, id: EventId, draft: &EventDraft) -> Result<bool, StoreError> {
        let (id, text) = (id.get(), draft.text.as_str());
        let times = StoredTimes::of(draft);
        let update = sqlx::query!(
            "UPDATE events SET text = $1, day = $2, appears_at = $3, disappears_at = $4
             WHERE id = $5",
            text,
            times.day,
            times.appears_at,
            times.disappears_at,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    pub async fn remove_event(&self, id: EventId) -> Result<bool, StoreError> {
        let id = id.get();
        let deletion = sqlx::query!("DELETE FROM events WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(deletion.rows_affected() > 0)
    }

    /// Makes `code` the only code that connects a tablet.
    pub async fn set_pairing_code(
        &self,
        code: &SecretHash,
        expires_at: Timestamp,
    ) -> Result<(), StoreError> {
        let (code, expires_at) = (code.as_bytes(), expires_at.as_second());
        let mut transaction = self.pool.begin().await?;
        sqlx::query!("DELETE FROM pairing_codes")
            .execute(&mut *transaction)
            .await?;
        sqlx::query!(
            "INSERT INTO pairing_codes (code_hash, expires_at_seconds) VALUES ($1, $2)",
            code,
            expires_at
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }

    /// Connects a tablet and uses up the code. It returns `false` when the code is not valid.
    pub async fn pair_tablet(
        &self,
        code: &SecretHash,
        token: &SecretHash,
        now: Timestamp,
    ) -> Result<bool, StoreError> {
        let (code, token, now) = (code.as_bytes(), token.as_bytes(), now.as_second());
        let mut transaction = self.pool.begin().await?;
        let used = sqlx::query!(
            "DELETE FROM pairing_codes WHERE code_hash = $1 AND expires_at_seconds > $2",
            code,
            now
        )
        .execute(&mut *transaction)
        .await?;
        if used.rows_affected() == 0 {
            return Ok(false);
        }
        sqlx::query!(
            "INSERT INTO tablets (token_hash, paired_at_seconds) VALUES ($1, $2)",
            token,
            now
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(true)
    }

    pub async fn tablets(&self) -> Result<Vec<Tablet>, StoreError> {
        let rows = sqlx::query!(
            "SELECT id, name, paired_at_seconds, app_version FROM tablets ORDER BY id"
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                Ok(Tablet {
                    id: TabletId::new(u32::try_from(row.id)?),
                    name: row.name.as_deref().map(TabletName::try_new).transpose()?,
                    paired_at: Timestamp::from_second(row.paired_at_seconds)?,
                    app_version: app_version(row.app_version.as_deref())?,
                })
            })
            .collect()
    }

    pub async fn tablet_with_token(
        &self,
        token: &SecretHash,
    ) -> Result<Option<StoredTablet>, StoreError> {
        let token = token.as_bytes();
        let row = sqlx::query!(
            "SELECT id, app_version FROM tablets WHERE token_hash = $1",
            token
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| {
            Ok(StoredTablet {
                id: TabletId::new(u32::try_from(row.id)?),
                app_version: app_version(row.app_version.as_deref())?,
            })
        })
        .transpose()
    }

    pub async fn set_tablet_app_version(
        &self,
        id: TabletId,
        version: AppVersion,
    ) -> Result<(), StoreError> {
        let (id, version) = (id.get(), version.to_string());
        sqlx::query!(
            "UPDATE tablets SET app_version = $1 WHERE id = $2",
            version,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn has_tablet(&self, id: TabletId) -> Result<bool, StoreError> {
        let id = id.get();
        let found = sqlx::query_scalar!("SELECT id FROM tablets WHERE id = $1", id);
        Ok(found.fetch_optional(&self.pool).await?.is_some())
    }

    pub async fn tablet_name(&self, id: TabletId) -> Result<Option<TabletName>, StoreError> {
        let id = id.get();
        let name = sqlx::query_scalar!("SELECT name FROM tablets WHERE id = $1", id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(name
            .flatten()
            .as_deref()
            .map(TabletName::try_new)
            .transpose()?)
    }

    pub async fn remove_tablet(&self, id: TabletId) -> Result<bool, StoreError> {
        let id = id.get();
        let deletion = sqlx::query!("DELETE FROM tablets WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(deletion.rows_affected() > 0)
    }

    /// Keeps what a tablet reports. It returns `false` when the tablet was removed.
    pub async fn set_report(
        &self,
        id: TabletId,
        report: &TabletReport,
        received_at: Timestamp,
    ) -> Result<bool, StoreError> {
        let (id, received_at) = (id.get(), received_at.as_second());
        let report = serde_json::to_string(report)?;
        let update = sqlx::query!(
            "UPDATE tablets SET report = $1, reported_at_seconds = $2 WHERE id = $3",
            report,
            received_at,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    pub async fn reporting_tablets(&self) -> Result<Vec<ReportingTablet>, StoreError> {
        let rows =
            sqlx::query!("SELECT id, name, report, reported_at_seconds FROM tablets ORDER BY id")
                .fetch_all(&self.pool)
                .await?;
        rows.into_iter()
            .map(|row| {
                // An older server may have kept a report of another shape. The next one replaces it.
                let report = row
                    .report
                    .and_then(|report| serde_json::from_str(&report).ok());
                let last = match (report, row.reported_at_seconds) {
                    (Some(report), Some(seconds)) => Some(LastReport {
                        report,
                        received_at: Timestamp::from_second(seconds)?,
                    }),
                    _ => None,
                };
                Ok(ReportingTablet {
                    id: TabletId::new(u32::try_from(row.id)?),
                    name: row.name.as_deref().map(TabletName::try_new).transpose()?,
                    last,
                })
            })
            .collect()
    }

    pub async fn set_tablet_name(
        &self,
        id: TabletId,
        name: Option<&TabletName>,
    ) -> Result<bool, StoreError> {
        let (id, name) = (id.get(), name.map(TabletName::as_str));
        let update = sqlx::query!("UPDATE tablets SET name = $1 WHERE id = $2", name, id)
            .execute(&self.pool)
            .await?;
        Ok(update.rows_affected() > 0)
    }

    pub async fn contacts(&self) -> Result<Vec<Contact>, StoreError> {
        let rows = sqlx::query!(
            "SELECT id, name, member_id, face_version, photo_file_name, face_left, face_top,
                 face_zoom
             FROM contacts ORDER BY id"
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let face_version = u32::try_from(row.face_version)?;
                let frame = FaceFrame::try_new(
                    u16::try_from(row.face_left)?,
                    u16::try_from(row.face_top)?,
                    u16::try_from(row.face_zoom)?,
                )?;
                Ok(Contact {
                    id: ContactId::new(u32::try_from(row.id)?),
                    draft: ContactDraft {
                        name: ContactName::try_new(&row.name)?,
                        member: MemberId::new(u32::try_from(row.member_id)?),
                    },
                    face: (face_version > 0).then(|| FaceVersion::new(face_version)),
                    frame: row.photo_file_name.map(|_| frame),
                })
            })
            .collect()
    }

    /// Returns `false` when there are already as many contacts as the screen can show.
    pub async fn add_contact(&self, draft: &ContactDraft) -> Result<bool, StoreError> {
        let (name, member) = (draft.name.as_str(), draft.member.get());
        let max = i64::try_from(MAX_CONTACTS)?;
        let insertion = sqlx::query!(
            "INSERT INTO contacts (name, member_id)
             SELECT $1, $2 WHERE (SELECT COUNT(*) FROM contacts) < $3",
            name,
            member,
            max
        )
        .execute(&self.pool)
        .await?;
        Ok(insertion.rows_affected() > 0)
    }

    pub async fn update_contact(
        &self,
        id: ContactId,
        draft: &ContactDraft,
    ) -> Result<bool, StoreError> {
        let (id, name, member) = (id.get(), draft.name.as_str(), draft.member.get());
        let update = sqlx::query!(
            "UPDATE contacts SET name = $1, member_id = $2 WHERE id = $3",
            name,
            member,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    pub async fn remove_contact(&self, id: ContactId) -> Result<bool, StoreError> {
        let id = id.get();
        let deletion = sqlx::query!("DELETE FROM contacts WHERE id = $1", id)
            .execute(&self.pool)
            .await?;
        Ok(deletion.rows_affected() > 0)
    }

    /// Gives the contact a new photo, and the face made from this part of it.
    pub async fn set_photo(
        &self,
        id: ContactId,
        photo: &str,
        face: &str,
        frame: FaceFrame,
    ) -> Result<bool, StoreError> {
        let (id, left, top, zoom) = (id.get(), frame.left(), frame.top(), frame.zoom());
        let update = sqlx::query!(
            "UPDATE contacts SET photo_file_name = $1, face_file_name = $2, face_left = $3,
                 face_top = $4, face_zoom = $5, face_version = face_version + 1
             WHERE id = $6",
            photo,
            face,
            left,
            top,
            zoom,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    /// Changes which part of `photo` the face shows. It returns `false` when the contact has
    /// another photo by now.
    pub async fn set_frame(
        &self,
        id: ContactId,
        photo: &str,
        face: &str,
        frame: FaceFrame,
    ) -> Result<bool, StoreError> {
        let (id, left, top, zoom) = (id.get(), frame.left(), frame.top(), frame.zoom());
        let update = sqlx::query!(
            "UPDATE contacts SET face_file_name = $1, face_left = $2, face_top = $3,
                 face_zoom = $4, face_version = face_version + 1
             WHERE id = $5 AND photo_file_name = $6",
            face,
            left,
            top,
            zoom,
            id,
            photo
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    /// The files of the contact, which has none when it does not exist.
    pub async fn contact_files(&self, id: ContactId) -> Result<ContactFiles, StoreError> {
        let id = id.get();
        let files = sqlx::query_as!(
            ContactFiles,
            "SELECT photo_file_name AS photo, face_file_name AS face FROM contacts WHERE id = $1",
            id
        );
        Ok(files.fetch_optional(&self.pool).await?.unwrap_or_default())
    }

    pub async fn photos(&self) -> Result<Vec<Photo>, StoreError> {
        let rows = sqlx::query!("SELECT id, caption FROM photos ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(Photo {
                    id: PhotoId::new(u32::try_from(row.id)?),
                    caption: Caption::try_new(&row.caption)?,
                })
            })
            .collect()
    }

    pub async fn add_photo(&self, file_name: &str) -> Result<(), StoreError> {
        sqlx::query!(
            "INSERT INTO photos (file_name, caption) VALUES ($1, '')",
            file_name
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn photo_file_name(&self, id: PhotoId) -> Result<Option<String>, StoreError> {
        let id = id.get();
        let name = sqlx::query_scalar!("SELECT file_name FROM photos WHERE id = $1", id);
        Ok(name.fetch_optional(&self.pool).await?)
    }

    pub async fn set_caption(&self, id: PhotoId, caption: &Caption) -> Result<bool, StoreError> {
        let (id, caption) = (id.get(), caption.as_str());
        let update = sqlx::query!("UPDATE photos SET caption = $1 WHERE id = $2", caption, id)
            .execute(&self.pool)
            .await?;
        Ok(update.rows_affected() > 0)
    }

    /// Removes a photo and returns its file's name, or `None` when there is no such photo.
    pub async fn remove_photo(&self, id: PhotoId) -> Result<Option<String>, StoreError> {
        let id = id.get();
        let name = sqlx::query_scalar!("DELETE FROM photos WHERE id = $1 RETURNING file_name", id);
        Ok(name.fetch_optional(&self.pool).await?)
    }

    pub async fn settings(&self) -> Result<TabletSettings, StoreError> {
        let row = sqlx::query!(
            r#"SELECT photo_interval_seconds, night_calls AS "night_calls: bool",
                      tablet_hang_up AS "tablet_hang_up: bool", language
               FROM settings"#
        )
        .fetch_one(&self.pool)
        .await?;
        let seconds = u32::try_from(row.photo_interval_seconds)?;
        Ok(TabletSettings {
            photo_interval: PhotoInterval::try_from_seconds(seconds)?,
            night_calls: if row.night_calls {
                NightCalls::Allowed
            } else {
                NightCalls::Hidden
            },
            tablet_hang_up: if row.tablet_hang_up {
                TabletHangUp::Allowed
            } else {
                TabletHangUp::Hidden
            },
            language: TabletLanguage::from_code(&row.language)
                .ok_or(StoreError::Language(row.language))?,
        })
    }

    pub async fn set_settings(&self, settings: SettingsChange) -> Result<(), StoreError> {
        let seconds = settings.photo_interval.seconds();
        let night_calls = settings.night_calls == NightCalls::Allowed;
        let tablet_hang_up = settings.tablet_hang_up == TabletHangUp::Allowed;
        let language = settings.language.map(TabletLanguage::code);
        sqlx::query!(
            "UPDATE settings
             SET photo_interval_seconds = $1, night_calls = $2, tablet_hang_up = $3,
                 language = coalesce($4, language)",
            seconds,
            night_calls,
            tablet_hang_up,
            language
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

fn ending_text(ending: CallEnding) -> &'static str {
    match ending {
        CallEnding::Abandoned => "abandoned",
        CallEnding::Declined => "declined",
        CallEnding::Unanswered => "unanswered",
        CallEnding::Unconnected => "unconnected",
        CallEnding::TabletHungUp => "tablet hung up",
        CallEnding::FamilyHungUp => "family hung up",
    }
}

fn app_version(text: Option<&str>) -> Result<Option<AppVersion>, StoreError> {
    Ok(text.map(AppVersion::try_new).transpose()?)
}

fn last_contact(seconds: Option<i64>) -> Result<Option<Timestamp>, StoreError> {
    Ok(seconds.map(Timestamp::from_second).transpose()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::Language;
    use tempfile::TempDir;

    fn draft(
        text: &str,
        appears_at: civil::DateTime,
        disappears_at: civil::DateTime,
    ) -> EventDraft {
        EventDraft {
            text: EventText::try_new(text).unwrap(),
            day: appears_at.date(),
            display: DisplayPeriod::try_new(appears_at, disappears_at).unwrap(),
        }
    }

    #[tokio::test]
    async fn a_contact_without_a_version_keeps_the_last_one() {
        let folder = TempDir::new().unwrap();
        let store = Store::open(&folder.path().join("test.db")).await.unwrap();
        store.add_member("Marie", "hash").await.unwrap();
        let session = SecretHash::of("token");
        let now = Timestamp::now();
        let expires_at = now + SignedDuration::from_hours(1);
        store
            .add_session(MemberId::new(1), &session, now, expires_at)
            .await
            .unwrap();

        let version = Some(AppVersion::new(0, 2, 2));
        for sent in [version, None] {
            store.set_phone_contact(&session, sent, now).await.unwrap();
            let stored = store.session(&session, now).await.unwrap().unwrap();
            assert_eq!(stored.app_version, version);
        }
    }

    #[tokio::test]
    async fn a_face_without_its_whole_photo_has_no_frame() {
        let folder = TempDir::new().unwrap();
        let store = Store::open(&folder.path().join("test.db")).await.unwrap();
        store.add_member("Marie", "hash").await.unwrap();
        sqlx::query!(
            "INSERT INTO contacts (name, member_id, face_version, face_file_name)
             VALUES ('Marie', 1, 1, 'face.jpg')"
        )
        .execute(&store.pool)
        .await
        .unwrap();

        let contacts = store.contacts().await.unwrap();
        let contact = contacts.first().unwrap();
        assert!(contact.face.is_some());
        assert_eq!(contact.frame, None);
        let files = store.contact_files(contact.id).await.unwrap();
        assert_eq!(files.into_names().collect::<Vec<_>>(), ["face.jpg"]);
    }

    #[tokio::test]
    async fn a_frame_is_for_the_photo_that_the_contact_has() {
        let folder = TempDir::new().unwrap();
        let store = Store::open(&folder.path().join("test.db")).await.unwrap();
        store.add_member("Marie", "hash").await.unwrap();
        let draft = ContactDraft {
            name: ContactName::try_new("Marie").unwrap(),
            member: MemberId::new(1),
        };
        store.add_contact(&draft).await.unwrap();
        let id = ContactId::new(1);
        let frame = FaceFrame::try_new(0, 1000, 200).unwrap();
        let middle = FaceFrame::MIDDLE;
        assert!(store.set_photo(id, "new", "face", middle).await.unwrap());

        assert!(!store.set_frame(id, "old", "other", frame).await.unwrap());
        assert!(store.set_frame(id, "new", "framed", frame).await.unwrap());
        let contacts = store.contacts().await.unwrap();
        assert_eq!(contacts.first().unwrap().frame, Some(frame));
        let files = store.remove_member("Marie").await.unwrap();
        assert_eq!(files.unwrap(), ["new", "framed"], "both files go");
    }

    #[tokio::test]
    async fn a_server_with_members_keeps_a_tablet_in_french() {
        for (members, language) in [
            (vec![], TabletLanguage::Automatic),
            (vec!["Marie"], TabletLanguage::Fixed(Language::French)),
        ] {
            let folder = TempDir::new().unwrap();
            let path = folder.path().join("family-tablet.db");
            let store = Store::open(&path).await.unwrap();
            for member in members {
                store.add_member(member, "hash").await.unwrap();
            }
            // The database as the versions before this migration left it.
            sqlx::raw_sql(
                "DELETE FROM _sqlx_migrations WHERE version = 14;
                 ALTER TABLE settings DROP COLUMN language;",
            )
            .execute(&store.pool)
            .await
            .unwrap();
            store.pool.close().await;

            let store = Store::open(&path).await.unwrap();
            assert_eq!(store.settings().await.unwrap().language, language);
        }
    }

    #[tokio::test]
    async fn every_language_is_kept() {
        let folder = TempDir::new().unwrap();
        let store = Store::open(&folder.path().join("test.db")).await.unwrap();
        let languages = Language::ALL.map(TabletLanguage::Fixed);
        for language in languages.into_iter().chain([TabletLanguage::Automatic]) {
            let settings = TabletSettings {
                language,
                ..TabletSettings::default()
            };
            store.set_settings(settings.into()).await.unwrap();
            assert_eq!(store.settings().await.unwrap(), settings);
        }
    }

    #[tokio::test]
    async fn messages_saved_with_a_space_in_their_times_are_still_read() {
        let folder = TempDir::new().unwrap();
        let path = folder.path().join("family-tablet.db");
        let store = Store::open(&path).await.unwrap();
        // The database as the versions before this migration left it.
        sqlx::raw_sql(
            "DELETE FROM _sqlx_migrations WHERE version = 9;
             INSERT INTO events (author, text, day, appears_at, disappears_at)
             VALUES ('Marie', 'Ancien', '2026-12-23', '2026-12-23 14:00:00', '2026-12-23 22:00:00');",
        )
        .execute(&store.pool)
        .await
        .unwrap();
        store.pool.close().await;

        let store = Store::open(&path).await.unwrap();
        let day = civil::date(2026, 12, 23);
        let old = draft("Ancien", day.at(14, 0, 0, 0), day.at(22, 0, 0, 0));
        let new = draft("Nouveau", day.at(9, 0, 0, 0), day.at(12, 0, 0, 0));
        store.add_event("Marie", &new).await.unwrap();

        let drafts_since = async |since| {
            let events = store.events_since(since).await.unwrap();
            events
                .into_iter()
                .map(|event| event.draft)
                .collect::<Vec<_>>()
        };
        assert_eq!(drafts_since(day.at(0, 0, 0, 0)).await, [new, old.clone()]);
        assert_eq!(drafts_since(day.at(18, 0, 0, 0)).await, [old]);
        assert_eq!(drafts_since(day.at(22, 0, 1, 0)).await, []);
    }
}
