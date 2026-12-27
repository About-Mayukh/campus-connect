use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{Alert, AlertTone, Badge, BadgeTone};
use crate::supabase;

const NAV_ITEMS: &[(&str, &str, &str)] = &[
    ("/", "Home", "home"),
    ("/events", "Events", "calendar"),
    ("/community", "Community", "users"),
    ("/messages", "Messages", "message"),
    ("/profile", "Profile", "user"),
];

#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let location = use_location();
    let navigate = use_navigate();
    let signing_out = RwSignal::new(false);
    let unread_count = RwSignal::new(0i32);

    Effect::new(move |_| {
        if auth.session.get().is_some() {
            spawn_local(async move {
                if let Ok(c) = supabase::unread_notification_count().await {
                    unread_count.set(c);
                }
            });
        } else {
            unread_count.set(0);
        }
    });

    let on_sign_out = Callback::new(move |_| {
        signing_out.set(true);
        let nav = navigate.clone();
        spawn_local(async move {
            match supabase::sign_out().await {
                Ok(_) => {
                    auth.session.set(None);
                    auth.db_error.set(None);
                    toast.info("Signed out.");
                    nav("/auth/login", Default::default());
                }
                Err(e) => toast.error(e),
            }
            signing_out.set(false);
        });
    });

    view! {
        <div class="min-h-screen bg-[#F8FAFC] text-[#0F172A] flex flex-col md:flex-row">
            // Desktop Sidebar
            <aside class="hidden md:flex md:w-64 md:flex-col md:fixed md:inset-y-0 border-r border-[#E2E8F0] bg-white">
                <div class="flex items-center gap-3 px-4 py-5 border-b border-[#E2E8F0]">
                    <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl bg-[#172554] text-white shadow-sm">
                        <Icon name="graduation-cap" class="w-5 h-5" />
                    </div>
                    <div class="min-w-0">
                        <p class="text-base font-bold tracking-tight text-[#172554] leading-tight">
                            "Campus Connect"
                        </p>
                        <p class="text-[11px] text-[#64748B] whitespace-nowrap">"One Campus. One Community."</p>
                    </div>
                </div>

                <nav class="flex-1 space-y-1 px-3 py-4" aria-label="Primary navigation">
                    {NAV_ITEMS.iter().map(|(href, label, icon)| {
                        let href = *href;
                        let label = *label;
                        let icon = *icon;
                        let is_active = move || {
                            let path = location.pathname.get();
                            if href == "/" {
                                path == "/"
                            } else {
                                path == href || path.starts_with(&format!("{href}/"))
                            }
                        };
                        view! {
                            <A
                                href=href
                                attr:class=move || {
                                    if is_active() {
                                        "flex items-center gap-3 rounded-lg bg-[#172554] px-3.5 py-2.5 text-sm font-medium text-white shadow-sm"
                                    } else {
                                        "flex items-center gap-3 rounded-lg px-3.5 py-2.5 text-sm font-medium text-[#64748B] hover:bg-[#F1F5F9] hover:text-[#0F172A]"
                                    }
                                }
                            >
                                <Icon name=icon class="w-5 h-5 shrink-0" />
                                <span class="flex-1">{label}</span>
                                {if href == "/messages" {
                                    view! {
                                        <Show when=move || { unread_count.get() > 0 }>
                                            <span class="rounded-full bg-[#38BDF8] px-2 py-0.5 text-[11px] font-bold text-[#0F172A]">
                                                {move || unread_count.get()}
                                            </span>
                                        </Show>
                                    }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                            </A>
                        }
                    }).collect_view()}

                    <div class="pt-4 mt-4 border-t border-[#E2E8F0]">
                        <p class="px-3.5 mb-1.5 text-[11px] font-semibold uppercase tracking-wider text-[#64748B]">
                            "Campus Board"
                        </p>
                        <A
                            href="/notices"
                            attr:class=move || {
                                let path = location.pathname.get();
                                if path == "/notices" || path.starts_with("/notices/") {
                                    "flex items-center gap-3 rounded-lg bg-[#172554] px-3.5 py-2.5 text-sm font-medium text-white shadow-sm"
                                } else {
                                    "flex items-center gap-3 rounded-lg px-3.5 py-2.5 text-sm font-medium text-[#64748B] hover:bg-[#F1F5F9] hover:text-[#0F172A]"
                                }
                            }
                        >
                            <Icon name="megaphone" class="w-5 h-5 shrink-0" />
                            <span>"Official Notices"</span>
                        </A>
                    </div>

                    <Show when=move || {
                        auth.session.get()
                            .and_then(|s| s.profile)
                            .map(|p| p.is_admin())
                            .unwrap_or(false)
                    }>
                        <div class="pt-4 mt-4 border-t border-[#E2E8F0]">
                            <p class="px-3.5 mb-1.5 text-[11px] font-semibold uppercase tracking-wider text-[#64748B]">
                                "Administration"
                            </p>
                            <A
                                href="/admin"
                                attr:class=move || {
                                    let path = location.pathname.get();
                                    if path == "/admin" || path.starts_with("/admin/") {
                                        "flex items-center gap-3 rounded-lg bg-[#2563EB] px-3.5 py-2.5 text-sm font-medium text-white shadow-sm"
                                    } else {
                                        "flex items-center gap-3 rounded-lg px-3.5 py-2.5 text-sm font-medium text-[#64748B] hover:bg-[#F1F5F9] hover:text-[#0F172A]"
                                    }
                                }
                            >
                                <Icon name="shield" class="w-5 h-5 shrink-0" />
                                <span>"Admin Dashboard"</span>
                            </A>
                        </div>
                    </Show>
                </nav>

                <div class="border-t border-[#E2E8F0] p-4">
                    <Show
                        when=move || auth.session.get().is_some()
                        fallback=|| view! {
                            <div class="flex flex-col gap-2">
                                <A
                                    href="/auth/login"
                                    attr:class="flex items-center justify-center gap-2 rounded-lg bg-[#172554] px-3.5 py-2 text-sm font-medium text-white hover:bg-[#1E3A8A]"
                                >
                                    <Icon name="log-in" class="w-4 h-4" />
                                    <span>"Sign In"</span>
                                </A>
                                <A
                                    href="/auth/register"
                                    attr:class="flex items-center justify-center rounded-lg border border-[#E2E8F0] bg-white px-3.5 py-2 text-sm font-medium text-[#0F172A] hover:bg-[#F8FAFC]"
                                >
                                    "Create Account"
                                </A>
                            </div>
                        }
                    >
                        {move || {
                            let session = auth.session.get();
                            let (name, email, role_label, initials) = match session {
                                Some(s) => match s.profile {
                                    Some(p) => (p.full_name.clone(), p.email.clone(), p.role_label(), p.initials()),
                                    None => ("Student".to_string(), s.email, "Pending Setup", "ST".to_string()),
                                },
                                None => ("Student".to_string(), String::new(), "Student", "ST".to_string()),
                            };
                            view! {
                                <div class="flex items-center gap-3 mb-3">
                                    <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#2563EB]/10 text-xs font-bold text-[#172554]">
                                        {initials}
                                    </div>
                                    <div class="min-w-0 flex-1">
                                        <p class="truncate text-sm font-semibold text-[#0F172A]">{name}</p>
                                        <p class="truncate text-xs text-[#64748B]">{email}</p>
                                    </div>
                                </div>
                                <div class="flex items-center justify-between gap-2">
                                    <Badge tone=BadgeTone::Blue>{role_label}</Badge>
                                    <button
                                        type="button"
                                        disabled=move || signing_out.get()
                                        on:click=move |_| on_sign_out.run(())
                                        class="inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium text-[#64748B] hover:bg-slate-100 hover:text-rose-600 cursor-pointer"
                                    >
                                        <Icon name="log-out" class="w-4 h-4" />
                                        <span>"Sign Out"</span>
                                    </button>
                                </div>
                            }
                        }}
                    </Show>
                </div>
            </aside>

            // Mobile Top Header
            <header class="md:hidden sticky top-0 z-30 flex items-center justify-between border-b border-[#E2E8F0] bg-white px-4 py-3">
                <A href="/" attr:class="flex items-center gap-2.5">
                    <div class="flex h-8 w-8 items-center justify-center rounded-lg bg-[#172554] text-white">
                        <Icon name="graduation-cap" class="w-4 h-4" />
                    </div>
                    <span class="text-sm font-bold text-[#172554]">"Campus Connect"</span>
                </A>
                <Show
                    when=move || auth.session.get().is_some()
                    fallback=|| view! {
                        <A
                            href="/auth/login"
                            attr:class="rounded-lg bg-[#172554] px-3 py-1.5 text-xs font-medium text-white"
                        >
                            "Sign In"
                        </A>
                    }
                >
                    <button
                        type="button"
                        disabled=move || signing_out.get()
                        on:click=move |_| on_sign_out.run(())
                        class="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-[#64748B] hover:bg-slate-100"
                    >
                        <Icon name="log-out" class="w-4 h-4" />
                        <span>"Logout"</span>
                    </button>
                </Show>
            </header>

            // Main Content
            <main class="flex-1 md:pl-64 pb-20 md:pb-8">
                <div class="mx-auto max-w-6xl px-4 py-6 sm:px-6 lg:px-8">
                    <Show when=move || !auth.configured.get()>
                        <div class="mb-5">
                            <Alert tone=AlertTone::Warning title="Supabase configuration missing">
                                "Add SUPABASE_URL and SUPABASE_PUBLISHABLE_KEY to your .env file (see .env.example), then rebuild with Trunk."
                            </Alert>
                        </div>
                    </Show>

                    <Show when=move || auth.db_error.get().is_some()>
                        <div class="mb-5">
                            <Alert tone=AlertTone::Warning title="Database setup check">
                                <span class="break-words">
                                    {move || auth.db_error.get().unwrap_or_default()}
                                </span>
                                " Run supabase/schema.sql and supabase/rls.sql in your Supabase SQL Editor."
                            </Alert>
                        </div>
                    </Show>

                    {children()}
                </div>
            </main>

            // Mobile Bottom Navigation Bar
            <nav
                class="md:hidden fixed bottom-0 inset-x-0 z-30 grid grid-cols-5 border-t border-[#E2E8F0] bg-white"
                aria-label="Mobile navigation"
            >
                {NAV_ITEMS.iter().map(|(href, label, icon)| {
                    let href = *href;
                    let label = *label;
                    let icon = *icon;
                    let is_active = move || {
                        let path = location.pathname.get();
                        if href == "/" {
                            path == "/"
                        } else {
                            path == href || path.starts_with(&format!("{href}/"))
                        }
                    };
                    view! {
                        <A
                            href=href
                            attr:class=move || {
                                if is_active() {
                                    "flex flex-col items-center justify-center gap-0.5 py-2.5 text-[11px] font-semibold text-[#172554]"
                                } else {
                                    "flex flex-col items-center justify-center gap-0.5 py-2.5 text-[11px] font-medium text-[#64748B]"
                                }
                            }
                        >
                            <Icon name=icon class="w-5 h-5" />
                            <span>{label}</span>
                        </A>
                    }
                }).collect_view()}
            </nav>
        </div>
    }
}
