use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use wasm_bindgen::JsCast;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField,
    PageHeader, Spinner, VerifiedTeacherBadge, INPUT_CLASS,
};
use crate::models::{
    CampusEvent, Notice, PlatformSettings, TeacherVerificationRequest, DEPARTMENTS,
};
use crate::supabase::{self, app_href};

const DOC_TYPES: &str = "application/pdf,image/jpeg,image/png";
const DOC_MAX_BYTES: u32 = 10 * 1024 * 1024;

#[component]
pub fn TeacherDashboardPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let tab = RwSignal::new("overview".to_string()); // overview | verification | notices | events
    let settings = RwSignal::new(PlatformSettings::default());
    let ver_requests = RwSignal::new(Vec::<TeacherVerificationRequest>::new());
    let my_notices = RwSignal::new(Vec::<Notice>::new());
    let my_events = RwSignal::new(Vec::<CampusEvent>::new());
    let loading = RwSignal::new(true);
    let reload_key = RwSignal::new(0u32);

    // Verification request form
    let v_inst = RwSignal::new(String::new());
    let v_dept = RwSignal::new(DEPARTMENTS[0].to_string());
    let v_note = RwSignal::new(String::new());
    let v_doc_path = RwSignal::new(String::new());
    let v_uploading = RwSignal::new(false);
    let v_saving = RwSignal::new(false);
    let v_error = RwSignal::new(Option::<String>::None);

    let is_teacher_or_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_teacher() || p.is_admin())
            .unwrap_or(false)
    };

    let is_verified = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_verified_teacher() || p.is_admin())
            .unwrap_or(false)
    };

    Effect::new(move |_| {
        let _ = reload_key.get();
        if !is_teacher_or_admin() {
            loading.set(false);
            return;
        }
        loading.set(true);
        spawn_local(async move {
            if let Ok(s) = supabase::get_platform_settings().await {
                settings.set(s);
            }
            if let Ok(reqs) = supabase::list_my_teacher_verification_requests().await {
                ver_requests.set(reqs);
            }
            if let Ok(n) = supabase::list_notices("all", "", true).await {
                my_notices.set(n);
            }
            if let Ok(e) = supabase::list_events("all", "", true).await {
                my_events.set(e);
            }
            loading.set(false);
        });
    });

    let on_doc_change = move |ev: Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        v_uploading.set(true);
        spawn_local(async move {
            match supabase::upload_file("teacher-verification-docs", &file, DOC_TYPES, DOC_MAX_BYTES)
                .await
            {
                Ok(path) => {
                    v_doc_path.set(path);
                    toast.success("Verification document uploaded privately.");
                }
                Err(err) => {
                    v_error.set(Some(err.clone()));
                    toast.error(err);
                }
            }
            v_uploading.set(false);
        });
    };

    let on_submit_verification = move |ev: SubmitEvent| {
        ev.prevent_default();
        let inst = v_inst.get().trim().to_string();
        if inst.len() < 2 {
            v_error.set(Some("Institution name is required.".into()));
            return;
        }
        let dept = v_dept.get();
        let note = v_note.get().trim().to_string();
        let doc = v_doc_path.get();

        v_saving.set(true);
        v_error.set(None);
        spawn_local(async move {
            match supabase::submit_teacher_verification(&inst, &dept, &note, &doc).await {
                Ok(_) => {
                    v_inst.set(String::new());
                    v_note.set(String::new());
                    v_doc_path.set(String::new());
                    toast.success("Verification request submitted for admin review.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => v_error.set(Some(err)),
            }
            v_saving.set(false);
        });
    };

    let on_delete_notice = Callback::new(move |id: String| {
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

    let on_delete_event = Callback::new(move |id: String| {
        spawn_local(async move {
            match supabase::delete_event(&id).await {
                Ok(_) => {
                    toast.info("Event deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    view! {
        <PageHeader
            title="Teacher Client Portal"
            subtitle="Manage institutional verification, publish official notices, and create college events."
        />

        <Show
            when=is_teacher_or_admin
            fallback=|| view! {
                <Alert tone=AlertTone::Error title="Teacher access required">
                    "This portal is reserved for Teacher accounts. Students can access their dashboard at Home."
                </Alert>
            }
        >
            // Verification Status Banner
            <div class="mb-6">
                {move || {
                    let profile = auth.session.get().and_then(|s| s.profile);
                    let ver_status = profile.as_ref().map(|p| p.teacher_verification_status.clone()).unwrap_or_default();
                    if is_verified() {
                        view! {
                            <Card class="flex flex-wrap items-center justify-between gap-4 border-l-4 border-l-emerald-600">
                                <div class="space-y-1">
                                    <div class="flex items-center gap-2">
                                        <VerifiedTeacherBadge />
                                        <span class="text-sm font-semibold text-[#0F172A]">"Publishing Unlocked"</span>
                                    </div>
                                    <p class="text-xs text-[#64748B]">
                                        "You can publish official notices and college events directly. Admins retain overriding moderation authority."
                                    </p>
                                </div>
                                <div class="flex flex-wrap gap-2">
                                    <A href=app_href("/notices") attr:class="inline-flex items-center gap-1.5 rounded-lg bg-[#172554] px-3.5 py-2 text-xs font-medium text-white">
                                        <Icon name="megaphone" class="w-4 h-4" />
                                        "Publish Notice"
                                    </A>
                                    <A href=app_href("/events") attr:class="inline-flex items-center gap-1.5 rounded-lg border border-[#E2E8F0] bg-white px-3.5 py-2 text-xs font-medium text-[#0F172A]">
                                        <Icon name="calendar" class="w-4 h-4" />
                                        "Publish Event"
                                    </A>
                                </div>
                            </Card>
                        }.into_any()
                    } else {
                        view! {
                            <Alert tone=AlertTone::Warning title="Teacher Verification Required">
                                {format!("Current status: {}. Unverified teachers cannot publish official notices or events until approved by an administrator.", ver_status)}
                            </Alert>
                        }.into_any()
                    }
                }}
            </div>

            // Tabs
            <div class="mb-6 flex flex-wrap gap-2 border-b border-[#E2E8F0] pb-3">
                {[
                    ("overview", "Overview"),
                    ("verification", "Verification Request"),
                    ("notices", "My Notices"),
                    ("events", "My Events"),
                ].into_iter().map(|(id, label)| {
                    let active = move || tab.get() == id;
                    view! {
                        <button
                            type="button"
                            on:click=move |_| tab.set(id.to_string())
                            class=move || if active() {
                                "rounded-lg bg-[#172554] px-3.5 py-2 text-xs font-medium text-white cursor-pointer"
                            } else {
                                "rounded-lg border border-[#E2E8F0] bg-white px-3.5 py-2 text-xs font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                            }
                        >{label}</button>
                    }
                }).collect_view()}
            </div>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-10 flex justify-center"><Spinner label="Loading teacher portal..." /></div> }
            >
                {move || match tab.get().as_str() {
                    "verification" => view! {
                        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                            <Card>
                                <h2 class="text-base font-semibold text-[#0F172A] mb-2">"Submit Verification Request"</h2>
                                <p class="text-xs text-[#64748B] mb-4">
                                    "Uploaded identity documents are stored in a strictly PRIVATE Supabase bucket readable only by you and administrators."
                                </p>
                                <form class="space-y-4" on:submit=on_submit_verification>
                                    <Show when=move || v_error.get().is_some()>
                                        <Alert tone=AlertTone::Error>{move || v_error.get().unwrap_or_default()}</Alert>
                                    </Show>
                                    <FormField label="Institution / College Name" id="tv-inst">
                                        <input id="tv-inst" type="text" required class=INPUT_CLASS
                                            prop:value=move || v_inst.get()
                                            on:input=move |ev| v_inst.set(event_target_value(&ev)) />
                                    </FormField>
                                    <FormField label="Department" id="tv-dept">
                                        <select id="tv-dept" class=INPUT_CLASS
                                            prop:value=move || v_dept.get()
                                            on:change=move |ev| v_dept.set(event_target_value(&ev))>
                                            {DEPARTMENTS.iter().map(|d| view! { <option value=*d>{*d}</option> }).collect_view()}
                                        </select>
                                    </FormField>
                                    <FormField label="Employee / Faculty Note" id="tv-note">
                                        <input id="tv-note" type="text" placeholder="Designation or faculty reference note" class=INPUT_CLASS
                                            prop:value=move || v_note.get()
                                            on:input=move |ev| v_note.set(event_target_value(&ev)) />
                                    </FormField>
                                    <FormField label="Institutional ID Document (PDF/JPEG/PNG ≤ 10 MB, Private)" id="tv-doc">
                                        <input id="tv-doc" type="file" accept="application/pdf,image/jpeg,image/png" class="text-xs text-[#64748B]"
                                            on:change=on_doc_change />
                                        <Show when=move || v_uploading.get()>
                                            <Spinner label="Uploading privately..." />
                                        </Show>
                                        <Show when=move || !v_doc_path.get().is_empty()>
                                            <p class="text-xs text-emerald-700">"Document uploaded securely."</p>
                                        </Show>
                                    </FormField>
                                    <Button button_type="submit" loading=v_saving>"Submit Request"</Button>
                                </form>
                            </Card>

                            <Card>
                                <h2 class="text-base font-semibold text-[#0F172A] mb-3">"My Verification History"</h2>
                                {move || {
                                    let list = ver_requests.get();
                                    if list.is_empty() {
                                        view! { <EmptyState icon="shield" title="No requests yet" description="Submit institutional details to request Verified Teacher status." /> }.into_any()
                                    } else {
                                        view! {
                                            <div class="space-y-3">
                                                {list.into_iter().map(|r| {
                                                    let tone = match r.status.as_str() {
                                                        "verified" => BadgeTone::Success,
                                                        "pending" => BadgeTone::Warning,
                                                        _ => BadgeTone::Danger,
                                                    };
                                                    let date = r.short_date();
                                                    view! {
                                                        <div class="rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] p-3 text-xs space-y-1">
                                                            <div class="flex items-center justify-between">
                                                                <Badge tone=tone>{r.status}</Badge>
                                                                <span class="text-[#64748B]">{date}</span>
                                                            </div>
                                                            <p class="font-semibold text-[#0F172A]">{r.institution_name} " · " {r.department}</p>
                                                            {r.admin_note.map(|n| view! { <p class="text-[#475569]">"Admin note: " {n}</p> })}
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </Card>
                        </div>
                    }.into_any(),
                    "notices" => {
                        let list = my_notices.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="megaphone" title="No notices created yet" description="Verified teachers can publish official notices from the Notice Board." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|n| {
                                        let status = n.status_label();
                                        let date = n.short_date();
                                        let id = n.id;
                                        view! {
                                            <Card class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 p-4">
                                                <div>
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <p class="font-semibold text-sm text-[#0F172A]">{n.title}</p>
                                                        <Badge tone=BadgeTone::Blue>{status}</Badge>
                                                    </div>
                                                    <p class="text-xs text-[#64748B]">{date}</p>
                                                </div>
                                                <Button variant=ButtonVariant::Danger class="py-1.5 px-2.5 text-xs"
                                                    on:click=move |_| on_delete_notice.run(id.clone())>"Delete"</Button>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    "events" => {
                        let list = my_events.get();
                        if list.is_empty() {
                            view! { <EmptyState icon="calendar" title="No events created yet" description="Verified teachers can publish college events directly from the Event Hub." /> }.into_any()
                        } else {
                            view! {
                                <div class="space-y-3">
                                    {list.into_iter().map(|ev| {
                                        let st_label = ev.status_label();
                                        let id = ev.id;
                                        let mod_reason = ev.moderation_reason;
                                        view! {
                                            <Card class="flex flex-col sm:flex-row sm:items-center justify-between gap-3 p-4">
                                                <div>
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <p class="font-semibold text-sm text-[#0F172A]">{ev.title}</p>
                                                        <Badge tone=BadgeTone::Blue>{st_label}</Badge>
                                                    </div>
                                                    <p class="text-xs text-[#64748B]">{ev.event_date} " · " {ev.venue}</p>
                                                    {mod_reason.map(|r| view! { <p class="text-xs text-rose-700 mt-1">"Admin note: " {r}</p> })}
                                                </div>
                                                <Button variant=ButtonVariant::Danger class="py-1.5 px-2.5 text-xs"
                                                    on:click=move |_| on_delete_event.run(id.clone())>"Delete"</Button>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }
                    }
                    _ => {
                        let s = settings.get();
                        view! {
                            <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
                                <Card>
                                    <p class="text-xs font-medium text-[#64748B]">"My Notices"</p>
                                    <p class="text-3xl font-bold text-[#0F172A] mt-1">{my_notices.get().len()}</p>
                                </Card>
                                <Card>
                                    <p class="text-xs font-medium text-[#64748B]">"My Events"</p>
                                    <p class="text-3xl font-bold text-[#0F172A] mt-1">{my_events.get().len()}</p>
                                </Card>
                                <Card>
                                    <p class="text-xs font-medium text-[#64748B]">"Platform Event Publishing"</p>
                                    <div class="mt-2">
                                        {if s.event_publishing_enabled {
                                            view! { <Badge tone=BadgeTone::Success>"Enabled"</Badge> }.into_any()
                                        } else {
                                            view! { <Badge tone=BadgeTone::Danger>"Disabled by Admin"</Badge> }.into_any()
                                        }}
                                    </div>
                                </Card>
                            </div>
                        }.into_any()
                    }
                }}
            </Show>
        </Show>
    }
}
