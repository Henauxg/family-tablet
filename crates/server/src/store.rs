use std::path::Path;

use chrono::{DateTime, NaiveDateTime, Utc};
use family_tablet_model::{
    CallCamera, Caption, CaptionTooLong, Contact, ContactDraft, ContactId, ContactName,
    ContactNameError, DisplayPeriod, DisplayPeriodError, Event, EventDraft, EventId, EventText,
    EventTextError, FaceVersion, MAX_CONTACTS, Member, MemberId, NightCalls, PhoneNumber,
    PhoneNumberError, Photo, PhotoId, PhotoInterval, PhotoIntervalError, Tablet, TabletId,
    TabletName, TabletNameError, TabletReport, TabletSettings,
};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use thiserror::Error;

use crate::secret::SecretHash;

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

/// A tablet, with its last report.
pub struct ReportingTablet {
    pub id: TabletId,
    pub name: Option<TabletName>,
    pub last: Option<LastReport>,
}

/// What a tablet reported last.
pub struct LastReport {
    pub report: TabletReport,
    pub received_at: DateTime<Utc>,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("the database failed: {0}")]
    Database(#[from] sqlx::Error),
    #[error("the database cannot be updated: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("the database holds an ID out of range: {0}")]
    Id(#[from] std::num::TryFromIntError),
    #[error("the database holds a time out of range")]
    Time,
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
    #[error("the database holds a bad number: {0}")]
    PhoneNumber(#[from] PhoneNumberError),
    #[error("the database holds a bad tablet name: {0}")]
    TabletName(#[from] TabletNameError),
    #[error("a report cannot be written: {0}")]
    Report(#[from] serde_json::Error),
}

struct EventRow {
    id: i64,
    author: String,
    text: String,
    time: NaiveDateTime,
    appears_at: NaiveDateTime,
    disappears_at: NaiveDateTime,
}

impl TryFrom<EventRow> for Event {
    type Error = StoreError;

    fn try_from(row: EventRow) -> Result<Self, StoreError> {
        Ok(Self {
            id: EventId::new(u32::try_from(row.id)?),
            author: row.author,
            draft: EventDraft {
                text: EventText::try_new(&row.text)?,
                time: row.time,
                display: DisplayPeriod::try_new(row.appears_at, row.disappears_at)?,
            },
        })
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

    pub async fn remove_member(&self, name: &str) -> Result<bool, StoreError> {
        let deletion = sqlx::query!("DELETE FROM members WHERE name = $1", name)
            .execute(&self.pool)
            .await?;
        Ok(deletion.rows_affected() > 0)
    }

    pub async fn add_session(
        &self,
        member: MemberId,
        token: &SecretHash,
        now: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let now = now.timestamp();
        sqlx::query!("DELETE FROM sessions WHERE expires_at_seconds <= $1", now)
            .execute(&self.pool)
            .await?;
        let (token, member) = (token.as_bytes(), member.get());
        let expires_at = expires_at.timestamp();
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
    pub async fn session_member(
        &self,
        token: &SecretHash,
        now: DateTime<Utc>,
    ) -> Result<Option<Member>, StoreError> {
        let (token, now) = (token.as_bytes(), now.timestamp());
        let row = sqlx::query!(
            "SELECT members.id, members.name
             FROM sessions JOIN members ON members.id = sessions.member_id
             WHERE token_hash = $1 AND expires_at_seconds > $2",
            token,
            now
        )
        .fetch_optional(&self.pool)
        .await?;
        row.map(|row| {
            Ok(Member {
                id: MemberId::new(u32::try_from(row.id)?),
                name: row.name,
            })
        })
        .transpose()
    }

    pub async fn remove_session(&self, token: &SecretHash) -> Result<(), StoreError> {
        let token = token.as_bytes();
        sqlx::query!("DELETE FROM sessions WHERE token_hash = $1", token)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The events, by time, that were still on screen or to come after `since`.
    pub async fn events_since(&self, since: NaiveDateTime) -> Result<Vec<Event>, StoreError> {
        let rows = sqlx::query_file_as!(EventRow, "src/store_events_since.sql", since)
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter().map(Event::try_from).collect()
    }

    pub async fn add_event(&self, author: &str, draft: &EventDraft) -> Result<(), StoreError> {
        let text = draft.text.as_str();
        let (appears_at, disappears_at) =
            (draft.display.appears_at(), draft.display.disappears_at());
        sqlx::query!(
            "INSERT INTO events (author, text, time, appears_at, disappears_at)
             VALUES ($1, $2, $3, $4, $5)",
            author,
            text,
            draft.time,
            appears_at,
            disappears_at
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_event(&self, id: EventId, draft: &EventDraft) -> Result<bool, StoreError> {
        let (id, text) = (id.get(), draft.text.as_str());
        let (appears_at, disappears_at) =
            (draft.display.appears_at(), draft.display.disappears_at());
        let update = sqlx::query!(
            "UPDATE events SET text = $1, time = $2, appears_at = $3, disappears_at = $4
             WHERE id = $5",
            text,
            draft.time,
            appears_at,
            disappears_at,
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
        expires_at: DateTime<Utc>,
    ) -> Result<(), StoreError> {
        let (code, expires_at) = (code.as_bytes(), expires_at.timestamp());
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
        now: DateTime<Utc>,
    ) -> Result<bool, StoreError> {
        let (code, token, now) = (code.as_bytes(), token.as_bytes(), now.timestamp());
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
        let rows = sqlx::query!("SELECT id, name, paired_at_seconds FROM tablets ORDER BY id")
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter()
            .map(|row| {
                let paired_at = DateTime::from_timestamp(row.paired_at_seconds, 0);
                Ok(Tablet {
                    id: TabletId::new(u32::try_from(row.id)?),
                    name: row.name.as_deref().map(TabletName::try_new).transpose()?,
                    paired_at: paired_at.ok_or(StoreError::Time)?,
                })
            })
            .collect()
    }

    pub async fn tablet_with_token(
        &self,
        token: &SecretHash,
    ) -> Result<Option<TabletId>, StoreError> {
        let token = token.as_bytes();
        let id = sqlx::query_scalar!("SELECT id FROM tablets WHERE token_hash = $1", token)
            .fetch_optional(&self.pool)
            .await?;
        Ok(id.map(u32::try_from).transpose()?.map(TabletId::new))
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
        received_at: DateTime<Utc>,
    ) -> Result<bool, StoreError> {
        let (id, received_at) = (id.get(), received_at.timestamp());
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
                        received_at: DateTime::from_timestamp(seconds, 0)
                            .ok_or(StoreError::Time)?,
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
            "SELECT id, name, member_id, phone, face_version FROM contacts ORDER BY id"
        )
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .map(|row| {
                let face_version = u32::try_from(row.face_version)?;
                let member = row.member_id.map(u32::try_from).transpose()?;
                Ok(Contact {
                    id: ContactId::new(u32::try_from(row.id)?),
                    draft: ContactDraft {
                        name: ContactName::try_new(&row.name)?,
                        member: member.map(MemberId::new),
                        phone: row.phone.as_deref().map(PhoneNumber::try_new).transpose()?,
                    },
                    face: (face_version > 0).then(|| FaceVersion::new(face_version)),
                })
            })
            .collect()
    }

    /// Returns `false` when there are already as many contacts as the screen can show.
    pub async fn add_contact(&self, draft: &ContactDraft) -> Result<bool, StoreError> {
        let (name, member, phone) = contact_columns(draft);
        let max = i64::try_from(MAX_CONTACTS)?;
        let insertion = sqlx::query!(
            "INSERT INTO contacts (name, member_id, phone)
             SELECT $1, $2, $3 WHERE (SELECT COUNT(*) FROM contacts) < $4",
            name,
            member,
            phone,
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
        let id = id.get();
        let (name, member, phone) = contact_columns(draft);
        let update = sqlx::query!(
            "UPDATE contacts SET name = $1, member_id = $2, phone = $3 WHERE id = $4",
            name,
            member,
            phone,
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

    pub async fn set_face(&self, id: ContactId, file_name: &str) -> Result<bool, StoreError> {
        let id = id.get();
        let update = sqlx::query!(
            "UPDATE contacts SET face_file_name = $1, face_version = face_version + 1 WHERE id = $2",
            file_name,
            id
        )
        .execute(&self.pool)
        .await?;
        Ok(update.rows_affected() > 0)
    }

    pub async fn face_file_name(&self, id: ContactId) -> Result<Option<String>, StoreError> {
        let id = id.get();
        let name = sqlx::query_scalar!("SELECT face_file_name FROM contacts WHERE id = $1", id);
        Ok(name.fetch_optional(&self.pool).await?.flatten())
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
                 call_camera AS "call_camera: bool" FROM settings"#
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
            call_camera: if row.call_camera {
                CallCamera::On
            } else {
                CallCamera::Off
            },
        })
    }

    pub async fn set_settings(&self, settings: TabletSettings) -> Result<(), StoreError> {
        let seconds = settings.photo_interval.seconds();
        let night_calls = settings.night_calls == NightCalls::Allowed;
        let call_camera = settings.call_camera == CallCamera::On;
        sqlx::query!(
            "UPDATE settings SET photo_interval_seconds = $1, night_calls = $2, call_camera = $3",
            seconds,
            night_calls,
            call_camera
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

fn contact_columns(draft: &ContactDraft) -> (&str, Option<u32>, Option<&str>) {
    let phone = draft.phone.as_ref().map(PhoneNumber::as_str);
    (draft.name.as_str(), draft.member.map(MemberId::get), phone)
}
