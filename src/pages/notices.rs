use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_query_map;
use wasm_bindgen::JsCast;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField, Modal,
    PageHeader, Spinner, VerifiedTeacherBadge, INPUT_CLASS,
};
use crate::models::{notice_category_label, Notice};
use crate::supabase;

const CATEGORIES: &[&str] = &[
    "all",
    "examination",
    "academic",
    "department",
    "placement",
    "holiday",
    "general",
    "emergency",
];

const PDF_TYPES: &str = "application/pdf";
const PDF_MAX_BYTES: u32 = 10 * 1024 * 1024;

#[component]
pub fn NoticesPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let query = use_query_map();

    let category = RwSignal::new("all".to_string());
    let search = RwSignal::new(query.get_untracked().get("q").unwrap_or_default());
    let notices = RwSignal::new(Vec::<Notice>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let reload_key = RwSignal::new(0u32);

    let create_open = RwSignal::new(false);
    let n_title = RwSignal::new(String::new());
    let n_content = RwSignal::new(String::new());
    let n_cat = RwSignal::new("general".to_string());
    let n_pinned = RwSignal::new(false);
    let n_pdf_url = RwSignal::new(Option::<String>::None);
    let n_pdf_name = RwSignal::new(Option::<String>::None);
    let n_uploading = RwSignal::new(false);
    let n_saving = RwSignal::new(false);
    let n_error = RwSignal::new(Option::<String>::None);

    let can_publish = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.can_publish_notices())
            .unwrap_or(false)
    };

    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };

    Effect::new(move |_| {
        let _ = reload_key.get();
        let cat = category.get();
        let q = search.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::list_notices(&cat, &q, false).await {
                Ok(list) => notices.set(list),
                Err(err) => error.set(Some(err)),
            }
            loading.set(false);
        });
    });

    let on_pdf_change = move |ev: Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };
        let file_name = file.name();

        n_uploading.set(true);
        spawn_local(async move {
            match supabase::upload_file("notice-attachments", &file, PDF_TYPES, PDF_MAX_BYTES).await
            {
                Ok(url) => {
                    n_pdf_url.set(Some(url));
                    n_pdf_name.set(Some(file_name));
                    toast.success("PDF attachment uploaded.");
                }
                Err(err) => {
                    n_error.set(Some(err.clone()));
                    toast.error(err);
                }
            }
            n_uploading.set(false);
        });
    };

    let on_publish = move |ev: SubmitEvent| {
        ev.prevent_default();
        let title = n_title.get().trim().to_string();
        let content = n_content.get().trim().to_string();
        if title.len() < 3 {
            n_error.set(Some("Title must be at least 3 characters.".into()));
            return;
        }
        if content.len() < 10 {
            n_error.set(Some("Notice content must be at least 10 characters.".into()));
            return;
        }

        let payload = serde_json::json!({
            "title": title,
            "content": content,
            "category": n_cat.get(),
            "notice_type": "official",
            "approval_status": "approved",
            "is_pinned": n_pinned.get(),
            "attachment_url": n_pdf_url.get(),
            "attachment_name": n_pdf_name.get(),
        });
        n_saving.set(true);
        n_error.set(None);
        spawn_local(async move {
            match supabase::create_notice(&payload).await {
                Ok(_) => {
                    n_title.set(String::new());
                    n_content.set(String::new());
                    n_pinned.set(false);
                    n_pdf_url.set(None);
                    n_pdf_name.set(None);
                    create_open.set(false);
                    toast.success("Official notice published.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => n_error.set(Some(err)),
            }
            n_saving.set(false);
        });
    };

    let on_toggle_pin = Callback::new(move |(id, next_pinned): (String, bool)| {
        spawn_local(async move {
            match supabase::toggle_pin_notice(&id, next_pinned).await {
                Ok(_) => {
                    toast.info(if next_pinned {
                        "Notice pinned."
                    } else {
                        "Notice unpinned."
                    });
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let on_delete = Callback::new(move |id: String| {
        spawn_local(async move {
            match supabase::delete_notice(&id).await {
                Ok(_) => {
                    toast.info("Notice deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    view! {
        <div class="mb-6 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <PageHeader
                title="Official Notice Board"
                subtitle="Verified academic, examination, department, placement, and emergency announcements."
            />
            <Show when=can_publish>
                <Button on:click=move |_| {
                    n_error.set(None);
                    create_open.set(true);
                }>
                    <Icon name="plus" class="w-4 h-4" />
                    "Publish Notice"
                </Button>
            </Show>
        </div>

        <Card class="mb-6 flex flex-col sm:flex-row gap-3">
            <div class="relative flex-1">
                <Icon name="search" class="w-4 h-4 text-[#64748B] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                <input
                    type="search"
                    placeholder="Search notices..."
                    class=format!("{INPUT_CLASS} pl-9")
                    prop:value=move || search.get()
                    on:input=move |ev| search.set(event_target_value(&ev))
                />
            </div>
            <select
                aria-label="Filter notices by category"
                class=format!("{INPUT_CLASS} sm:w-48")
                prop:value=move || category.get()
                on:change=move |ev| category.set(event_target_value(&ev))
            >
                {CATEGORIES.iter().map(|c| {
                    let label = if *c == "all" { "All Categories" } else { notice_category_label(c) };
                    view! { <option value=*c>{label}</option> }
                }).collect_view()}
            </select>
        </Card>

        <Show when=move || error.get().is_some()>
            <div class="mb-4">
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </div>
        </Show>

        <Show
            when=move || !loading.get()
            fallback=|| view! { <div class="py-12 flex justify-center"><Spinner label="Loading official notices..." /></div> }
        >
            {move || {
                let list = notices.get();
                let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                let admin = is_admin();
                let publisher = can_publish();
                if list.is_empty() {
                    view! {
                        <EmptyState
                            icon="megaphone"
                            title="No notices published"
                            description="Official announcements from faculty and campus administrators will appear here."
                        />
                    }.into_any()
                } else {
                    view! {
                        <div class="space-y-4">
                            {list.into_iter().map(|n| {
                                let tone = match n.category.as_str() {
                                    "emergency" => BadgeTone::Danger,
                                    "examination" => BadgeTone::Warning,
                                    "placement" => BadgeTone::Success,
                                    _ => BadgeTone::Blue,
                                };
                                let can_manage = admin || (publisher && n.author_id == my_id);
                                let id_pin = n.id.clone();
                                let id_del = n.id.clone();
                                let is_pinned = n.is_pinned;
                                let date_str = n.short_date();
                                let cat_label = n.category_label();
                                let n_title = n.title;
                                let n_content = n.content;
                                let n_att_url = n.attachment_url;
                                let n_att_name = n.attachment_name;
                                let author_label = n.author.as_ref().map(|a| a.full_name.clone());
                                let author_verified_teacher = n.author.as_ref().map(|a| a.is_verified_teacher()).unwrap_or(false);
                                let author_verified = n.author.as_ref().map(|a| a.is_verified).unwrap_or(false);
                                view! {
                                    <Card class=if is_pinned { "border-l-4 border-l-[#172554]" } else { "" }>
                                        <div class="flex flex-wrap items-start justify-between gap-3">
                                            <div class="min-w-0 flex-1">
                                                <div class="flex flex-wrap items-center gap-2 mb-2">
                                                    {if is_pinned {
                                                        view! {
                                                            <Badge tone=BadgeTone::Navy>
                                                                <Icon name="pin" class="w-3 h-3" />
                                                                "Pinned"
                                                            </Badge>
                                                        }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                    <Badge tone=tone>{cat_label}</Badge>
                                                    <span class="text-xs text-[#64748B]">{date_str}</span>
                                                </div>
                                                <h3 class="text-lg font-semibold text-[#0F172A]">{n_title}</h3>
                                                <p class="mt-2 whitespace-pre-line text-sm text-[#475569]">{n_content}</p>
                                            </div>
                                            {if can_manage {
                                                view! {
                                                    <div class="flex items-center gap-1 shrink-0">
                                                        <Button
                                                            variant=ButtonVariant::Ghost
                                                            class="px-2.5 py-1.5 text-xs"
                                                            on:click=move |_| on_toggle_pin.run((id_pin.clone(), !is_pinned))
                                                        >
                                                            <Icon name="pin" class="w-4 h-4" />
                                                            {if is_pinned { "Unpin" } else { "Pin" }}
                                                        </Button>
                                                        <Button
                                                            variant=ButtonVariant::Ghost
                                                            class="px-2.5 py-1.5 text-xs text-rose-600"
                                                            on:click=move |_| on_delete.run(id_del.clone())
                                                        >
                                                            <Icon name="trash" class="w-4 h-4" />
                                                        </Button>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                        </div>

                                        <div class="mt-4 pt-3 border-t border-[#E2E8F0] flex flex-wrap items-center justify-between gap-3 text-xs">
                                            <div class="flex items-center gap-2 text-[#64748B]">
                                                <span>
                                                    {match author_label {
                                                        Some(name) => format!("Published by {name}"),
                                                        None => "Official Campus Notice".to_string(),
                                                    }}
                                                </span>
                                                {if author_verified_teacher {
                                                    view! { <VerifiedTeacherBadge /> }.into_any()
                                                } else if author_verified {
                                                    view! { <Badge tone=BadgeTone::Success>"Verified Author"</Badge> }.into_any()
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                            </div>
                                            {n_att_url.map(|url| {
                                                let name = n_att_name.unwrap_or_else(|| "Download PDF".to_string());
                                                view! {
                                                    <a
                                                        href=url
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        class="inline-flex items-center gap-1.5 rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] px-3 py-1.5 font-medium text-[#172554] hover:bg-slate-100"
                                                    >
                                                        <Icon name="paperclip" class="w-3.5 h-3.5" />
                                                        <span>{name}</span>
                                                    </a>
                                                }
                                            })}
                                        </div>
                                    </Card>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }
            }}
        </Show>

        // Publish Notice Modal (faculty & admins only)
        <Modal open=create_open title="Publish Official Notice">
            <form class="space-y-4" on:submit=on_publish>
                <Show when=move || n_error.get().is_some()>
                    <Alert tone=AlertTone::Error>{move || n_error.get().unwrap_or_default()}</Alert>
                </Show>

                <FormField label="Title" id="notice-title">
                    <input id="notice-title" type="text" required class=INPUT_CLASS
                        prop:value=move || n_title.get()
                        on:input=move |ev| n_title.set(event_target_value(&ev)) />
                </FormField>

                <FormField label="Category" id="notice-cat">
                    <select id="notice-cat" class=INPUT_CLASS
                        prop:value=move || n_cat.get()
                        on:change=move |ev| n_cat.set(event_target_value(&ev))>
                        {CATEGORIES.iter().filter(|c| **c != "all").map(|c| {
                            view! { <option value=*c>{notice_category_label(c)}</option> }
                        }).collect_view()}
                    </select>
                </FormField>

                <FormField label="Notice Content" id="notice-content">
                    <textarea id="notice-content" rows="4" required class=INPUT_CLASS
                        prop:value=move || n_content.get()
                        on:input=move |ev| n_content.set(event_target_value(&ev))></textarea>
                </FormField>

                <FormField label="PDF Attachment (optional, ≤ 10 MB)" id="notice-pdf">
                    <input id="notice-pdf" type="file" accept="application/pdf" class="text-xs text-[#64748B]"
                        on:change=on_pdf_change />
                    <Show when=move || n_uploading.get()>
                        <Spinner label="Uploading PDF..." />
                    </Show>
                    <Show when=move || n_pdf_name.get().is_some()>
                        <p class="text-xs text-emerald-700">
                            "Attached: " {move || n_pdf_name.get().unwrap_or_default()}
                        </p>
                    </Show>
                </FormField>

                <label class="flex items-center gap-2.5 text-sm text-[#0F172A] cursor-pointer">
                    <input
                        type="checkbox"
                        class="h-4 w-4 rounded border-[#E2E8F0] accent-[#172554]"
                        prop:checked=move || n_pinned.get()
                        on:change=move |ev| n_pinned.set(event_target_checked(&ev))
                    />
                    <span>"Pin this notice to the top of the board"</span>
                </label>

                <div class="flex justify-end gap-2 pt-2">
                    <Button variant=ButtonVariant::Secondary on:click=move |_| create_open.set(false)>"Cancel"</Button>
                    <Button button_type="submit" loading=n_saving>"Publish Notice"</Button>
                </div>
            </form>
        </Modal>
    }
}
