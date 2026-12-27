// Minimal JS interoperability layer between Rust/Leptos (WASM) and @supabase/supabase-js.
// Keeps all UI, validation, and application logic in Rust.
(function () {
  const cfg = window.__CAMPUS_CONNECT_CONFIG__ || {};
  let client = null;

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
    const { data, error } = await sb
      .from("profiles")
      .select(
        "id, full_name, email, department, academic_year, bio, avatar_url, interests, collaboration_available, role, is_verified, is_suspended, created_at"
      )
      .eq("id", user.id)
      .maybeSingle();

    if (error) {
      // Surface missing-table setup guidance clearly
      throw error;
    }
    return data;
  }

  window.CampusSupabase = {
    isConfigured() {
      return Boolean(cfg.supabaseUrl && cfg.supabasePublishableKey);
    },

    getProjectUrl() {
      return cfg.supabaseUrl || "";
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

    async signUp(fullName, email, password, department, academicYear) {
      try {
        const sb = ensureClient();
        const { data, error } = await sb.auth.signUp({
          email,
          password,
          options: {
            emailRedirectTo: `${window.location.origin}/auth/login`,
            data: {
              full_name: fullName,
              department,
              academic_year: academicYear,
            },
          },
        });
        if (error) return fail(error);

        const user = data?.user || null;
        const session = data?.session || null;
        let profile = null;

        if (session && user) {
          // Ensure profile exists even if DB trigger hasn't settled yet
          try {
            profile = await fetchProfileForUser(sb, user);
            if (!profile) {
              const { data: created } = await sb
                .from("profiles")
                .upsert(
                  {
                    id: user.id,
                    full_name: fullName,
                    email: user.email || email,
                    department,
                    academic_year: academicYear,
                  },
                  { onConflict: "id" }
                )
                .select(
                  "id, full_name, email, department, academic_year, bio, avatar_url, interests, collaboration_available, role, is_verified, is_suspended, created_at"
                )
                .maybeSingle();
              profile = created || null;
            }
          } catch (_) {
            // Surface safely on next session refresh if schema isn't applied yet
          }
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

        if (profile && profile.is_suspended) {
          await sb.auth.signOut();
          return fail(new Error("This account has been suspended. Please contact a campus administrator."));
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
          redirectTo: `${window.location.origin}/auth/reset-password`,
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
          options: {
            emailRedirectTo: `${window.location.origin}/auth/login`,
          },
        });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    async healthCheck() {
      try {
        const sb = ensureClient();
        const { error } = await sb.from("notices").select("id", { head: true, count: "exact" });
        if (error) return fail(error);
        return ok(true);
      } catch (e) {
        return fail(e);
      }
    },

    // --- Storage upload helper (client-side validation + scoped to <uid>/...) ---
    async uploadFile(bucket, file, allowedTypesCsv, maxBytes) {
      try {
        const sb = ensureClient();
        const { data: sessionData } = await sb.auth.getSession();
        const user = sessionData?.session?.user;
        if (!user) return fail(new Error("Please sign in to upload files."));
        if (!file) return fail(new Error("No file selected."));

        const allowed = allowedTypesCsv.split(",").map((s) => s.trim()).filter(Boolean);
        if (allowed.length && !allowed.includes(file.type)) {
          return fail(new Error(`Invalid file type (${file.type || "unknown"}). Allowed: ${allowed.join(", ")}.`));
        }
        if (file.size > maxBytes) {
          const mb = (maxBytes / (1024 * 1024)).toFixed(0);
          return fail(new Error(`File is too large. Maximum size is ${mb} MB.`));
        }

        const safeName = String(file.name || "file")
          .replace(/[^a-zA-Z0-9._-]/g, "_")
          .slice(-60);
        const path = `${user.id}/${Date.now()}_${safeName}`;

        const { error: uploadErr } = await sb.storage
          .from(bucket)
          .upload(path, file, {
            cacheControl: "3600",
            upsert: true,
            contentType: file.type,
          });
        if (uploadErr) return fail(uploadErr);

        const { data } = sb.storage.from(bucket).getPublicUrl(path);
        return ok(data?.publicUrl || "");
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

        const interests = JSON.parse(interestsJson || "[]");
        const payload = {
          full_name: fullName,
          department,
          academic_year: academicYear,
          bio,
          interests,
          collaboration_available: Boolean(collaborationAvailable),
        };
        if (avatarUrl) {
          payload.avatar_url = avatarUrl;
        }

        const { data, error } = await sb
          .from("profiles")
          .update(payload)
          .eq("id", user.id)
          .select(
            "id, full_name, email, department, academic_year, bio, avatar_url, interests, collaboration_available, role, is_verified, is_suspended, created_at"
          )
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
            "id, full_name, department, academic_year, bio, avatar_url, interests, collaboration_available, role, is_verified, is_suspended, created_at"
          )
          .eq("id", profileId)
          .maybeSingle();
        if (error) return fail(error);
        return ok(data);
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
          .insert({
            user_id: user.id,
            skill_name: skillName.trim(),
            proficiency,
          })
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
        let q = sb
          .from("events")
          .select(
            "id, title, description, category, event_date, start_time, end_time, venue, organizer_id, organizer_name, banner_url, registration_deadline, max_participants, status, created_at"
          )
          .order("event_date", { ascending: true })
          .limit(60);

        if (onlyMine) {
          const { data: sessionData } = await sb.auth.getSession();
          const user = sessionData?.session?.user;
          if (!user) return ok([]);
          q = q.eq("organizer_id", user.id);
        } else {
          q = q.eq("status", "approved");
        }

        if (category && category !== "all") {
          q = q.eq("category", category);
        }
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
          .upsert(
            { event_id: eventId, user_id: user.id, status: "registered" },
            { onConflict: "event_id,user_id" }
          )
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
          .select("id, status")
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
          .insert({
            event_id: eventId,
            user_id: user.id,
            status: "cancelled",
            is_saved: Boolean(isSaved),
          })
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
            status: p.status || "pending",
          })
          .select(
            "id, title, description, category, event_date, start_time, end_time, venue, organizer_id, organizer_name, banner_url, registration_deadline, max_participants, status, created_at"
          )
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
    async listNotices(category, searchQuery) {
      try {
        const sb = ensureClient();
        let q = sb
          .from("notices")
          .select(
            "id, title, content, category, is_pinned, attachment_url, attachment_name, author_id, published_at, author:profiles!author_id(full_name, role, is_verified)"
          )
          .order("is_pinned", { ascending: false })
          .order("published_at", { ascending: false })
          .limit(60);

        if (category && category !== "all") {
          q = q.eq("category", category);
        }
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
        if (!user) return fail(new Error("Please sign in to publish notices."));

        const p = JSON.parse(payloadJson);
        const { data, error } = await sb
          .from("notices")
          .insert({
            title: p.title,
            content: p.content,
            category: p.category,
            is_pinned: Boolean(p.is_pinned),
            attachment_url: p.attachment_url || null,
            attachment_name: p.attachment_name || null,
            author_id: user.id,
          })
          .select(
            "id, title, content, category, is_pinned, attachment_url, attachment_name, author_id, published_at, author:profiles!author_id(full_name, role, is_verified)"
          )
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
        const { data, error } = await sb
          .from("notices")
          .update({ is_pinned: Boolean(isPinned) })
          .eq("id", noticeId)
          .select("id")
          .single();
        if (error) return fail(error);
        return ok(Boolean(data));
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
  };
})();
