-- =============================================================================
-- Campus Connect - Complete PostgreSQL Schema (Single Supabase Project)
-- Run this file first in the Supabase SQL Editor, then run supabase/rls.sql
-- Never put service_role keys or secrets in this file.
-- =============================================================================

create extension if not exists "pgcrypto";

-- -----------------------------------------------------------------------------
-- Utility trigger: keep updated_at fresh
-- -----------------------------------------------------------------------------
create or replace function public.set_updated_at()
returns trigger
language plpgsql
as $$
begin
  new.updated_at = now();
  return new;
end;
$$;

-- -----------------------------------------------------------------------------
-- 1. profiles (linked 1:1 with auth.users)
-- -----------------------------------------------------------------------------
create table if not exists public.profiles (
  id uuid primary key references auth.users(id) on delete cascade,
  full_name text not null check (char_length(trim(full_name)) >= 2),
  email text not null unique,
  department text not null default '',
  academic_year text not null default '',
  bio text not null default '' check (char_length(bio) <= 600),
  avatar_url text,
  interests text[] not null default '{}',
  collaboration_available boolean not null default true,
  role text not null default 'student'
    check (role in ('student', 'club_admin', 'faculty', 'college_admin', 'super_admin')),
  is_verified boolean not null default false,
  is_suspended boolean not null default false,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_profiles_department on public.profiles(department);
create index if not exists idx_profiles_academic_year on public.profiles(academic_year);
create index if not exists idx_profiles_role on public.profiles(role);
create index if not exists idx_profiles_search on public.profiles
  using gin (to_tsvector('english', coalesce(full_name, '') || ' ' || coalesce(department, '') || ' ' || coalesce(bio, '')));

drop trigger if exists trg_profiles_updated_at on public.profiles;
create trigger trg_profiles_updated_at
  before update on public.profiles
  for each row execute function public.set_updated_at();

-- Helper functions (defined early so triggers and rls.sql can reuse them)
create or replace function public.current_user_role()
returns text
language sql
stable
security definer
set search_path = public
as $$
  select role from public.profiles where id = auth.uid() and is_suspended = false;
$$;

create or replace function public.is_admin()
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select coalesce(public.current_user_role() in ('college_admin', 'super_admin'), false);
$$;

create or replace function public.is_notice_publisher()
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select coalesce(public.current_user_role() in ('faculty', 'college_admin', 'super_admin'), false);
$$;

create or replace function public.is_event_organizer()
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select coalesce(public.current_user_role() in ('club_admin', 'faculty', 'college_admin', 'super_admin'), false);
$$;

-- Prevent students/non-admins from modifying privileged profile columns
create or replace function public.prevent_profile_privilege_escalation()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  -- Allow trusted DB/service contexts (e.g., SQL editor, migrations) where auth.uid() is null
  if auth.uid() is null then
    return new;
  end if;

  if not public.is_admin() then
    if new.role is distinct from old.role then
      raise exception 'You are not authorized to change account roles.';
    end if;
    if new.is_verified is distinct from old.is_verified then
      raise exception 'You are not authorized to change verification status.';
    end if;
    if new.is_suspended is distinct from old.is_suspended then
      raise exception 'You are not authorized to change suspension status.';
    end if;
    if new.email is distinct from old.email then
      raise exception 'Email cannot be changed directly on the profile.';
    end if;
  end if;

  if new.id is distinct from old.id then
    raise exception 'Profile ID cannot be modified.';
  end if;

  return new;
end;
$$;

drop trigger if exists trg_profiles_guard on public.profiles;
create trigger trg_profiles_guard
  before update on public.profiles
  for each row execute function public.prevent_profile_privilege_escalation();

-- Auto-create profile row on Supabase Auth signup (always defaults to role='student')
create or replace function public.handle_new_user()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  insert into public.profiles (id, full_name, email, department, academic_year, role, is_verified, is_suspended)
  values (
    new.id,
    coalesce(nullif(trim(new.raw_user_meta_data->>'full_name'), ''), split_part(new.email, '@', 1)),
    new.email,
    coalesce(trim(new.raw_user_meta_data->>'department'), ''),
    coalesce(trim(new.raw_user_meta_data->>'academic_year'), ''),
    'student',
    false,
    false
  )
  on conflict (id) do nothing;
  return new;
end;
$$;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();

-- -----------------------------------------------------------------------------
-- 2. skills
-- -----------------------------------------------------------------------------
create table if not exists public.skills (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  skill_name text not null check (char_length(trim(skill_name)) >= 1 and char_length(skill_name) <= 40),
  proficiency text not null default 'intermediate'
    check (proficiency in ('beginner', 'intermediate', 'advanced')),
  created_at timestamptz not null default now()
);

create unique index if not exists idx_skills_user_unique_lower
  on public.skills(user_id, lower(trim(skill_name)));
create index if not exists idx_skills_name_lower
  on public.skills(lower(trim(skill_name)));
create index if not exists idx_skills_user_id
  on public.skills(user_id);

-- -----------------------------------------------------------------------------
-- 3. events
-- -----------------------------------------------------------------------------
create table if not exists public.events (
  id uuid primary key default gen_random_uuid(),
  title text not null check (char_length(trim(title)) >= 3 and char_length(title) <= 140),
  description text not null check (char_length(trim(description)) >= 10),
  category text not null check (category in (
    'hackathon', 'workshop', 'technical', 'cultural', 'sports', 'seminar', 'club'
  )),
  event_date date not null,
  start_time time not null,
  end_time time not null,
  venue text not null check (char_length(trim(venue)) >= 2),
  organizer_id uuid not null references public.profiles(id) on delete cascade,
  organizer_name text not null,
  banner_url text,
  registration_deadline timestamptz,
  max_participants integer check (max_participants is null or max_participants > 0),
  status text not null default 'pending'
    check (status in ('pending', 'approved', 'rejected', 'cancelled')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (end_time > start_time)
);

create index if not exists idx_events_date on public.events(event_date);
create index if not exists idx_events_category on public.events(category);
create index if not exists idx_events_status on public.events(status);
create index if not exists idx_events_organizer on public.events(organizer_id);
create index if not exists idx_events_search on public.events
  using gin (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(description, '') || ' ' || coalesce(venue, '')));

drop trigger if exists trg_events_updated_at on public.events;
create trigger trg_events_updated_at
  before update on public.events
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 4. event_registrations
-- -----------------------------------------------------------------------------
create table if not exists public.event_registrations (
  id uuid primary key default gen_random_uuid(),
  event_id uuid not null references public.events(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  status text not null default 'registered' check (status in ('registered', 'cancelled')),
  is_saved boolean not null default false,
  created_at timestamptz not null default now(),
  unique (event_id, user_id)
);

create index if not exists idx_event_reg_event on public.event_registrations(event_id);
create index if not exists idx_event_reg_user on public.event_registrations(user_id);

-- Enforce deadline, capacity, and approved event status on registration
create or replace function public.validate_event_registration()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  v_event record;
  v_count integer;
begin
  if new.status <> 'registered' then
    return new;
  end if;

  select * into v_event from public.events where id = new.event_id for share;
  if not found then
    raise exception 'Event not found.';
  end if;

  if v_event.status <> 'approved' then
    raise exception 'Registration is only open for approved events.';
  end if;

  if v_event.registration_deadline is not null and now() > v_event.registration_deadline then
    raise exception 'The registration deadline for this event has passed.';
  end if;

  if v_event.max_participants is not null then
    select count(*) into v_count
    from public.event_registrations
    where event_id = new.event_id
      and status = 'registered'
      and user_id <> new.user_id;

    if v_count >= v_event.max_participants then
      raise exception 'This event has reached its maximum participant limit.';
    end if;
  end if;

  return new;
end;
$$;

drop trigger if exists trg_validate_event_reg on public.event_registrations;
create trigger trg_validate_event_reg
  before insert or update on public.event_registrations
  for each row execute function public.validate_event_registration();

-- -----------------------------------------------------------------------------
-- 5. notices
-- -----------------------------------------------------------------------------
create table if not exists public.notices (
  id uuid primary key default gen_random_uuid(),
  title text not null check (char_length(trim(title)) >= 3 and char_length(title) <= 160),
  content text not null check (char_length(trim(content)) >= 10),
  category text not null check (category in (
    'examination', 'academic', 'department', 'placement', 'holiday', 'general', 'emergency'
  )),
  is_pinned boolean not null default false,
  attachment_url text,
  attachment_name text,
  author_id uuid not null references public.profiles(id) on delete cascade,
  published_at timestamptz not null default now(),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_notices_category on public.notices(category);
create index if not exists idx_notices_pinned_date on public.notices(is_pinned desc, published_at desc);
create index if not exists idx_notices_search on public.notices
  using gin (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(content, '')));

drop trigger if exists trg_notices_updated_at on public.notices;
create trigger trg_notices_updated_at
  before update on public.notices
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 6. lost_found
-- -----------------------------------------------------------------------------
create table if not exists public.lost_found (
  id uuid primary key default gen_random_uuid(),
  item_name text not null check (char_length(trim(item_name)) >= 2 and char_length(item_name) <= 100),
  item_category text not null check (item_category in (
    'electronics', 'books', 'keys', 'clothing', 'accessories', 'bag', 'documents_redacted', 'other'
  )),
  report_type text not null check (report_type in ('lost', 'found')),
  description text not null check (char_length(trim(description)) >= 5 and char_length(description) <= 1000),
  photo_url text,
  location text not null check (char_length(trim(location)) >= 2),
  item_date date not null default current_date,
  -- Safe contact instructions only (e.g., "Contact via Campus Connect messages"). Do NOT store raw phone/ID numbers.
  contact_method text not null default 'Campus Connect Messages' check (char_length(contact_method) <= 160),
  status text not null default 'open' check (status in ('open', 'claimed', 'resolved')),
  reporter_id uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_lost_found_type_status on public.lost_found(report_type, status);
create index if not exists idx_lost_found_date on public.lost_found(item_date desc);
create index if not exists idx_lost_found_reporter on public.lost_found(reporter_id);
create index if not exists idx_lost_found_search on public.lost_found
  using gin (to_tsvector('english', coalesce(item_name, '') || ' ' || coalesce(description, '') || ' ' || coalesce(location, '')));

drop trigger if exists trg_lost_found_updated_at on public.lost_found;
create trigger trg_lost_found_updated_at
  before update on public.lost_found
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 7. projects
-- -----------------------------------------------------------------------------
create table if not exists public.projects (
  id uuid primary key default gen_random_uuid(),
  title text not null check (char_length(trim(title)) >= 3 and char_length(title) <= 140),
  description text not null check (char_length(trim(description)) >= 10),
  category text not null default 'software'
    check (category in ('software', 'ai_ml', 'iot_hardware', 'design', 'research', 'hackathon', 'other')),
  required_skills text[] not null default '{}',
  required_roles text[] not null default '{}',
  available_positions integer not null default 1 check (available_positions >= 1 and available_positions <= 50),
  owner_id uuid not null references public.profiles(id) on delete cascade,
  application_deadline timestamptz,
  status text not null default 'open' check (status in ('open', 'in_progress', 'completed', 'closed')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_projects_owner on public.projects(owner_id);
create index if not exists idx_projects_status on public.projects(status);
create index if not exists idx_projects_skills on public.projects using gin(required_skills);
create index if not exists idx_projects_search on public.projects
  using gin (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(description, '')));

drop trigger if exists trg_projects_updated_at on public.projects;
create trigger trg_projects_updated_at
  before update on public.projects
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 8. project_applications
-- -----------------------------------------------------------------------------
create table if not exists public.project_applications (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects(id) on delete cascade,
  applicant_id uuid not null references public.profiles(id) on delete cascade,
  role_applied text not null default '' check (char_length(role_applied) <= 80),
  message text not null default '' check (char_length(message) <= 600),
  status text not null default 'pending' check (status in ('pending', 'accepted', 'rejected', 'withdrawn')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (project_id, applicant_id)
);

create index if not exists idx_proj_apps_project on public.project_applications(project_id);
create index if not exists idx_proj_apps_applicant on public.project_applications(applicant_id);
create index if not exists idx_proj_apps_status on public.project_applications(status);

drop trigger if exists trg_proj_apps_updated_at on public.project_applications;
create trigger trg_proj_apps_updated_at
  before update on public.project_applications
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 9. notifications
-- -----------------------------------------------------------------------------
create table if not exists public.notifications (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  notification_type text not null check (notification_type in (
    'event_registration', 'project_application', 'application_status',
    'notice', 'event_reminder', 'connection_request', 'system'
  )),
  title text not null,
  body text not null,
  link_url text,
  is_read boolean not null default false,
  created_at timestamptz not null default now()
);

create index if not exists idx_notifications_user_unread on public.notifications(user_id, is_read, created_at desc);

-- -----------------------------------------------------------------------------
-- 10. connection_requests
-- -----------------------------------------------------------------------------
create table if not exists public.connection_requests (
  id uuid primary key default gen_random_uuid(),
  sender_id uuid not null references public.profiles(id) on delete cascade,
  receiver_id uuid not null references public.profiles(id) on delete cascade,
  message text not null default '' check (char_length(message) <= 300),
  status text not null default 'pending' check (status in ('pending', 'accepted', 'rejected')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (sender_id, receiver_id),
  check (sender_id <> receiver_id)
);

create index if not exists idx_conn_req_receiver on public.connection_requests(receiver_id, status);
create index if not exists idx_conn_req_sender on public.connection_requests(sender_id, status);

drop trigger if exists trg_conn_req_updated_at on public.connection_requests;
create trigger trg_conn_req_updated_at
  before update on public.connection_requests
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 11. conversations
-- -----------------------------------------------------------------------------
create table if not exists public.conversations (
  id uuid primary key default gen_random_uuid(),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

drop trigger if exists trg_conversations_updated_at on public.conversations;
create trigger trg_conversations_updated_at
  before update on public.conversations
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 12. conversation_members
-- -----------------------------------------------------------------------------
create table if not exists public.conversation_members (
  id uuid primary key default gen_random_uuid(),
  conversation_id uuid not null references public.conversations(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  joined_at timestamptz not null default now(),
  unique (conversation_id, user_id)
);

create index if not exists idx_conv_members_user on public.conversation_members(user_id);
create index if not exists idx_conv_members_conv on public.conversation_members(conversation_id);

-- Helper for participant-only RLS checks without recursion
create or replace function public.is_conversation_member(p_conversation_id uuid)
returns boolean
language sql
stable
security definer
set search_path = public
as $$
  select exists (
    select 1 from public.conversation_members
    where conversation_id = p_conversation_id
      and user_id = auth.uid()
  );
$$;

-- -----------------------------------------------------------------------------
-- 13. messages
-- -----------------------------------------------------------------------------
create table if not exists public.messages (
  id uuid primary key default gen_random_uuid(),
  conversation_id uuid not null references public.conversations(id) on delete cascade,
  sender_id uuid not null references public.profiles(id) on delete cascade,
  content text not null check (char_length(trim(content)) >= 1 and char_length(content) <= 2000),
  created_at timestamptz not null default now()
);

create index if not exists idx_messages_conv_created on public.messages(conversation_id, created_at desc);

-- Bump conversation.updated_at when a message is inserted
create or replace function public.touch_conversation_on_message()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
begin
  update public.conversations set updated_at = now() where id = new.conversation_id;
  return new;
end;
$$;

drop trigger if exists trg_touch_conversation on public.messages;
create trigger trg_touch_conversation
  after insert on public.messages
  for each row execute function public.touch_conversation_on_message();

-- -----------------------------------------------------------------------------
-- 14. reports (moderation)
-- -----------------------------------------------------------------------------
create table if not exists public.reports (
  id uuid primary key default gen_random_uuid(),
  reporter_id uuid not null references public.profiles(id) on delete cascade,
  target_type text not null check (target_type in ('event', 'notice', 'lost_found', 'project', 'profile', 'message')),
  target_id uuid not null,
  reason text not null check (char_length(trim(reason)) >= 3 and char_length(reason) <= 120),
  details text not null default '' check (char_length(details) <= 800),
  status text not null default 'pending' check (status in ('pending', 'reviewing', 'resolved', 'dismissed')),
  reviewed_by uuid references public.profiles(id) on delete set null,
  resolution_note text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_reports_status on public.reports(status, created_at desc);
create index if not exists idx_reports_target on public.reports(target_type, target_id);

drop trigger if exists trg_reports_updated_at on public.reports;
create trigger trg_reports_updated_at
  before update on public.reports
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- Automatic notification triggers (lightweight, free-tier friendly)
-- -----------------------------------------------------------------------------
create or replace function public.notify_on_event_registration()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  v_title text;
begin
  if new.status = 'registered' then
    select title into v_title from public.events where id = new.event_id;
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (
      new.user_id,
      'event_registration',
      'Event Registration Confirmed',
      'You are registered for "' || coalesce(v_title, 'an event') || '".',
      '/events'
    );
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_event_reg on public.event_registrations;
create trigger trg_notify_event_reg
  after insert on public.event_registrations
  for each row execute function public.notify_on_event_registration();

create or replace function public.notify_on_project_application()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  v_project record;
begin
  select id, title, owner_id into v_project from public.projects where id = new.project_id;
  if tg_op = 'INSERT' then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (
      v_project.owner_id,
      'project_application',
      'New Project Application',
      'Someone applied to join "' || coalesce(v_project.title, 'your project') || '".',
      '/community'
    );
  elsif tg_op = 'UPDATE' and new.status is distinct from old.status and new.status in ('accepted', 'rejected') then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (
      new.applicant_id,
      'application_status',
      'Application ' || initcap(new.status),
      'Your application for "' || coalesce(v_project.title, 'a project') || '" was ' || new.status || '.',
      '/community'
    );
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_proj_app on public.project_applications;
create trigger trg_notify_proj_app
  after insert or update on public.project_applications
  for each row execute function public.notify_on_project_application();

create or replace function public.notify_on_connection_request()
returns trigger
language plpgsql
security definer
set search_path = public
as $$
declare
  v_sender_name text;
begin
  select full_name into v_sender_name from public.profiles where id = new.sender_id;
  if tg_op = 'INSERT' then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (
      new.receiver_id,
      'connection_request',
      'New Connection Request',
      coalesce(v_sender_name, 'A student') || ' sent you a connection request.',
      '/messages'
    );
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_conn_req on public.connection_requests;
create trigger trg_notify_conn_req
  after insert on public.connection_requests
  for each row execute function public.notify_on_connection_request();

-- Secure RPC to start or fetch an existing 1-to-1 conversation between two connected users
create or replace function public.get_or_create_conversation(p_other_user_id uuid)
returns uuid
language plpgsql
security definer
set search_path = public
as $$
declare
  v_me uuid := auth.uid();
  v_conv_id uuid;
  v_connected boolean;
begin
  if v_me is null then
    raise exception 'Authentication required.';
  end if;
  if p_other_user_id = v_me then
    raise exception 'Cannot start a conversation with yourself.';
  end if;

  select exists (
    select 1 from public.connection_requests
    where status = 'accepted'
      and ((sender_id = v_me and receiver_id = p_other_user_id)
        or (sender_id = p_other_user_id and receiver_id = v_me))
  ) into v_connected;

  if not v_connected then
    raise exception 'You must have an accepted connection to message this user.';
  end if;

  select cm1.conversation_id into v_conv_id
  from public.conversation_members cm1
  join public.conversation_members cm2 on cm1.conversation_id = cm2.conversation_id
  where cm1.user_id = v_me and cm2.user_id = p_other_user_id
  limit 1;

  if v_conv_id is null then
    insert into public.conversations default values returning id into v_conv_id;
    insert into public.conversation_members (conversation_id, user_id)
    values (v_conv_id, v_me), (v_conv_id, p_other_user_id);
  end if;

  return v_conv_id;
end;
$$;

-- Storage buckets (configured safely with size and MIME limits)
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values
  ('avatars', 'avatars', true, 2097152, array['image/jpeg', 'image/png', 'image/webp']),
  ('event-banners', 'event-banners', true, 5242880, array['image/jpeg', 'image/png', 'image/webp']),
  ('lost-found-images', 'lost-found-images', true, 4194304, array['image/jpeg', 'image/png', 'image/webp']),
  ('notice-attachments', 'notice-attachments', true, 10485760, array['application/pdf'])
on conflict (id) do update set
  file_size_limit = excluded.file_size_limit,
  allowed_mime_types = excluded.allowed_mime_types;
