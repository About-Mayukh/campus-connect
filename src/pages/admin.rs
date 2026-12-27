use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, PageHeader,
    Spinner, INPUT_CLASS,
};
use crate::models::{AdminStats, CampusEvent, ModerationReport, Notice, Profile};
use crate::supabase;

const ROLES: &[&str] = &[
    "student",
    "club_admin",
    "faculty",
    "college_admin",
    "super_admin",
];

#[component]
pub fn AdminPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };

    let tab = RwSignal::new("overview".to_string()); // overview | users | events | notices | moderation
    let reload_key = RwSignal::new(0u32);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);

    let stats = RwSignal::new(AdminStats::default());
    let users = RwSignal::new(Vec::<Profile>::new());
    let user_search = RwSignal::new(String::new());
    let events = RwSignal::new(Vec::<CampusEvent>::new());
    let notices = RwSignal::new(Vec::<Notice>::new());
    let reports = RwSignal::new(Vec::<ModerationReport>::new());

    Effect::new(move |_| {
        if !is_admin() {
            loading.set(false);
            return;
        }
        let _ = reload_key.get();
        let current_tab = tab.get();
        let uq = user_search.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match current_tab.as_str() {
                "users" => match supabase::admin_list_users(&uq).await {
                    Ok(list) => users.set(list),
                    Err(e) => error.set(Some(e)),
                },
                "events" => match supabase::admin_list_all_events().await {
                    Ok(list) => events.set(list),
                    Err(e) => error.set(Some(e)),
                },
                "notices" => match supabase::list_notices("all", "").await {
                    Ok(list) => notices.set(list),
                    Err(e) => error.set(Some(e)),
                },
                "moderation" => match supabase::admin_list_reports().await {
                    Ok(list) => reports.set(list),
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

    let update_user = Callback::new(
        move |(uid, role, verified, suspended): (String, String, bool, bool)| {
            spawn_local(async move {
                match supabase::admin_update_user(&uid, &role, verified, suspended).await {
                    Ok(_) => {
                        toast.success("User updated.");
                        reload_key.update(|k| *k += 1);
                    }
                    Err(e) => toast.error(e),
                }
            });
        },
    );

    let set_event_status = Callback::new(move |(eid, status): (String, &'static str)| {
        spawn_local(async move {
            match supabase::admin_set_event_status(&eid, status).await {
                Ok(_) => {
                    toast.success(format!("Event marked {status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let delete_event = Callback::new(move |eid: String| {
        spawn_local(async move {
            match supabase::delete_event(&eid).await {
                Ok(_) => {
                    toast.info("Event removed.");
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let toggle_pin_notice = Callback::new(move |(nid, next_pinned): (String, bool)| {
        spawn_local(async move {
            match supabase::toggle_pin_notice(&nid, next_pinned).await {
                Ok(_) => {
                    toast.info(if next_pinned { "Notice pinned." } else { "Notice unpinned." });
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let delete_notice = Callback::new(move |nid: String| {
        spawn_local(async move {
            match supabase::delete_notice(&nid).await {
                Ok(_) => {
                    toast.info("Notice deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let update_report = Callback::new(move |(rid, status, note): (String, &'static str, &'static str)| {
        spawn_local(async move {
            match supabase::admin_update_report(&rid, status, note).await {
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
            title="Admin Dashboard"
            subtitle="Manage users, roles, event approvals, official notices, and moderation reports."
        />

        <Show
            when=is_admin
            fallback=|| view! {
                <Alert tone=AlertTone::Error title="Access denied">
                    "This section is restricted to College Admin and Super Admin accounts. Every administrative operation is also enforced by PostgreSQL Row Level Security."
                </Alert>
            }
        >
            <div class="mb-6 flex flex-wrap items-center justify-between gap-3 border-b border-[#E2E8F0] pb-3">
                <div class="flex flex-wrap gap-2">
                    {[
                        ("overview", "Overview"),
                        ("users", "Users"),
                        ("events", "Events"),
                        ("notices", "Notices"),
                        ("moderation", "Moderation"),
                    ].into_iter().map(|(id, label)| {
                        let active = move || tab.get() == id;
                        view! {
                            <button
                                type="button"
                                on:click=move |_| tab.set(id.to_string())
                                class=move || {
                                    if active() {
                                        "rounded-lg bg-[#172554] px-3.5 py-2 text-xs font-medium text-white shadow-sm cursor-pointer"
                                    } else {
                                        "rounded-lg border border-[#E2E8F0] bg-white px-3.5 py-2 text-xs font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                                    }
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()}
                </div>
                <Button variant=ButtonVariant::Secondary class="py-1.5 px-3 text-xs" on:click=move |_| reload_key.update(|k| *k += 1)>
                    <Icon name="refresh" class="w-4 h-4" />
                    "Refresh"
                </Button>
            </div>

            <Show when=move || error.get().is_some()>
                <div class="mb-4">
                    <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
                </div>
            </Show>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-12 flex justify-center"><Spinner label="Loading admin data..." /></div> }
            >
                {move || match tab.get().as_str() {
                    "users" => {
                        let list = users.get();
                        view! {
                            <div class="space-y-4">
                                <Card class="p-4">
                                    <input
                                        type="search"
                                        placeholder="Search users by name, email, or department..."
                                        class=INPUT_CLASS
                                        prop:value=move || user_search.get()
                                        on:input=move |ev| user_search.set(event_target_value(&ev))
                                    />
                                </Card>
                                {if list.is_empty() {
                                    view! { <EmptyState icon="users" title="No users found" description="Try another search query." /> }.into_any()
                                } else {
                                    view! {
                                        <div class="space-y-3">
                                            {list.into_iter().map(|u| {
                                                let uid_role = u.id.clone();
                                                let uid_ver = u.id.clone();
                                                let uid_sus = u.id.clone();
                                                let cur_role = u.role.clone();
                                                let cur_role_ver = u.role.clone();
                                                let cur_role_sus = u.role.clone();
                                                let is_ver = u.is_verified;
                                                let is_sus = u.is_suspended;
                                                view! {
                                                    <Card class="flex flex-col lg:flex-row lg:items-center justify-between gap-4 p-4">
                                                        <div class="min-w-0">
                                                            <div class="flex flex-wrap items-center gap-2">
                                                                <p class="font-semibold text-sm text-[#0F172A]">{u.full_name}</p>
                                                                {if is_ver {
                                                                    view! { <Badge tone=BadgeTone::Success>"Verified"</Badge> }.into_any()
                                                                } else {
                                                                    view! { <Badge tone=BadgeTone::Warning>"Unverified"</Badge> }.into_any()
                                                                }}
                                                                {if is_sus {
                                                                    view! { <Badge tone=BadgeTone::Danger>"Suspended"</Badge> }.into_any()
                                                                } else {
                                                                    view! { <span></span> }.into_any()
                                                                }}
                                                            </div>
                                                            <p class="text-xs text-[#64748B] truncate">{u.email} " · " {u.department}</p>
                                                        </div>
                                                        <div class="flex flex-wrap items-center gap-2 shrink-0">
                                                            <select
                                                                aria-label="Account role"
                                                                class="rounded-lg border border-[#E2E8F0] bg-white px-2.5 py-1.5 text-xs text-[#0F172A]"
                                                                prop:value=cur_role
                                                                on:change=move |ev| {
                                                                    let next_role = event_target_value(&ev);
                                                                    update_user.run((uid_role.clone(), next_role, is_ver, is_sus));
                                                                }
                                                            >
                                                                {ROLES.iter().map(|r| view! { <option value=*r>{*r}</option> }).collect_view()}
                                                            </select>
                                                            <Button
                                                                variant=ButtonVariant::Secondary
                                                                class="py-1.5 px-2.5 text-xs"
                                                                on:click=move |_| update_user.run((uid_ver.clone(), cur_role_ver.clone(), !is_ver, is_sus))
                                                            >
                                                                {if is_ver { "Unverify" } else { "Verify" }}
                                                            </Button>
                                                            <Button
                                                                variant=if is_sus { ButtonVariant::Primary } else { ButtonVariant::Danger }
                                                                class="py-1.5 px-2.5 text-xs"
                                                                on:click=move |_| update_user.run((uid_sus.clone(), cur_role_sus.clone(), is_ver, !is_sus))
                                                            >
                                                                {if is_sus { "Unsuspend" } else { "Suspend" }}
                                                            </Button>
                                                        </div>
                                                    </Card>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                    "events" => {
                        let list = events.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="calendar" title="No events submitted" description="Submitted campus events will appear here for review." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|ev| {
                                        let eid_app = ev.id.clone();
                                        let eid_rej = ev.id.clone();
                                        let eid_del = ev.id.clone();
                                        let st = ev.status;
                                        let tone = match st.as_str() {
                                            "approved" => BadgeTone::Success,
                                            "pending" => BadgeTone::Warning,
                                            _ => BadgeTone::Danger,
                                        };
                                        view! {
                                            <Card class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 p-4">
                                                <div class="min-w-0">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <p class="font-semibold text-sm text-[#0F172A]">{ev.title}</p>
                                                        <Badge tone=tone>{st}</Badge>
                                                    </div>
                                                    <p class="text-xs text-[#64748B]">{ev.event_date} " · " {ev.venue} " · By " {ev.organizer_name}</p>
                                                </div>
                                                <div class="flex flex-wrap gap-2 shrink-0">
                                                    <Button
                                                        variant=ButtonVariant::Primary
                                                        class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| set_event_status.run((eid_app.clone(), "approved"))
                                                    >"Approve"</Button>
                                                    <Button
                                                        variant=ButtonVariant::Secondary
                                                        class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| set_event_status.run((eid_rej.clone(), "rejected"))
                                                    >"Reject"</Button>
                                                    <Button
                                                        variant=ButtonVariant::Danger
                                                        class="py-1.5 px-2.5 text-xs"
                                                        on:click=move |_| delete_event.run(eid_del.clone())
                                                    >"Delete"</Button>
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
                        view! {
                            <div class="space-y-4">
                                <div class="flex justify-end">
                                    <A
                                        href="/notices"
                                        attr:class="inline-flex items-center gap-1.5 rounded-lg bg-[#172554] px-3.5 py-2 text-xs font-medium text-white"
                                    >
                                        <Icon name="plus" class="w-4 h-4" />
                                        "Publish New Notice"
                                    </A>
                                </div>
                                {if list.is_empty() {
                                    view! { <EmptyState icon="megaphone" title="No notices" description="Publish official notices from the Notice Board." /> }.into_any()
                                } else {
                                    view! {
                                        <div class="space-y-3">
                                            {list.into_iter().map(|n| {
                                                let nid_pin = n.id.clone();
                                                let nid_del = n.id.clone();
                                                let pinned = n.is_pinned;
                                                let date = n.short_date();
                                                let cat = n.category_label();
                                                view! {
                                                    <Card class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 p-4">
                                                        <div class="min-w-0">
                                                            <div class="flex flex-wrap items-center gap-2">
                                                                <p class="font-semibold text-sm text-[#0F172A]">{n.title}</p>
                                                                <Badge tone=BadgeTone::Blue>{cat}</Badge>
                                                                {if pinned {
                                                                    view! { <Badge tone=BadgeTone::Navy>"Pinned"</Badge> }.into_any()
                                                                } else {
                                                                    view! { <span></span> }.into_any()
                                                                }}
                                                            </div>
                                                            <p class="text-xs text-[#64748B]">{date}</p>
                                                        </div>
                                                        <div class="flex gap-2 shrink-0">
                                                            <Button
                                                                variant=ButtonVariant::Secondary
                                                                class="py-1.5 px-2.5 text-xs"
                                                                on:click=move |_| toggle_pin_notice.run((nid_pin.clone(), !pinned))
                                                            >{if pinned { "Unpin" } else { "Pin" }}</Button>
                                                            <Button
                                                                variant=ButtonVariant::Danger
                                                                class="py-1.5 px-2.5 text-xs"
                                                                on:click=move |_| delete_notice.run(nid_del.clone())
                                                            >"Delete"</Button>
                                                        </div>
                                                    </Card>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                    "moderation" => {
                        let list = reports.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="shield" title="Moderation queue empty" description="No inappropriate content reports have been submitted." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|r| {
                                        let rid_res = r.id.clone();
                                        let rid_dis = r.id.clone();
                                        let date = r.short_date();
                                        let st = r.status;
                                        let tone = match st.as_str() {
                                            "resolved" => BadgeTone::Success,
                                            "dismissed" => BadgeTone::Neutral,
                                            _ => BadgeTone::Warning,
                                        };
                                        view! {
                                            <Card class="p-4 space-y-2">
                                                <div class="flex flex-wrap items-center justify-between gap-2">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <Badge tone=BadgeTone::Blue>{r.target_type}</Badge>
                                                        <Badge tone=tone>{st}</Badge>
                                                        <span class="text-xs text-[#64748B]">{date}</span>
                                                    </div>
                                                    <div class="flex gap-2">
                                                        <Button
                                                            variant=ButtonVariant::Primary
                                                            class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| update_report.run((rid_res.clone(), "resolved", "Reviewed and resolved by admin."))
                                                        >"Resolve"</Button>
                                                        <Button
                                                            variant=ButtonVariant::Secondary
                                                            class="py-1 px-2.5 text-xs"
                                                            on:click=move |_| update_report.run((rid_dis.clone(), "dismissed", "Dismissed after review."))
                                                        >"Dismiss"</Button>
                                                    </div>
                                                </div>
                                                <p class="text-sm font-semibold text-[#0F172A]">{r.reason}</p>
                                                {if !r.details.is_empty() {
                                                    view! { <p class="text-xs text-[#475569]">{r.details}</p> }.into_any()
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    _ => {
                        let s = stats.get();
                        view! {
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                <StatCard label="Registered Students" value=s.profiles_count tone=BadgeTone::Navy />
                                <StatCard label="Total Events" value=s.events_count tone=BadgeTone::Blue />
                                <StatCard label="Pending Event Approvals" value=s.pending_events_count tone=BadgeTone::Warning />
                                <StatCard label="Official Notices" value=s.notices_count tone=BadgeTone::Sky />
                                <StatCard label="Lost & Found Reports" value=s.lost_found_count tone=BadgeTone::Neutral />
                                <StatCard label="Project Applications" value=s.applications_count tone=BadgeTone::Success />
                                <StatCard label="Pending Moderation Reports" value=s.pending_reports_count tone=BadgeTone::Danger />
                            </div>
                        }.into_any()
                    }
                }}
            </Show>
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
