-- Friends, step 5: moments, and reactions at a moment in a song.
--
-- A moment is where someone is listening (gym, home, work, car, study, party). It shows
-- on their picture for six hours, and what they play meanwhile is tagged with it, so
-- the friends of someone at the gym get a mix of what their friends play at the gym.
-- A mark is a reaction (one of the five kinds, with a few words if they like) at a
-- second of a song: friends playing the same song see it on the seek bar, and the
-- words come up when the song gets there.

alter table public.accounts
  add column moment text check (moment in ('gym', 'home', 'work', 'car', 'study', 'party')),
  add column moment_at timestamptz;
alter table public.posts
  add column moment text check (moment in ('gym', 'home', 'work', 'car', 'study', 'party'));
create index posts_moment on public.posts(moment, created_at desc) where moment is not null;

create table public.song_marks (
  id bigint generated always as identity primary key,
  account uuid not null references public.accounts(id) on delete cascade,
  song text not null check (char_length(song) between 1 and 80),
  at_secs int not null check (at_secs between 0 and 36000),
  kind text not null check (kind in ('heart', 'fire', 'repeat', 'chills', 'dance')),
  note text check (note is null or char_length(note) <= 80),
  created_at timestamptz not null default now()
);
create index song_marks_song on public.song_marks(song, at_secs);
create index song_marks_account_time on public.song_marks(account, created_at desc);
alter table public.song_marks enable row level security;
revoke all on public.song_marks from anon, authenticated;

-- The moment someone is in now, if any: one set in the last six hours.
create function public.social_moment_of(a accounts) returns text
language sql stable set search_path = public as $$
  select case when a.moment_at > now() - interval '6 hours' then a.moment end
$$;
revoke all on function public.social_moment_of(accounts) from public, anon, authenticated;

-- Cards carry the moment, so every picture of someone can show it.
create or replace function public.social_card(a accounts) returns jsonb
language sql stable set search_path = public as $$
  select jsonb_build_object('id', a.id, 'handle', a.handle, 'name', a.name,
    'avatar', a.avatar, 'avatar_version', a.avatar_version, 'moment', social_moment_of(a))
$$;

-- Set the moment I'm in, or none.
create function public.social_moment(p_secret text, p_moment text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  update accounts set moment = p_moment, moment_at = case when p_moment is null then null else now() end where id = me;
end $$;

-- What's played or shared is tagged with the moment its author is in.
create or replace function public.social_post(p_secret text, p_kind text, p_target_kind text, p_target_id text, p_title text, p_subtitle text, p_thumb text, p_note text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); now_in text;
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
  select social_moment_of(a) into now_in from accounts a where a.id = me;
  insert into posts(account, kind, target_kind, target_id, title, subtitle, thumb, note, moment)
  values (me, p_kind, coalesce(p_target_kind, 'song'), p_target_id, p_title, coalesce(p_subtitle, ''), p_thumb, nullif(trim(p_note), ''), now_in);
end $$;

-- The friends' mix for a moment: the songs the people I follow (and I) played or shared
-- in it over the last 90 days, those the most people played first. And who's in it now.
create function public.social_moment_mix(p_secret text, p_moment text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  people as (select me.id from me union select f.followee from follows f, me where f.follower = me.id),
  picked as (
    select p.target_id id, max(p.title) title, max(p.subtitle) subtitle, max(p.thumb) thumb,
           count(distinct p.account) people, count(*) plays, max(p.created_at) latest
    from posts p join accounts a on a.id = p.account
    where p.moment = p_moment and p.target_kind = 'song' and p.account in (select id from people)
      and (a.show_listening or p.kind = 'share' or p.account = (select id from me))
      and not social_apart(p.account, (select id from me))
      and p.created_at > now() - interval '90 days'
    group by p.target_id order by people desc, plays desc, latest desc limit 40)
  select jsonb_build_object(
    'songs', coalesce((select jsonb_agg(jsonb_build_object('id', id, 'title', title, 'subtitle', subtitle,
        'thumb', thumb, 'people', people)) from picked), '[]'),
    'now', coalesce((select jsonb_agg(social_card(a)) from accounts a
        where a.id in (select id from people) and a.id <> (select id from me)
          and social_moment_of(a) = p_moment and not social_apart(a.id, (select id from me))), '[]'))
$$;

-- A song's marks from me and the people I follow, in song order.
create function public.social_marks(p_secret text, p_song text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(jsonb_build_object('id', m.id, 'at', m.at_secs, 'kind', m.kind, 'note', m.note,
      'author', social_card(a), 'mine', m.account = me.id) order by m.at_secs, m.id), '[]')
  from (select m.* from song_marks m, me
        where m.song = p_song
          and (m.account = me.id or exists(select 1 from follows f where f.follower = me.id and f.followee = m.account))
          and not social_apart(m.account, me.id)
        order by m.created_at desc limit 60) m
  join accounts a on a.id = m.account, me
$$;

create function public.social_mark(p_secret text, p_song text, p_at int, p_kind text, p_note text) returns bigint
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); res bigint;
begin
  if me is null then raise exception 'no account'; end if;
  if (select count(*) from song_marks where account = me and created_at > now() - interval '10 minutes') >= 30 then
    raise exception 'too many';
  end if;
  -- At most 10 marks of mine on one song: the oldest goes.
  delete from song_marks where id in (select id from song_marks where account = me and song = p_song
    order by created_at desc offset 9);
  insert into song_marks(account, song, at_secs, kind, note)
  values (me, p_song, greatest(p_at, 0), p_kind, nullif(left(trim(p_note), 80), '')) returning id into res;
  return res;
end $$;

create function public.social_mark_delete(p_secret text, p_mark bigint) returns void
language sql security definer set search_path = public, extensions as $$
  delete from song_marks where id = p_mark and account = social_account(p_secret)
$$;

-- A device joining a profile brings its marks along too.
create or replace function public.social_join(p_hash text, p_account uuid, p_name text, p_platform text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare old uuid;
begin
  select account into old from devices where secret_hash = p_hash;
  if old = p_account then return; end if;
  insert into devices(secret_hash, account, name, platform)
  values (p_hash, p_account, left(coalesce(p_name, ''), 60),
          case when p_platform in ('phone', 'tv', 'computer') then p_platform else '' end)
  on conflict (secret_hash) do update set account = excluded.account, last_seen = now(),
    name = case when excluded.name <> '' then excluded.name else devices.name end,
    platform = case when excluded.platform <> '' then excluded.platform else devices.platform end;
  update listens set account = p_account where device = p_hash;
  if old is not null and not exists(select 1 from devices where account = old) then
    update posts set account = p_account where account = old;
    update listens set account = p_account where account = old;
    insert into follows(follower, followee) select p_account, followee from follows
      where follower = old and followee <> p_account on conflict do nothing;
    insert into follows(follower, followee) select follower, p_account from follows
      where followee = old and follower <> p_account on conflict do nothing;
    insert into reactions(post, account, kind, created_at) select post, p_account, kind, created_at
      from reactions where account = old on conflict do nothing;
    update comments set account = p_account where account = old;
    update song_marks set account = p_account where account = old;
    insert into blocks(blocker, blocked) select p_account, blocked from blocks
      where blocker = old and blocked <> p_account on conflict do nothing;
    insert into blocks(blocker, blocked) select blocker, p_account from blocks
      where blocked = old and blocker <> p_account on conflict do nothing;
    update reports set reporter = p_account where reporter = old;
    update messages set sender = p_account where sender = old;
    update messages set recipient = p_account where recipient = old;
    delete from accounts where id = old;
  end if;
end $$;
