-- Friends, step 6: chat. Two people who follow each other one way or the other can talk:
-- words, a song (or playlist or album), or both. A conversation is the messages between
-- two people, in order; opening it marks what they sent as seen, and the sender sees that.
--
-- Songs sent from the share sheet were already messages: they show in the conversation,
-- their note as the words under them.

alter table public.messages
  alter column target_kind drop not null,
  alter column target_id drop not null,
  alter column title drop not null,
  add column body text check (body is null or char_length(body) <= 1000),
  add constraint messages_has_something check (target_id is not null or body is not null);
create index messages_pair on public.messages (least(sender, recipient), greatest(sender, recipient), id desc);

-- Whether a and b can talk: not the same, neither blocked the other, and one follows the other.
create function public.social_can_talk(a uuid, b uuid) returns boolean
language sql stable security definer set search_path = public, extensions as $$
  select a is not null and b is not null and a <> b and not social_apart(a, b)
     and exists(select 1 from follows where (follower = a and followee = b) or (follower = b and followee = a))
$$;
revoke all on function public.social_can_talk(uuid, uuid) from public, anon, authenticated;

-- A message as the app shows it, to `me`.
create function public.social_message(m messages, me uuid) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  select jsonb_build_object('id', m.id, 'mine', m.sender = me, 'body', coalesce(m.body, m.note),
    'item', case when m.target_id is null then null else jsonb_build_object('target_kind', m.target_kind,
        'target_id', m.target_id, 'title', coalesce(m.title, ''), 'subtitle', m.subtitle, 'thumb', m.thumb) end,
    'at', extract(epoch from m.created_at)::bigint, 'seen', m.read_at is not null)
$$;
revoke all on function public.social_message(messages, uuid) from public, anon, authenticated;

-- My conversations, the latest first: who with, the last message, how many unread.
create function public.social_chats(p_secret text) returns jsonb
language sql stable security definer set search_path = public, extensions as $$
  with me as (select social_account(p_secret) as id),
  mine as (
    select m.id, case when m.sender = me.id then m.recipient else m.sender end as other
    from messages m, me where m.sender = me.id or m.recipient = me.id),
  last as (select distinct on (other) id, other from mine order by other, id desc)
  select coalesce(jsonb_agg(jsonb_build_object(
      'person', social_card(a),
      'last', social_message(m, (select id from me)),
      'unread', (select count(*) from messages u where u.sender = l.other and u.recipient = (select id from me) and u.read_at is null),
      'can_talk', social_can_talk((select id from me), l.other)) order by l.id desc), '[]')
  from last l join messages m on m.id = l.id join accounts a on a.id = l.other
  where not social_apart(l.other, (select id from me))
$$;

-- A conversation: the latest 60 messages with someone (or the 60 before `p_before`), in
-- order. What they sent me is seen from now.
create function public.social_chat(p_secret text, p_with uuid, p_before bigint) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); res jsonb;
begin
  if me is null or social_apart(me, p_with) then return '[]'; end if;
  select coalesce(jsonb_agg(social_message(m, me) order by m.id), '[]') into res
  from messages m
  where m.id in (select id from messages
                 where ((sender = me and recipient = p_with) or (sender = p_with and recipient = me))
                   and (p_before is null or id < p_before)
                 order by id desc limit 60);
  update messages set read_at = now() where sender = p_with and recipient = me and read_at is null;
  return res;
end $$;

-- Say something to someone: words, something to play, or both. Gives the message back.
create function public.social_say(p_secret text, p_to uuid, p_body text, p_target_kind text, p_target_id text,
    p_title text, p_subtitle text, p_thumb text) returns jsonb
language plpgsql security definer set search_path = public, extensions as $$
declare me uuid := social_account(p_secret); words text := nullif(trim(p_body), ''); sent messages;
begin
  if me is null then raise exception 'no account'; end if;
  if not social_can_talk(me, p_to) then raise exception 'cannot talk'; end if;
  if words is null and p_target_id is null then raise exception 'empty'; end if;
  -- Quick, but not a flood: 20 a minute, 300 an hour.
  if (select count(*) from messages where sender = me and created_at > now() - interval '1 minute') >= 20
     or (select count(*) from messages where sender = me and created_at > now() - interval '1 hour') >= 300 then
    raise exception 'too many';
  end if;
  insert into messages(sender, recipient, target_kind, target_id, title, subtitle, thumb, body)
  values (me, p_to, case when p_target_id is null then null else coalesce(p_target_kind, 'song') end, p_target_id,
          p_title, coalesce(p_subtitle, ''), p_thumb, left(words, 1000))
  returning * into sent;
  return social_message(sent, me);
end $$;

-- Take back something I said.
create function public.social_unsay(p_secret text, p_message bigint) returns void
language sql security definer set search_path = public, extensions as $$
  delete from messages where id = p_message and sender = social_account(p_secret)
$$;

