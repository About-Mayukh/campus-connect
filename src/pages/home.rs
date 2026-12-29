use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::ui::{Badge, BadgeTone, Card, Spinner};
use crate::models::{CampusEvent, Notice};
use crate::supabase::{self, app_href};

#[component]
pub fn HomePage() -> impl IntoView {
    let auth = use_auth();
    let navigate = use_navigate();
    let search_q = RwSignal::new(String::new());

    let events = RwSignal::new(Vec::<CampusEvent>::new());
    let notices = RwSignal::new(Vec::<Notice>::new());
    let loading = RwSignal::new(true);

    Effect::new(move |_| {
        if !auth.configured.get() {
            loading.set(false);
            return;
        }
        loading.set(true);
        spawn_local(async move {
            if let Ok(list) = supabase::list_events("all", "", false).await {
                events.set(list.into_iter().take(4).collect());
            }
            if let Ok(list) = supabase::list_notices("all", "", false).await {
                notices.set(list.into_iter().take(4).collect());
            }
            loading.set(false);
        });
    });

    let on_search = move |ev: SubmitEvent| {
        ev.prevent_default();
        let q = search_q.get().trim().to_string();
        if q.is_empty() {
            navigate("/events", Default::default());
        } else {
            navigate(&format!("/events?q={q}"), Default::default());
        }
    };

    view! {
        <div class="space-y-6">
            // Welcome Hero + Search Bar
            <div class="rounded-2xl bg-[#172554] px-6 py-8 text-white shadow-sm sm:px-8">
                <h1 class="text-2xl sm:text-3xl font-bold tracking-tight">
                    {move || match auth.session.get().and_then(|s| s.profile) {
                        Some(p) => format!("Welcome back, {}", p.full_name),
                        None => "Welcome to Campus Connect".to_string(),
                    }}
                </h1>
                <p class="mt-1.5 max-w-2xl text-sm sm:text-base text-slate-200">
                    "One Campus. One Community. Discover events, read official notices, and collaborate across campus."
                </p>

                <form class="mt-5 flex max-w-xl gap-2" on:submit=on_search>
                    <div class="relative flex-1">
                        <Icon name="search" class="w-4 h-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            type="search"
                            placeholder="Search events, workshops, hackathons..."
                            class="w-full rounded-lg bg-white pl-10 pr-4 py-2.5 text-sm text-[#0F172A] placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-[#38BDF8]"
                            prop:value=move || search_q.get()
                            on:input=move |ev| search_q.set(event_target_value(&ev))
                        />
                    </div>
                    <button
                        type="submit"
                        class="rounded-lg bg-[#2563EB] px-4 py-2.5 text-sm font-medium text-white hover:bg-[#1D4ED8] cursor-pointer"
                    >
                        "Search"
                    </button>
                </form>
            </div>

            // Quick Access Links
            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
                <QuickLink href="/events" icon="calendar" title="Events" subtitle="Browse & register" />
                <QuickLink href="/notices" icon="megaphone" title="Notices" subtitle="Official updates" />
                <QuickLink href="/community?tab=lost-found" icon="compass" title="Lost & Found" subtitle="Report & browse" />
                <QuickLink href="/community?tab=skills" icon="code" title="Skill Finder" subtitle="Find teammates" />
            </div>

            // Upcoming Events + Important Notices
            <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                <Card>
                    <div class="mb-4 flex items-center justify-between">
                        <h2 class="text-base font-semibold text-[#0F172A]">"Upcoming Events"</h2>
                        <A href=app_href("/events") attr:class="text-xs font-medium text-[#2563EB] hover:underline">"View all"</A>
                    </div>
                    <Show
                        when=move || !loading.get()
                        fallback=|| view! { <Spinner label="Loading events..." /> }
                    >
                        {move || {
                            let list = events.get();
                            if list.is_empty() {
                                view! {
                                    <p class="text-sm text-[#64748B]">"No approved upcoming events yet."</p>
                                }.into_any()
                            } else {
                                view! {
                                    <ul class="divide-y divide-[#E2E8F0]">
                                        {list.into_iter().map(|ev| view! {
                                            <li class="py-3 first:pt-0 last:pb-0">
                                                <div class="flex items-start justify-between gap-2">
                                                    <div class="min-w-0">
                                                        <p class="truncate text-sm font-medium text-[#0F172A]">{ev.title.clone()}</p>
                                                        <p class="text-xs text-[#64748B] mt-0.5">{ev.event_date.clone()} " · " {ev.venue.clone()}</p>
                                                    </div>
                                                    <Badge tone=BadgeTone::Blue>{ev.category_label()}</Badge>
                                                </div>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }}
                    </Show>
                </Card>

                <Card>
                    <div class="mb-4 flex items-center justify-between">
                        <h2 class="text-base font-semibold text-[#0F172A]">"Important Notices"</h2>
                        <A href=app_href("/notices") attr:class="text-xs font-medium text-[#2563EB] hover:underline">"View all"</A>
                    </div>
                    <Show
                        when=move || !loading.get()
                        fallback=|| view! { <Spinner label="Loading notices..." /> }
                    >
                        {move || {
                            let list = notices.get();
                            if list.is_empty() {
                                view! {
                                    <p class="text-sm text-[#64748B]">"No official notices posted yet."</p>
                                }.into_any()
                            } else {
                                view! {
                                    <ul class="divide-y divide-[#E2E8F0]">
                                        {list.into_iter().map(|n| view! {
                                            <li class="py-3 first:pt-0 last:pb-0">
                                                <div class="flex items-start justify-between gap-2">
                                                    <div class="min-w-0">
                                                        <p class="truncate text-sm font-medium text-[#0F172A]">{n.title.clone()}</p>
                                                        <p class="text-xs text-[#64748B] mt-0.5">{n.short_date()}</p>
                                                    </div>
                                                    {if n.is_pinned {
                                                        view! { <Badge tone=BadgeTone::Navy>"Pinned"</Badge> }.into_any()
                                                    } else {
                                                        view! { <Badge tone=BadgeTone::Neutral>{n.category_label()}</Badge> }.into_any()
                                                    }}
                                                </div>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                }.into_any()
                            }
                        }}
                    </Show>
                </Card>
            </div>
        </div>
    }
}

#[component]
fn QuickLink(
    href: &'static str,
    icon: &'static str,
    title: &'static str,
    subtitle: &'static str,
) -> impl IntoView {
    view! {
        <A
            href=app_href(href)
            attr:class="flex items-center gap-3 rounded-xl border border-[#E2E8F0] bg-white p-4 shadow-sm hover:border-[#2563EB]/40 hover:shadow-md"
        >
            <div class="flex h-10 w-10 shrink-0 items-center justify-center rounded-lg bg-[#172554]/5 text-[#172554]">
                <Icon name=icon class="w-5 h-5" />
            </div>
            <div class="min-w-0">
                <p class="text-sm font-semibold text-[#0F172A] truncate">{title}</p>
                <p class="text-xs text-[#64748B] truncate">{subtitle}</p>
            </div>
        </A>
    }
}
