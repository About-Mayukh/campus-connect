use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use wasm_bindgen::JsCast;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField, Modal,
    Spinner, INPUT_CLASS,
};
use crate::models::{lost_found_category_label, LostFoundItem};
use crate::supabase::{self, app_href};

const ITEM_CATEGORIES: &[&str] = &[
    "electronics",
    "books",
    "keys",
    "clothing",
    "accessories",
    "bag",
    "documents_redacted",
    "other",
];

const IMG_TYPES: &str = "image/jpeg,image/png,image/webp";
const IMG_MAX_BYTES: u32 = 4 * 1024 * 1024;

#[component]
pub fn LostFoundPanel() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let type_filter = RwSignal::new("all".to_string());
    let status_filter = RwSignal::new("open".to_string());
    let search = RwSignal::new(String::new());
    let items = RwSignal::new(Vec::<LostFoundItem>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let reload_key = RwSignal::new(0u32);

    // Create report modal
    let create_open = RwSignal::new(false);
    let f_type = RwSignal::new("lost".to_string());
    let f_name = RwSignal::new(String::new());
    let f_cat = RwSignal::new("electronics".to_string());
    let f_desc = RwSignal::new(String::new());
    let f_location = RwSignal::new(String::new());
    let f_date = RwSignal::new(String::new());
    let f_contact = RwSignal::new("Contact via Campus Connect Messages".to_string());
    let f_photo_url = RwSignal::new(Option::<String>::None);
    let f_uploading = RwSignal::new(false);
    let f_saving = RwSignal::new(false);
    let f_error = RwSignal::new(Option::<String>::None);

    // Report inappropriate listing modal
    let flag_open = RwSignal::new(false);
    let flag_target_id = RwSignal::new(String::new());
    let flag_reason = RwSignal::new("Spam or misleading listing".to_string());
    let flag_details = RwSignal::new(String::new());
    let flag_saving = RwSignal::new(false);

    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };

    Effect::new(move |_| {
        let _ = reload_key.get();
        let t = type_filter.get();
        let st = status_filter.get();
        let q = search.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::list_lost_found(&t, &st, &q).await {
                Ok(list) => items.set(list),
                Err(err) => error.set(Some(err)),
            }
            loading.set(false);
        });
    });

    let on_photo_change = move |ev: Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        f_uploading.set(true);
        spawn_local(async move {
            match supabase::upload_file("lost-found-images", &file, IMG_TYPES, IMG_MAX_BYTES).await
            {
                Ok(url) => {
                    f_photo_url.set(Some(url));
                    toast.success("Photo uploaded.");
                }
                Err(err) => {
                    f_error.set(Some(err.clone()));
                    toast.error(err);
                }
            }
            f_uploading.set(false);
        });
    };

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = f_name.get().trim().to_string();
        let desc = f_desc.get().trim().to_string();
        let loc = f_location.get().trim().to_string();
        let date = f_date.get().trim().to_string();
        if name.len() < 2 {
            f_error.set(Some("Item name must be at least 2 characters.".into()));
            return;
        }
        if desc.len() < 5 {
            f_error.set(Some("Please add a short description.".into()));
            return;
        }
        if loc.len() < 2 || date.is_empty() {
            f_error.set(Some("Approximate location and date are required.".into()));
            return;
        }

        let payload = serde_json::json!({
            "item_name": name,
            "item_category": f_cat.get(),
            "report_type": f_type.get(),
            "description": desc,
            "photo_url": f_photo_url.get(),
            "location": loc,
            "item_date": date,
            "contact_method": f_contact.get().trim(),
        });

        f_saving.set(true);
        f_error.set(None);
        spawn_local(async move {
            match supabase::create_lost_found(&payload).await {
                Ok(_) => {
                    f_name.set(String::new());
                    f_desc.set(String::new());
                    f_location.set(String::new());
                    f_photo_url.set(None);
                    create_open.set(false);
                    toast.success("Report submitted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => f_error.set(Some(err)),
            }
            f_saving.set(false);
        });
    };

    let on_status = Callback::new(move |(id, next_status): (String, &'static str)| {
        spawn_local(async move {
            match supabase::update_lost_found_status(&id, next_status).await {
                Ok(_) => {
                    toast.success(format!("Marked as {next_status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let on_delete = Callback::new(move |id: String| {
        spawn_local(async move {
            match supabase::delete_lost_found(&id).await {
                Ok(_) => {
                    toast.info("Report deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let on_flag_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let tid = flag_target_id.get();
        let reason = flag_reason.get();
        let details = flag_details.get().trim().to_string();
        flag_saving.set(true);
        spawn_local(async move {
            match supabase::submit_report("lost_found", &tid, &reason, &details).await {
                Ok(_) => {
                    flag_open.set(false);
                    flag_details.set(String::new());
                    toast.success("Report sent to moderators.");
                }
                Err(err) => toast.error(err),
            }
            flag_saving.set(false);
        });
    };

    view! {
        <div class="space-y-5">
            <Card class="space-y-4">
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div class="flex flex-wrap gap-2">
                        <Button
                            on:click=move |_| {
                                f_type.set("lost".to_string());
                                f_error.set(None);
                                create_open.set(true);
                            }
                        >
                            <Icon name="plus" class="w-4 h-4" />
                            "Report Lost Item"
                        </Button>
                        <Button
                            variant=ButtonVariant::Secondary
                            on:click=move |_| {
                                f_type.set("found".to_string());
                                f_error.set(None);
                                create_open.set(true);
                            }
                        >
                            <Icon name="plus" class="w-4 h-4" />
                            "Report Found Item"
                        </Button>
                    </div>
                </div>

                <div class="flex flex-col sm:flex-row gap-3">
                    <div class="relative flex-1">
                        <Icon name="search" class="w-4 h-4 text-[#64748B] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            type="search"
                            placeholder="Search item, location, or description..."
                            class=format!("{INPUT_CLASS} pl-9")
                            prop:value=move || search.get()
                            on:input=move |ev| search.set(event_target_value(&ev))
                        />
                    </div>
                    <select
                        aria-label="Filter by lost or found"
                        class=format!("{INPUT_CLASS} sm:w-40")
                        prop:value=move || type_filter.get()
                        on:change=move |ev| type_filter.set(event_target_value(&ev))
                    >
                        <option value="all">"Lost & Found"</option>
                        <option value="lost">"Lost Only"</option>
                        <option value="found">"Found Only"</option>
                    </select>
                    <select
                        aria-label="Filter by status"
                        class=format!("{INPUT_CLASS} sm:w-40")
                        prop:value=move || status_filter.get()
                        on:change=move |ev| status_filter.set(event_target_value(&ev))
                    >
                        <option value="open">"Open"</option>
                        <option value="claimed">"Claimed"</option>
                        <option value="resolved">"Resolved"</option>
                        <option value="all">"All Statuses"</option>
                    </select>
                </div>
            </Card>

            <Show when=move || error.get().is_some()>
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </Show>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-10 flex justify-center"><Spinner label="Loading reports..." /></div> }
            >
                {move || {
                    let list = items.get();
                    let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                    let admin = is_admin();
                    if list.is_empty() {
                        view! {
                            <EmptyState
                                icon="compass"
                                title="No reports found"
                                description="No lost or found items match your current filter."
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                                {list.into_iter().map(|it| {
                                    let is_owner = it.reporter_id == my_id || admin;
                                    let type_tone = if it.report_type == "lost" { BadgeTone::Danger } else { BadgeTone::Success };
                                    let type_label = if it.report_type == "lost" { "Lost" } else { "Found" };
                                    let status_tone = match it.status.as_str() {
                                        "open" => BadgeTone::Blue,
                                        "claimed" => BadgeTone::Warning,
                                        _ => BadgeTone::Neutral,
                                    };
                                    let id_resolve = it.id.clone();
                                    let id_claim = it.id.clone();
                                    let id_del = it.id.clone();
                                    let id_flag = it.id.clone();
                                    let profile_href = app_href(&format!("/profiles/{}", it.reporter_id));
                                    let photo = it.photo_url.clone();
                                    let cat_label = it.category_label();
                                    let name = it.item_name;
                                    let desc = it.description;
                                    let loc = it.location;
                                    let date = it.item_date;
                                    let contact = it.contact_method;
                                    let is_open = it.status == "open";
                                    let is_resolved = it.status == "resolved";
                                    let st = it.status;
                                    view! {
                                        <Card class="flex flex-col p-0 overflow-hidden">
                                            {photo.filter(|u| !u.is_empty()).map(|url| view! {
                                                <img src=url alt=name.clone() class="h-36 w-full object-cover" loading="lazy" />
                                            })}
                                            <div class="flex flex-1 flex-col p-5 space-y-2.5">
                                                <div class="flex flex-wrap items-center gap-1.5">
                                                    <Badge tone=type_tone>{type_label}</Badge>
                                                    <Badge tone=status_tone>{st}</Badge>
                                                    <Badge tone=BadgeTone::Neutral>{cat_label}</Badge>
                                                </div>
                                                <h3 class="text-base font-semibold text-[#0F172A]">{name}</h3>
                                                <p class="text-sm text-[#475569] line-clamp-3">{desc}</p>
                                                <div class="text-xs text-[#64748B] space-y-1 pt-1">
                                                    <p class="flex items-center gap-1.5">
                                                        <Icon name="map-pin" class="w-3.5 h-3.5 shrink-0" />
                                                        <span>{loc} " · " {date}</span>
                                                    </p>
                                                    <p class="flex items-center gap-1.5">
                                                        <Icon name="info" class="w-3.5 h-3.5 shrink-0" />
                                                        <span>{contact}</span>
                                                    </p>
                                                </div>
                                                <div class="mt-auto pt-3 border-t border-[#E2E8F0] flex flex-wrap items-center justify-between gap-2 text-xs">
                                                    <A
                                                        href=profile_href
                                                        attr:class="font-medium text-[#2563EB] hover:underline"
                                                    >
                                                        "View Reporter"
                                                    </A>
                                                    <div class="flex items-center gap-1.5">
                                                        {if is_owner {
                                                            view! {
                                                                <>
                                                                    {if is_open {
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class="rounded-md border border-[#E2E8F0] px-2 py-1 text-[#0F172A] hover:bg-slate-50 cursor-pointer"
                                                                                on:click=move |_| on_status.run((id_claim.clone(), "claimed"))
                                                                            >"Claimed"</button>
                                                                        }.into_any()
                                                                    } else {
                                                                        view! { <span></span> }.into_any()
                                                                    }}
                                                                    {if !is_resolved {
                                                                        view! {
                                                                            <button
                                                                                type="button"
                                                                                class="rounded-md bg-emerald-600 px-2 py-1 text-white hover:bg-emerald-700 cursor-pointer"
                                                                                on:click=move |_| on_status.run((id_resolve.clone(), "resolved"))
                                                                            >"Resolve"</button>
                                                                        }.into_any()
                                                                    } else {
                                                                        view! { <span></span> }.into_any()
                                                                    }}
                                                                    <button
                                                                        type="button"
                                                                        aria-label="Delete report"
                                                                        class="rounded-md p-1 text-[#64748B] hover:text-rose-600 cursor-pointer"
                                                                        on:click=move |_| on_delete.run(id_del.clone())
                                                                    >
                                                                        <Icon name="trash" class="w-4 h-4" />
                                                                    </button>
                                                                </>
                                                            }.into_any()
                                                        } else {
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="text-[#64748B] hover:text-rose-600 cursor-pointer"
                                                                    on:click=move |_| {
                                                                        flag_target_id.set(id_flag.clone());
                                                                        flag_open.set(true);
                                                                    }
                                                                >
                                                                    "Report"
                                                                </button>
                                                            }.into_any()
                                                        }}
                                                    </div>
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

            // Create Lost/Found Modal
            <Modal open=create_open title="Submit Lost & Found Report">
                <form class="space-y-3.5 max-h-[75vh] overflow-y-auto pr-1" on:submit=on_create>
                    <Alert tone=AlertTone::Info>
                        "For privacy, do NOT include phone numbers, addresses, or full ID card numbers in your report or photos."
                    </Alert>
                    <Show when=move || f_error.get().is_some()>
                        <Alert tone=AlertTone::Error>{move || f_error.get().unwrap_or_default()}</Alert>
                    </Show>

                    <div class="grid grid-cols-2 gap-3">
                        <FormField label="Report Type" id="lf-type">
                            <select id="lf-type" class=INPUT_CLASS
                                prop:value=move || f_type.get()
                                on:change=move |ev| f_type.set(event_target_value(&ev))>
                                <option value="lost">"Lost Item"</option>
                                <option value="found">"Found Item"</option>
                            </select>
                        </FormField>
                        <FormField label="Category" id="lf-cat">
                            <select id="lf-cat" class=INPUT_CLASS
                                prop:value=move || f_cat.get()
                                on:change=move |ev| f_cat.set(event_target_value(&ev))>
                                {ITEM_CATEGORIES.iter().map(|c| view! {
                                    <option value=*c>{lost_found_category_label(c)}</option>
                                }).collect_view()}
                            </select>
                        </FormField>
                    </div>

                    <FormField label="Item Name" id="lf-name">
                        <input id="lf-name" type="text" required placeholder="e.g., Black Wireless Earbuds" class=INPUT_CLASS
                            prop:value=move || f_name.get()
                            on:input=move |ev| f_name.set(event_target_value(&ev)) />
                    </FormField>

                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                        <FormField label="Approximate Location" id="lf-loc">
                            <input id="lf-loc" type="text" required placeholder="e.g., Library 2nd Floor" class=INPUT_CLASS
                                prop:value=move || f_location.get()
                                on:input=move |ev| f_location.set(event_target_value(&ev)) />
                        </FormField>
                        <FormField label="Date" id="lf-date">
                            <input id="lf-date" type="date" required class=INPUT_CLASS
                                prop:value=move || f_date.get()
                                on:input=move |ev| f_date.set(event_target_value(&ev)) />
                        </FormField>
                    </div>

                    <FormField label="Description" id="lf-desc">
                        <textarea id="lf-desc" rows="3" required class=INPUT_CLASS
                            placeholder="Color, distinguishing marks, or how to verify ownership..."
                            prop:value=move || f_desc.get()
                            on:input=move |ev| f_desc.set(event_target_value(&ev))></textarea>
                    </FormField>

                    <FormField label="Safe Contact Method" id="lf-contact">
                        <input id="lf-contact" type="text" class=INPUT_CLASS
                            prop:value=move || f_contact.get()
                            on:input=move |ev| f_contact.set(event_target_value(&ev)) />
                    </FormField>

                    <FormField label="Photo (optional, JPEG/PNG/WebP ≤ 4 MB)" id="lf-photo">
                        <input id="lf-photo" type="file" accept="image/jpeg,image/png,image/webp" class="text-xs text-[#64748B]"
                            on:change=on_photo_change />
                        <Show when=move || f_uploading.get()>
                            <Spinner label="Uploading photo..." />
                        </Show>
                    </FormField>

                    <div class="flex justify-end gap-2 pt-2">
                        <Button variant=ButtonVariant::Secondary on:click=move |_| create_open.set(false)>"Cancel"</Button>
                        <Button button_type="submit" loading=f_saving>"Submit Report"</Button>
                    </div>
                </form>
            </Modal>

            // Flag Inappropriate Listing Modal
            <Modal open=flag_open title="Report Listing">
                <form class="space-y-4" on:submit=on_flag_submit>
                    <FormField label="Reason" id="flag-reason">
                        <select id="flag-reason" class=INPUT_CLASS
                            prop:value=move || flag_reason.get()
                            on:change=move |ev| flag_reason.set(event_target_value(&ev))>
                            <option value="Spam or misleading listing">"Spam or misleading listing"</option>
                            <option value="Exposes private phone/ID information">"Exposes private phone/ID information"</option>
                            <option value="Inappropriate content">"Inappropriate content"</option>
                            <option value="Other">"Other"</option>
                        </select>
                    </FormField>
                    <FormField label="Details (optional)" id="flag-details">
                        <textarea id="flag-details" rows="3" class=INPUT_CLASS
                            prop:value=move || flag_details.get()
                            on:input=move |ev| flag_details.set(event_target_value(&ev))></textarea>
                    </FormField>
                    <div class="flex justify-end gap-2">
                        <Button variant=ButtonVariant::Secondary on:click=move |_| flag_open.set(false)>"Cancel"</Button>
                        <Button button_type="submit" variant=ButtonVariant::Danger loading=flag_saving>"Send Report"</Button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
