-- =============================================================================
-- Campus Connect - Complete RBAC PostgreSQL Schema (Single Supabase Project)
-- Run this file FIRST in the Supabase SQL Editor, then run supabase/rls.sql.
-- Safe to re-run on fresh or existing databases (uses IF NOT EXISTS / ALTER).
-- Never put service_role keys or secrets in this file.
-- =============================================================================

create extension if not exists "pgcrypto";

create or replace function public.set_updated_at()
returns trigger language plpgsql as $$
begin
  new.updated_at = now();
  return new;
end;
$$;

-- -----------------------------------------------------------------------------
-- 1. profiles (single auth system: student | teacher | admin)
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
    check (role in ('student', 'teacher', 'admin', 'club_admin', 'faculty', 'college_admin', 'super_admin')),
  account_status text not null default 'active'
    check (account_status in ('active', 'suspended', 'blocked', 'terminated')),
  teacher_verification_status text not null default 'none'
    check (teacher_verification_status in ('none', 'pending', 'verified', 'rejected', 'suspended', 'revoked')),
  is_verified boolean not null default false,
  is_suspended boolean not null default false,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- Upgrade existing profiles table safely if created from an earlier version
alter table public.profiles add column if not exists account_status text not null default 'active';
alter table public.profiles add column if not exists teacher_verification_status text not null default 'none';

do $$
begin
  alter table public.profiles drop constraint if exists profiles_role_check;
  alter table public.profiles add constraint profiles_role_check
    check (role in ('student', 'teacher', 'admin', 'club_admin', 'faculty', 'college_admin', 'super_admin'));
exception when others then null;
end $$;

do $$
begin
  alter table public.profiles drop constraint if exists profiles_account_status_check;
  alter table public.profiles add constraint profiles_account_status_check
    check (account_status in ('active', 'suspended', 'blocked', 'terminated'));
exception when others then null;
end $$;

do $$
begin
  alter table public.profiles drop constraint if exists profiles_teacher_verification_status_check;
  alter table public.profiles add constraint profiles_teacher_verification_status_check
    check (teacher_verification_status in ('none', 'pending', 'verified', 'rejected', 'suspended', 'revoked'));
exception when others then null;
end $$;

create index if not exists idx_profiles_department on public.profiles(department);
create index if not exists idx_profiles_academic_year on public.profiles(academic_year);
create index if not exists idx_profiles_role on public.profiles(role);
create index if not exists idx_profiles_account_status on public.profiles(account_status);
create index if not exists idx_profiles_teacher_ver on public.profiles(teacher_verification_status);
create index if not exists idx_profiles_search on public.profiles
  using gin (to_tsvector('english', coalesce(full_name, '') || ' ' || coalesce(department, '') || ' ' || coalesce(bio, '')));

drop trigger if exists trg_profiles_updated_at on public.profiles;
create trigger trg_profiles_updated_at
  before update on public.profiles
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 2. platform_settings (singleton row id = 1, admin-controlled)
-- -----------------------------------------------------------------------------
create table if not exists public.platform_settings (
  id integer primary key check (id = 1),
  student_custom_notices_enabled boolean not null default true,
  official_notice_publishing_enabled boolean not null default true,
  event_publishing_enabled boolean not null default true,
  messaging_enabled boolean not null default true,
  updated_by uuid references public.profiles(id) on delete set null,
  updated_at timestamptz not null default now()
);

insert into public.platform_settings (id) values (1) on conflict (id) do nothing;

-- -----------------------------------------------------------------------------
-- 3. Trusted role, status & settings helper functions (SECURITY DEFINER)
-- -----------------------------------------------------------------------------
create or replace function public.current_user_role()
returns text language sql stable security definer set search_path = public as $$
  select role from public.profiles where id = auth.uid();
$$;

create or replace function public.is_account_active()
returns boolean language sql stable security definer set search_path = public as $$
  select coalesce((
    select account_status = 'active' and not is_suspended
    from public.profiles where id = auth.uid()
  ), false);
$$;

create or replace function public.is_admin()
returns boolean language sql stable security definer set search_path = public as $$
  select coalesce((
    select role in ('admin', 'college_admin', 'super_admin')
       and account_status = 'active'
       and not is_suspended
    from public.profiles where id = auth.uid()
  ), false);
$$;

