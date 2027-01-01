use chrono::{DateTime, Utc};
use diesel::Connection;
use uuid::Uuid;

use crate::adapters::auth::tokens::{GoogleTokenProvider, TokenDoorClient};
use crate::adapters::cloudflare::r2::client::ObjectStore;
use crate::adapters::gmail::client::{GmailClient, GmailError};
use crate::adapters::gmail::extract::{
    extract_attachments, extract_body_text, header, parse_from_header,
};
use crate::adapters::gmail::types::GmailMessage;
use crate::db::{DbPool, with_connection};
use crate::domain::mail::repository::get_all_mailboxes::SyncableMailbox;
use crate::domain::mail::repository::get_mailbox_for_owner::get_mailbox_for_owner;
use crate::domain::mail::repository::update_attachment_object_key::update_attachment_object_key;
use crate::domain::mail::repository::update_mailbox_sync_state::update_mailbox_sync_state;
use crate::domain::mail::repository::upsert_attachment::{AttachmentUpsert, upsert_attachment};
use crate::domain::mail::repository::upsert_mailbox::upsert_mailbox;
use crate::domain::mail::repository::upsert_message::{MessageUpsert, upsert_message};
use crate::domain::mail::repository::upsert_thread::{ThreadUpsert, upsert_thread};
use crate::domain::user::repository::get_all_users::{SyncableUser, get_all_users};

#[derive(Debug, Clone)]
pub struct MailSyncService {
    db: DbPool,
    token_door: TokenDoorClient,
    object_store: Option<ObjectStore>,
    tracker: SyncTracker,
    inflight: SyncInflight,
}

struct PreparedMessage {
    gmail_message_id: String,
    rfc_message_id: Option<String>,
    from_address: String,
    from_name: Option<String>,
    sent_at: DateTime<Utc>,
    snippet: Option<String>,
    body_text: Option<String>,
    attachments: Vec<PreparedAttachment>,
}

struct PreparedAttachment {
    gmail_attachment_id: String,
    filename: String,
    mime_type: String,
    size_bytes: i64,
}

struct PendingUpload {
    attachment_row_id: Uuid,
    gmail_message_id: String,
    gmail_attachment_id: String,
    mime_type: String,
}

const THREAD_FETCH_DELAY_MS: u64 = 100;

/// Live progress of a running backfill, shared with the HTTP layer so the
/// sidebar can render an honest progress bar instead of a spinner.
/// `threads_total` is Gmail's own `threadsTotal` from the profile.
#[derive(Debug, Clone, Copy)]
pub struct SyncProgress {
    pub threads_synced: usize,
    pub threads_total: i64,
}

pub type SyncTracker =
    std::sync::Arc<tokio::sync::RwLock<std::collections::HashMap<uuid::Uuid, SyncProgress>>>;
pub type SyncInflight = std::sync::Arc<tokio::sync::Mutex<std::collections::HashSet<uuid::Uuid>>>;

#[derive(Debug, thiserror::Error)]
#[error("mailbox sync failed")]
pub struct SyncFailure;

enum SyncStep {
    HistoryExpired,
    Failed,
}

impl MailSyncService {
    pub fn new(db: DbPool, token_door: TokenDoorClient, object_store: Option<ObjectStore>) -> Self {
        Self {
            db,
            token_door,
            object_store,
            tracker: SyncTracker::default(),
            inflight: SyncInflight::default(),
        }
    }

    /// Live backfill progress for a mailbox, while one is running.
    pub async fn progress_for(&self, mailbox_id: uuid::Uuid) -> Option<SyncProgress> {
        self.tracker.read().await.get(&mailbox_id).copied()
    }

    /// Starts a discovery+sync pass for one user in the background.
    /// The per-user in-flight guard inside `sync_user` makes repeated
    /// kicks harmless, so callers never need to dedupe themselves.
    pub fn kick_for_user(&self, user: SyncableUser) {
        let service = self.clone();
        tokio::spawn(async move {
            service.sync_user(&user).await;
        });
    }

    pub async fn sync_all_mailboxes(&self) {
        let users = match with_connection(&self.db, get_all_users).await {
            Ok(users) => users,
            Err(error) => {
                tracing::warn!(%error, "mail sync could not list users");
                return;
            }
        };

        for user in users {
            self.sync_user(&user).await;
        }
    }

