-- =============================================================================
-- Campus Connect - Complete RBAC Row Level Security (RLS) & Storage Policies
-- Run this file AFTER supabase/schema.sql in the Supabase SQL Editor.
-- =============================================================================

alter table public.profiles enable row level security;
alter table public.platform_settings enable row level security;
alter table public.teacher_verification_requests enable row level security;
alter table public.user_restrictions enable row level security;
alter table public.admin_audit_logs enable row level security;
alter table public.skills enable row level security;
alter table public.events enable row level security;
alter table public.event_registrations enable row level security;
alter table public.notices enable row level security;
alter table public.lost_found enable row level security;
alter table public.projects enable row level security;
alter table public.project_applications enable row level security;
alter table public.notifications enable row level security;
alter table public.connection_requests enable row level security;
alter table public.conversations enable row level security;
alter table public.conversation_members enable row level security;
alter table public.messages enable row level security;
alter table public.reports enable row level security;

-- -----------------------------------------------------------------------------
-- 1. profiles
-- -----------------------------------------------------------------------------
drop policy if exists "Authenticated users can view active profiles" on public.profiles;
create policy "Authenticated users can view active profiles"
  on public.profiles for select to authenticated
  using (account_status = 'active' or id = auth.uid() or public.is_admin());

drop policy if exists "Users can insert own student profile" on public.profiles;
drop policy if exists "Users can insert own safe profile" on public.profiles;
create policy "Users can insert own safe profile"
  on public.profiles for insert to authenticated
  with check (
    id = auth.uid()
    and role in ('student', 'teacher')
    and account_status = 'active'
    and teacher_verification_status in ('none', 'pending')
    and is_verified = false
    and is_suspended = false
  );

drop policy if exists "Users can update own profile" on public.profiles;
create policy "Users can update own profile"
  on public.profiles for update to authenticated
  using (id = auth.uid() and account_status = 'active')
  with check (id = auth.uid());

drop policy if exists "Admins can update any profile" on public.profiles;
create policy "Admins can update any profile"
  on public.profiles for update to authenticated
  using (public.is_admin()) with check (public.is_admin());

-- -----------------------------------------------------------------------------
-- 2. platform_settings
-- -----------------------------------------------------------------------------
drop policy if exists "Anyone can read platform settings" on public.platform_settings;
create policy "Anyone can read platform settings"
  on public.platform_settings for select to anon, authenticated
  using (true);

drop policy if exists "Only admins update platform settings" on public.platform_settings;
create policy "Only admins update platform settings"
  on public.platform_settings for update to authenticated
  using (public.is_admin()) with check (public.is_admin());

-- -----------------------------------------------------------------------------
-- 3. teacher_verification_requests (private to teacher and admins)
-- -----------------------------------------------------------------------------
drop policy if exists "Teachers view own verification requests; admins view all" on public.teacher_verification_requests;
create policy "Teachers view own verification requests; admins view all"
  on public.teacher_verification_requests for select to authenticated
  using (teacher_id = auth.uid() or public.is_admin());

drop policy if exists "Teachers submit own pending verification request" on public.teacher_verification_requests;
create policy "Teachers submit own pending verification request"
  on public.teacher_verification_requests for insert to authenticated
  with check (
    teacher_id = auth.uid()
    and status = 'pending'
    and public.is_account_active()
    and exists (
      select 1 from public.profiles p
      where p.id = auth.uid() and p.role in ('teacher', 'faculty')
    )
  );

drop policy if exists "Only admins update teacher verification requests" on public.teacher_verification_requests;
create policy "Only admins update teacher verification requests"
  on public.teacher_verification_requests for update to authenticated
  using (public.is_admin()) with check (public.is_admin());

-- -----------------------------------------------------------------------------
-- 4. user_restrictions & 5. admin_audit_logs
-- -----------------------------------------------------------------------------
drop policy if exists "Users read own restrictions; admins read all" on public.user_restrictions;
create policy "Users read own restrictions; admins read all"
  on public.user_restrictions for select to authenticated
  using (user_id = auth.uid() or public.is_admin());

drop policy if exists "Only admins manage user restrictions" on public.user_restrictions;
create policy "Only admins manage user restrictions"
  on public.user_restrictions for all to authenticated
  using (public.is_admin()) with check (public.is_admin());