create or replace function public.is_verified_teacher()
returns boolean language sql stable security definer set search_path = public as $$
  select coalesce((
    select (
      (role = 'teacher' and teacher_verification_status = 'verified')
      or (role = 'faculty' and (teacher_verification_status = 'verified' or is_verified))
    )
    and account_status = 'active'
    and not is_suspended
    from public.profiles where id = auth.uid()
  ), false);
$$;

create or replace function public.is_notice_publisher()
returns boolean language sql stable security definer set search_path = public as $$
  select public.is_admin() or public.is_verified_teacher();
$$;

create or replace function public.is_event_organizer()
returns boolean language sql stable security definer set search_path = public as $$
  select public.is_admin() or public.is_verified_teacher();
$$;

-- Prevent non-admins from escalating role, verification, or account status
create or replace function public.prevent_profile_privilege_escalation()
returns trigger language plpgsql security definer set search_path = public as $$
begin
  if new.id is distinct from old.id then
    raise exception 'Profile ID cannot be modified.';
  end if;

  -- Keep legacy boolean columns synchronized with canonical status columns
  if new.account_status is distinct from old.account_status then
    new.is_suspended := (new.account_status <> 'active');
  end if;
  if new.teacher_verification_status is distinct from old.teacher_verification_status then
    new.is_verified := (new.teacher_verification_status = 'verified');
  end if;

  if auth.uid() is null then
    return new;
  end if;

  if not public.is_admin() then
    if new.role is distinct from old.role then
      raise exception 'You are not authorized to change account roles.';
    end if;
    if new.account_status is distinct from old.account_status
       or new.is_suspended is distinct from old.is_suspended then
      raise exception 'You are not authorized to change account status.';
    end if;
    if new.teacher_verification_status is distinct from old.teacher_verification_status
       or new.is_verified is distinct from old.is_verified then
      raise exception 'You are not authorized to change verification status.';
    end if;
    if new.email is distinct from old.email then
      raise exception 'Email cannot be changed directly on the profile.';
    end if;
  end if;

  return new;
end;
$$;

drop trigger if exists trg_profiles_guard on public.profiles;
create trigger trg_profiles_guard
  before update on public.profiles
  for each row execute function public.prevent_profile_privilege_escalation();

-- Signup trigger: ONLY allows 'student' (active) or 'teacher' (pending verification). NEVER 'admin'.
create or replace function public.handle_new_user()
returns trigger language plpgsql security definer set search_path = public as $$
declare
  v_requested_role text := lower(coalesce(new.raw_user_meta_data->>'role', 'student'));
  v_role text;
  v_teacher_ver text;
