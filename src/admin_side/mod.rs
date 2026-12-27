use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, ConfirmDialog, EmptyState,
    FormField, Modal, PageHeader, Spinner, VerifiedTeacherBadge, INPUT_CLASS,
};
use crate::models::{
    AdminStats, AuditLogEntry, CampusEvent, MessageItem, ModerationReport, Notice,
    PlatformSettings, Profile, TeacherVerificationRequest,
};
use crate::supabase;

#[component]
pub fn AdminDashboardPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };

    let tab = RwSignal::new("overview".to_string());
    let reload_key = RwSignal::new(0u32);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);

    let stats = RwSignal::new(AdminStats::default());
    let users = RwSignal::new(Vec::<Profile>::new());
    let user_search = RwSignal::new(String::new());
    let user_role_filter = RwSignal::new("all".to_string());
    let ver_reqs = RwSignal::new(Vec::<TeacherVerificationRequest>::new());
    let notices = RwSignal::new(Vec::<Notice>::new());
    let events = RwSignal::new(Vec::<CampusEvent>::new());
    let reports = RwSignal::new(Vec::<ModerationReport>::new());
    let audit_logs = RwSignal::new(Vec::<AuditLogEntry>::new());
    let settings = RwSignal::new(PlatformSettings::default());

    // Audited reported message viewer modal
    let msg_modal_open = RwSignal::new(false);
    let reviewed_msg = RwSignal::new(Option::<MessageItem>::None);

    // Confirmation dialog state for destructive actions
    let confirm_open = RwSignal::new(false);
    let confirm_desc = RwSignal::new(String::new());
    let pending_action = RwSignal::new(Option::<(String, String, String)>::None); // (kind, id, status)

    // Account action reason modal
    let reason_input = RwSignal::new(String::new());
    let settings_reason = RwSignal::new(String::new());
    let settings_saving = RwSignal::new(false);

    Effect::new(move |_| {
        if !is_admin() {
            loading.set(false);
            return;
        }
        let _ = reload_key.get();
        let current = tab.get();
        let uq = user_search.get();
        let rf = user_role_filter.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match current.as_str() {
                "users" => match supabase::admin_list_users(&uq, &rf).await {
                    Ok(l) => users.set(l),
                    Err(e) => error.set(Some(e)),
                },
                "verification" => match supabase::admin_list_teacher_verifications().await {
                    Ok(l) => ver_reqs.set(l),
                    Err(e) => error.set(Some(e)),
                },
                "notices" => match supabase::admin_list_all_notices().await {
                    Ok(l) => notices.set(l),
                    Err(e) => error.set(Some(e)),
                },
                "events" => match supabase::admin_list_all_events().await {
                    Ok(l) => events.set(l),
                    Err(e) => error.set(Some(e)),
                },
                "moderation" => match supabase::admin_list_reports().await {
                    Ok(l) => reports.set(l),
                    Err(e) => error.set(Some(e)),
                },
                "settings" => match supabase::get_platform_settings().await {
                    Ok(s) => settings.set(s),
                    Err(e) => error.set(Some(e)),
                },
                "audit" => match supabase::admin_list_audit_logs().await {
                    Ok(l) => audit_logs.set(l),
                    Err(e) => error.set(Some(e)),
                },
                _ => match supabase::get_admin_stats().await {
                    Ok(s) => stats.set(s),
                    Err(e) => error.set(Some(e)),
                },
            }
            loading.set(false);
        });
    });

    let execute_confirmed = Callback::new(move |_| {
        let Some((kind, id, status)) = pending_action.get_untracked() else {
            return;
        };
        let reason = reason_input.get_untracked();
        spawn_local(async move {
            let res = match kind.as_str() {
                "account" => supabase::admin_set_account_status(&id, &status, &reason, "").await,
                "event" => supabase::admin_moderate_event(&id, &status, status == "published", &reason).await,
                "event_delete" => supabase::delete_event(&id).await,
                "notice" => supabase::admin_review_notice(&id, &status, &reason).await,
                _ => Ok(()),
            };
            match res {
                Ok(_) => {
                    toast.success("Action completed and recorded in audit logs.");
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let ask_confirm = Callback::new(move |(kind, id, status, desc): (&'static str, String, &'static str, String)| {
        pending_action.set(Some((kind.to_string(), id, status.to_string())));
        confirm_desc.set(desc);
        confirm_open.set(true);
    });

    let set_teacher_ver = Callback::new(move |(req_id, teacher_id, status): (String, String, &'static str)| {
        let reason = reason_input.get_untracked();
        spawn_local(async move {
            match supabase::admin_set_teacher_verification(&req_id, &teacher_id, status, &reason).await {
                Ok(_) => {
                    toast.success(format!("Teacher verification set to {status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let open_private_doc = Callback::new(move |doc_path: String| {
        spawn_local(async move {
            match supabase::get_signed_private_doc_url(&doc_path).await {
                Ok(url) => {
                    if let Some(win) = web_sys::window() {
                        let _ = win.open_with_url_and_target(&url, "_blank");
                    }
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let set_msg_restrict = Callback::new(move |(uid, suspend): (String, bool)| {
        let reason = reason_input.get_untracked();
        spawn_local(async move {
            match supabase::admin_set_messaging_restriction(&uid, suspend, &reason).await {
                Ok(_) => {
                    toast.info(if suspend { "Messaging suspended." } else { "Messaging restored." });
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let inspect_reported_message = Callback::new(move |report_id: String| {
        let reason = reason_input.get_untracked();
        spawn_local(async move {
            match supabase::admin_review_reported_message(&report_id, &reason).await {
                Ok(Some(m)) => {
                    reviewed_msg.set(Some(m));
                    msg_modal_open.set(true);
                    toast.info("Private message access recorded in audit logs.");
                }
                Ok(None) => toast.error("Referenced message no longer exists."),
                Err(e) => toast.error(e),
            }
        });
    });

    let on_save_settings = move |ev: SubmitEvent| {
        ev.prevent_default();
        let s = settings.get_untracked();
        let reason = settings_reason.get_untracked();
        settings_saving.set(true);
        spawn_local(async move {
            match supabase::admin_update_platform_settings(
                s.student_custom_notices_enabled,
                s.official_notice_publishing_enabled,
                s.event_publishing_enabled,
                s.messaging_enabled,
                &reason,
            ).await {
                Ok(_) => {
                    settings_reason.set(String::new());
                    toast.success("Platform controls saved and logged.");
                }
                Err(e) => toast.error(e),
            }
            settings_saving.set(false);
        });
    };

    let update_report = Callback::new(move |(rid, status): (String, &'static str)| {
        let note = reason_input.get_untracked();
        spawn_local(async move {
            match supabase::admin_update_report(&rid, status, &note).await {
                Ok(_) => {
                    toast.success(format!("Report marked {status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    view! {
        <PageHeader
            title="Admin Control Console"
            subtitle="Highest authority moderation across users, teacher verification, notices, events, platform controls, and audit logs."
        />

        <Show
            when=is_admin
            fallback=|| view! {
                <Alert tone=AlertTone::Error title="Admin authorization required">
                    "This console is restricted to Admin accounts. All admin operations are enforced by PostgreSQL RLS and audited SECURITY DEFINER RPCs."
                </Alert>
            }
        >
            <div class="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-[#E2E8F0] pb-3">
                <div class="flex flex-wrap gap-1.5">
                    {[
                        ("overview", "Overview"),
                        ("users", "Users"),
                        ("verification", "Teacher Verification"),
                        ("notices", "Notice Approval"),
                        ("events", "Event Control"),
                        ("moderation", "Moderation"),
                        ("settings", "Platform Controls"),
                        ("audit", "Audit Logs"),
                    ].into_iter().map(|(id, label)| {
                        let active = move || tab.get() == id;
                        view! {
                            <button
                                type="button"
                                on:click=move |_| tab.set(id.to_string())
                                class=move || if active() {
                                    "rounded-lg bg-[#172554] px-3 py-2 text-xs font-medium text-white shadow-sm cursor-pointer"
                                } else {
                                    "rounded-lg border border-[#E2E8F0] bg-white px-3 py-2 text-xs font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                                }
                            >{label}</button>
                        }
                    }).collect_view()}
                </div>
                <Button variant=ButtonVariant::Secondary class="py-1.5 px-3 text-xs" on:click=move |_| reload_key.update(|k| *k += 1)>
                    <Icon name="refresh" class="w-4 h-4" />
                    "Refresh"
                </Button>
            </div>

            // Optional global moderation reason input applied to audit logs
            <Show when=move || matches!(tab.get().as_str(), "users" | "verification" | "notices" | "events" | "moderation")>
                <div class="mb-4">
                    <input
                        type="text"
                        placeholder="Optional moderation reason (saved into audit logs and user notifications)..."
                        class=INPUT_CLASS
                        prop:value=move || reason_input.get()
                        on:input=move |ev| reason_input.set(event_target_value(&ev))
                    />
                </div>
            </Show>

            <Show when=move || error.get().is_some()>
                <div class="mb-4">
                    <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
                </div>
            </Show>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-12 flex justify-center"><Spinner label="Loading admin console..." /></div> }
            >
                {move || match tab.get().as_str() {
                    "users" => view! {
                        <div class="space-y-4">
                            <Card class="flex flex-col sm:flex-row gap-3 p-4">
                                <input type="search" placeholder="Search users by name, email, or department..."
                                    class=format!("{INPUT_CLASS} flex-1")
                                    prop:value=move || user_search.get()
                                    on:input=move |ev| user_search.set(event_target_value(&ev)) />
                                <select aria-label="Filter by role" class=format!("{INPUT_CLASS} sm:w-40")
                                    prop:value=move || user_role_filter.get()
                                    on:change=move |ev| user_role_filter.set(event_target_value(&ev))>
                                    <option value="all">"All Roles"</option>
                                    <option value="student">"Students"</option>
                                    <option value="teacher">"Teachers"</option>
                                    <option value="admin">"Admins"</option>
                                </select>
                            </Card>
                            <div class="space-y-3">
                                {users.get().into_iter().map(|u| {
                                    let is_ver_t = u.is_verified_teacher();
                                    let role_lbl = u.role_label();
                                    let status = u.account_status.clone();
                                    let st_tone = match status.as_str() {
                                        "active" => BadgeTone::Success,
                                        "suspended" => BadgeTone::Warning,
                                        _ => BadgeTone::Danger,
                                    };
                                    let uid_act = u.id.clone();
                                    let uid_sus = u.id.clone();
                                    let uid_blk = u.id.clone();
                                    let uid_ter = u.id.clone();
                                    let uid_msg = u.id.clone();
                                    let name_for_desc = u.full_name.clone();
                                    let name_blk = u.full_name.clone();
                                    let name_ter = u.full_name.clone();
                                    view! {
                                        <Card class="flex flex-col lg:flex-row lg:items-center justify-between gap-3 p-4">
                                            <div class="min-w-0">
                                                <div class="flex flex-wrap items-center gap-2">
                                                    <p class="font-semibold text-sm text-[#0F172A]">{u.full_name}</p>
                                                    {if is_ver_t {
                                                        view! { <VerifiedTeacherBadge /> }.into_any()
                                                    } else {
                                                        view! { <Badge tone=BadgeTone::Blue>{role_lbl}</Badge> }.into_any()
                                                    }}
                                                    <Badge tone=st_tone>{status}</Badge>
                                                </div>
                                                <p class="text-xs text-[#64748B] truncate">{u.email} " · " {u.department}</p>
                                            </div>
                                            <div class="flex flex-wrap gap-1.5 shrink-0">
                                                <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs"
                                                    on:click=move |_| set_msg_restrict.run((uid_msg.clone(), true))>"Mute Chat"</Button>
                                                <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs"
                                                    on:click=move |_| ask_confirm.run(("account", uid_act.clone(), "active", "Reactivate this user account?".into()))>"Reactivate"</Button>
                                                <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs text-amber-700"
                                                    on:click=move |_| ask_confirm.run(("account", uid_sus.clone(), "suspended", format!("Suspend {name_for_desc}? They will lose publishing, messaging, and registration access.")))>"Suspend"</Button>
                                                <Button variant=ButtonVariant::Danger class="py-1 px-2.5 text-xs"
                                                    on:click=move |_| ask_confirm.run(("account", uid_blk.clone(), "blocked", format!("Block {name_blk}? Protected access will be restricted immediately.")))>"Block"</Button>
                                                <Button variant=ButtonVariant::Danger class="py-1 px-2.5 text-xs"
                                                    on:click=move |_| ask_confirm.run(("account", uid_ter.clone(), "terminated", format!("Permanently TERMINATE {name_ter}? Audit logs are preserved.")))>"Terminate"</Button>
                                            </div>
                                        </Card>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }.into_any(),
                    "verification" => {
                        let list = ver_reqs.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="shield" title="No teacher verification requests" description="New teacher requests will appear here for review." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|r| {
                                        let tone = match r.status.as_str() {
                                            "verified" => BadgeTone::Success,
                                            "pending" => BadgeTone::Warning,
                                            _ => BadgeTone::Danger,
                                        };
                                        let name = r.teacher.as_ref().map(|t| t.full_name.clone()).unwrap_or_else(|| "Teacher".into());
                                        let rid_a = r.id.clone();
                                        let tid_a = r.teacher_id.clone();
                                        let rid_r = r.id.clone();
                                        let tid_r = r.teacher_id.clone();
                                        let rid_s = r.id.clone();
                                        let tid_s = r.teacher_id.clone();
                                        let date = r.short_date();
                                        let doc_path = r.document_path.filter(|p| !p.is_empty());
                                        view! {
                                            <Card class="flex flex-col lg:flex-row lg:items-center justify-between gap-4 p-4">
                                                <div class="space-y-1 min-w-0">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <p class="font-semibold text-sm text-[#0F172A]">{name}</p>
                                                        <Badge tone=tone>{r.status}</Badge>
                                                        <span class="text-xs text-[#64748B]">{date}</span>
                                                    </div>
                                                    <p class="text-xs text-[#475569]">{r.institution_name} " · " {r.department}</p>
                                                    {if !r.employee_id_note.is_empty() {
                                                        view! { <p class="text-xs text-[#64748B]">"Note: " {r.employee_id_note}</p> }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                    {doc_path.map(|path| view! {
                                                        <button
                                                            type="button"
                                                            class="inline-flex items-center gap-1 text-xs font-medium text-[#2563EB] hover:underline cursor-pointer"
                                                            on:click=move |_| open_private_doc.run(path.clone())
                                                        >
                                                            <Icon name="paperclip" class="w-3.5 h-3.5" />
                                                            "Open Private Verification Document (120s link)"
                                                        </button>
                                                    })}
                                                </div>
                                                <div class="flex flex-wrap gap-2 shrink-0">
                                                    <Button variant=ButtonVariant::Primary class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| set_teacher_ver.run((rid_a.clone(), tid_a.clone(), "verified"))>"Approve & Verify"</Button>
                                                    <Button variant=ButtonVariant::Secondary class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| set_teacher_ver.run((rid_r.clone(), tid_r.clone(), "rejected"))>"Reject"</Button>
                                                    <Button variant=ButtonVariant::Danger class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| set_teacher_ver.run((rid_s.clone(), tid_s.clone(), "revoked"))>"Revoke"</Button>
                                                </div>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    "notices" => {
                        let list = notices.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="megaphone" title="No notices" description="Submitted and official notices appear here." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|n| {
                                        let st_label = n.status_label();
                                        let tone = match n.approval_status.as_str() {
                                            "approved" => BadgeTone::Success,
                                            "pending_approval" => BadgeTone::Warning,
                                            _ => BadgeTone::Danger,
                                        };
                                        let type_label = if n.notice_type == "student_custom" { "Student Custom" } else { "Official" };
                                        let nid_a = n.id.clone();
                                        let nid_r = n.id.clone();
                                        let nid_rm = n.id.clone();
                                        let title = n.title;
                                        let content = n.content;
                                        view! {
                                            <Card class="p-4 space-y-2">
                                                <div class="flex flex-wrap items-center justify-between gap-2">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <Badge tone=BadgeTone::Navy>{type_label}</Badge>
                                                        <Badge tone=tone>{st_label}</Badge>
                                                    </div>
                                                    <div class="flex flex-wrap gap-1.5">
                                                        <Button variant=ButtonVariant::Primary class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| ask_confirm.run(("notice", nid_a.clone(), "approved", "Approve this notice for public visibility?".into()))>"Approve"</Button>
                                                        <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| ask_confirm.run(("notice", nid_r.clone(), "rejected", "Reject this notice? It will stay private to the creator and admins.".into()))>"Reject"</Button>
                                                        <Button variant=ButtonVariant::Danger class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| ask_confirm.run(("notice", nid_rm.clone(), "removed", "Remove this notice from the board?".into()))>"Remove"</Button>
                                                    </div>
                                                </div>
                                                <p class="font-semibold text-sm text-[#0F172A]">{title}</p>
                                                <p class="text-xs text-[#475569] line-clamp-2">{content}</p>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    "events" => {
                        let list = events.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="calendar" title="No events" description="All platform events will appear here for moderation." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|ev| {
                                        let st_label = ev.status_label();
                                        let tone = match ev.status.as_str() {
                                            "published" => BadgeTone::Success,
                                            "pending_approval" => BadgeTone::Warning,
                                            "suspended" | "cancelled" => BadgeTone::Danger,
                                            _ => BadgeTone::Neutral,
                                        };
                                        let eid_pub = ev.id.clone();
                                        let eid_sus = ev.id.clone();
                                        let eid_can = ev.id.clone();
                                        let eid_del = ev.id.clone();
                                        let title = ev.title;
                                        let reg_label = if ev.registration_enabled { "Reg Open" } else { "Reg Stopped" };
                                        view! {
                                            <Card class="flex flex-col lg:flex-row lg:items-center justify-between gap-3 p-4">
                                                <div class="min-w-0">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <p class="font-semibold text-sm text-[#0F172A]">{title}</p>
                                                        <Badge tone=tone>{st_label}</Badge>
                                                        <Badge tone=BadgeTone::Neutral>{reg_label}</Badge>
                                                    </div>
                                                    <p class="text-xs text-[#64748B]">{ev.event_date} " · " {ev.venue} " · By " {ev.organizer_name}</p>
                                                </div>
                                                <div class="flex flex-wrap gap-1.5 shrink-0">
                                                    <Button variant=ButtonVariant::Primary class="py-1 px-2.5 text-xs"
                                                        on:click=move |_| ask_confirm.run(("event", eid_pub.clone(), "published", "Publish / restore this event and open registrations?".into()))>"Publish/Restore"</Button>
                                                    <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs text-amber-700"
                                                        on:click=move |_| ask_confirm.run(("event", eid_sus.clone(), "suspended", "Suspend this event? Registrations stop and participants will be notified.".into()))>"Suspend"</Button>
                                                    <Button variant=ButtonVariant::Danger class="py-1 px-2.5 text-xs"
                                                        on:click=move |_| ask_confirm.run(("event", eid_can.clone(), "cancelled", "Cancel this event? Registrations stop immediately and participants will be notified.".into()))>"Cancel"</Button>
                                                    <Button variant=ButtonVariant::Danger class="py-1 px-2.5 text-xs"
                                                        on:click=move |_| ask_confirm.run(("event_delete", eid_del.clone(), "deleted", "Permanently delete this event record?".into()))>"Delete"</Button>
                                                </div>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    "moderation" => {
                        let list = reports.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="shield" title="Moderation queue empty" description="User reports and reported messages appear here." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|r| {
                                        let is_msg = r.target_type == "message";
                                        let rid_view = r.id.clone();
                                        let rid_res = r.id.clone();
                                        let rid_dis = r.id.clone();
                                        let date = r.short_date();
                                        let st = r.status;
                                        view! {
                                            <Card class="p-4 space-y-2">
                                                <div class="flex flex-wrap items-center justify-between gap-2">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <Badge tone=BadgeTone::Blue>{r.target_type}</Badge>
                                                        <Badge tone=BadgeTone::Warning>{st}</Badge>
                                                        <span class="text-xs text-[#64748B]">{date}</span>
                                                    </div>
                                                    <div class="flex flex-wrap gap-1.5">
                                                        {if is_msg {
                                                            view! {
                                                                <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs"
                                                                    on:click=move |_| inspect_reported_message.run(rid_view.clone())>"Audited View"</Button>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span></span> }.into_any()
                                                        }}
                                                        <Button variant=ButtonVariant::Primary class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| update_report.run((rid_res.clone(), "resolved"))>"Resolve"</Button>
                                                        <Button variant=ButtonVariant::Secondary class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| update_report.run((rid_dis.clone(), "dismissed"))>"Dismiss"</Button>
                                                    </div>
                                                </div>
                                                <p class="text-sm font-semibold text-[#0F172A]">{r.reason}</p>
                                                {if !r.details.is_empty() { view! { <p class="text-xs text-[#475569]">{r.details}</p> }.into_any() } else { view! { <span></span> }.into_any() }}
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    "settings" => view! {
                        <Card>
                            <h2 class="text-base font-semibold text-[#0F172A] mb-1">"Platform-Wide Controls"</h2>
                            <p class="text-xs text-[#64748B] mb-4">"Changes take effect immediately inside PostgreSQL RLS policies and triggers."</p>
                            <form class="space-y-4" on:submit=on_save_settings>
                                <label class="flex items-center justify-between gap-4 rounded-lg border border-[#E2E8F0] p-3.5 cursor-pointer">
                                    <div>
                                        <p class="text-sm font-medium text-[#0F172A]">"Student Custom Notice Submissions"</p>
                                        <p class="text-xs text-[#64748B]">"Allow students to submit custom notices into the approval queue."</p>
                                    </div>
                                    <input type="checkbox" class="h-5 w-5 accent-[#172554]"
                                        prop:checked=move || settings.get().student_custom_notices_enabled
                                        on:change=move |ev| settings.update(|s| s.student_custom_notices_enabled = event_target_checked(&ev)) />
                                </label>
                                <label class="flex items-center justify-between gap-4 rounded-lg border border-[#E2E8F0] p-3.5 cursor-pointer">
                                    <div>
                                        <p class="text-sm font-medium text-[#0F172A]">"Official Notice Publishing (Verified Teachers)"</p>
                                        <p class="text-xs text-[#64748B]">"Admins can always publish even when disabled."</p>
                                    </div>
                                    <input type="checkbox" class="h-5 w-5 accent-[#172554]"
                                        prop:checked=move || settings.get().official_notice_publishing_enabled
                                        on:change=move |ev| settings.update(|s| s.official_notice_publishing_enabled = event_target_checked(&ev)) />
                                </label>
                                <label class="flex items-center justify-between gap-4 rounded-lg border border-[#E2E8F0] p-3.5 cursor-pointer">
                                    <div>
                                        <p class="text-sm font-medium text-[#0F172A]">"Platform-Wide Event Publishing"</p>
                                        <p class="text-xs text-[#64748B]">"Disable to stop new verified-teacher event publications immediately."</p>
                                    </div>
                                    <input type="checkbox" class="h-5 w-5 accent-[#172554]"
                                        prop:checked=move || settings.get().event_publishing_enabled
                                        on:change=move |ev| settings.update(|s| s.event_publishing_enabled = event_target_checked(&ev)) />
                                </label>
                                <label class="flex items-center justify-between gap-4 rounded-lg border border-[#E2E8F0] p-3.5 cursor-pointer">
                                    <div>
                                        <p class="text-sm font-medium text-[#0F172A]">"Platform-Wide Messaging"</p>
                                        <p class="text-xs text-[#64748B]">"Disable to suspend private messages and new connection requests globally."</p>
                                    </div>
                                    <input type="checkbox" class="h-5 w-5 accent-[#172554]"
                                        prop:checked=move || settings.get().messaging_enabled
                                        on:change=move |ev| settings.update(|s| s.messaging_enabled = event_target_checked(&ev)) />
                                </label>
                                <FormField label="Audit Log Reason" id="settings-reason">
                                    <input id="settings-reason" type="text" placeholder="e.g., Emergency freeze during exams" class=INPUT_CLASS
                                        prop:value=move || settings_reason.get()
                                        on:input=move |ev| settings_reason.set(event_target_value(&ev)) />
                                </FormField>
                                <Button button_type="submit" loading=settings_saving>"Save Platform Controls"</Button>
                            </form>
                        </Card>
                    }.into_any(),
                    "audit" => {
                        let list = audit_logs.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="shield" title="No audit logs yet" description="Every admin moderation action is recorded immutably here." /> }.into_any()
                        } else {
                            view! {
                                <Card class="p-0 overflow-x-auto">
                                    <table class="min-w-full divide-y divide-[#E2E8F0] text-xs">
                                        <thead class="bg-[#F8FAFC] text-left font-semibold text-[#475569]">
                                            <tr>
                                                <th class="px-4 py-3">"Timestamp"</th>
                                                <th class="px-4 py-3">"Action"</th>
                                                <th class="px-4 py-3">"Target"</th>
                                                <th class="px-4 py-3">"Reason"</th>
                                            </tr>
                                        </thead>
                                        <tbody class="divide-y divide-[#E2E8F0] bg-white">
                                            {list.into_iter().map(|l| {
                                                let ts = l.short_timestamp();
                                                let target = l.target_user_id.or(l.target_content_id).unwrap_or_else(|| "platform".into());
                                                view! {
                                                    <tr>
                                                        <td class="px-4 py-2.5 whitespace-nowrap text-[#64748B]">{ts}</td>
                                                        <td class="px-4 py-2.5"><Badge tone=BadgeTone::Navy>{l.action_type}</Badge></td>
                                                        <td class="px-4 py-2.5 font-mono text-[11px] text-[#475569]">{target}</td>
                                                        <td class="px-4 py-2.5 text-[#0F172A]">{l.reason}</td>
                                                    </tr>
                                                }
                                            }).collect_view()}
                                        </tbody>
                                    </table>
                                </Card>
                            }.into_any()
                        }
                    }
                    _ => {
                        let s = stats.get();
                        view! {
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                <StatCard label="Total Students" value=s.total_students tone=BadgeTone::Navy />
                                <StatCard label="Total Teachers" value=s.total_teachers tone=BadgeTone::Blue />
                                <StatCard label="Verified Teachers" value=s.verified_teachers tone=BadgeTone::Success />
                                <StatCard label="Pending Teacher Requests" value=s.pending_teacher_requests tone=BadgeTone::Warning />
                                <StatCard label="Suspended / Blocked" value=s.suspended_blocked_count tone=BadgeTone::Danger />
                                <StatCard label="Pending Student Notices" value=s.pending_student_notices tone=BadgeTone::Warning />
                                <StatCard label="Published Events" value=s.published_events tone=BadgeTone::Success />
                                <StatCard label="Pending Event Proposals" value=s.pending_events tone=BadgeTone::Sky />
                                <StatCard label="Pending Moderation Reports" value=s.pending_reports tone=BadgeTone::Danger />
                            </div>
                        }.into_any()
                    }
                }}
            </Show>

            <ConfirmDialog
                open=confirm_open
                title="Confirm Admin Action"
                description=Signal::derive(move || confirm_desc.get())
                confirm_label="Confirm"
                on_confirm=execute_confirmed
            />

            <Modal open=msg_modal_open title="Audited Reported Message">
                {move || match reviewed_msg.get() {
                    Some(m) => {
                        let ts = m.short_timestamp();
                        view! {
                            <div class="space-y-3 text-sm">
                                <Alert tone=AlertTone::Info>"This access has been permanently recorded in admin_audit_logs."</Alert>
                                <p class="rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] p-3 text-[#0F172A]">{m.content}</p>
                                <p class="text-xs text-[#64748B]">"Sent at " {ts}</p>
                            </div>
                        }.into_any()
                    }
                    None => view! { <div></div> }.into_any(),
                }}
            </Modal>
        </Show>
    }
}

#[component]
fn StatCard(label: &'static str, value: i32, tone: BadgeTone) -> impl IntoView {
    view! {
        <Card class="flex flex-col gap-2">
            <Badge tone=tone>{label}</Badge>
            <p class="text-3xl font-bold tracking-tight text-[#0F172A]">{value}</p>
        </Card>
    }
}
