// Minimal JS interoperability layer between Rust/Leptos (WASM) and @supabase/supabase-js.
// Keeps all UI, validation, and application logic in Rust; DB enforces all RBAC permissions.
(function () {
  const cfg = window.__CAMPUS_CONNECT_CONFIG__ || {};
  let client = null;

  const PROFILE_COLS =
    "id, full_name, email, department, academic_year, bio, avatar_url, interests, collaboration_available, role, account_status, teacher_verification_status, is_verified, is_suspended, created_at";
  const EVENT_COLS =
    "id, title, description, category, event_date, start_time, end_time, venue, organizer_id, organizer_name, banner_url, registration_deadline, max_participants, registration_enabled, status, moderation_reason, created_at";
  const NOTICE_COLS =
    "id, title, content, category, notice_type, approval_status, moderation_note, is_pinned, attachment_url, attachment_name, author_id, published_at, author:profiles!author_id(full_name, role, teacher_verification_status, is_verified)";

  function ensureClient() {
    if (client) return client;
    if (!window.supabase || !window.supabase.createClient) {
      throw new Error("Supabase JS SDK failed to load.");
    }
    if (!cfg.supabaseUrl || !cfg.supabasePublishableKey) {
      throw new Error(
        "Supabase is not configured. Add SUPABASE_URL and SUPABASE_PUBLISHABLE_KEY to .env and rebuild."
      );
    }
    client = window.supabase.createClient(cfg.supabaseUrl, cfg.supabasePublishableKey, {
      auth: {
        persistSession: true,
        autoRefreshToken: true,
        detectSessionInUrl: true,
      },
    });
    return client;
  }

  function ok(data) {
    return JSON.stringify({ ok: true, data: data ?? null });
  }

  function fail(err) {
    const message =
      err && typeof err === "object" && err.message
        ? String(err.message)
        : String(err || "Unknown error");
    return JSON.stringify({ ok: false, error: message });
  }

  async function fetchProfileForUser(sb, user) {
    if (!user) return null;
    const { data, error } = await sb.from("profiles").select(PROFILE_COLS).eq("id", user.id).maybeSingle();
    if (error) throw error;
    return data;
  }

  window.CampusSupabase = {
    isConfigured() {
      return Boolean(cfg.supabaseUrl && cfg.supabasePublishableKey);
    },

    async getCurrentSession() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.auth.getSession();
        if (error) return fail(error);
        const session = data?.session || null;
        if (!session) return ok(null);

        const user = session.user;
        let profile = null;
        let profileWarning = null;
        try {
          profile = await fetchProfileForUser(sb, user);
        } catch (profileErr) {
          profileWarning = profileErr.message || String(profileErr);
        }
        return ok({
          user_id: user.id,
          email: user.email || "",
          email_confirmed: Boolean(user.email_confirmed_at),
          profile,
          profile_warning: profileWarning,
        });
      } catch (e) {
        return fail(e);
      }
    },

    // Reads Supabase auth callback hash messages (e.g. otp_expired or email confirmed)
    // and cleans the URL fragment so the user gets a clear message instead of a silent failure.
    consumeAuthHashNotice() {
      try {
        const rawHash = window.location.hash || "";
        if (!rawHash || rawHash.length < 2) return ok(null);
        const params = new URLSearchParams(rawHash.slice(1));
        const errCode = params.get("error_code");
        const errDesc = params.get("error_description");
        const err = params.get("error");
        const authType = params.get("type");

        if (err || errCode || errDesc) {
          const cleanUrl = window.location.pathname + window.location.search;
          window.history.replaceState({}, document.title, cleanUrl);
          const friendly =
            errCode === "otp_expired"
              ? "This verification link is invalid or has expired. Request a new link from Sign In → Resend verification email."
              : (errDesc ? errDesc.replace(/\+/g, " ") : "Email verification failed. Please request a new link.");
          return ok({ kind: "error", message: friendly });
        }

        if (authType === "signup") {
          const cleanUrl = window.location.pathname + window.location.search;
          window.history.replaceState({}, document.title, cleanUrl);
          return ok({ kind: "success", message: "Your email has been verified! Welcome to Campus Connect." });
        }

        return ok(null);
      } catch (_) {
        return ok(null);
      }
    },

    // Only allows requesting 'student' or 'teacher' (DB trigger rejects/downgrades anything else).
    async signUp(fullName, email, password, department, academicYear, requestedRole) {
      try {
        const sb = ensureClient();
        const safeRole = requestedRole === "teacher" ? "teacher" : "student";
        const redirectBase = `${window.location.origin}${cfg.basePath || ""}/`;
        const { data, error } = await sb.auth.signUp({
          email,
          password,
          options: {
            emailRedirectTo: redirectBase,
            data: {
              full_name: fullName,
              department,
              academic_year: academicYear,
              role: safeRole,
            },
          },
        });
        if (error) return fail(error);

        const user = data?.user || null;
        const session = data?.session || null;
        let profile = null;
        if (session && user) {
          try {
            profile = await fetchProfileForUser(sb, user);
          } catch (_) {}
        }
        return ok({
          has_session: Boolean(session),
          needs_email_verification: Boolean(user && !session),
          user_id: user?.id || null,
          email: user?.email || email,
          email_confirmed: Boolean(user?.email_confirmed_at),
          profile,
        });
      } catch (e) {
        return fail(e);
      }
    },

    async signIn(email, password) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.auth.signInWithPassword({ email, password });
        if (error) return fail(error);

        const user = data?.user;
        let profile = null;
        let profileWarning = null;
        try {
          profile = await fetchProfileForUser(sb, user);
        } catch (profileErr) {
          profileWarning = profileErr.message || String(profileErr);
        }

        // Terminated accounts cannot stay logged in; suspended/blocked see status screen.
        if (profile && profile.account_status === "terminated") {
          await sb.auth.signOut();
          return fail(new Error("This account has been permanently terminated by an administrator."));
        }

        return ok({
          user_id: user.id,
          email: user.email || "",
          email_confirmed: Boolean(user.email_confirmed_at),
          profile,
          profile_warning: profileWarning,
        });
      } catch (e) {
        return fail(e);
      }
    },

    async signOut() {
      try {
        const sb = ensureClient();
        const { error } = await sb.auth.signOut();
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async requestPasswordReset(email) {
      try {
        const sb = ensureClient();
        const { error } = await sb.auth.resetPasswordForEmail(email, {
          redirectTo: `${window.location.origin}${cfg.basePath || ""}/auth/reset-password`,
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async updatePassword(newPassword) {
      try {
        const sb = ensureClient();
        const { error } = await sb.auth.updateUser({ password: newPassword });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async resendVerification(email) {
      try {
        const sb = ensureClient();
        const { error } = await sb.auth.resend({
          type: "signup",
          email,
          options: { emailRedirectTo: `${window.location.origin}${cfg.basePath || ""}/` },
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Storage uploads (public buckets return URL; private bucket returns storage path) ---
    async uploadFile(bucket, file, allowedTypesCsv, maxBytes) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to upload files."));
        if (!file) return fail(new Error("No file selected."));

        const allowed = allowedTypesCsv.split(",").map((s) => s.trim()).filter(Boolean);
        if (allowed.length && !allowed.includes(file.type)) {
          return fail(new Error(`Invalid file type (${file.type || "unknown"}).`));
        }
        if (file.size > maxBytes) {
          const mb = (maxBytes / (1024 * 1024)).toFixed(0);
          return fail(new Error(`File is too large. Maximum size is ${mb} MB.`));
        }
        const safeName = String(file.name || "file").replace(/[^a-zA-Z0-9._-]/g, "_").slice(-60);
        const path = `${user.id}/${Date.now()}_${safeName}`;

        const { error: uploadErr } = await sb.storage
          .from(bucket)
          .upload(path, file, { cacheControl: "3600", upsert: true, contentType: file.type });
        if (uploadErr) return fail(uploadErr);

        if (bucket === "teacher-verification-docs") {
          return ok(path); // Private bucket — never return a public URL
        }
        const { data } = sb.storage.from(bucket).getPublicUrl(path);
        return ok(data?.publicUrl || "");
      } catch (e) {
        return fail(e);
      }
    },

    async getSignedPrivateDocUrl(path) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.storage
          .from("teacher-verification-docs")
          .createSignedUrl(path, 120);
        if (error) return fail(error);
        return ok(data?.signedUrl || "");
      } catch (e) {
        return fail(e);
      }
    },

    // --- Platform Settings ---
    async getPlatformSettings() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("platform_settings")
          .select("student_custom_notices_enabled, official_notice_publishing_enabled, event_publishing_enabled, messaging_enabled, updated_at")
          .eq("id", 1)
          .maybeSingle();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Profiles ---
    async updateProfile(fullName, department, academicYear, bio, interestsJson, collaborationAvailable, avatarUrl) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to update your profile."));

        const payload = {
          full_name: fullName,
          department,
          academic_year: academicYear,
          bio,
          interests: JSON.parse(interestsJson || "[]"),
          collaboration_available: Boolean(collaborationAvailable),
        };
        if (avatarUrl) payload.avatar_url = avatarUrl;

        const { data, error } = await sb
          .from("profiles")
          .update(payload)
          .eq("id", user.id)
          .select(PROFILE_COLS)
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async getPublicProfile(profileId) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("profiles")
          .select(
            "id, full_name, department, academic_year, bio, avatar_url, interests, collaboration_available, role, account_status, teacher_verification_status, is_verified, is_suspended, created_at"
          )
          .eq("id", profileId)
          .maybeSingle();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Teacher Verification ---
    async submitTeacherVerification(institutionName, department, employeeIdNote, documentPath) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in first."));

        const { data, error } = await sb
          .from("teacher_verification_requests")
          .insert({
            teacher_id: user.id,
            institution_name: institutionName,
            department,
            employee_id_note: employeeIdNote || "",
            document_path: documentPath || null,
            status: "pending",
          })
          .select("id, teacher_id, institution_name, department, employee_id_note, document_path, status, admin_note, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async listMyTeacherVerificationRequests() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);

        const { data, error } = await sb
          .from("teacher_verification_requests")
          .select("id, teacher_id, institution_name, department, employee_id_note, document_path, status, admin_note, created_at")
          .eq("teacher_id", user.id)
          .order("created_at", { ascending: false });
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Skills ---
    async listSkillsForUser(userId) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("skills")
          .select("id, user_id, skill_name, proficiency, created_at")
          .eq("user_id", userId)
          .order("created_at", { ascending: false });
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async addSkill(skillName, proficiency) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to add skills."));
        const { data, error } = await sb
          .from("skills")
          .insert({ user_id: user.id, skill_name: skillName.trim(), proficiency })
          .select("id, user_id, skill_name, proficiency, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async deleteSkill(skillId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("skills").delete().eq("id", skillId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Events ---
    async listEvents(category, searchQuery, onlyMine) {
      try {
        const sb = ensureClient();
        let q = sb.from("events").select(EVENT_COLS).order("event_date", { ascending: true }).limit(60);

        if (onlyMine) {
          const { data: sessionData } = await sb.auth.getSession();
          const user = sessionData?.session?.user;
          if (!user) return ok([]);
          q = q.eq("organizer_id", user.id);
        } else {
          q = q.in("status", ["published", "completed"]);
        }

        if (category && category !== "all") q = q.eq("category", category);
        const trimmed = (searchQuery || "").trim();
        if (trimmed) {
          const pattern = `%${trimmed.replace(/[%_]/g, "")}%`;
          q = q.or(`title.ilike.${pattern},description.ilike.${pattern},venue.ilike.${pattern}`);
        }

        const { data, error } = await q;
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async listMyRegistrations() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);
        const { data, error } = await sb
          .from("event_registrations")
          .select("id, event_id, user_id, status, is_saved, created_at")
          .eq("user_id", user.id);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async registerEvent(eventId) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to register for events."));
        const { data, error } = await sb
          .from("event_registrations")
          .upsert({ event_id: eventId, user_id: user.id, status: "registered" }, { onConflict: "event_id,user_id" })
          .select("id, event_id, user_id, status, is_saved, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async cancelEventRegistration(eventId) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in first."));
        const { data, error } = await sb
          .from("event_registrations")
          .update({ status: "cancelled" })
          .eq("event_id", eventId)
          .eq("user_id", user.id)
          .select("id, event_id, user_id, status, is_saved, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async toggleSaveEvent(eventId, isSaved) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to save events."));

        const { data: existing } = await sb
          .from("event_registrations")
          .select("id")
          .eq("event_id", eventId)
          .eq("user_id", user.id)
          .maybeSingle();

        if (existing) {
          const { data, error } = await sb
            .from("event_registrations")
            .update({ is_saved: Boolean(isSaved) })
            .eq("id", existing.id)
            .select("id, event_id, user_id, status, is_saved, created_at")
            .single();
          if (error) return fail(error);
          return ok(data);
        }
        const { data, error } = await sb
          .from("event_registrations")
          .insert({ event_id: eventId, user_id: user.id, status: "cancelled", is_saved: Boolean(isSaved) })
          .select("id, event_id, user_id, status, is_saved, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async createEvent(payloadJson) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to create events."));
        const p = JSON.parse(payloadJson);
        const { data, error } = await sb
          .from("events")
          .insert({
            title: p.title,
            description: p.description,
            category: p.category,
            event_date: p.event_date,
            start_time: p.start_time,
            end_time: p.end_time,
            venue: p.venue,
            organizer_id: user.id,
            organizer_name: p.organizer_name,
            banner_url: p.banner_url || null,
            registration_deadline: p.registration_deadline || null,
            max_participants: p.max_participants || null,
            registration_enabled: p.registration_enabled !== false,
            status: p.status || "pending_approval",
          })
          .select(EVENT_COLS)
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async deleteEvent(eventId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("events").delete().eq("id", eventId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Notices ---
    async listNotices(category, searchQuery, onlyMine) {
      try {
        const sb = ensureClient();
        let q = sb
          .from("notices")
          .select(NOTICE_COLS)
          .order("is_pinned", { ascending: false })
          .order("published_at", { ascending: false })
          .limit(80);

        if (onlyMine) {
          const { data: sessionData } = await sb.auth.getSession();
          const user = sessionData?.session?.user;
          if (!user) return ok([]);
          q = q.eq("author_id", user.id);
        } else {
          q = q.eq("approval_status", "approved");
        }
        if (category && category !== "all") q = q.eq("category", category);
        const trimmed = (searchQuery || "").trim();
        if (trimmed) {
          const pattern = `%${trimmed.replace(/[%_]/g, "")}%`;
          q = q.or(`title.ilike.${pattern},content.ilike.${pattern}`);
        }

        const { data, error } = await q;
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async createNotice(payloadJson) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to submit notices."));
        const p = JSON.parse(payloadJson);
        const { data, error } = await sb
          .from("notices")
          .insert({
            title: p.title,
            content: p.content,
            category: p.category,
            notice_type: p.notice_type || "student_custom",
            approval_status: p.approval_status || "pending_approval",
            is_pinned: Boolean(p.is_pinned),
            attachment_url: p.attachment_url || null,
            attachment_name: p.attachment_name || null,
            author_id: user.id,
          })
          .select(NOTICE_COLS)
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async togglePinNotice(noticeId, isPinned) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("notices").update({ is_pinned: Boolean(isPinned) }).eq("id", noticeId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async deleteNotice(noticeId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("notices").delete().eq("id", noticeId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Lost & Found ---
    async listLostFound(reportType, statusFilter, searchQuery) {
      try {
        const sb = ensureClient();
        let q = sb
          .from("lost_found")
          .select("id, item_name, item_category, report_type, description, photo_url, location, item_date, contact_method, status, reporter_id, created_at")
          .order("created_at", { ascending: false })
          .limit(60);
        if (reportType && reportType !== "all") q = q.eq("report_type", reportType);
        if (statusFilter && statusFilter !== "all") q = q.eq("status", statusFilter);
        const trimmed = (searchQuery || "").trim();
        if (trimmed) {
          const pattern = `%${trimmed.replace(/[%_]/g, "")}%`;
          q = q.or(`item_name.ilike.${pattern},description.ilike.${pattern},location.ilike.${pattern}`);
        }
        const { data, error } = await q;
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async createLostFound(payloadJson) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to submit a report."));
        const p = JSON.parse(payloadJson);
        const { data, error } = await sb
          .from("lost_found")
          .insert({
            item_name: p.item_name,
            item_category: p.item_category,
            report_type: p.report_type,
            description: p.description,
            photo_url: p.photo_url || null,
            location: p.location,
            item_date: p.item_date,
            contact_method: p.contact_method || "Campus Connect Messages",
            reporter_id: user.id,
          })
          .select("id, item_name, item_category, report_type, description, photo_url, location, item_date, contact_method, status, reporter_id, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async updateLostFoundStatus(itemId, status) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("lost_found").update({ status }).eq("id", itemId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async deleteLostFound(itemId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("lost_found").delete().eq("id", itemId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Skill Finder ---
    async searchStudentsBySkill(skillQuery, department, academicYear) {
      try {
        const sb = ensureClient();
        let q = sb
          .from("profiles")
          .select("id, full_name, department, academic_year, bio, avatar_url, collaboration_available, skills(id, user_id, skill_name, proficiency, created_at)")
          .eq("account_status", "active")
          .order("full_name", { ascending: true })
          .limit(80);
        if (department && department !== "all") q = q.eq("department", department);
        if (academicYear && academicYear !== "all") q = q.eq("academic_year", academicYear);
        const { data, error } = await q;
        if (error) return fail(error);
        const needle = (skillQuery || "").trim().toLowerCase();
        const filtered = (data || []).filter((p) => {
          if (!needle) return true;
          return (
            (p.skills || []).some((s) => String(s.skill_name || "").toLowerCase().includes(needle)) ||
            String(p.full_name || "").toLowerCase().includes(needle) ||
            String(p.bio || "").toLowerCase().includes(needle)
          );
        });
        return ok(filtered);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Projects ---
    async listProjects(category, searchQuery, onlyMine) {
      try {
        const sb = ensureClient();
        let q = sb
          .from("projects")
          .select("id, title, description, category, required_skills, required_roles, available_positions, owner_id, application_deadline, status, created_at, owner:profiles!owner_id(full_name, department)")
          .order("created_at", { ascending: false })
          .limit(60);
        if (onlyMine) {
          const { data: sessionData } = await sb.auth.getSession();
          const user = sessionData?.session?.user;
          if (!user) return ok([]);
          q = q.eq("owner_id", user.id);
        }
        if (category && category !== "all") q = q.eq("category", category);
        const trimmed = (searchQuery || "").trim();
        if (trimmed) {
          const pattern = `%${trimmed.replace(/[%_]/g, "")}%`;
          q = q.or(`title.ilike.${pattern},description.ilike.${pattern}`);
        }
        const { data, error } = await q;
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async createProject(payloadJson) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to create a project."));
        const p = JSON.parse(payloadJson);
        const { data, error } = await sb
          .from("projects")
          .insert({
            title: p.title,
            description: p.description,
            category: p.category,
            required_skills: p.required_skills || [],
            required_roles: p.required_roles || [],
            available_positions: p.available_positions || 1,
            owner_id: user.id,
            application_deadline: p.application_deadline || null,
            status: p.status || "open",
          })
          .select("id, title, description, category, required_skills, required_roles, available_positions, owner_id, application_deadline, status, created_at, owner:profiles!owner_id(full_name, department)")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async updateProjectStatus(projectId, status) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("projects").update({ status }).eq("id", projectId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async deleteProject(projectId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("projects").delete().eq("id", projectId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async listApplicationsForProject(projectId) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("project_applications")
          .select("id, project_id, applicant_id, role_applied, message, status, created_at, applicant:profiles!applicant_id(full_name, department, academic_year)")
          .eq("project_id", projectId)
          .order("created_at", { ascending: false });
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async listMyApplications() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);
        const { data, error } = await sb
          .from("project_applications")
          .select("id, project_id, applicant_id, role_applied, message, status, created_at, applicant:profiles!applicant_id(full_name, department, academic_year)")
          .eq("applicant_id", user.id)
          .order("created_at", { ascending: false });
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async applyToProject(projectId, roleApplied, message) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to apply to projects."));
        const { data, error } = await sb
          .from("project_applications")
          .insert({ project_id: projectId, applicant_id: user.id, role_applied: roleApplied || "", message: message || "", status: "pending" })
          .select("id, project_id, applicant_id, role_applied, message, status, created_at, applicant:profiles!applicant_id(full_name, department, academic_year)")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async updateApplicationStatus(applicationId, status) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("project_applications").update({ status }).eq("id", applicationId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Reports ---
    async submitReport(targetType, targetId, reason, details) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to report content."));
        const { error } = await sb.from("reports").insert({
          reporter_id: user.id,
          target_type: targetType,
          target_id: targetId,
          reason,
          details: details || "",
          status: "pending",
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Connections, Messages & Notifications ---
    async listConnectionRequests() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);
        const { data, error } = await sb
          .from("connection_requests")
          .select("id, sender_id, receiver_id, message, status, created_at, sender:profiles!sender_id(id, full_name, department, academic_year, avatar_url), receiver:profiles!receiver_id(id, full_name, department, academic_year, avatar_url)")
          .or(`sender_id.eq.${user.id},receiver_id.eq.${user.id}`)
          .order("updated_at", { ascending: false });
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async sendConnectionRequest(receiverId, message) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in first."));
        const { data, error } = await sb
          .from("connection_requests")
          .insert({ sender_id: user.id, receiver_id: receiverId, message: message || "", status: "pending" })
          .select("id")
          .single();
        if (error) return fail(error);
        return ok(data?.id || "");
      } catch (e) {
        return fail(e);
      }
    },

    async respondConnectionRequest(requestId, status) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("connection_requests").update({ status }).eq("id", requestId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async cancelConnectionRequest(requestId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("connection_requests").delete().eq("id", requestId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async openConversationWith(otherUserId) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.rpc("get_or_create_conversation", { p_other_user_id: otherUserId });
        if (error) return fail(error);
        return ok(String(data || ""));
      } catch (e) {
        return fail(e);
      }
    },

    async listConversations() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);
        const { data: myMems, error: memErr } = await sb
          .from("conversation_members")
          .select("conversation_id")
          .eq("user_id", user.id);
        if (memErr) return fail(memErr);
        const convIds = (myMems || []).map((m) => m.conversation_id);
        if (!convIds.length) return ok([]);

        const { data: convs, error: cErr } = await sb
          .from("conversations")
          .select("id, updated_at")
          .in("id", convIds)
          .order("updated_at", { ascending: false });
        if (cErr) return fail(cErr);

        const { data: otherMems } = await sb
          .from("conversation_members")
          .select("conversation_id, user:profiles!user_id(id, full_name, department, academic_year, avatar_url)")
          .in("conversation_id", convIds)
          .neq("user_id", user.id);
        const otherByConv = {};
        for (const m of otherMems || []) otherByConv[m.conversation_id] = m.user || null;

        const results = [];
        for (const c of convs || []) {
          const { data: lastMsgs } = await sb
            .from("messages")
            .select("content")
            .eq("conversation_id", c.id)
            .order("created_at", { ascending: false })
            .limit(1);
          results.push({
            id: c.id,
            updated_at: c.updated_at,
            other_user: otherByConv[c.id] || null,
            last_message: lastMsgs && lastMsgs[0] ? lastMsgs[0].content : null,
          });
        }
        return ok(results);
      } catch (e) {
        return fail(e);
      }
    },

    async listMessages(conversationId) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("messages")
          .select("id, conversation_id, sender_id, content, created_at")
          .eq("conversation_id", conversationId)
          .order("created_at", { ascending: true })
          .limit(200);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async sendMessage(conversationId, content) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to send messages."));
        const { data, error } = await sb
          .from("messages")
          .insert({ conversation_id: conversationId, sender_id: user.id, content: content.trim() })
          .select("id, conversation_id, sender_id, content, created_at")
          .single();
        if (error) return fail(error);
        return ok(data);
      } catch (e) {
        return fail(e);
      }
    },

    async listNotifications() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok([]);
        const { data, error } = await sb
          .from("notifications")
          .select("id, user_id, notification_type, title, body, link_url, is_read, created_at")
          .eq("user_id", user.id)
          .order("created_at", { ascending: false })
          .limit(60);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async markNotificationRead(notificationId) {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("notifications").update({ is_read: true }).eq("id", notificationId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async markAllNotificationsRead() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok(true);
        const { error } = await sb.from("notifications").update({ is_read: true }).eq("user_id", user.id).eq("is_read", false);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async unreadNotificationCount() {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return ok(0);
        const { count, error } = await sb
          .from("notifications")
          .select("id", { head: true, count: "exact" })
          .eq("user_id", user.id)
          .eq("is_read", false);
        if (error) return fail(error);
        return ok(count || 0);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Admin RPCs & Queues (ALL security-enforced in PostgreSQL) ---
    async getAdminStats() {
      try {
        const sb = ensureClient();
        const [st, te, vte, ptv, sbk, psn, pev, penev, rep] = await Promise.all([
          sb.from("profiles").select("id", { head: true, count: "exact" }).eq("role", "student"),
          sb.from("profiles").select("id", { head: true, count: "exact" }).in("role", ["teacher", "faculty"]),
          sb.from("profiles").select("id", { head: true, count: "exact" }).eq("teacher_verification_status", "verified"),
          sb.from("teacher_verification_requests").select("id", { head: true, count: "exact" }).eq("status", "pending"),
          sb.from("profiles").select("id", { head: true, count: "exact" }).neq("account_status", "active"),
          sb.from("notices").select("id", { head: true, count: "exact" }).eq("approval_status", "pending_approval"),
          sb.from("events").select("id", { head: true, count: "exact" }).eq("status", "published"),
          sb.from("events").select("id", { head: true, count: "exact" }).eq("status", "pending_approval"),
          sb.from("reports").select("id", { head: true, count: "exact" }).eq("status", "pending"),
        ]);
        return ok({
          total_students: st.count || 0,
          total_teachers: te.count || 0,
          verified_teachers: vte.count || 0,
          pending_teacher_requests: ptv.count || 0,
          suspended_blocked_count: sbk.count || 0,
          pending_student_notices: psn.count || 0,
          published_events: pev.count || 0,
          pending_events: penev.count || 0,
          pending_reports: rep.count || 0,
        });
      } catch (e) {
        return fail(e);
      }
    },

    async adminListUsers(searchQuery, roleFilter) {
      try {
        const sb = ensureClient();
        let q = sb.from("profiles").select(PROFILE_COLS).order("created_at", { ascending: false }).limit(120);
        if (roleFilter && roleFilter !== "all") q = q.eq("role", roleFilter);
        const trimmed = (searchQuery || "").trim();
        if (trimmed) {
          const pattern = `%${trimmed.replace(/[%_]/g, "")}%`;
          q = q.or(`full_name.ilike.${pattern},email.ilike.${pattern},department.ilike.${pattern}`);
        }
        const { data, error } = await q;
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async adminSetAccountStatus(userId, status, reason, expiresAt) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_set_account_status", {
          p_user_id: userId,
          p_status: status,
          p_reason: reason || "Updated by admin",
          p_expires_at: expiresAt || null,
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminSetMessagingRestriction(userId, suspend, reason) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_set_messaging_restriction", {
          p_user_id: userId,
          p_suspend: Boolean(suspend),
          p_reason: reason || "",
          p_expires_at: null,
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminListTeacherVerifications() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("teacher_verification_requests")
          .select("id, teacher_id, institution_name, department, employee_id_note, document_path, status, admin_note, created_at, teacher:profiles!teacher_id(id, full_name, department, academic_year, avatar_url)")
          .order("created_at", { ascending: false })
          .limit(100);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async adminSetTeacherVerification(requestId, teacherId, status, reason) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_set_teacher_verification", {
          p_request_id: requestId || null,
          p_teacher_id: teacherId,
          p_status: status,
          p_reason: reason || "",
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminListAllNotices() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("notices")
          .select(NOTICE_COLS)
          .order("created_at", { ascending: false })
          .limit(120);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async adminReviewNotice(noticeId, status, reason) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_review_notice", {
          p_notice_id: noticeId,
          p_status: status,
          p_reason: reason || "",
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminListAllEvents() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.from("events").select(EVENT_COLS).order("created_at", { ascending: false }).limit(120);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async adminModerateEvent(eventId, status, registrationEnabled, reason) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_moderate_event", {
          p_event_id: eventId,
          p_status: status,
          p_registration_enabled: Boolean(registrationEnabled),
          p_reason: reason || "",
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminUpdatePlatformSettings(studentNotices, officialNotices, events, messaging, reason) {
      try {
        const sb = ensureClient();
        const { error } = await sb.rpc("admin_update_platform_settings", {
          p_student_notices: Boolean(studentNotices),
          p_official_notices: Boolean(officialNotices),
          p_events: Boolean(events),
          p_messaging: Boolean(messaging),
          p_reason: reason || "Updated platform controls",
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminListReports() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("reports")
          .select("id, reporter_id, target_type, target_id, reason, details, status, resolution_note, created_at")
          .order("created_at", { ascending: false })
          .limit(100);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },

    async adminUpdateReport(reportId, status, resolutionNote) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        const { error } = await sb
          .from("reports")
          .update({ status, resolution_note: resolutionNote || null, reviewed_by: user?.id || null })
          .eq("id", reportId);
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async adminReviewReportedMessage(reportId, reason) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.rpc("admin_review_reported_message", {
          p_report_id: reportId,
          p_reason: reason || "",
        });
        if (error) return fail(error);
        return ok((data && data[0]) || null);
      } catch (e) {
        return fail(e);
      }
    },

    async adminListAuditLogs() {
      try {
        const sb = ensureClient();
        const { data, error } = await sb
          .from("admin_audit_logs")
          .select("id, admin_id, action_type, target_user_id, target_content_type, target_content_id, reason, created_at")
          .order("created_at", { ascending: false })
          .limit(120);
        if (error) return fail(error);
        return ok(data || []);
      } catch (e) {
        return fail(e);
      }
    },
  };
})();
