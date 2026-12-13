-- One account on several devices (spec 002-account-devices).
--
-- Each device keeps its own secret; `devices` says which account it belongs to. A new
-- device joins an account by a 6-digit code shown on it and typed on a device that's
-- already in, or by signing in with Google (finished by the `google-login` edge
-- function). Old app versions keep working: the functions keep their names and still
-- find the account from the secret.

create table public.devices (
  secret_hash text primary key,
  account uuid not null references public.accounts(id) on delete cascade,
  name text not null default '' check (char_length(name) <= 60),
  platform text not null default '' check (platform in ('', 'phone', 'tv', 'computer')),
  created_at timestamptz not null default now(),
  last_seen timestamptz not null default now()
);
create index devices_account on public.devices(account);
insert into public.devices(secret_hash, account) select secret_hash, id from public.accounts;

alter table public.accounts add column google_sub text unique check (google_sub is null or char_length(google_sub) <= 64);

-- Codes a new device shows, until a device already in types one (10 minutes).
create table public.link_codes (
  code text primary key check (code ~ '^[0-9]{6}$'),
  secret_hash text not null,
  name text not null default '' check (char_length(name) <= 60),
  platform text not null default '',
  created_at timestamptz not null default now(),
  approved_at timestamptz
);

-- Google sign-ins under way: the device that asked, and how it ended.
create table public.google_logins (
  state text primary key,
  secret_hash text not null,
  created_at timestamptz not null default now(),
  result text check (result in ('linked', 'unknown', 'error')),
  -- Google's id, kept only when no profile had it: a profile made next on this device takes it.
  sub text
);

alter table public.devices enable row level security;
alter table public.link_codes enable row level security;
alter table public.google_logins enable row level security;
revoke all on public.devices, public.link_codes, public.google_logins from anon, authenticated;

create or replace function public.social_hash(p_secret text) returns text
language sql immutable set search_path = public, extensions as $$
  select encode(digest(p_secret, 'sha256'), 'hex')
$$;

create or replace function public.social_account(p_secret text) returns uuid
language sql stable security definer set search_path = public, extensions as $$
  select account from devices where secret_hash = social_hash(p_secret)
$$;

-- The register function made the account with the secret on it; now the device row holds it.
create or replace function public.social_register(p_secret text, p_handle text, p_name text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid;
begin
  if char_length(p_secret) < 32 then raise exception 'bad secret'; end if;
  me := social_account(p_secret);
  if me is null then
    insert into accounts(handle, name) values (lower(p_handle), trim(p_name)) returning id into me;
    insert into devices(secret_hash, account) values (social_hash(p_secret), me);
    update accounts set google_sub = g.sub
    from (select sub from google_logins where secret_hash = social_hash(p_secret) and result = 'unknown'
          and created_at > now() - interval '1 hour' order by created_at desc limit 1) g
    where id = me and not exists(select 1 from accounts where google_sub = g.sub);
  end if;
  return social_me(p_secret);
end $$;

alter table public.accounts drop column secret_hash;

create or replace function public.social_me(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select social_card(a) || jsonb_build_object(
    'show_listening', a.show_listening, 'searchable', a.searchable,
    'followers', (select count(*) from follows where followee = a.id),
    'following', (select count(*) from follows where follower = a.id),
    'unread', (select count(*) from messages where recipient = a.id and read_at is null),
    'google', a.google_sub is not null,
    'devices', (select count(*) from devices where account = a.id))
  from accounts a where a.id = social_account(p_secret)
$$;

-- What this device is called, and that it's in use.
create or replace function public.social_hello(p_secret text, p_name text, p_platform text) returns void
language sql security definer set search_path = public, extensions as $$
  update devices set name = left(coalesce(trim(p_name), ''), 60),
    platform = case when p_platform in ('phone', 'tv', 'computer') then p_platform else platform end,
    last_seen = now()
  where secret_hash = social_hash(p_secret)
$$;

create or replace function public.social_devices(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', left(d.secret_hash, 16), 'name', d.name, 'platform', d.platform,
      'seen', extract(epoch from d.last_seen)::bigint,
      'this', d.secret_hash = social_hash(p_secret)) order by d.last_seen desc), '[]')
  from devices d where d.account = social_account(p_secret)
$$;

-- Take another device out of the account (it keeps nothing; it can join again).
create or replace function public.social_device_remove(p_secret text, p_device text) returns void
language sql security definer set search_path = public, extensions as $$
  delete from devices d
  where d.account = social_account(p_secret) and left(d.secret_hash, 16) = p_device
    and d.secret_hash <> social_hash(p_secret)
$$;

