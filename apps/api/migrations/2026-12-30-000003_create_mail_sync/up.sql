create table helo.mailboxes (
    id uuid primary key default gen_random_uuid(),
    owner_user_id uuid not null references helo.users(id),
    email_address text not null,
    history_id text,
    last_synced_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    constraint mailboxes_owner_user_id_key unique (owner_user_id)
);

create table helo.threads (
    id uuid primary key default gen_random_uuid(),
    mailbox_id uuid not null references helo.mailboxes(id),
    gmail_thread_id text not null,
    subject text,
    snippet text,
    last_message_at timestamptz,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    constraint threads_mailbox_gmail_thread_key unique (mailbox_id, gmail_thread_id)
);
create index threads_mailbox_id_idx on helo.threads (mailbox_id);

create table helo.messages (
    id uuid primary key default gen_random_uuid(),
    thread_id uuid not null references helo.threads(id),
    gmail_message_id text not null,
    rfc_message_id text,
    from_address text not null,
    from_name text,
    sent_at timestamptz not null,
    snippet text,
    body_text text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    constraint messages_thread_gmail_message_key unique (thread_id, gmail_message_id)
);
create index messages_thread_id_idx on helo.messages (thread_id);

create table helo.attachments (
    id uuid primary key default gen_random_uuid(),
    message_id uuid not null references helo.messages(id),
    gmail_attachment_id text not null,
    filename text not null,
    mime_type text not null,
    size_bytes bigint not null,
    object_key text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    constraint attachments_message_gmail_attachment_key unique (message_id, gmail_attachment_id)
);
create index attachments_message_id_idx on helo.attachments (message_id);
