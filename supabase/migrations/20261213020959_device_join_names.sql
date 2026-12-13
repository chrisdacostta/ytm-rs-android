-- A device that already had its own profile keeps the name and kind it sent when it joins.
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
revoke all on function public.social_join(text, uuid, text, text) from public, anon, authenticated;
