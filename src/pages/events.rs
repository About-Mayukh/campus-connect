use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;
use std::collections::HashMap;
use wasm_bindgen::JsCast;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField, Modal,
    PageHeader, Spinner, INPUT_CLASS,
};
use crate::models::{event_category_label, CampusEvent, EventRegistration};
use crate::supabase;

const CATEGORIES: &[&str] = &[
    "all",
    "hackathon",
    "workshop",
    "technical",
    "cultural",
    "sports",
    "seminar",
    "club",
];

const BANNER_TYPES: &str = "image/jpeg,image/png,image/webp";
const BANNER_MAX_BYTES: u32 = 5 * 1024 * 1024;

#[component]
pub fn EventsPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let query = use_query_map();

    let tab = RwSignal::new("all".to_string()); // all | registered | saved | mine
    let category = RwSignal::new("all".to_string());
    let search = RwSignal::new(query.get_untracked().get("q").unwrap_or_default());

    let events = RwSignal::new(Vec::<CampusEvent>::new());
    let regs = RwSignal::new(HashMap::<String, EventRegistration>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let reload_key = RwSignal::new(0u32);

    let selected_event = RwSignal::new(Option::<CampusEvent>::None);
    let detail_open = RwSignal::new(false);
    let action_loading = RwSignal::new(false);

    // Create event modal state
    let create_open = RwSignal::new(false);
    let c_title = RwSignal::new(String::new());
    let c_desc = RwSignal::new(String::new());
    let c_cat = RwSignal::new("workshop".to_string());
    let c_date = RwSignal::new(String::new());
    let c_start = RwSignal::new("10:00".to_string());
    let c_end = RwSignal::new("12:00".to_string());
    let c_venue = RwSignal::new(String::new());
    let c_org = RwSignal::new(String::new());
    let c_deadline = RwSignal::new(String::new());
    let c_max = RwSignal::new(String::new());
    let c_banner_url = RwSignal::new(Option::<String>::None);
    let c_uploading = RwSignal::new(false);
    let c_saving = RwSignal::new(false);
    let c_error = RwSignal::new(Option::<String>::None);

    let can_create = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_active_account())
            .unwrap_or(false)
    };

    let can_publish_directly = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.can_publish_events_directly())
            .unwrap_or(false)
    };

    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };

    // Fetch events + user registrations
    Effect::new(move |_| {
        let _ = reload_key.get();
        let cat = category.get();
        let q = search.get();
        let only_mine = tab.get() == "mine";
        let has_session = auth.session.get().is_some();

        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::list_events(&cat, &q, only_mine).await {
                Ok(list) => events.set(list),
                Err(err) => error.set(Some(err)),
            }
            if has_session {
                if let Ok(rlist) = supabase::list_my_registrations().await {
                    let map: HashMap<String, EventRegistration> =
                        rlist.into_iter().map(|r| (r.event_id.clone(), r)).collect();
                    regs.set(map);
                }
            } else {
                regs.set(HashMap::new());
            }
            loading.set(false);
        });
    });

    let on_register = Callback::new(move |event_id: String| {
        if auth.session.get_untracked().is_none() {
            toast.info("Please sign in to register for events.");
            return;
        }
        action_loading.set(true);
        spawn_local(async move {
            match supabase::register_event(&event_id).await {
                Ok(reg) => {
                    regs.update(|m| {
                        m.insert(event_id, reg);
                    });
                    toast.success("Registered for event!");
                }
                Err(err) => toast.error(err),
            }
            action_loading.set(false);
        });
    });

    let on_cancel = Callback::new(move |event_id: String| {
        action_loading.set(true);
        spawn_local(async move {
            match supabase::cancel_event_registration(&event_id).await {
                Ok(reg) => {
                    regs.update(|m| {
                        m.insert(event_id, reg);
                    });
                    toast.info("Registration cancelled.");
                }
                Err(err) => toast.error(err),
            }
            action_loading.set(false);
        });
    });

    let on_toggle_save = Callback::new(move |(event_id, next_saved): (String, bool)| {
        if auth.session.get_untracked().is_none() {
            toast.info("Please sign in to save events.");
            return;
        }
        spawn_local(async move {
            match supabase::toggle_save_event(&event_id, next_saved).await {
                Ok(reg) => {
                    regs.update(|m| {
                        m.insert(event_id, reg);
                    });
                    toast.info(if next_saved {
                        "Event saved."
                    } else {
                        "Removed from saved."
                    });
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let on_delete_event = Callback::new(move |event_id: String| {
        action_loading.set(true);
        spawn_local(async move {
            match supabase::delete_event(&event_id).await {
                Ok(_) => {
                    detail_open.set(false);
                    toast.info("Event deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
            action_loading.set(false);
        });
    });

    let on_banner_change = move |ev: Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        c_uploading.set(true);
        spawn_local(async move {
            match supabase::upload_file("event-banners", &file, BANNER_TYPES, BANNER_MAX_BYTES)
                .await
            {
                Ok(url) => {
                    c_banner_url.set(Some(url));
                    toast.success("Banner uploaded.");
                }
                Err(err) => {
                    c_error.set(Some(err.clone()));
                    toast.error(err);
                }
            }
            c_uploading.set(false);
        });
    };

    let on_create_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let title = c_title.get().trim().to_string();
        let desc = c_desc.get().trim().to_string();
        let date = c_date.get().trim().to_string();
        let start = c_start.get().trim().to_string();
        let end = c_end.get().trim().to_string();
        let venue = c_venue.get().trim().to_string();
        let org = c_org.get().trim().to_string();

        if title.len() < 3 {
            c_error.set(Some("Event title must be at least 3 characters.".into()));
            return;
        }
        if desc.len() < 10 {
            c_error.set(Some("Description must be at least 10 characters.".into()));
            return;
        }
        if date.is_empty() || venue.is_empty() {
            c_error.set(Some("Date and venue are required.".into()));
            return;
        }
        if end <= start {
            c_error.set(Some("End time must be after start time.".into()));
            return;
        }
        let max_part: Option<i32> = {
            let m = c_max.get().trim().to_string();
            if m.is_empty() {
                None
            } else {
                match m.parse::<i32>() {
                    Ok(v) if v > 0 => Some(v),
                    _ => {
                        c_error.set(Some("Max participants must be a positive number.".into()));
                        return;
                    }
                }
            }
        };
        let deadline_opt = {
            let d = c_deadline.get().trim().to_string();
            if d.is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::Value::String(format!("{d}:00Z"))
            }
        };
        let status = if can_publish_directly() { "published" } else { "pending_approval" };
        let org_name = if org.is_empty() {
            auth.session
                .get_untracked()
                .and_then(|s| s.profile)
                .map(|p| p.full_name)
                .unwrap_or_else(|| "Campus Organizer".to_string())
        } else {
            org
        };

        let payload = serde_json::json!({
            "title": title,
            "description": desc,
            "category": c_cat.get(),
            "event_date": date,
            "start_time": format!("{start}:00"),
            "end_time": format!("{end}:00"),
            "venue": venue,
            "organizer_name": org_name,
            "banner_url": c_banner_url.get(),
            "registration_deadline": deadline_opt,
            "max_participants": max_part,
            "status": status,
        });

        c_saving.set(true);
        c_error.set(None);
        spawn_local(async move {
            match supabase::create_event(&payload).await {
                Ok(_) => {
                    c_title.set(String::new());
                    c_desc.set(String::new());
                    c_venue.set(String::new());
                    c_max.set(String::new());
                    c_banner_url.set(None);
                    create_open.set(false);
                    toast.success(if status == "published" {
                        "Event published!"
                    } else {
                        "Event proposal submitted for admin approval."
                    });
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => c_error.set(Some(err)),
            }
            c_saving.set(false);
        });
    };

    let filtered_events = move || {
        let current_tab = tab.get();
        let all = events.get();
        let reg_map = regs.get();
        match current_tab.as_str() {
            "registered" => all
                .into_iter()
                .filter(|e| {
                    reg_map
                        .get(&e.id)
                        .map(|r| r.status == "registered")
                        .unwrap_or(false)
                })
                .collect::<Vec<_>>(),
            "saved" => all
                .into_iter()
                .filter(|e| reg_map.get(&e.id).map(|r| r.is_saved).unwrap_or(false))
                .collect::<Vec<_>>(),
            _ => all,
        }
    };

    view! {
        <div class="mb-6 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <PageHeader
                title="Campus Event Hub"
                subtitle="Discover hackathons, workshops, seminars, cultural fests, and club activities."
            />
            <Show when=can_create>
                <Button on:click=move |_| {
                    c_error.set(None);
                    create_open.set(true);
                }>
                    <Icon name="plus" class="w-4 h-4" />
                    "Create Event"
                </Button>
            </Show>
        </div>

        // Tabs + Search + Category Filter
        <Card class="mb-6 space-y-4">
            <div class="flex flex-wrap gap-2">
                {move || {
                    let mut tabs = vec![("all", "All Events")];
                    if auth.session.get().is_some() {
                        tabs.push(("registered", "My Registrations"));
                        tabs.push(("saved", "Saved"));
                    }
                    if can_create() {
                        tabs.push(("mine", "My Created"));
                    }
                    tabs.into_iter().map(|(id, label)| {
                        let active = move || tab.get() == id;
                        view! {
                            <button
                                type="button"
                                on:click=move |_| tab.set(id.to_string())
                                class=move || {
                                    if active() {
                                        "rounded-lg bg-[#172554] px-3.5 py-1.5 text-xs font-medium text-white cursor-pointer"
                                    } else {
                                        "rounded-lg bg-[#F8FAFC] border border-[#E2E8F0] px-3.5 py-1.5 text-xs font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                                    }
                                }
                            >
                                {label}
                            </button>
                        }
                    }).collect_view()
                }}
            </div>

            <div class="flex flex-col sm:flex-row gap-3">
                <div class="relative flex-1">
                    <Icon name="search" class="w-4 h-4 text-[#64748B] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                    <input
                        type="search"
                        placeholder="Search events by title, venue, or description..."
                        class=format!("{INPUT_CLASS} pl-9")
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                </div>
                <select
                    aria-label="Filter by event category"
                    class=format!("{INPUT_CLASS} sm:w-48")
                    prop:value=move || category.get()
                    on:change=move |ev| category.set(event_target_value(&ev))
                >
                    {CATEGORIES.iter().map(|c| {
                        let label = if *c == "all" { "All Categories" } else { event_category_label(c) };
                        view! { <option value=*c>{label}</option> }
                    }).collect_view()}
                </select>
            </div>
        </Card>

        <Show when=move || error.get().is_some()>
            <div class="mb-4">
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </div>
        </Show>

        <Show
            when=move || !loading.get()
            fallback=|| view! { <div class="py-12 flex justify-center"><Spinner label="Loading campus events..." /></div> }
        >
            {move || {
                let list = filtered_events();
                if list.is_empty() {
                    view! {
                        <EmptyState
                            icon="calendar"
                            title="No events found"
                            description="There are no matching events right now. Try adjusting filters, or check back as organizers publish upcoming activities."
                        />
                    }.into_any()
                } else {
                    let reg_map = regs.get();
                    view! {
                        <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                            {list.into_iter().map(|ev| {
                                let reg = reg_map.get(&ev.id);
                                let is_reg = reg.map(|r| r.status == "registered").unwrap_or(false);
                                let is_saved = reg.map(|r| r.is_saved).unwrap_or(false);
                                let ev_id = ev.id.clone();
                                let ev_id_save = ev.id.clone();
                                let ev_detail = ev.clone();
                                let ev_banner = ev.banner_url.clone();
                                let ev_cat_label = ev.category_label();
                                let ev_status = ev.status.clone();
                                let ev_title = ev.title.clone();
                                let ev_date = ev.event_date.clone();
                                let ev_time = ev.short_time();
                                let ev_venue = ev.venue.clone();
                                let status_tone = match ev_status.as_str() {
                                    "published" => BadgeTone::Success,
                                    "pending_approval" => BadgeTone::Warning,
                                    "suspended" | "cancelled" => BadgeTone::Danger,
                                    _ => BadgeTone::Neutral,
                                };
                                let is_approved = ev_status == "published" && ev.registration_enabled;
                                view! {
                                    <Card class="flex flex-col p-0 overflow-hidden hover:shadow-md">
                                        {match ev_banner {
                                            Some(url) if !url.is_empty() => view! {
                                                <img src=url alt=ev_title.clone() class="h-36 w-full object-cover" loading="lazy" />
                                            }.into_any(),
                                            _ => view! {
                                                <div class="flex h-28 items-center justify-center bg-[#172554]/5 text-[#172554]">
                                                    <Icon name="calendar" class="w-8 h-8 opacity-60" />
                                                </div>
                                            }.into_any(),
                                        }}
                                        <div class="flex flex-1 flex-col p-5">
                                            <div class="flex items-center justify-between gap-2 mb-2">
                                                <Badge tone=BadgeTone::Blue>{ev_cat_label}</Badge>
                                                {if tab.get() == "mine" {
                                                    view! { <Badge tone=status_tone>{ev_status}</Badge> }.into_any()
                                                } else if is_reg {
                                                    view! { <Badge tone=BadgeTone::Success>"Registered"</Badge> }.into_any()
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                            </div>
                                            <h3 class="text-base font-semibold text-[#0F172A] line-clamp-2">{ev_title}</h3>
                                            <div class="mt-2 space-y-1 text-xs text-[#64748B]">
                                                <p class="flex items-center gap-1.5">
                                                    <Icon name="calendar" class="w-3.5 h-3.5 shrink-0" />
                                                    <span>{ev_date} " · " {ev_time}</span>
                                                </p>
                                                <p class="flex items-center gap-1.5">
                                                    <Icon name="map-pin" class="w-3.5 h-3.5 shrink-0" />
                                                    <span class="truncate">{ev_venue}</span>
                                                </p>
                                            </div>
                                            <div class="mt-auto pt-4 flex items-center gap-2">
                                                <Button
                                                    variant=ButtonVariant::Secondary
                                                    class="flex-1 py-2 text-xs"
                                                    on:click=move |_| {
                                                        selected_event.set(Some(ev_detail.clone()));
                                                        detail_open.set(true);
                                                    }
                                                >
                                                    "Details"
                                                </Button>
                                                <button
                                                    type="button"
                                                    aria-label=if is_saved { "Remove bookmark" } else { "Save event" }
                                                    on:click=move |_| on_toggle_save.run((ev_id_save.clone(), !is_saved))
                                                    class=if is_saved {
                                                        "rounded-lg border border-[#2563EB] bg-[#2563EB]/10 p-2 text-[#2563EB] cursor-pointer"
                                                    } else {
                                                        "rounded-lg border border-[#E2E8F0] bg-white p-2 text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                                                    }
                                                >
                                                    <Icon name="bookmark" class="w-4 h-4" />
                                                </button>
                                                {if is_approved {
                                                    if is_reg {
                                                        view! {
                                                            <Button
                                                                variant=ButtonVariant::Ghost
                                                                class="py-2 px-3 text-xs"
                                                                disabled=action_loading
                                                                on:click=move |_| on_cancel.run(ev_id.clone())
                                                            >
                                                                "Cancel"
                                                            </Button>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <Button
                                                                variant=ButtonVariant::Primary
                                                                class="py-2 px-3 text-xs"
                                                                disabled=action_loading
                                                                on:click=move |_| on_register.run(ev_id.clone())
                                                            >
                                                                "Register"
                                                            </Button>
                                                        }.into_any()
                                                    }
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                            </div>
                                        </div>
                                    </Card>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}
        </Show>

        // Event Details Modal
        <Modal open=detail_open title="Event Details">
            {move || match selected_event.get() {
                None => view! { <div></div> }.into_any(),
                Some(ev) => {
                    let is_reg = regs.get().get(&ev.id).map(|r| r.status == "registered").unwrap_or(false);
                    let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                    let can_delete = is_admin() || (ev.organizer_id == my_id && matches!(ev.status.as_str(), "draft" | "pending_approval"));
                    let is_approved = ev.status == "published" && ev.registration_enabled;
                    let ev_cat_label = ev.category_label();
                    let ev_org_label = format!("By {}", ev.organizer_name);
                    let ev_banner = ev.banner_url;
                    let ev_max = ev.max_participants;
                    let ev_title = ev.title;
                    let ev_desc = ev.description;
                    let ev_date = ev.event_date;
                    let ev_time = format!("{s} – {e}", s = ev.start_time.get(..5).unwrap_or(&ev.start_time), e = ev.end_time.get(..5).unwrap_or(&ev.end_time));
                    let ev_venue = ev.venue;
                    let ev_id_reg = ev.id.clone();
                    let ev_id_del = ev.id;
                    view! {
                        <div class="space-y-4 text-sm">
                            {ev_banner.map(|url| view! {
                                <img src=url alt="Event banner" class="h-44 w-full rounded-xl object-cover" />
                            })}
                            <div>
                                <div class="flex flex-wrap gap-2 mb-2">
                                    <Badge tone=BadgeTone::Blue>{ev_cat_label}</Badge>
                                    <Badge tone=BadgeTone::Navy>{ev_org_label}</Badge>
                                    {ev_max.map(|m| view! {
                                        <Badge tone=BadgeTone::Neutral>{format!("Limit: {m}")}</Badge>
                                    })}
                                </div>
                                <h3 class="text-lg font-bold text-[#0F172A]">{ev_title}</h3>
                                <p class="mt-2 whitespace-pre-line text-[#64748B]">{ev_desc}</p>
                            </div>
                            <dl class="grid grid-cols-2 gap-3 rounded-lg bg-[#F8FAFC] border border-[#E2E8F0] p-3.5 text-xs">
                                <div>
                                    <dt class="font-medium text-[#64748B]">"Date & Time"</dt>
                                    <dd class="mt-0.5 text-[#0F172A]">{ev_date} " · " {ev_time}</dd>
                                </div>
                                <div>
                                    <dt class="font-medium text-[#64748B]">"Venue"</dt>
                                    <dd class="mt-0.5 text-[#0F172A]">{ev_venue}</dd>
                                </div>
                            </dl>
                            <div class="flex flex-wrap justify-between gap-2 pt-2">
                                <div>
                                    {if can_delete {
                                        view! {
                                            <Button
                                                variant=ButtonVariant::Danger
                                                loading=action_loading
                                                on:click=move |_| on_delete_event.run(ev_id_del.clone())
                                            >
                                                <Icon name="trash" class="w-4 h-4" />
                                                "Delete"
                                            </Button>
                                        }.into_any()
                                    } else {
                                        view! { <span></span> }.into_any()
                                    }}
                                </div>
                                {if is_approved {
                                    if is_reg {
                                        view! {
                                            <Button
                                                variant=ButtonVariant::Secondary
                                                loading=action_loading
                                                on:click=move |_| on_cancel.run(ev_id_reg.clone())
                                            >
                                                "Cancel Registration"
                                            </Button>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <Button
                                                variant=ButtonVariant::Primary
                                                loading=action_loading
                                                on:click=move |_| on_register.run(ev_id_reg.clone())
                                            >
                                                "Register Now"
                                            </Button>
                                        }.into_any()
                                    }
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </Modal>

        // Create Event Modal (organizers & admins only)
        <Modal open=create_open title="Create Campus Event">
            <form class="space-y-3.5 max-h-[75vh] overflow-y-auto pr-1" on:submit=on_create_submit>
                <Show when=move || c_error.get().is_some()>
                    <Alert tone=AlertTone::Error>{move || c_error.get().unwrap_or_default()}</Alert>
                </Show>

                <FormField label="Title" id="ev-title">
                    <input id="ev-title" type="text" required class=INPUT_CLASS
                        prop:value=move || c_title.get()
                        on:input=move |ev| c_title.set(event_target_value(&ev)) />
                </FormField>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <FormField label="Category" id="ev-cat">
                        <select id="ev-cat" class=INPUT_CLASS
                            prop:value=move || c_cat.get()
                            on:change=move |ev| c_cat.set(event_target_value(&ev))>
                            {CATEGORIES.iter().filter(|c| **c != "all").map(|c| {
                                view! { <option value=*c>{event_category_label(c)}</option> }
                            }).collect_view()}
                        </select>
                    </FormField>
                    <FormField label="Organizer Name" id="ev-org">
                        <input id="ev-org" type="text" placeholder="e.g., Coding Club" class=INPUT_CLASS
                            prop:value=move || c_org.get()
                            on:input=move |ev| c_org.set(event_target_value(&ev)) />
                    </FormField>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
                    <FormField label="Date" id="ev-date">
                        <input id="ev-date" type="date" required class=INPUT_CLASS
                            prop:value=move || c_date.get()
                            on:input=move |ev| c_date.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="Start Time" id="ev-start">
                        <input id="ev-start" type="time" required class=INPUT_CLASS
                            prop:value=move || c_start.get()
                            on:input=move |ev| c_start.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="End Time" id="ev-end">
                        <input id="ev-end" type="time" required class=INPUT_CLASS
                            prop:value=move || c_end.get()
                            on:input=move |ev| c_end.set(event_target_value(&ev)) />
                    </FormField>
                </div>

                <FormField label="Venue" id="ev-venue">
                    <input id="ev-venue" type="text" required placeholder="e.g., Main Auditorium" class=INPUT_CLASS
                        prop:value=move || c_venue.get()
                        on:input=move |ev| c_venue.set(event_target_value(&ev)) />
                </FormField>

                <FormField label="Description" id="ev-desc">
                    <textarea id="ev-desc" rows="3" required class=INPUT_CLASS
                        prop:value=move || c_desc.get()
                        on:input=move |ev| c_desc.set(event_target_value(&ev))></textarea>
                </FormField>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                    <FormField label="Registration Deadline (optional)" id="ev-deadline">
                        <input id="ev-deadline" type="datetime-local" class=INPUT_CLASS
                            prop:value=move || c_deadline.get()
                            on:input=move |ev| c_deadline.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="Max Participants (optional)" id="ev-max">
                        <input id="ev-max" type="number" min="1" placeholder="Unlimited" class=INPUT_CLASS
                            prop:value=move || c_max.get()
                            on:input=move |ev| c_max.set(event_target_value(&ev)) />
                    </FormField>
                </div>

                <FormField label="Banner Image (optional, JPEG/PNG/WebP ≤ 5 MB)" id="ev-banner">
                    <input id="ev-banner" type="file" accept="image/jpeg,image/png,image/webp" class="text-xs text-[#64748B]"
                        on:change=on_banner_change />
                    <Show when=move || c_uploading.get()>
                        <Spinner label="Uploading banner..." />
                    </Show>
                </FormField>

                <div class="flex justify-end gap-2 pt-2">
                    <Button variant=ButtonVariant::Secondary on:click=move |_| create_open.set(false)>"Cancel"</Button>
                    <Button button_type="submit" loading=c_saving>
                        {move || if can_publish_directly() { "Publish Event" } else { "Submit Proposal for Approval" }}
                    </Button>
                </div>
            </form>
        </Modal>
    }
}
