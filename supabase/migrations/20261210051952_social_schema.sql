-- Friends (beta): profiles, follows, posts, hearts and messages. Applied before this
-- folder existed; kept here as it ran, so the folder rebuilds the server from scratch.

create extension if not exists pgcrypto with schema extensions;

create table public.accounts (
  id uuid primary key default gen_random_uuid(),
  secret_hash text not null unique,
  handle text not null unique check (handle ~ '^[a-z0-9_.]{3,24}$'),
  name text not null check (char_length(name) between 1 and 40),
  avatar text check (avatar is null or char_length(avatar) <= 60000),
  avatar_version int not null default 0,
  show_listening boolean not null default true,
  searchable boolean not null default true,
  created_at timestamptz not null default now()
);

create table public.follows (
  follower uuid not null references public.accounts(id) on delete cascade,
  followee uuid not null references public.accounts(id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (follower, followee),
  check (follower <> followee)
);
create index follows_followee on public.follows(followee);

create table public.posts (
  id bigint generated always as identity primary key,
  account uuid not null references public.accounts(id) on delete cascade,
  kind text not null check (kind in ('listen','share')),
  target_kind text not null default 'song' check (target_kind in ('song','playlist','album')),
  target_id text not null check (char_length(target_id) <= 80),
  title text not null check (char_length(title) <= 200),
  subtitle text not null default '' check (char_length(subtitle) <= 200),
  thumb text check (thumb is null or char_length(thumb) <= 500),
  note text check (note is null or char_length(note) <= 280),
  created_at timestamptz not null default now()
);
create index posts_account_time on public.posts(account, created_at desc);

create table public.hearts (
  post bigint not null references public.posts(id) on delete cascade,
  account uuid not null references public.accounts(id) on delete cascade,
  primary key (post, account)
);

create table public.messages (
  id bigint generated always as identity primary key,
  sender uuid not null references public.accounts(id) on delete cascade,
  recipient uuid not null references public.accounts(id) on delete cascade,
  target_kind text not null check (target_kind in ('song','playlist','album')),
  target_id text not null check (char_length(target_id) <= 80),
  title text not null check (char_length(title) <= 200),
  subtitle text not null default '' check (char_length(subtitle) <= 200),
  thumb text check (thumb is null or char_length(thumb) <= 500),
  note text check (note is null or char_length(note) <= 280),
  created_at timestamptz not null default now(),
  read_at timestamptz
);
create index messages_recipient_time on public.messages(recipient, created_at desc);

-- Nothing is reachable directly: the app only calls the functions below, which find
-- the account from the secret kept on the phone.
alter table public.accounts enable row level security;
alter table public.follows enable row level security;
alter table public.posts enable row level security;
alter table public.hearts enable row level security;
alter table public.messages enable row level security;
revoke all on public.accounts, public.follows, public.posts, public.hearts, public.messages from anon, authenticated;

create function public.social_account(p_secret text) returns uuid
language sql stable security definer set search_path = public, extensions as $$
  select id from accounts where secret_hash = encode(digest(p_secret, 'sha256'), 'hex')
$$;

create function public.social_card(a accounts) returns jsonb
language sql stable set search_path = public as $$
  select jsonb_build_object('id', a.id, 'handle', a.handle, 'name', a.name,
    'avatar', a.avatar, 'avatar_version', a.avatar_version)
$$;

create function public.social_register(p_secret text, p_handle text, p_name text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid;
begin
  if char_length(p_secret) < 32 then raise exception 'bad secret'; end if;
  me := social_account(p_secret);
  if me is null then
    insert into accounts(secret_hash, handle, name)
    values (encode(digest(p_secret, 'sha256'), 'hex'), lower(p_handle), trim(p_name))
    returning id into me;
  end if;
  return social_me(p_secret);
end $$;

create function public.social_me(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select social_card(a) || jsonb_build_object(
    'show_listening', a.show_listening, 'searchable', a.searchable,
    'followers', (select count(*) from follows where followee = a.id),
    'following', (select count(*) from follows where follower = a.id),
    'unread', (select count(*) from messages where recipient = a.id and read_at is null))
  from accounts a where a.id = social_account(p_secret)
$$;

create function public.social_update(p_secret text, p_name text, p_avatar text, p_show_listening boolean, p_searchable boolean) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  update accounts set
    name = coalesce(nullif(trim(p_name), ''), name),
    avatar = case when p_avatar is null then avatar when p_avatar = '' then null else p_avatar end,
    avatar_version = avatar_version + case when p_avatar is null then 0 else 1 end,
    show_listening = coalesce(p_show_listening, show_listening),
    searchable = coalesce(p_searchable, searchable)
  where id = me;
  return social_me(p_secret);
end $$;

create function public.social_search(p_secret text, p_query text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following',
      exists(select 1 from follows f where f.follower = social_account(p_secret) and f.followee = a.id))), '[]')
  from (select * from accounts a
        where a.searchable and a.id <> coalesce(social_account(p_secret), '00000000-0000-0000-0000-000000000000')
          and char_length(trim(p_query)) >= 2
          and (a.handle ilike '%' || trim(p_query) || '%' or a.name ilike '%' || trim(p_query) || '%')
        order by a.handle limit 20) a
$$;

create function public.social_following(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following', true) order by a.name), '[]')
  from follows f join accounts a on a.id = f.followee where f.follower = social_account(p_secret)
$$;

create function public.social_follow(p_secret text, p_account uuid, p_on boolean) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_on then
    insert into follows(follower, followee) values (me, p_account) on conflict do nothing;
  else
    delete from follows where follower = me and followee = p_account;
  end if;
end $$;

create function public.social_post(p_secret text, p_kind text, p_target_kind text, p_target_id text, p_title text, p_subtitle text, p_thumb text, p_note text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then return; end if;
  if p_kind = 'listen' then
    if not (select show_listening from accounts where id = me) then return; end if;
    -- The same song again soon after isn't news.
    if exists(select 1 from posts where account = me and kind = 'listen' and target_id = p_target_id
              and created_at > now() - interval '3 hours') then return; end if;
  end if;
  -- At most 120 posts an hour, so a stuck client can't flood anyone's feed.
  if (select count(*) from posts where account = me and created_at > now() - interval '1 hour') >= 120 then return; end if;
  insert into posts(account, kind, target_kind, target_id, title, subtitle, thumb, note)
  values (me, p_kind, coalesce(p_target_kind, 'song'), p_target_id, p_title, coalesce(p_subtitle, ''), p_thumb, nullif(trim(p_note), ''));
end $$;

create function public.social_feed(p_secret text, p_before bigint) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', p.id, 'kind', p.kind, 'target_kind', p.target_kind, 'target_id', p.target_id,
      'title', p.title, 'subtitle', p.subtitle, 'thumb', p.thumb, 'note', p.note,
      'at', extract(epoch from p.created_at)::bigint,
      'author', social_card(a),
      'hearts', (select count(*) from hearts h where h.post = p.id),
      'hearted', exists(select 1 from hearts h, me where h.post = p.id and h.account = me.id)
    ) order by p.id desc), '[]')
  from (select p.* from posts p, me
        where (p.account = me.id or p.account in (select followee from follows f where f.follower = me.id))
          and (p_before is null or p.id < p_before)
        order by p.id desc limit 40) p
  join accounts a on a.id = p.account