drop policy if exists "Only admins read audit logs" on public.admin_audit_logs;
create policy "Only admins read audit logs"
  on public.admin_audit_logs for select to authenticated
  using (public.is_admin());

drop policy if exists "Only admins insert audit logs" on public.admin_audit_logs;
create policy "Only admins insert audit logs"
  on public.admin_audit_logs for insert to authenticated
  with check (public.is_admin() and admin_id = auth.uid());

-- -----------------------------------------------------------------------------
-- 6. skills
-- -----------------------------------------------------------------------------
drop policy if exists "Authenticated users can view skills" on public.skills;
create policy "Authenticated users can view skills"
  on public.skills for select to authenticated using (true);

drop policy if exists "Users can add own skills" on public.skills;
create policy "Users can add own skills"
  on public.skills for insert to authenticated
  with check (user_id = auth.uid() and public.is_account_active());

drop policy if exists "Users can update own skills" on public.skills;
create policy "Users can update own skills"
  on public.skills for update to authenticated
  using (user_id = auth.uid() and public.is_account_active())
  with check (user_id = auth.uid());

drop policy if exists "Users can delete own skills" on public.skills;
create policy "Users can delete own skills"
  on public.skills for delete to authenticated
  using (user_id = auth.uid() or public.is_admin());

-- -----------------------------------------------------------------------------
-- 7. events
-- -----------------------------------------------------------------------------
drop policy if exists "Public can view approved events" on public.events;
drop policy if exists "Public can view published events" on public.events;
create policy "Public can view published events"
  on public.events for select to anon, authenticated
  using (status in ('published', 'completed'));

drop policy if exists "Organizers and admins view own or all events" on public.events;
create policy "Organizers and admins view own or all events"
  on public.events for select to authenticated
  using (organizer_id = auth.uid() or public.is_admin());

drop policy if exists "Authorized organizers can create events" on public.events;
drop policy if exists "Active users submit proposals; verified teachers/admins publish" on public.events;
create policy "Active users submit proposals; verified teachers/admins publish"
  on public.events for insert to authenticated
  with check (
    organizer_id = auth.uid()
    and public.is_account_active()
    and (
      public.is_admin()
      or (public.is_verified_teacher() and status in ('draft', 'pending_approval', 'published'))
      or status in ('draft', 'pending_approval')
    )
  );

drop policy if exists "Organizers update own events; admins update any" on public.events;
create policy "Organizers update own events; admins update any"
  on public.events for update to authenticated
  using (public.is_admin() or (organizer_id = auth.uid() and public.is_account_active()))
  with check (public.is_admin() or organizer_id = auth.uid());

drop policy if exists "Organizers delete own pending events; admins delete any" on public.events;
create policy "Organizers delete own pending events; admins delete any"
  on public.events for delete to authenticated
  using (public.is_admin() or (organizer_id = auth.uid() and status in ('draft', 'pending_approval')));

-- -----------------------------------------------------------------------------
-- 8. event_registrations
-- -----------------------------------------------------------------------------
drop policy if exists "Users view own registrations; organizers/admins view event regs" on public.event_registrations;
create policy "Users view own registrations; organizers/admins view event regs"
  on public.event_registrations for select to authenticated
  using (
    user_id = auth.uid()
    or public.is_admin()
    or exists (select 1 from public.events e where e.id = event_id and e.organizer_id = auth.uid())
  );

drop policy if exists "Users can register themselves for events" on public.event_registrations;
create policy "Users can register themselves for events"
  on public.event_registrations for insert to authenticated
  with check (user_id = auth.uid() and public.is_account_active());

drop policy if exists "Users can update own registrations" on public.event_registrations;
create policy "Users can update own registrations"
  on public.event_registrations for update to authenticated
  using (user_id = auth.uid() and public.is_account_active())
  with check (user_id = auth.uid());

drop policy if exists "Users or admins can delete registrations" on public.event_registrations;
create policy "Users or admins can delete registrations"
  on public.event_registrations for delete to authenticated
  using (user_id = auth.uid() or public.is_admin());

-- -----------------------------------------------------------------------------
-- 9. notices (pending/rejected/removed student notices stay private!)
-- -----------------------------------------------------------------------------
drop policy if exists "Everyone can read official notices" on public.notices;
drop policy if exists "Public reads approved notices" on public.notices;
create policy "Public reads approved notices"
  on public.notices for select to anon, authenticated
  using (approval_status = 'approved');

