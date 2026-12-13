-- Friends, step 4: named reactions in place of the heart alone, comments with replies,
-- blocking and reporting.
--
-- A reaction is one of five kinds, one per person per post. The old hearts become
-- reactions of the 'heart' kind, and social_heart keeps working for older apps.
-- A comment answers a post, or another comment on it (one level). The post's author
-- can hide any comment on it; a comment's author can delete it.
-- Blocking someone is mutual in effect: neither sees the other's posts, comments or
-- profile, neither can follow, react to, comment on or message the other, and the
-- follows between them go.

create table public.reactions (
  post bigint not null references public.posts(id) on delete cascade,
  account uuid not null references public.accounts(id) on delete cascade,
  kind text not null check (kind in ('heart', 'fire', 'repeat', 'chills', 'dance')),
  created_at timestamptz not null default now(),
  primary key (post, account)
);
insert into public.reactions(post, account, kind) select post, account, 'heart' from public.hearts;
drop table public.hearts;

create table public.comments (
  id bigint generated always as identity primary key,
  post bigint not null references public.posts(id) on delete cascade,
  account uuid not null references public.accounts(id) on delete cascade,
  reply_to bigint references public.comments(id) on delete cascade,
  body text not null check (char_length(body) between 1 and 500),
  hidden boolean not null default false,
  created_at timestamptz not null default now()
);
create index comments_post on public.comments(post, id);
create index comments_account_time on public.comments(account, created_at desc);

create table public.blocks (
  blocker uuid not null references public.accounts(id) on delete cascade,
  blocked uuid not null references public.accounts(id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (blocker, blocked),
  check (blocker <> blocked)
);
create index blocks_blocked on public.blocks(blocked);

-- Kept for whoever looks after the service; nobody can read them back from the app.
create table public.reports (
  id bigint generated always as identity primary key,
  reporter uuid references public.accounts(id) on delete set null,
  account uuid references public.accounts(id) on delete set null,
  post bigint references public.posts(id) on delete set null,
  comment bigint references public.comments(id) on delete set null,
  reason text not null check (reason in ('spam', 'abuse', 'hate', 'other')),
  note text check (note is null or char_length(note) <= 500),
  created_at timestamptz not null default now()
);

alter table public.reactions enable row level security;
alter table public.comments enable row level security;
alter table public.blocks enable row level security;
alter table public.reports enable row level security;
revoke all on public.reactions, public.comments, public.blocks, public.reports from anon, authenticated;

-- Whether either of the two blocked the other.
create function public.social_apart(a uuid, b uuid) returns boolean
language sql stable set search_path = public as $$
  select exists(select 1 from blocks where (blocker = a and blocked = b) or (blocker = b and blocked = a))
$$;
revoke all on function public.social_apart(uuid, uuid) from public, anon, authenticated;

-- A post's reactions: how many of each kind, and the one I gave.
create function public.social_reactions(p_post bigint, p_me uuid) returns jsonb
language sql stable set search_path = public as $$
  select jsonb_build_object(
    'reactions', coalesce((select jsonb_object_agg(kind, n) from (select kind, count(*) n from reactions where post = p_post group by kind) k), '{}'),
    'mine', (select kind from reactions where post = p_post and account = p_me),
    'hearts', (select count(*) from reactions where post = p_post),
    'hearted', exists(select 1 from reactions where post = p_post and account = p_me),
    'comments', (select count(*) from comments c where c.post = p_post and not c.hidden
                 and not social_apart(c.account, p_me)))
$$;
revoke all on function public.social_reactions(bigint, uuid) from public, anon, authenticated;

-- Whether I may see (and so react to or comment on) a post.
create function public.social_sees(p_me uuid, p_post bigint) returns boolean
language sql stable set search_path = public as $$
  select exists(select 1 from posts p join accounts a on a.id = p.account
    where p.id = p_post and not social_apart(p.account, p_me)
      and (p.account = p_me or a.show_listening
           or exists(select 1 from follows f where f.follower = p_me and f.followee = p.account)))
$$;
revoke all on function public.social_sees(uuid, bigint) from public, anon, authenticated;

create or replace function public.social_feed(p_secret text, p_before bigint) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', p.id, 'kind', p.kind, 'target_kind', p.target_kind, 'target_id', p.target_id,
      'title', p.title, 'subtitle', p.subtitle, 'thumb', p.thumb, 'note', p.note,
      'at', extract(epoch from p.created_at)::bigint,
      'author', social_card(a)
    ) || social_reactions(p.id, (select id from me)) order by p.id desc), '[]')
  from (select p.* from posts p, me
        where (p.account = me.id or p.account in (select followee from follows f where f.follower = me.id))
          and not social_apart(p.account, me.id)
          and (p_before is null or p.id < p_before)
        order by p.id desc limit 40) p
  join accounts a on a.id = p.account
