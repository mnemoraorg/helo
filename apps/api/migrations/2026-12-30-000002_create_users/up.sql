create table helo.users (
    id uuid primary key default gen_random_uuid(),
    auth_user_id text not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),

    constraint users_auth_user_id_key unique (auth_user_id)
);