drop policy if exists "Creators and admins read all own/pending notices" on public.notices;
create policy "Creators and admins read all own/pending notices"
  on public.notices for select to authenticated
  using (author_id = auth.uid() or public.is_admin());

drop policy if exists "Only faculty and admins can publish notices" on public.notices;
drop policy if exists "Authorized notice creation" on public.notices;
create policy "Authorized notice creation"
  on public.notices for insert to authenticated
  with check (
    author_id = auth.uid()
    and public.is_account_active()
    and (
      public.is_admin()
      or (notice_type = 'official' and public.is_verified_teacher())
      or (notice_type = 'student_custom' and approval_status in ('draft', 'pending_approval') and is_pinned = false)
    )
  );

drop policy if exists "Authors and admins can update notices" on public.notices;
create policy "Authors and admins can update notices"
  on public.notices for update to authenticated
  using (
    public.is_admin()
    or (author_id = auth.uid() and public.is_account_active() and approval_status in ('draft', 'pending_approval', 'rejected'))
    or (author_id = auth.uid() and notice_type = 'official' and public.is_verified_teacher())
  )
  with check (
    public.is_admin()
    or (author_id = auth.uid() and (
      (notice_type = 'official' and public.is_verified_teacher())
      or (notice_type = 'student_custom' and approval_status in ('draft', 'pending_approval'))
    ))
  );

drop policy if exists "Authors and admins can delete notices" on public.notices;
create policy "Authors and admins can delete notices"
  on public.notices for delete to authenticated
  using (public.is_admin() or (author_id = auth.uid() and public.is_account_active()));

-- -----------------------------------------------------------------------------
-- 10. lost_found
-- -----------------------------------------------------------------------------
drop policy if exists "Authenticated users can browse lost and found" on public.lost_found;
create policy "Authenticated users can browse lost and found"
  on public.lost_found for select to authenticated
  using (public.is_account_active() or public.is_admin());

drop policy if exists "Authenticated users can report lost or found items" on public.lost_found;
create policy "Authenticated users can report lost or found items"
  on public.lost_found for insert to authenticated
  with check (reporter_id = auth.uid() and public.is_account_active());

drop policy if exists "Reporters and admins can update lost and found reports" on public.lost_found;
create policy "Reporters and admins can update lost and found reports"
  on public.lost_found for update to authenticated
  using (public.is_admin() or (reporter_id = auth.uid() and public.is_account_active()))
  with check (public.is_admin() or reporter_id = auth.uid());

drop policy if exists "Reporters and admins can delete lost and found reports" on public.lost_found;
create policy "Reporters and admins can delete lost and found reports"
  on public.lost_found for delete to authenticated
  using (public.is_admin() or (reporter_id = auth.uid() and public.is_account_active()));

-- -----------------------------------------------------------------------------
-- 11. projects & 12. project_applications
-- -----------------------------------------------------------------------------
drop policy if exists "Authenticated users can browse projects" on public.projects;
create policy "Authenticated users can browse projects"
  on public.projects for select to authenticated
  using (public.is_account_active() or public.is_admin());

drop policy if exists "Authenticated users can create projects" on public.projects;
create policy "Authenticated users can create projects"
  on public.projects for insert to authenticated
  with check (owner_id = auth.uid() and public.is_account_active());

drop policy if exists "Project owners and admins can update projects" on public.projects;
create policy "Project owners and admins can update projects"
  on public.projects for update to authenticated
  using (public.is_admin() or (owner_id = auth.uid() and public.is_account_active()))
  with check (public.is_admin() or owner_id = auth.uid());

drop policy if exists "Project owners and admins can delete projects" on public.projects;
create policy "Project owners and admins can delete projects"
  on public.projects for delete to authenticated
  using (public.is_admin() or (owner_id = auth.uid() and public.is_account_active()));

drop policy if exists "Applicants, project owners, and admins view applications" on public.project_applications;
create policy "Applicants, project owners, and admins view applications"
  on public.project_applications for select to authenticated
  using (
    applicant_id = auth.uid()
    or public.is_admin()
    or exists (select 1 from public.projects p where p.id = project_id and p.owner_id = auth.uid())
  );