    /// Syncs one user end to end: discovers their mailbox through their
    /// Google grant when none is registered yet, then syncs it. The
    /// in-flight guard serializes the timer loop and manual kicks for
    /// the same user — overlapping passes would double-fetch every thread.
    async fn sync_user(&self, user: &SyncableUser) {
        if !self.inflight.lock().await.insert(user.id) {
            tracing::debug!(user_id = %user.id, "sync already in flight for user; skipping");
            return;
        }
        self.sync_user_inner(user).await;
        self.inflight.lock().await.remove(&user.id);
    }

    async fn sync_user_inner(&self, user: &SyncableUser) {
        let db = self.db.clone();
        let user_id = user.id;
        let existing = with_connection(&db, move |connection| {
            get_mailbox_for_owner(connection, user_id)
        })
        .await;

        let mailbox = match existing {
            Ok(Some(mailbox)) => Some(mailbox),
            Ok(None) => self.discover_mailbox(user).await,
            Err(error) => {
                tracing::warn!(%error, user_id = %user.id, "mailbox lookup failed");
                None
            }
        };

        let Some(mailbox) = mailbox else { return };

        if let Err(error) = self.sync_mailbox(&mailbox).await {
            tracing::warn!(%error, mailbox_id = %mailbox.id, "mailbox sync failed; will retry next interval");
        }
        // A finished pass is never progress, success or failure — the
        // tracker only represents work in flight, so clear it here where
        // every exit path converges.
        self.tracker.write().await.remove(&mailbox.id);
    }

    /// Discovers a user's mailbox through their own Google grant: the
    /// access token is proof of ownership, and Gmail's profile answers
    /// which address it belongs to. Returns None quietly when the user
    /// has no Google account connected — that is a state, not an error.
    async fn discover_mailbox(&self, user: &SyncableUser) -> Option<SyncableMailbox> {
        let token = match self
            .token_door
            .google_access_token(&user.auth_user_id)
            .await
        {
            Ok(token) => token,
            Err(_) => {
                tracing::debug!(user_id = %user.id, "no google grant for user; nothing to discover");
                return None;
            }
        };
        let provider = GoogleTokenProvider::new(self.token_door.clone(), user.auth_user_id.clone());
        let gmail = GmailClient::new(token.access_token, provider);
        let profile = match gmail.get_profile().await {
            Ok(profile) => profile,
            Err(error) => {
                tracing::warn!(%error, user_id = %user.id, "gmail profile fetch failed during discovery");
                return None;
            }
        };

        let db = self.db.clone();
        let owner_user_id = user.id;
        let email_address = profile.email_address.clone();
        let mailbox_id = match with_connection(&db, move |connection| {
            upsert_mailbox(connection, owner_user_id, &email_address)
        })
        .await
        {
            Ok(id) => id,
            Err(error) => {
                tracing::warn!(%error, user_id = %user.id, "mailbox upsert failed");
                return None;
            }
        };

        tracing::info!(user_id = %user.id, email = %profile.email_address, "mailbox discovered");
        Some(SyncableMailbox {
            id: mailbox_id,
            email_address: profile.email_address,
            history_id: None,
            auth_user_id: user.auth_user_id.clone(),
        })
    }

    async fn sync_mailbox(&self, mailbox: &SyncableMailbox) -> Result<(), SyncFailure> {
        let token = self
            .token_door
            .google_access_token(&mailbox.auth_user_id)
            .await
            .map_err(|error| {
                tracing::warn!(%error, "token door failed for mailbox");
                SyncFailure
            })?;
        let provider =
            GoogleTokenProvider::new(self.token_door.clone(), mailbox.auth_user_id.clone());
        let gmail = GmailClient::new(token.access_token, provider);

        match &mailbox.history_id {
            None => self.full_sync(&gmail, mailbox).await,
            Some(history_id) => match self.incremental_sync(&gmail, mailbox, history_id).await {
                Ok(()) => Ok(()),
                Err(SyncStep::HistoryExpired) => {
                    tracing::info!(mailbox_id = %mailbox.id, "history expired; falling back to full sync");
                    self.full_sync(&gmail, mailbox).await
                }
                Err(SyncStep::Failed) => Err(SyncFailure),
            },
        }
    }