-- Move the device with `p_hash` into `p_account`. An account left with no device is
-- folded into it: its posts, follows, hearts and messages carry over.
create or replace function public.social_join(p_hash text, p_account uuid, p_name text, p_platform text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare old uuid;
begin
  select account into old from devices where secret_hash = p_hash;
  if old = p_account then return; end if;
  insert into devices(secret_hash, account, name, platform)
  values (p_hash, p_account, coalesce(p_name, ''), case when p_platform in ('phone', 'tv', 'computer') then p_platform else '' end)
  on conflict (secret_hash) do update set account = excluded.account, last_seen = now();
  if old is not null and not exists(select 1 from devices where account = old) then
    update posts set account = p_account where account = old;
    insert into follows(follower, followee) select p_account, followee from follows
      where follower = old and followee <> p_account on conflict do nothing;
    insert into follows(follower, followee) select follower, p_account from follows
      where followee = old and follower <> p_account on conflict do nothing;
    insert into hearts(post, account) select post, p_account from hearts where account = old on conflict do nothing;
    update messages set sender = p_account where sender = old;
    update messages set recipient = p_account where recipient = old;
    delete from accounts where id = old;
  end if;
end $$;

-- On the new device: a code to show.
create or replace function public.social_link_request(p_secret text, p_name text, p_platform text) returns text
language plpgsql security definer set search_path = public, extensions as $$
declare c text; h text := social_hash(p_secret);
begin
  if char_length(p_secret) < 32 then raise exception 'bad secret'; end if;
  delete from link_codes where created_at < now() - interval '1 day' or secret_hash = h;
  loop
    c := lpad((floor(random() * 1000000))::int::text, 6, '0');
    exit when not exists(select 1 from link_codes where code = c);
  end loop;
  insert into link_codes(code, secret_hash, name, platform) values (c, h, left(coalesce(p_name, ''), 60), coalesce(p_platform, ''));
  return c;
end $$;

-- On the new device, every few seconds: waiting, linked or expired.
create or replace function public.social_link_check(p_secret text, p_code text) returns text
language sql stable security definer set search_path = public, extensions as $$
  select coalesce((select case when approved_at is not null then 'linked'
                               when created_at < now() - interval '10 minutes' then 'expired'
                               else 'waiting' end
                   from link_codes where code = p_code and secret_hash = social_hash(p_secret)), 'expired')
$$;

-- Tries at typing a code, so six digits can't be guessed: 10 an hour per account.
create table public.link_tries (
  account uuid not null references public.accounts(id) on delete cascade,
  at timestamptz not null default now()
);
create index link_tries_account on public.link_tries(account, at);
alter table public.link_tries enable row level security;
revoke all on public.link_tries from anon, authenticated;

-- On a device already in: the code the new one shows. 'linked', 'bad' or 'slow'.
create or replace function public.social_link_approve(p_secret text, p_code text) returns text
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); r link_codes;
begin
  if me is null then raise exception 'no account'; end if;
  delete from link_tries where at < now() - interval '1 hour';
  if (select count(*) from link_tries where account = me) >= 10 then return 'slow'; end if;
  insert into link_tries(account) values (me);
  select * into r from link_codes where code = trim(p_code) and approved_at is null
    and created_at > now() - interval '10 minutes';
  if not found then return 'bad'; end if;
  perform social_join(r.secret_hash, me, r.name, r.platform);
  update link_codes set approved_at = now() where code = r.code;
  return 'linked';
end $$;

-- Google: the app opens the edge function with this state; it comes back with the result.
create or replace function public.social_google_begin(p_secret text) returns text
language plpgsql security definer set search_path = public, extensions as $$
declare s text := encode(gen_random_bytes(24), 'hex');
begin
  if char_length(p_secret) < 32 then raise exception 'bad secret'; end if;
  delete from google_logins where created_at < now() - interval '1 day';
  insert into google_logins(state, secret_hash) values (s, social_hash(p_secret));
  return s;
end $$;

create or replace function public.social_google_check(p_secret text, p_state text) returns text
language sql stable security definer set search_path = public, extensions as $$
  select coalesce((select coalesce(result, case when created_at < now() - interval '15 minutes' then 'error' else 'waiting' end)
                   from google_logins where state = p_state and secret_hash = social_hash(p_secret)), 'error')
$$;

-- Called by the edge function alone (service role), with Google's id for the person.
create or replace function public.social_google_finish(p_state text, p_sub text) returns text
language plpgsql security definer set search_path = public, extensions as $$
declare g google_logins; known uuid; mine uuid; res text;
begin
  select * into g from google_logins where state = p_state and result is null
    and created_at > now() - interval '15 minutes';
  if not found then return 'error'; end if;
  select id into known from accounts where google_sub = p_sub;
  select account into mine from devices where secret_hash = g.secret_hash;
  if known is not null then
    perform social_join(g.secret_hash, known, null, null);
    res := 'linked';
  elsif mine is not null then
    update accounts set google_sub = p_sub where id = mine;
    res := 'linked';
  else
    res := 'unknown';
  end if;
  update google_logins set result = res, sub = case when res = 'unknown' then p_sub end where state = p_state;
  return res;
end $$;

create or replace function public.social_google_forget(p_secret text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
begin
  update accounts set google_sub = null where id = social_account(p_secret);
  return social_me(p_secret);
end $$;

-- Deleting the account takes its devices with it (cascade), so every device is signed out.

revoke all on function public.social_hash(text), public.social_join(text, uuid, text, text),
  public.social_google_finish(text, text) from public, anon, authenticated;
grant execute on function public.social_google_finish(text, text) to service_role;
grant execute on function
  public.social_hello(text, text, text), public.social_devices(text),
  public.social_device_remove(text, text), public.social_link_request(text, text, text),
  public.social_link_check(text, text), public.social_link_approve(text, text),
  public.social_google_begin(text), public.social_google_check(text, text),
  public.social_google_forget(text)
to anon;