$$;

create or replace function public.social_heart(p_secret text, p_post bigint, p_on boolean) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_on then
    if not social_sees(me, p_post) then return; end if;
    insert into reactions(post, account, kind) values (p_post, me, 'heart') on conflict do nothing;
  else
    delete from reactions where post = p_post and account = me;
  end if;
end $$;

-- React to a post with one of the kinds, or take the reaction back with null.
create function public.social_react(p_secret text, p_post bigint, p_kind text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_kind is null then
    delete from reactions where post = p_post and account = me;
  elsif social_sees(me, p_post) then
    insert into reactions(post, account, kind) values (p_post, me, p_kind)
    on conflict (post, account) do update set kind = excluded.kind, created_at = now();
  end if;
  return social_reactions(p_post, me);
end $$;

-- Who reacted to a post, and how, the latest first.
create function public.social_reacted(p_secret text, p_post bigint) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('kind', r.kind) order by r.created_at desc), '[]')
  from reactions r join accounts a on a.id = r.account, me
  where r.post = p_post and social_sees(me.id, p_post) and not social_apart(r.account, me.id)
$$;

-- A post's comments, in order, replies with the comment they answer. Hidden ones only
-- to the post's author (marked) and to whoever wrote them.
create function public.social_comments(p_secret text, p_post bigint) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  post as (select p.account from posts p, me where p.id = p_post and social_sees(me.id, p_post))
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', c.id, 'reply_to', c.reply_to, 'body', c.body, 'hidden', c.hidden,
      'at', extract(epoch from c.created_at)::bigint, 'author', social_card(a),
      'mine', c.account = me.id, 'can_hide', post.account = me.id) order by c.id), '[]')
  from comments c join accounts a on a.id = c.account, me, post
  where c.post = p_post and not social_apart(c.account, me.id)
    and (not c.hidden or c.account = me.id or post.account = me.id)
$$;

create function public.social_comment(p_secret text, p_post bigint, p_reply_to bigint, p_body text) returns bigint
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); body text := trim(p_body); top bigint; res bigint;
begin
  if me is null then raise exception 'no account'; end if;
  if body is null or body = '' then raise exception 'empty'; end if;
  if not social_sees(me, p_post) then raise exception 'not found'; end if;
  -- Replies go one level deep: an answer to a reply answers the comment it was on.
  if p_reply_to is not null then
    select coalesce(c.reply_to, c.id) into top from comments c where c.id = p_reply_to and c.post = p_post;
    if top is null then raise exception 'not found'; end if;
  end if;
  -- At most 30 comments in ten minutes.
  if (select count(*) from comments where account = me and created_at > now() - interval '10 minutes') >= 30 then
    raise exception 'too many';
  end if;
  insert into comments(post, account, reply_to, body) values (p_post, me, top, left(body, 500)) returning id into res;
  return res;
end $$;

-- Delete my comment (its replies go with it).
create function public.social_comment_delete(p_secret text, p_comment bigint) returns void
language sql security definer set search_path = public, extensions as $$
  delete from comments where id = p_comment and account = social_account(p_secret)
$$;

-- Hide a comment on my post from everyone else, or show it again.
create function public.social_comment_hide(p_secret text, p_comment bigint, p_hidden boolean) returns void
language sql security definer set search_path = public, extensions as $$
  update comments c set hidden = p_hidden from posts p
  where c.id = p_comment and p.id = c.post and p.account = social_account(p_secret)
$$;

create function public.social_block(p_secret text, p_account uuid, p_on boolean) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_account = me then return; end if;
  if p_on then
    insert into blocks(blocker, blocked) values (me, p_account) on conflict do nothing;
    delete from follows where (follower = me and followee = p_account) or (follower = p_account and followee = me);
  else
    delete from blocks where blocker = me and blocked = p_account;
  end if;
end $$;