    async fn full_sync(
        &self,
        gmail: &GmailClient<GoogleTokenProvider>,
        mailbox: &SyncableMailbox,
    ) -> Result<(), SyncFailure> {
        let profile = gmail.get_profile().await.map_err(|error| {
            tracing::warn!(%error, "gmail profile fetch failed");
            SyncFailure
        })?;
        self.tracker.write().await.insert(
            mailbox.id,
            SyncProgress {
                threads_synced: 0,
                threads_total: profile.threads_total,
            },
        );

        let mut page_token: Option<String> = None;
        let mut thread_count = 0usize;
        let mut failed_count = 0usize;
        loop {
            let page = gmail
                .list_threads(page_token.as_deref())
                .await
                .map_err(|error| {
                    tracing::warn!(%error, "gmail thread listing failed");
                    SyncFailure
                })?;
            for thread_ref in &page.threads {
                if let Err(error) = self.sync_thread(gmail, mailbox, &thread_ref.id).await {
                    failed_count += 1;
                    tracing::warn!(%error, thread_id = %thread_ref.id, "thread sync failed; continuing");
                }
                thread_count += 1;
                self.tracker
                    .write()
                    .await
                    .entry(mailbox.id)
                    .and_modify(|progress| progress.threads_synced = thread_count);
                if thread_count.is_multiple_of(25) {
                    tracing::info!(mailbox_id = %mailbox.id, threads = thread_count, "full sync progress");
                }
                tokio::time::sleep(std::time::Duration::from_millis(THREAD_FETCH_DELAY_MS)).await;
            }
            match page.next_page_token {
                Some(token) => page_token = Some(token),
                None => break,
            }
        }
        if failed_count > 0 {
            tracing::warn!(mailbox_id = %mailbox.id, failed = failed_count, "some threads failed during full sync");
        }

        self.record_sync_state(mailbox, &profile.history_id, Some(&profile.email_address))
            .await?;
        tracing::info!(mailbox_id = %mailbox.id, threads = thread_count, "full sync complete");
        Ok(())
    }

    async fn incremental_sync(
        &self,
        gmail: &GmailClient<GoogleTokenProvider>,
        mailbox: &SyncableMailbox,
        start_history_id: &str,
    ) -> Result<(), SyncStep> {
        let mut affected_threads = std::collections::HashSet::new();
        let mut latest_history_id: Option<String> = None;
        let mut page_token: Option<String> = None;

        loop {
            let page = gmail
                .list_history(start_history_id, page_token.as_deref())
                .await
                .map_err(|error| match error {
                    GmailError::HistoryExpired => SyncStep::HistoryExpired,
                    GmailError::Unavailable => SyncStep::Failed,
                })?;

            for record in &page.history {
                for added in &record.messages_added {
                    affected_threads.insert(added.message.thread_id.clone());
                }
            }
            if let Some(id) = page.history_id {
                latest_history_id = Some(id);
            }
            match page.next_page_token {
                Some(token) => page_token = Some(token),
                None => break,
            }
        }

        for thread_id in &affected_threads {
            self.sync_thread(gmail, mailbox, thread_id)
                .await
                .map_err(|_| SyncStep::Failed)?;
        }

        if let Some(history_id) = latest_history_id {
            self.record_sync_state(mailbox, &history_id, None)
                .await
                .map_err(|_| SyncStep::Failed)?;
        }
        tracing::info!(mailbox_id = %mailbox.id, threads = affected_threads.len(), "incremental sync complete");
        Ok(())
    }

    async fn sync_thread(
        &self,
        gmail: &GmailClient<GoogleTokenProvider>,
        mailbox: &SyncableMailbox,
        thread_id: &str,
    ) -> Result<(), SyncFailure> {
        let thread = gmail.get_thread(thread_id).await.map_err(|error| {
            tracing::warn!(%error, thread_id, "gmail thread fetch failed");
            SyncFailure
        })?;

        let subject = thread
            .messages
            .first()
            .and_then(|message| header(&message.payload, "Subject"))
            .map(|value| value.to_string());
        let last_message = thread.messages.iter().max_by_key(|message| {
            parse_internal_date(&message.internal_date)
                .map(|date| date.timestamp())
                .unwrap_or(0)
        });
        let last_message_at =
            last_message.and_then(|message| parse_internal_date(&message.internal_date));
        let snippet = last_message.and_then(|message| message.snippet.clone());
        let prepared: Vec<PreparedMessage> = thread.messages.iter().map(prepare_message).collect();

        let db = self.db.clone();
        let mailbox_id = mailbox.id;
        let gmail_thread_id = thread.id.clone();
        let pending = with_connection(&db, move |connection| {
            connection.transaction(|connection| {
                let thread_row_id = upsert_thread(
                    connection,
                    ThreadUpsert {
                        mailbox_id,
                        gmail_thread_id: &gmail_thread_id,
                        subject: subject.as_deref(),
                        snippet: snippet.as_deref(),
                        last_message_at,
                    },
                )?;

                let mut pending = Vec::new();
                for message in &prepared {
                    let message_row_id = upsert_message(
                        connection,
                        MessageUpsert {
                            thread_id: thread_row_id,
                            gmail_message_id: &message.gmail_message_id,
                            rfc_message_id: message.rfc_message_id.as_deref(),
                            from_address: &message.from_address,
                            from_name: message.from_name.as_deref(),
                            sent_at: message.sent_at,
                            snippet: message.snippet.as_deref(),
                            body_text: message.body_text.as_deref(),
                        },
                    )?;

                    for attachment in &message.attachments {
                        let (attachment_row_id, existing_key) = upsert_attachment(
                            connection,
                            AttachmentUpsert {
                                message_id: message_row_id,
                                gmail_attachment_id: &attachment.gmail_attachment_id,
                                filename: &attachment.filename,
                                mime_type: &attachment.mime_type,
                                size_bytes: attachment.size_bytes,
                            },
                        )?;
                        if existing_key.is_none() {
                            pending.push(PendingUpload {
                                attachment_row_id,
                                gmail_message_id: message.gmail_message_id.clone(),
                                gmail_attachment_id: attachment.gmail_attachment_id.clone(),
                                mime_type: attachment.mime_type.clone(),
                            });
                        }
                    }
                }
                Ok(pending)
            })
        })
        .await
        .map_err(|error| {
            tracing::warn!(%error, thread_id, "thread persistence failed");
            SyncFailure
        })?;

        self.upload_pending_attachments(gmail, mailbox, pending)
            .await;
        Ok(())
    }