$$;

create function public.social_heart(p_secret text, p_post bigint, p_on boolean) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_on then
    insert into hearts(post, account) values (p_post, me) on conflict do nothing;
  else
    delete from hearts where post = p_post and account = me;
  end if;
end $$;

create function public.social_send(p_secret text, p_to uuid, p_target_kind text, p_target_id text, p_title text, p_subtitle text, p_thumb text, p_note text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  -- Only to people you follow, and not too many.
  if not exists(select 1 from follows where follower = me and followee = p_to) then raise exception 'not following'; end if;
  if (select count(*) from messages where sender = me and created_at > now() - interval '1 hour') >= 60 then raise exception 'too many'; end if;
  insert into messages(sender, recipient, target_kind, target_id, title, subtitle, thumb, note)
  values (me, p_to, p_target_kind, p_target_id, p_title, coalesce(p_subtitle, ''), p_thumb, nullif(trim(p_note), ''));
end $$;

create function public.social_inbox(p_secret text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); out jsonb;
begin
  if me is null then return '[]'; end if;
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', m.id, 'target_kind', m.target_kind, 'target_id', m.target_id, 'title', m.title,
      'subtitle', m.subtitle, 'thumb', m.thumb, 'note', m.note,
      'at', extract(epoch from m.created_at)::bigint, 'unread', m.read_at is null,
      'from', social_card(a)) order by m.id desc), '[]')
  into out
  from (select * from messages where recipient = me order by id desc limit 60) m
  join accounts a on a.id = m.sender;
  update messages set read_at = now() where recipient = me and read_at is null;
  return out;
end $$;

create function public.social_delete(p_secret text) returns void
language sql security definer set search_path = public, extensions as $$
  delete from accounts where id = social_account(p_secret)
$$;

revoke all on function public.social_account(text), public.social_card(accounts) from public, anon, authenticated;
grant execute on function
  public.social_register(text, text, text), public.social_me(text),
  public.social_update(text, text, text, boolean, boolean), public.social_search(text, text),
  public.social_following(text), public.social_follow(text, uuid, boolean),
  public.social_post(text, text, text, text, text, text, text, text), public.social_feed(text, bigint),
  public.social_heart(text, bigint, boolean),
  public.social_send(text, uuid, text, text, text, text, text, text), public.social_inbox(text),
  public.social_delete(text)
to anon;