drop policy if exists "Students can apply to open projects (not their own)" on public.project_applications;
create policy "Students can apply to open projects (not their own)"
  on public.project_applications for insert to authenticated
  with check (
    applicant_id = auth.uid()
    and status = 'pending'
    and public.is_account_active()
    and exists (
      select 1 from public.projects p
      where p.id = project_id and p.status = 'open' and p.owner_id <> auth.uid()
    )
  );

drop policy if exists "Applicants can withdraw own pending application" on public.project_applications;
create policy "Applicants can withdraw own pending application"
  on public.project_applications for update to authenticated
  using (applicant_id = auth.uid() and status = 'pending' and public.is_account_active())
  with check (applicant_id = auth.uid() and status = 'withdrawn');

drop policy if exists "Project owners and admins can review applications" on public.project_applications;
create policy "Project owners and admins can review applications"
  on public.project_applications for update to authenticated
  using (
    public.is_admin()
    or exists (select 1 from public.projects p where p.id = project_id and p.owner_id = auth.uid())
  )
  with check (status in ('pending', 'accepted', 'rejected'));

-- -----------------------------------------------------------------------------
-- 13. notifications
-- -----------------------------------------------------------------------------
drop policy if exists "Users read own notifications" on public.notifications;
create policy "Users read own notifications"
  on public.notifications for select to authenticated
  using (user_id = auth.uid());

drop policy if exists "Users mark own notifications read" on public.notifications;
create policy "Users mark own notifications read"
  on public.notifications for update to authenticated
  using (user_id = auth.uid()) with check (user_id = auth.uid());

drop policy if exists "Admins can create system notifications" on public.notifications;
create policy "Admins can create system notifications"
  on public.notifications for insert to authenticated
  with check (public.is_admin());

-- -----------------------------------------------------------------------------
-- 14. connection_requests, conversations, conversation_members, messages
-- (Admins do NOT have blanket SELECT on private messages; use audited RPC!)
-- -----------------------------------------------------------------------------
drop policy if exists "Users view own connection requests" on public.connection_requests;
create policy "Users view own connection requests"
  on public.connection_requests for select to authenticated
  using (sender_id = auth.uid() or receiver_id = auth.uid());

drop policy if exists "Users send connection requests" on public.connection_requests;
create policy "Users send connection requests"
  on public.connection_requests for insert to authenticated
  with check (
    sender_id = auth.uid()
    and receiver_id <> auth.uid()
    and status = 'pending'
    and public.is_messaging_allowed()
  );

drop policy if exists "Receivers respond to connection requests" on public.connection_requests;
create policy "Receivers respond to connection requests"
  on public.connection_requests for update to authenticated
  using (receiver_id = auth.uid() and public.is_account_active())
  with check (receiver_id = auth.uid() and status in ('accepted', 'rejected'));

drop policy if exists "Senders can cancel pending requests" on public.connection_requests;
create policy "Senders can cancel pending requests"
  on public.connection_requests for delete to authenticated
  using (sender_id = auth.uid() and status = 'pending');

drop policy if exists "Members read own conversations" on public.conversations;
create policy "Members read own conversations"
  on public.conversations for select to authenticated
  using (public.is_conversation_member(id) and public.is_account_active());

drop policy if exists "Members read conversation membership" on public.conversation_members;
create policy "Members read conversation membership"
  on public.conversation_members for select to authenticated
  using (public.is_conversation_member(conversation_id) and public.is_account_active());

drop policy if exists "Members read conversation messages" on public.messages;
create policy "Members read conversation messages"
  on public.messages for select to authenticated
  using (public.is_conversation_member(conversation_id) and public.is_account_active());

drop policy if exists "Members send messages as themselves" on public.messages;
create policy "Members send messages as themselves"
  on public.messages for insert to authenticated
  with check (
    sender_id = auth.uid()
    and public.is_conversation_member(conversation_id)
    and public.is_messaging_allowed()
  );

-- -----------------------------------------------------------------------------
-- 15. reports
-- -----------------------------------------------------------------------------
drop policy if exists "Authenticated users submit reports" on public.reports;
create policy "Authenticated users submit reports"
  on public.reports for insert to authenticated
  with check (reporter_id = auth.uid() and status = 'pending' and public.is_account_active());