    async fn upload_pending_attachments(
        &self,
        gmail: &GmailClient<GoogleTokenProvider>,
        mailbox: &SyncableMailbox,
        pending: Vec<PendingUpload>,
    ) {
        let Some(store) = &self.object_store else {
            return;
        };

        for upload in pending {
            let bytes = match gmail
                .get_attachment(&upload.gmail_message_id, &upload.gmail_attachment_id)
                .await
            {
                Ok(bytes) => bytes,
                Err(error) => {
                    tracing::warn!(%error, "attachment download failed; will retry next sync");
                    continue;
                }
            };

            let object_key = format!(
                "mailboxes/{}/messages/{}/attachments/{}",
                mailbox.id, upload.gmail_message_id, upload.gmail_attachment_id
            );
            if let Err(error) = store
                .put_object(&object_key, &bytes, &upload.mime_type)
                .await
            {
                tracing::warn!(%error, "attachment upload failed; will retry next sync");
                continue;
            }

            let db = self.db.clone();
            let key = object_key.clone();
            let attachment_row_id = upload.attachment_row_id;
            let _ = with_connection(&db, move |connection| {
                update_attachment_object_key(connection, attachment_row_id, &key)
            })
            .await;
        }
    }

    async fn record_sync_state(
        &self,
        mailbox: &SyncableMailbox,
        history_id: &str,
        email_address: Option<&str>,
    ) -> Result<(), SyncFailure> {
        let db = self.db.clone();
        let mailbox_id = mailbox.id;
        let history_id = history_id.to_string();
        let email_address = email_address.map(|value| value.to_string());
        with_connection(&db, move |connection| {
            update_mailbox_sync_state(
                connection,
                mailbox_id,
                &history_id,
                email_address.as_deref(),
            )
        })
        .await
        .map_err(|error| {
            tracing::warn!(%error, "sync state update failed");
            SyncFailure
        })
    }
}

fn prepare_message(message: &GmailMessage) -> PreparedMessage {
    let from_header = header(&message.payload, "From").unwrap_or("");
    let (from_address, from_name) = parse_from_header(from_header);
    let sent_at = parse_internal_date(&message.internal_date).unwrap_or_else(Utc::now);

    PreparedMessage {
        gmail_message_id: message.id.clone(),
        rfc_message_id: header(&message.payload, "Message-ID").map(|value| value.to_string()),
        from_address,
        from_name,
        sent_at,
        snippet: message.snippet.clone(),
        body_text: extract_body_text(&message.payload),
        attachments: extract_attachments(&message.payload)
            .into_iter()
            .map(|attachment| PreparedAttachment {
                gmail_attachment_id: attachment.gmail_attachment_id,
                filename: attachment.filename,
                mime_type: attachment.mime_type,
                size_bytes: attachment.size_bytes,
            })
            .collect(),
    }
}

fn parse_internal_date(internal_date: &str) -> Option<DateTime<Utc>> {
    let millis: i64 = internal_date.parse().ok()?;
    DateTime::from_timestamp_millis(millis)
}
