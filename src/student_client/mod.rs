use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField,
    PageHeader, Spinner, INPUT_CLASS,
};
use crate::models::{notice_category_label, Notice, PlatformSettings};
use crate::supabase;

const CATEGORIES: &[&str] = &[
    "general",
    "academic",
    "department",
    "examination",
    "placement",
    "holiday",
];

/// Student Custom Notice submission & personal approval tracker.
/// Every submission enters `pending_approval` and stays private until an admin approves it.
#[component]
pub fn SubmitCustomNoticePage() -> impl IntoView {
    let toast = use_toast();

    let title = RwSignal::new(String::new());
    let category = RwSignal::new("general".to_string());
    let content = RwSignal::new(String::new());
    let saving = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);

    let settings = RwSignal::new(PlatformSettings::default());
    let my_notices = RwSignal::new(Vec::<Notice>::new());
    let loading = RwSignal::new(true);
    let reload_key = RwSignal::new(0u32);

    Effect::new(move |_| {
        let _ = reload_key.get();
        loading.set(true);
        spawn_local(async move {
            if let Ok(s) = supabase::get_platform_settings().await {
                settings.set(s);
            }
            if let Ok(list) = supabase::list_notices("all", "", true).await {
                my_notices.set(list);
            }
            loading.set(false);
        });
    });

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let t = title.get().trim().to_string();
        let c = content.get().trim().to_string();
        if t.len() < 3 {
            error.set(Some("Title must be at least 3 characters.".into()));
            return;
        }
        if c.len() < 10 {
            error.set(Some("Content must be at least 10 characters.".into()));
            return;
        }

        let payload = serde_json::json!({
            "title": t,
            "content": c,
            "category": category.get(),
            "notice_type": "student_custom",
            "approval_status": "pending_approval",
            "is_pinned": false,
        });
        saving.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::create_notice(&payload).await {
                Ok(_) => {
                    title.set(String::new());
                    content.set(String::new());
                    toast.success("Custom notice submitted for admin approval.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => error.set(Some(err)),
            }
            saving.set(false);
        });
    };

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
        <PageHeader
            title="Submit Custom Notice"
            subtitle="Student notices remain private under Pending Approval until reviewed by an administrator."
        />

        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <Card>
                <h2 class="text-base font-semibold text-[#0F172A] mb-3">"New Custom Notice"</h2>
                <Show when=move || !settings.get().student_custom_notices_enabled>
                    <div class="mb-4">
                        <Alert tone=AlertTone::Warning title="Submissions paused">
                            "Student custom notice submissions are currently disabled by an administrator."
                        </Alert>
                    </div>
                </Show>

                <form class="space-y-4" on:submit=on_submit>
                    <Show when=move || error.get().is_some()>
                        <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
                    </Show>
                    <FormField label="Title" id="cn-title">
                        <input id="cn-title" type="text" required class=INPUT_CLASS
                            prop:value=move || title.get()
                            on:input=move |ev| title.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="Category" id="cn-cat">
                        <select id="cn-cat" class=INPUT_CLASS
                            prop:value=move || category.get()
                            on:change=move |ev| category.set(event_target_value(&ev))>
                            {CATEGORIES.iter().map(|c| view! {
                                <option value=*c>{notice_category_label(c)}</option>
                            }).collect_view()}
                        </select>
                    </FormField>
                    <FormField label="Details" id="cn-content">
                        <textarea id="cn-content" rows="4" required class=INPUT_CLASS
                            prop:value=move || content.get()
                            on:input=move |ev| content.set(event_target_value(&ev))></textarea>
                    </FormField>
                    <Alert tone=AlertTone::Info>
                        "Your notice will be sent with status Pending Approval. Only admins and you can view it until approved."
                    </Alert>
                    <Button
                        button_type="submit"
                        loading=saving
                        disabled=Signal::derive(move || !settings.get().student_custom_notices_enabled)
                    >
                        <Icon name="plus" class="w-4 h-4" />
                        "Submit for Approval"
                    </Button>
                </form>
            </Card>

            <Card>
                <h2 class="text-base font-semibold text-[#0F172A] mb-3">"My Submitted Notices"</h2>
                <Show
                    when=move || !loading.get()
                    fallback=|| view! { <Spinner label="Loading your notices..." /> }
                >
                    {move || {
                        let list = my_notices.get();
                        if list.is_empty() {
                            view! {
                                <EmptyState
                                    icon="megaphone"
                                    title="No submissions yet"
                                    description="Your submitted custom notices and their approval status will appear here."
                                />
                            }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|n| {
                                        let tone = match n.approval_status.as_str() {
                                            "approved" => BadgeTone::Success,
                                            "pending_approval" => BadgeTone::Warning,
                                            "rejected" | "removed" => BadgeTone::Danger,
                                            _ => BadgeTone::Neutral,
                                        };
                                        let status_label = n.status_label();
                                        let date = n.short_date();
                                        let id = n.id;
                                        let note = n.moderation_note;
                                        view! {
                                            <div class="rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] p-3.5 text-sm space-y-1.5">
                                                <div class="flex flex-wrap items-center justify-between gap-2">
                                                    <Badge tone=tone>{status_label}</Badge>
                                                    <span class="text-xs text-[#64748B]">{date}</span>
                                                </div>
                                                <p class="font-semibold text-[#0F172A]">{n.title}</p>
                                                <p class="text-xs text-[#475569] line-clamp-2">{n.content}</p>
                                                {note.map(|m| view! {
                                                    <p class="text-xs text-amber-800 bg-amber-50 border border-amber-200 rounded px-2 py-1">
                                                        "Admin note: " {m}
                                                    </p>
                                                })}
                                                <div class="pt-1 flex justify-end">
                                                    <Button
                                                        variant=ButtonVariant::Ghost
                                                        class="py-1 px-2 text-xs text-rose-600"
                                                        on:click=move |_| on_delete.run(id.clone())
                                                    >"Delete"</Button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}
                </Show>
            </Card>
        </div>
    }
}