begin
  if v_requested_role = 'teacher' then
    v_role := 'teacher';
    v_teacher_ver := 'pending';
  else
    v_role := 'student';
    v_teacher_ver := 'none';
  end if;

  insert into public.profiles (
    id, full_name, email, department, academic_year,
    role, account_status, teacher_verification_status, is_verified, is_suspended
  )
  values (
    new.id,
    coalesce(nullif(trim(new.raw_user_meta_data->>'full_name'), ''), split_part(new.email, '@', 1)),
    new.email,
    coalesce(trim(new.raw_user_meta_data->>'department'), ''),
    coalesce(trim(new.raw_user_meta_data->>'academic_year'), ''),
    v_role,
    'active',
    v_teacher_ver,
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
-- 4. teacher_verification_requests (private documents)
-- -----------------------------------------------------------------------------
create table if not exists public.teacher_verification_requests (
  id uuid primary key default gen_random_uuid(),
  teacher_id uuid not null references public.profiles(id) on delete cascade,
  institution_name text not null check (char_length(trim(institution_name)) >= 2),
  department text not null default '',
  employee_id_note text not null default '' check (char_length(employee_id_note) <= 120),
  document_path text, -- Private storage bucket path (teacher-verification-docs), NEVER public
  status text not null default 'pending'
    check (status in ('pending', 'verified', 'rejected', 'suspended', 'revoked')),
  admin_note text,
  reviewed_by uuid references public.profiles(id) on delete set null,
  reviewed_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_teacher_ver_teacher on public.teacher_verification_requests(teacher_id);
create index if not exists idx_teacher_ver_status on public.teacher_verification_requests(status, created_at desc);

drop trigger if exists trg_teacher_ver_updated_at on public.teacher_verification_requests;
create trigger trg_teacher_ver_updated_at
  before update on public.teacher_verification_requests
  for each row execute function public.set_updated_at();

-- -----------------------------------------------------------------------------
-- 5. user_restrictions
-- -----------------------------------------------------------------------------
create table if not exists public.user_restrictions (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  restriction_type text not null
    check (restriction_type in ('suspend', 'block', 'terminate', 'messaging_suspend', 'publishing_suspend')),
  reason text not null check (char_length(trim(reason)) >= 3),
  expires_at timestamptz,
  is_active boolean not null default true,
  created_by uuid references public.profiles(id) on delete set null,
  created_at timestamptz not null default now()
);

create index if not exists idx_user_restrictions_user on public.user_restrictions(user_id, is_active);

-- Defined after user_restrictions and platform_settings exist (PostgreSQL validates language sql eagerly)
create or replace function public.is_messaging_allowed()
returns boolean language sql stable security definer set search_path = public as $$
  select public.is_account_active()
    and coalesce((select messaging_enabled from public.platform_settings where id = 1), true)
    and not exists (
      select 1 from public.user_restrictions ur
      where ur.user_id = auth.uid()
        and ur.is_active = true
        and ur.restriction_type in ('suspend', 'block', 'terminate', 'messaging_suspend')
        and (ur.expires_at is null or ur.expires_at > now())
    );
$$;

-- -----------------------------------------------------------------------------
-- 6. admin_audit_logs (immutable append-only moderation history)
-- -----------------------------------------------------------------------------
create table if not exists public.admin_audit_logs (
  id uuid primary key default gen_random_uuid(),
  admin_id uuid not null references public.profiles(id) on delete restrict,
  action_type text not null,
  target_user_id uuid references public.profiles(id) on delete set null,
  target_content_type text,
  target_content_id uuid,
  reason text not null default '',
  metadata jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);

create index if not exists idx_audit_logs_created on public.admin_audit_logs(created_at desc);
create index if not exists idx_audit_logs_action on public.admin_audit_logs(action_type);
create index if not exists idx_audit_logs_target_user on public.admin_audit_logs(target_user_id);

-- -----------------------------------------------------------------------------
-- 7. skills
-- -----------------------------------------------------------------------------
create table if not exists public.skills (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  skill_name text not null check (char_length(trim(skill_name)) >= 1 and char_length(skill_name) <= 40),
  proficiency text not null default 'intermediate'
    check (proficiency in ('beginner', 'intermediate', 'advanced')),
  created_at timestamptz not null default now()
);

create unique index if not exists idx_skills_user_unique_lower on public.skills(user_id, lower(trim(skill_name)));
create index if not exists idx_skills_name_lower on public.skills(lower(trim(skill_name)));
create index if not exists idx_skills_user_id on public.skills(user_id);

-- -----------------------------------------------------------------------------
-- 8. events (supports teacher/admin direct publish & student proposals + admin override)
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
  registration_enabled boolean not null default true,
  status text not null default 'pending_approval'
    check (status in ('draft', 'pending_approval', 'published', 'suspended', 'cancelled', 'completed')),
  moderation_reason text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (end_time > start_time)
);

alter table public.events add column if not exists registration_enabled boolean not null default true;
alter table public.events add column if not exists moderation_reason text;

do $$
begin
  alter table public.events drop constraint if exists events_status_check;
  update public.events set status = 'published' where status = 'approved';
  update public.events set status = 'pending_approval' where status = 'pending';
  update public.events set status = 'cancelled' where status = 'rejected';
  alter table public.events add constraint events_status_check
    check (status in ('draft', 'pending_approval', 'published', 'suspended', 'cancelled', 'completed'));
exception when others then null;
end $$;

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

-- Enforce publishing rules even against direct API calls
create or replace function public.guard_event_write()
returns trigger language plpgsql security definer set search_path = public as $$
declare
  v_publishing_enabled boolean;
begin
  if auth.uid() is null or public.is_admin() then
    return new;
  end if;

  if not public.is_account_active() then
    raise exception 'Your account is restricted and cannot create or modify events.';
  end if;

  select event_publishing_enabled into v_publishing_enabled from public.platform_settings where id = 1;
  if tg_op = 'INSERT' and new.status = 'published' then
    if not coalesce(v_publishing_enabled, true) then
      raise exception 'Event publishing is currently disabled by an administrator.';
    end if;
    if not public.is_verified_teacher() then
      raise exception 'Only verified teachers and admins can publish events directly.';
    end if;
  end if;

  if tg_op = 'INSERT' and new.status not in ('draft', 'pending_approval', 'published') then
    new.status := 'pending_approval';
  end if;

  if tg_op = 'UPDATE' then
    if old.status in ('suspended', 'cancelled') and new.status is distinct from old.status then
      raise exception 'Only administrators can restore a suspended or cancelled event.';
    end if;
    if new.status = 'published' and old.status <> 'published' and not public.is_verified_teacher() then
      raise exception 'Only verified teachers and admins can publish events.';
    end if;
  end if;

  return new;
end;
$$;

drop trigger if exists trg_guard_event_write on public.events;
create trigger trg_guard_event_write
  before insert or update on public.events
  for each row execute function public.guard_event_write();

-- Notify registered participants when an event is suspended or cancelled
create or replace function public.notify_on_event_moderation()
returns trigger language plpgsql security definer set search_path = public as $$
begin
  if tg_op = 'UPDATE'
     and new.status is distinct from old.status
     and new.status in ('suspended', 'cancelled') then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    select
      er.user_id,
      'event_reminder',
      'Event ' || initcap(new.status),
      '"' || new.title || '" has been ' || new.status ||
        coalesce('. Reason: ' || nullif(trim(new.moderation_reason), ''), '.'),
      '/events'
    from public.event_registrations er
    where er.event_id = new.id and er.status = 'registered';
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_event_mod on public.events;
create trigger trg_notify_event_mod
  after update on public.events
  for each row execute function public.notify_on_event_moderation();

-- -----------------------------------------------------------------------------
-- 9. event_registrations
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

create or replace function public.validate_event_registration()
returns trigger language plpgsql security definer set search_path = public as $$
declare
  v_event record;
  v_count integer;
begin
  if new.status <> 'registered' then
    return new;
  end if;

  if not public.is_account_active() then
    raise exception 'Your account is restricted and cannot register for events.';
  end if;

  select * into v_event from public.events where id = new.event_id for share;
  if not found then
    raise exception 'Event not found.';
  end if;
  if v_event.status <> 'published' or not coalesce(v_event.registration_enabled, true) then
    raise exception 'Registrations are currently closed for this event.';
  end if;
  if v_event.registration_deadline is not null and now() > v_event.registration_deadline then
    raise exception 'The registration deadline for this event has passed.';
  end if;
  if v_event.max_participants is not null then
    select count(*) into v_count
    from public.event_registrations
    where event_id = new.event_id and status = 'registered' and user_id <> new.user_id;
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
-- 10. notices (Official vs Student Custom with DB-enforced approval workflow)
-- -----------------------------------------------------------------------------
create table if not exists public.notices (
  id uuid primary key default gen_random_uuid(),
  title text not null check (char_length(trim(title)) >= 3 and char_length(title) <= 160),
  content text not null check (char_length(trim(content)) >= 10),
  category text not null check (category in (
    'examination', 'academic', 'department', 'placement', 'holiday', 'general', 'emergency'
  )),
  notice_type text not null default 'official'
    check (notice_type in ('official', 'student_custom')),
  approval_status text not null default 'approved'
    check (approval_status in ('draft', 'pending_approval', 'approved', 'rejected', 'removed')),
  approved_by uuid references public.profiles(id) on delete set null,
  approved_at timestamptz,
  moderation_note text,
  is_pinned boolean not null default false,
  attachment_url text,
  attachment_name text,
  author_id uuid not null references public.profiles(id) on delete cascade,
  published_at timestamptz not null default now(),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

alter table public.notices add column if not exists notice_type text not null default 'official';
alter table public.notices add column if not exists approval_status text not null default 'approved';
alter table public.notices add column if not exists approved_by uuid references public.profiles(id) on delete set null;
alter table public.notices add column if not exists approved_at timestamptz;
alter table public.notices add column if not exists moderation_note text;

create index if not exists idx_notices_category on public.notices(category);
create index if not exists idx_notices_status on public.notices(approval_status, notice_type);
create index if not exists idx_notices_pinned_date on public.notices(is_pinned desc, published_at desc);
create index if not exists idx_notices_search on public.notices
  using gin (to_tsvector('english', coalesce(title, '') || ' ' || coalesce(content, '')));

drop trigger if exists trg_notices_updated_at on public.notices;
create trigger trg_notices_updated_at
  before update on public.notices
  for each row execute function public.set_updated_at();

create or replace function public.guard_notice_write()
returns trigger language plpgsql security definer set search_path = public as $$
declare
  v_settings record;
begin
  if auth.uid() is null or public.is_admin() then
    if tg_op = 'INSERT' and new.approval_status = 'approved' and new.approved_at is null then
      new.approved_at := now();
      new.approved_by := auth.uid();
    end if;
    return new;
  end if;

  if not public.is_account_active() then
    raise exception 'Your account is restricted and cannot submit or modify notices.';
  end if;

  select * into v_settings from public.platform_settings where id = 1;

  if tg_op = 'INSERT' then
    if new.notice_type = 'official' then
      if not coalesce(v_settings.official_notice_publishing_enabled, true) then
        raise exception 'Official notice publishing is temporarily disabled by an administrator.';
      end if;
      if not public.is_verified_teacher() then
        raise exception 'Only verified teachers and admins can publish official notices.';
      end if;
      new.approval_status := 'approved';
      new.approved_by := auth.uid();
      new.approved_at := now();
    else
      if not coalesce(v_settings.student_custom_notices_enabled, true) then
        raise exception 'Student custom notice submissions are currently disabled by an administrator.';
      end if;
      -- Force every student submission into draft or pending_approval (NEVER self-approved)
      if new.approval_status not in ('draft', 'pending_approval') then
        new.approval_status := 'pending_approval';
      end if;
      new.is_pinned := false;
      new.approved_by := null;
      new.approved_at := null;
    end if;
  elsif tg_op = 'UPDATE' then
    if new.notice_type = 'student_custom' and new.approval_status = 'approved' and old.approval_status <> 'approved' then
      raise exception 'Students cannot approve their own notices.';
    end if;
    if new.notice_type = 'official' and not public.is_verified_teacher() then
      raise exception 'Only verified teachers and admins can modify official notices.';
    end if;
  end if;

  return new;
end;
$$;

drop trigger if exists trg_guard_notice_write on public.notices;
create trigger trg_guard_notice_write
  before insert or update on public.notices
  for each row execute function public.guard_notice_write();

-- -----------------------------------------------------------------------------
-- 11. lost_found, projects, project_applications, notifications, connections, chats, reports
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
  contact_method text not null default 'Campus Connect Messages' check (char_length(contact_method) <= 160),
  status text not null default 'open' check (status in ('open', 'claimed', 'resolved')),
  reporter_id uuid not null references public.profiles(id) on delete cascade,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create index if not exists idx_lost_found_type_status on public.lost_found(report_type, status);
create index if not exists idx_lost_found_date on public.lost_found(item_date desc);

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

create table if not exists public.notifications (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles(id) on delete cascade,
  notification_type text not null check (notification_type in (
    'event_registration', 'project_application', 'application_status',
    'notice', 'event_reminder', 'connection_request', 'verification', 'moderation', 'system'
  )),
  title text not null,
  body text not null,
  link_url text,
  is_read boolean not null default false,
  created_at timestamptz not null default now()
);

do $$
begin
  alter table public.notifications drop constraint if exists notifications_notification_type_check;
  alter table public.notifications add constraint notifications_notification_type_check
    check (notification_type in (
      'event_registration', 'project_application', 'application_status',
      'notice', 'event_reminder', 'connection_request', 'verification', 'moderation', 'system'
    ));
exception when others then null;
end $$;

create index if not exists idx_notifications_user_unread on public.notifications(user_id, is_read, created_at desc);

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

create table if not exists public.conversations (
  id uuid primary key default gen_random_uuid(),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.conversation_members (
  id uuid primary key default gen_random_uuid(),
  conversation_id uuid not null references public.conversations(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  joined_at timestamptz not null default now(),
  unique (conversation_id, user_id)
);

create or replace function public.is_conversation_member(p_conversation_id uuid)
returns boolean language sql stable security definer set search_path = public as $$
  select exists (
    select 1 from public.conversation_members
    where conversation_id = p_conversation_id and user_id = auth.uid()
  );
$$;

create table if not exists public.messages (
  id uuid primary key default gen_random_uuid(),
  conversation_id uuid not null references public.conversations(id) on delete cascade,
  sender_id uuid not null references public.profiles(id) on delete cascade,
  content text not null check (char_length(trim(content)) >= 1 and char_length(content) <= 2000),
  created_at timestamptz not null default now()
);

create index if not exists idx_messages_conv_created on public.messages(conversation_id, created_at desc);

create or replace function public.touch_conversation_on_message()
returns trigger language plpgsql security definer set search_path = public as $$
begin
  update public.conversations set updated_at = now() where id = new.conversation_id;
  return new;
end;
$$;

drop trigger if exists trg_touch_conversation on public.messages;
create trigger trg_touch_conversation
  after insert on public.messages
  for each row execute function public.touch_conversation_on_message();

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

-- -----------------------------------------------------------------------------
-- 12. Notification triggers for events, projects & connections
-- -----------------------------------------------------------------------------
create or replace function public.notify_on_event_registration()
returns trigger language plpgsql security definer set search_path = public as $$
declare v_title text;
begin
  if new.status = 'registered' then
    select title into v_title from public.events where id = new.event_id;
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (new.user_id, 'event_registration', 'Event Registration Confirmed',
      'You are registered for "' || coalesce(v_title, 'an event') || '".', '/events');
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_event_reg on public.event_registrations;
create trigger trg_notify_event_reg
  after insert on public.event_registrations
  for each row execute function public.notify_on_event_registration();

create or replace function public.notify_on_project_application()
returns trigger language plpgsql security definer set search_path = public as $$
declare v_project record;
begin
  select id, title, owner_id into v_project from public.projects where id = new.project_id;
  if tg_op = 'INSERT' then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (v_project.owner_id, 'project_application', 'New Project Application',
      'Someone applied to join "' || coalesce(v_project.title, 'your project') || '".', '/community?tab=projects');
  elsif tg_op = 'UPDATE' and new.status is distinct from old.status and new.status in ('accepted', 'rejected') then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (new.applicant_id, 'application_status', 'Application ' || initcap(new.status),
      'Your application for "' || coalesce(v_project.title, 'a project') || '" was ' || new.status || '.', '/community?tab=projects');
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_proj_app on public.project_applications;
create trigger trg_notify_proj_app
  after insert or update on public.project_applications
  for each row execute function public.notify_on_project_application();

create or replace function public.notify_on_connection_request()
returns trigger language plpgsql security definer set search_path = public as $$
declare v_sender_name text;
begin
  select full_name into v_sender_name from public.profiles where id = new.sender_id;
  if tg_op = 'INSERT' then
    insert into public.notifications (user_id, notification_type, title, body, link_url)
    values (new.receiver_id, 'connection_request', 'New Connection Request',
      coalesce(v_sender_name, 'A student') || ' sent you a connection request.', '/messages?tab=connections');
  end if;
  return new;
end;
$$;

drop trigger if exists trg_notify_conn_req on public.connection_requests;
create trigger trg_notify_conn_req
  after insert on public.connection_requests
  for each row execute function public.notify_on_connection_request();

-- -----------------------------------------------------------------------------
-- 13. Trusted Conversation & Admin Audit RPCs (SECURITY DEFINER)
-- -----------------------------------------------------------------------------
create or replace function public.get_or_create_conversation(p_other_user_id uuid)
returns uuid language plpgsql security definer set search_path = public as $$
declare
  v_me uuid := auth.uid();
  v_conv_id uuid;
  v_connected boolean;
begin
  if v_me is null then raise exception 'Authentication required.'; end if;
  if not public.is_messaging_allowed() then
    raise exception 'Messaging is currently restricted for your account or platform-wide.';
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

-- Admin RPC: Verify / Reject / Suspend / Revoke a teacher
create or replace function public.admin_set_teacher_verification(
  p_request_id uuid,
  p_teacher_id uuid,
  p_status text,
  p_reason text default ''
)
returns void language plpgsql security definer set search_path = public as $$
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  if p_status not in ('pending', 'verified', 'rejected', 'suspended', 'revoked') then
    raise exception 'Invalid teacher verification status.';
  end if;

  update public.profiles
  set teacher_verification_status = p_status,
      is_verified = (p_status = 'verified')
  where id = p_teacher_id;

  if p_request_id is not null then
    update public.teacher_verification_requests
    set status = p_status,
        admin_note = nullif(trim(p_reason), ''),
        reviewed_by = auth.uid(),
        reviewed_at = now()
    where id = p_request_id;
  end if;

  insert into public.admin_audit_logs (admin_id, action_type, target_user_id, target_content_type, target_content_id, reason)
  values (auth.uid(), 'teacher_verification_' || p_status, p_teacher_id, 'teacher_verification_request', p_request_id, coalesce(p_reason, ''));

  insert into public.notifications (user_id, notification_type, title, body, link_url)
  values (
    p_teacher_id,
    'verification',
    'Teacher Verification: ' || initcap(p_status),
    'Your teacher verification status is now "' || p_status || '"' ||
      coalesce('. Note: ' || nullif(trim(p_reason), ''), '.'),
    '/teacher'
  );
end;
$$;

-- Admin RPC: Suspend / Block / Terminate / Reactivate account (students or teachers)
create or replace function public.admin_set_account_status(
  p_user_id uuid,
  p_status text,
  p_reason text,
  p_expires_at timestamptz default null
)
returns void language plpgsql security definer set search_path = public as $$
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  if p_status not in ('active', 'suspended', 'blocked', 'terminated') then
    raise exception 'Invalid account status.';
  end if;
  if p_user_id = auth.uid() and p_status <> 'active' then
    raise exception 'Admins cannot suspend or terminate their own active account.';
  end if;

  update public.profiles
  set account_status = p_status,
      is_suspended = (p_status <> 'active')
  where id = p_user_id;

  if p_status = 'active' then
    update public.user_restrictions
    set is_active = false
    where user_id = p_user_id and restriction_type in ('suspend', 'block', 'terminate');
  else
    insert into public.user_restrictions (user_id, restriction_type, reason, expires_at, created_by)
    values (
      p_user_id,
      case p_status when 'suspended' then 'suspend' when 'blocked' then 'block' else 'terminate' end,
      coalesce(nullif(trim(p_reason), ''), 'Account action by administrator'),
      p_expires_at,
      auth.uid()
    );
  end if;

  insert into public.admin_audit_logs (admin_id, action_type, target_user_id, reason, metadata)
  values (auth.uid(), 'account_' || p_status, p_user_id, coalesce(p_reason, ''),
    jsonb_build_object('expires_at', p_expires_at));

  insert into public.notifications (user_id, notification_type, title, body, link_url)
  values (
    p_user_id,
    'moderation',
    'Account Status Updated: ' || initcap(p_status),
    'Your account status is now "' || p_status || '"' ||
      coalesce('. Reason: ' || nullif(trim(p_reason), ''), '.'),
    '/profile'
  );
end;
$$;

-- Admin RPC: Suspend/restore a user's messaging privilege
create or replace function public.admin_set_messaging_restriction(
  p_user_id uuid,
  p_suspend boolean,
  p_reason text,
  p_expires_at timestamptz default null
)
returns void language plpgsql security definer set search_path = public as $$
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  if p_suspend then
    insert into public.user_restrictions (user_id, restriction_type, reason, expires_at, created_by)
    values (p_user_id, 'messaging_suspend', coalesce(nullif(trim(p_reason), ''), 'Messaging restricted'), p_expires_at, auth.uid());
  else
    update public.user_restrictions
    set is_active = false
    where user_id = p_user_id and restriction_type = 'messaging_suspend';
  end if;

  insert into public.admin_audit_logs (admin_id, action_type, target_user_id, reason)
  values (auth.uid(), case when p_suspend then 'messaging_suspend' else 'messaging_restore' end, p_user_id, coalesce(p_reason, ''));
end;
$$;

-- Admin RPC: Approve / Reject / Remove a notice + notify creator + audit log
create or replace function public.admin_review_notice(
  p_notice_id uuid,
  p_status text,
  p_reason text default ''
)
returns void language plpgsql security definer set search_path = public as $$
declare v_notice record;
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  if p_status not in ('approved', 'rejected', 'removed', 'pending_approval') then
    raise exception 'Invalid notice status.';
  end if;

  select * into v_notice from public.notices where id = p_notice_id;
  if not found then raise exception 'Notice not found.'; end if;

  update public.notices
  set approval_status = p_status,
      approved_by = case when p_status = 'approved' then auth.uid() else approved_by end,
      approved_at = case when p_status = 'approved' then now() else approved_at end,
      moderation_note = nullif(trim(p_reason), ''),
      is_pinned = case when p_status in ('rejected', 'removed') then false else is_pinned end
  where id = p_notice_id;

  insert into public.admin_audit_logs (admin_id, action_type, target_user_id, target_content_type, target_content_id, reason)
  values (auth.uid(), 'notice_' || p_status, v_notice.author_id, 'notice', p_notice_id, coalesce(p_reason, ''));

  insert into public.notifications (user_id, notification_type, title, body, link_url)
  values (
    v_notice.author_id,
    'notice',
    'Notice ' || initcap(replace(p_status, '_', ' ')),
    'Your notice "' || v_notice.title || '" was marked ' || replace(p_status, '_', ' ') ||
      coalesce('. Note: ' || nullif(trim(p_reason), ''), '.'),
    '/notices'
  );
end;
$$;

-- Admin RPC: Override event status / registration_enabled + notify + audit
create or replace function public.admin_moderate_event(
  p_event_id uuid,
  p_status text,
  p_registration_enabled boolean,
  p_reason text default ''
)
returns void language plpgsql security definer set search_path = public as $$
declare v_event record;
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  if p_status not in ('draft', 'pending_approval', 'published', 'suspended', 'cancelled', 'completed') then
    raise exception 'Invalid event status.';
  end if;

  select * into v_event from public.events where id = p_event_id;
  if not found then raise exception 'Event not found.'; end if;

  update public.events
  set status = p_status,
      registration_enabled = case when p_status in ('suspended', 'cancelled') then false else p_registration_enabled end,
      moderation_reason = nullif(trim(p_reason), '')
  where id = p_event_id;

  insert into public.admin_audit_logs (admin_id, action_type, target_user_id, target_content_type, target_content_id, reason)
  values (auth.uid(), 'event_' || p_status, v_event.organizer_id, 'event', p_event_id, coalesce(p_reason, ''));
end;
$$;

-- Admin RPC: Update platform-wide switches + audit
create or replace function public.admin_update_platform_settings(
  p_student_notices boolean,
  p_official_notices boolean,
  p_events boolean,
  p_messaging boolean,
  p_reason text default ''
)
returns void language plpgsql security definer set search_path = public as $$
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;

  update public.platform_settings
  set student_custom_notices_enabled = p_student_notices,
      official_notice_publishing_enabled = p_official_notices,
      event_publishing_enabled = p_events,
      messaging_enabled = p_messaging,
      updated_by = auth.uid(),
      updated_at = now()
  where id = 1;

  insert into public.admin_audit_logs (admin_id, action_type, target_content_type, reason, metadata)
  values (
    auth.uid(),
    'platform_settings_update',
    'platform_settings',
    coalesce(p_reason, 'Updated platform controls'),
    jsonb_build_object(
      'student_custom_notices_enabled', p_student_notices,
      'official_notice_publishing_enabled', p_official_notices,
      'event_publishing_enabled', p_events,
      'messaging_enabled', p_messaging
    )
  );
end;
$$;

-- Audited RPC: Admins can inspect ONLY a single specifically reported message (no blanket access)
create or replace function public.admin_review_reported_message(
  p_report_id uuid,
  p_reason text
)
returns table (
  message_id uuid,
  conversation_id uuid,
  sender_id uuid,
  content text,
  created_at timestamptz
) language plpgsql security definer set search_path = public as $$
declare v_report record;
begin
  if not public.is_admin() then raise exception 'Admin authorization required.'; end if;
  select * into v_report from public.reports where id = p_report_id;
  if not found or v_report.target_type <> 'message' then
    raise exception 'Report does not reference a private message.';
  end if;

  insert into public.admin_audit_logs (admin_id, action_type, target_content_type, target_content_id, reason)
  values (auth.uid(), 'review_reported_message', 'message', v_report.target_id,
    coalesce(nullif(trim(p_reason), ''), 'Moderation review for report ' || p_report_id::text));

  return query
    select m.id, m.conversation_id, m.sender_id, m.content, m.created_at
    from public.messages m
    where m.id = v_report.target_id;
end;
$$;

-- -----------------------------------------------------------------------------
-- 14. Storage buckets (teacher-verification-docs is STRICTLY PRIVATE)
-- -----------------------------------------------------------------------------
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values
  ('avatars', 'avatars', true, 2097152, array['image/jpeg', 'image/png', 'image/webp']),
  ('event-banners', 'event-banners', true, 5242880, array['image/jpeg', 'image/png', 'image/webp']),
  ('lost-found-images', 'lost-found-images', true, 4194304, array['image/jpeg', 'image/png', 'image/webp']),
  ('notice-attachments', 'notice-attachments', true, 10485760, array['application/pdf']),
  ('teacher-verification-docs', 'teacher-verification-docs', false, 10485760, array['application/pdf', 'image/jpeg', 'image/png'])
on conflict (id) do update set
  public = excluded.public,
  file_size_limit = excluded.file_size_limit,
  allowed_mime_types = excluded.allowed_mime_types;