drop policy if exists "Reporters view own reports; admins view all" on public.reports;
create policy "Reporters view own reports; admins view all"
  on public.reports for select to authenticated
  using (reporter_id = auth.uid() or public.is_admin());

drop policy if exists "Only admins update moderation reports" on public.reports;
create policy "Only admins update moderation reports"
  on public.reports for update to authenticated
  using (public.is_admin()) with check (public.is_admin());

drop policy if exists "Only admins delete moderation reports" on public.reports;
create policy "Only admins delete moderation reports"
  on public.reports for delete to authenticated
  using (public.is_admin());

-- -----------------------------------------------------------------------------
-- Storage Policies (teacher-verification-docs is STRICTLY PRIVATE!)
-- -----------------------------------------------------------------------------
drop policy if exists "Public read campus storage buckets" on storage.objects;
create policy "Public read campus storage buckets"
  on storage.objects for select to anon, authenticated
  using (bucket_id in ('avatars', 'event-banners', 'lost-found-images', 'notice-attachments'));

drop policy if exists "Users upload own avatar" on storage.objects;
create policy "Users upload own avatar"
  on storage.objects for insert to authenticated
  with check (bucket_id = 'avatars' and (storage.foldername(name))[1] = auth.uid()::text and public.is_account_active());

drop policy if exists "Users update own avatar" on storage.objects;
create policy "Users update own avatar"
  on storage.objects for update to authenticated
  using (bucket_id = 'avatars' and (storage.foldername(name))[1] = auth.uid()::text)
  with check (bucket_id = 'avatars' and (storage.foldername(name))[1] = auth.uid()::text);

drop policy if exists "Users delete own avatar" on storage.objects;
create policy "Users delete own avatar"
  on storage.objects for delete to authenticated
  using (bucket_id = 'avatars' and (storage.foldername(name))[1] = auth.uid()::text);

drop policy if exists "Organizers upload event banners" on storage.objects;
create policy "Organizers upload event banners"
  on storage.objects for insert to authenticated
  with check (bucket_id = 'event-banners' and (storage.foldername(name))[1] = auth.uid()::text and public.is_account_active());

drop policy if exists "Organizers or admins delete event banners" on storage.objects;
create policy "Organizers or admins delete event banners"
  on storage.objects for delete to authenticated
  using (bucket_id = 'event-banners' and ((storage.foldername(name))[1] = auth.uid()::text or public.is_admin()));

drop policy if exists "Users upload lost and found images" on storage.objects;
create policy "Users upload lost and found images"
  on storage.objects for insert to authenticated
  with check (bucket_id = 'lost-found-images' and (storage.foldername(name))[1] = auth.uid()::text and public.is_account_active());

drop policy if exists "Owners or admins delete lost and found images" on storage.objects;
create policy "Owners or admins delete lost and found images"
  on storage.objects for delete to authenticated
  using (bucket_id = 'lost-found-images' and ((storage.foldername(name))[1] = auth.uid()::text or public.is_admin()));

drop policy if exists "Notice publishers upload PDF attachments" on storage.objects;
create policy "Notice publishers upload PDF attachments"
  on storage.objects for insert to authenticated
  with check (bucket_id = 'notice-attachments' and (storage.foldername(name))[1] = auth.uid()::text and public.is_account_active());

drop policy if exists "Notice publishers or admins delete attachments" on storage.objects;
create policy "Notice publishers or admins delete attachments"
  on storage.objects for delete to authenticated
  using (bucket_id = 'notice-attachments' and (public.is_admin() or (storage.foldername(name))[1] = auth.uid()::text));

-- Private teacher verification documents: ONLY owner teacher and admins can read!
drop policy if exists "Teachers upload own verification doc" on storage.objects;
create policy "Teachers upload own verification doc"
  on storage.objects for insert to authenticated
  with check (
    bucket_id = 'teacher-verification-docs'
    and (storage.foldername(name))[1] = auth.uid()::text
    and public.is_account_active()
  );

drop policy if exists "Teachers and admins view private verification docs" on storage.objects;
create policy "Teachers and admins view private verification docs"
  on storage.objects for select to authenticated
  using (
    bucket_id = 'teacher-verification-docs'
    and ((storage.foldername(name))[1] = auth.uid()::text or public.is_admin())
  );