-- The people I blocked, to unblock them.
create function public.social_blocked(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following', false) order by b.created_at desc), '[]')
  from blocks b join accounts a on a.id = b.blocked where b.blocker = social_account(p_secret)
$$;

create function public.social_report(p_secret text, p_account uuid, p_post bigint, p_comment bigint, p_reason text, p_note text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  -- At most 20 reports a day.
  if (select count(*) from reports where reporter = me and created_at > now() - interval '1 day') >= 20 then
    raise exception 'too many';
  end if;
  insert into reports(reporter, account, post, comment, reason, note)
  values (me, p_account, p_post, p_comment, p_reason, nullif(left(trim(p_note), 500), ''));
end $$;

-- Blocks reach the rest: following, messages, profiles, search and suggestions.
create or replace function public.social_follow(p_secret text, p_account uuid, p_on boolean) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  if p_on then
    if social_apart(me, p_account) then return; end if;
    insert into follows(follower, followee) values (me, p_account) on conflict do nothing;
  else
    delete from follows where follower = me and followee = p_account;
  end if;
end $$;

create or replace function public.social_send(p_secret text, p_to uuid, p_target_kind text, p_target_id text, p_title text, p_subtitle text, p_thumb text, p_note text) returns void
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret);
begin
  if me is null then raise exception 'no account'; end if;
  -- Only to people you follow, and not too many.
  if not exists(select 1 from follows where follower = me and followee = p_to) then raise exception 'not following'; end if;
  if social_apart(me, p_to) then raise exception 'not following'; end if;
  if (select count(*) from messages where sender = me and created_at > now() - interval '1 hour') >= 60 then raise exception 'too many'; end if;
  insert into messages(sender, recipient, target_kind, target_id, title, subtitle, thumb, note)
  values (me, p_to, p_target_kind, p_target_id, p_title, coalesce(p_subtitle, ''), p_thumb, nullif(trim(p_note), ''));
end $$;

create or replace function public.social_inbox(p_secret text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); res jsonb;
begin
  if me is null then return '[]'; end if;
  select coalesce(jsonb_agg(jsonb_build_object(
      'id', m.id, 'target_kind', m.target_kind, 'target_id', m.target_id, 'title', m.title,
      'subtitle', m.subtitle, 'thumb', m.thumb, 'note', m.note,
      'at', extract(epoch from m.created_at)::bigint, 'unread', m.read_at is null,
      'from', social_card(a)) order by m.id desc), '[]')
  into res
  from (select * from messages where recipient = me and not social_apart(sender, me) order by id desc limit 60) m
  join accounts a on a.id = m.sender;
  update messages set read_at = now() where recipient = me and read_at is null;
  return res;
end $$;

create or replace function public.social_profile(p_secret text, p_account uuid) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select social_card(a) || jsonb_build_object(
    'followers', (select count(*) from follows where followee = a.id),
    'following_count', (select count(*) from follows where follower = a.id),
    'following', exists(select 1 from follows f, me where f.follower = me.id and f.followee = a.id),
    'follows_you', exists(select 1 from follows f, me where f.follower = a.id and f.followee = me.id),
    'blocked', exists(select 1 from blocks b, me where b.blocker = me.id and b.blocked = a.id),
    'shows', a.show_listening,
    'week', case when a.show_listening or a.id = (select id from me) then social_summary(a.id, 7) end,
    'posts', case when a.show_listening or a.id = (select id from me) then coalesce((
        select jsonb_agg(jsonb_build_object('id', p.id, 'kind', p.kind, 'target_kind', p.target_kind,
          'target_id', p.target_id, 'title', p.title, 'subtitle', p.subtitle, 'thumb', p.thumb, 'note', p.note,
          'at', extract(epoch from p.created_at)::bigint) || social_reactions(p.id, (select id from me)) order by p.id desc)
        from (select * from posts where account = a.id order by id desc limit 10) p), '[]') end)
  from accounts a, me where a.id = p_account and me.id is not null
    -- Someone who blocked me isn't there; someone I blocked is, to unblock.
    and not exists(select 1 from blocks b where b.blocker = a.id and b.blocked = me.id)
$$;

create or replace function public.social_search(p_secret text, p_query text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following',
      exists(select 1 from follows f, me where f.follower = me.id and f.followee = a.id))), '[]')
  from (select a.* from accounts a, me
        where a.searchable and a.id <> coalesce(me.id, '00000000-0000-0000-0000-000000000000')
          and not social_apart(a.id, me.id)
          and char_length(trim(p_query)) >= 2
          and (a.handle ilike '%' || trim(p_query) || '%' or a.name ilike '%' || trim(p_query) || '%')
        order by a.handle limit 20) a
$$;

create or replace function public.social_suggestions(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  picks as (select f2.followee id, count(*) n from follows f1 join follows f2 on f2.follower = f1.followee, me
            where f1.follower = me.id and f2.followee <> me.id
              and not exists(select 1 from follows x where x.follower = me.id and x.followee = f2.followee)
              and not social_apart(f2.followee, me.id)
            group by f2.followee order by n desc limit 10)
  select coalesce(jsonb_agg(social_card(a) || jsonb_build_object('following', false, 'mutual', p.n) order by p.n desc), '[]')
  from picks p join accounts a on a.id = p.id where a.searchable
$$;

-- A device joining a profile brings its reactions, comments, blocks and reports along.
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
