use leptos::ev::{Event, SubmitEvent};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use wasm_bindgen::JsCast;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField,
    PageHeader, Spinner, VerifiedTeacherBadge, INPUT_CLASS,
};
use crate::models::{Profile, Skill, ACADEMIC_YEARS, DEPARTMENTS};
use crate::supabase::{self, app_href};

const AVATAR_TYPES: &str = "image/jpeg,image/png,image/webp";
const AVATAR_MAX_BYTES: u32 = 2 * 1024 * 1024;

#[component]
pub fn ProfilePage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let editing = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let uploading = RwSignal::new(false);
    let edit_error = RwSignal::new(Option::<String>::None);

    let full_name = RwSignal::new(String::new());
    let department = RwSignal::new(String::new());
    let academic_year = RwSignal::new(String::new());
    let bio = RwSignal::new(String::new());
    let interests_text = RwSignal::new(String::new());
    let collab_available = RwSignal::new(true);
    let pending_avatar_url = RwSignal::new(Option::<String>::None);

    let skills = RwSignal::new(Vec::<Skill>::new());
    let skills_loading = RwSignal::new(false);
    let new_skill = RwSignal::new(String::new());
    let new_proficiency = RwSignal::new("intermediate".to_string());
    let skill_saving = RwSignal::new(false);

    // Load skills whenever session changes
    Effect::new(move |_| {
        if let Some(s) = auth.session.get() {
            let uid = s.user_id;
            skills_loading.set(true);
            spawn_local(async move {
                match supabase::list_skills_for_user(&uid).await {
                    Ok(list) => skills.set(list),
                    Err(err) => toast.error(err),
                }
                skills_loading.set(false);
            });
        } else {
            skills.set(Vec::new());
        }
    });

    let start_edit = move |p: Profile| {
        full_name.set(p.full_name);
        department.set(if p.department.is_empty() {
            DEPARTMENTS[0].to_string()
        } else {
            p.department
        });
        academic_year.set(if p.academic_year.is_empty() {
            ACADEMIC_YEARS[0].to_string()
        } else {
            p.academic_year
        });
        bio.set(p.bio);
        interests_text.set(p.interests.join(", "));
        collab_available.set(p.collaboration_available);
        pending_avatar_url.set(None);
        edit_error.set(None);
        editing.set(true);
    };

    let on_avatar_change = move |ev: Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        let Some(files) = input.files() else { return };
        let Some(file) = files.get(0) else { return };

        uploading.set(true);
        edit_error.set(None);
        spawn_local(async move {
            match supabase::upload_file("avatars", &file, AVATAR_TYPES, AVATAR_MAX_BYTES).await {
                Ok(url) => {
                    pending_avatar_url.set(Some(url.clone()));
                    // Persist immediately if not editing form
                    if !editing.get_untracked() {
                        if let Some(mut s) = auth.session.get_untracked() {
                            if let Some(p) = s.profile.clone() {
                                match supabase::update_profile(
                                    &p.full_name,
                                    &p.department,
                                    &p.academic_year,
                                    &p.bio,
                                    &p.interests,
                                    p.collaboration_available,
                                    Some(&url),
                                )
                                .await
                                {
                                    Ok(updated) => {
                                        s.profile = Some(updated);
                                        auth.session.set(Some(s));
                                        toast.success("Profile photo updated.");
                                    }
                                    Err(err) => toast.error(err),
                                }
                            }
                        }
                    } else {
                        toast.info("Photo uploaded. Click Save Changes to apply.");
                    }
                }
                Err(err) => {
                    edit_error.set(Some(err.clone()));
                    toast.error(err);
                }
            }
            uploading.set(false);
        });
    };

    let on_save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name_val = full_name.get().trim().to_string();
        if name_val.len() < 2 {
            edit_error.set(Some("Full name must be at least 2 characters.".into()));
            return;
        }
        let bio_val = bio.get().trim().to_string();
        if bio_val.len() > 600 {
            edit_error.set(Some("Bio cannot exceed 600 characters.".into()));
            return;
        }
        let dept_val = department.get();
        let year_val = academic_year.get();
        let collab_val = collab_available.get();
        let interests: Vec<String> = interests_text
            .get()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .take(15)
            .collect();
        let avatar_opt = pending_avatar_url.get();

        saving.set(true);
        edit_error.set(None);
        spawn_local(async move {
            match supabase::update_profile(
                &name_val,
                &dept_val,
                &year_val,
                &bio_val,
                &interests,
                collab_val,
                avatar_opt.as_deref(),
            )
            .await
            {
                Ok(updated) => {
                    auth.session.update(|s| {
                        if let Some(sess) = s {
                            sess.profile = Some(updated);
                        }
                    });
                    editing.set(false);
                    toast.success("Profile updated successfully.");
                }
                Err(err) => edit_error.set(Some(err)),
            }
            saving.set(false);
        });
    };

    let on_add_skill = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = new_skill.get().trim().to_string();
        if name.is_empty() {
            return;
        }
        if name.len() > 40 {
            toast.error("Skill name must be 40 characters or fewer.");
            return;
        }
        let prof = new_proficiency.get();
        skill_saving.set(true);
        spawn_local(async move {
            match supabase::add_skill(&name, &prof).await {
                Ok(created) => {
                    skills.update(|list| list.insert(0, created));
                    new_skill.set(String::new());
                    toast.success("Skill added.");
                }
                Err(err) => toast.error(err),
            }
            skill_saving.set(false);
        });
    };

    let remove_skill = Callback::new(move |skill_id: String| {
        spawn_local(async move {
            match supabase::delete_skill(&skill_id).await {
                Ok(_) => {
                    skills.update(|list| list.retain(|s| s.id != skill_id));
                    toast.info("Skill removed.");
                }
                Err(err) => toast.error(err),
            }
        });
    });

    view! {
        <PageHeader
            title="Student Profile"
            subtitle="Manage your academic details, avatar, bio, interests, and technical skills."
        />

        {move || match auth.session.get() {
            None => view! {
                <EmptyState
                    icon="user"
                    title="Sign in required"
                    description="Sign in to view and manage your Campus Connect profile."
                />
            }.into_any(),
            Some(s) => match s.profile {
                None => view! {
                    <Alert tone=AlertTone::Warning title="Profile record not found">
                        "Your Auth account exists (" {s.email} "), but no row was returned from public.profiles. Execute supabase/schema.sql and supabase/rls.sql, then refresh."
                    </Alert>
                }.into_any(),
                Some(p) => {
                    let p_for_edit = p.clone();
                    let initials = p.initials();
                    let role_label = p.role_label();
                    let is_ver_teacher = p.is_verified_teacher();
                    let is_verified = p.is_verified;
                    let collab = p.collaboration_available;
                    let full_name_disp = p.full_name.clone();
                    let email_disp = p.email.clone();
                    let avatar_url = p.avatar_url.clone();
                    let bio_disp = p.bio.clone();
                    let dept_disp = if p.department.is_empty() { "Not set".to_string() } else { p.department.clone() };
                    let year_disp = if p.academic_year.is_empty() { "Not set".to_string() } else { p.academic_year.clone() };
                    let interests_disp = p.interests.clone();
                    let public_href = app_href(&format!("/profiles/{}", p.id));

                    view! {
                        <div class="space-y-6">
                            <Card>
                                <div class="flex flex-col sm:flex-row sm:items-start gap-5 border-b border-[#E2E8F0] pb-5">
                                    <div class="relative shrink-0">
                                        {match avatar_url {
                                            Some(url) if !url.is_empty() => view! {
                                                <img
                                                    src=url
                                                    alt="Profile avatar"
                                                    class="h-20 w-20 rounded-2xl object-cover border border-[#E2E8F0]"
                                                />
                                            }.into_any(),
                                            _ => view! {
                                                <div class="flex h-20 w-20 items-center justify-center rounded-2xl bg-[#172554] text-2xl font-bold text-white">
                                                    {initials}
                                                </div>
                                            }.into_any(),
                                        }}
                                        <label
                                            for="avatar-upload"
                                            class="mt-2 inline-flex items-center gap-1 rounded-lg border border-[#E2E8F0] bg-white px-2.5 py-1 text-xs font-medium text-[#0F172A] hover:bg-[#F8FAFC] cursor-pointer"
                                        >
                                            <Icon name="upload" class="w-3.5 h-3.5" />
                                            <span>{move || if uploading.get() { "Uploading..." } else { "Photo" }}</span>
                                        </label>
                                        <input
                                            id="avatar-upload"
                                            type="file"
                                            accept="image/jpeg,image/png,image/webp"
                                            class="sr-only"
                                            on:change=on_avatar_change
                                        />
                                    </div>

                                    <div class="min-w-0 flex-1">
                                        <div class="flex flex-wrap items-center gap-2">
                                            <h2 class="text-xl font-bold text-[#0F172A]">{full_name_disp}</h2>
                                            {if is_ver_teacher {
                                                view! { <VerifiedTeacherBadge /> }.into_any()
                                            } else {
                                                view! { <Badge tone=BadgeTone::Blue>{role_label}</Badge> }.into_any()
                                            }}
                                            {if is_verified && !is_ver_teacher {
                                                view! { <Badge tone=BadgeTone::Success>"Verified"</Badge> }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {if collab {
                                                view! { <Badge tone=BadgeTone::Sky>"Open to Collaborate"</Badge> }.into_any()
                                            } else {
                                                view! { <Badge tone=BadgeTone::Neutral>"Unavailable"</Badge> }.into_any()
                                            }}
                                        </div>
                                        <p class="mt-0.5 text-sm text-[#64748B]">{email_disp}</p>
                                        <p class="mt-2 text-sm text-[#0F172A]">
                                            {if bio_disp.is_empty() {
                                                "No bio added yet. Click Edit Profile to tell classmates what you are building.".to_string()
                                            } else {
                                                bio_disp
                                            }}
                                        </p>
                                    </div>

                                    <div class="flex flex-wrap gap-2 shrink-0">
                                        <A
                                            href=public_href
                                            attr:class="inline-flex items-center gap-1.5 rounded-lg border border-[#E2E8F0] bg-white px-3 py-2 text-xs font-medium text-[#0F172A] hover:bg-[#F8FAFC]"
                                        >
                                            <Icon name="external-link" class="w-3.5 h-3.5" />
                                            "Public View"
                                        </A>
                                        <Button
                                            variant=ButtonVariant::Primary
                                            on:click=move |_| start_edit(p_for_edit.clone())
                                        >
                                            <Icon name="edit" class="w-4 h-4" />
                                            "Edit Profile"
                                        </Button>
                                    </div>
                                </div>

                                <Show
                                    when=move || editing.get()
                                    fallback=move || {
                                        let dept = dept_disp.clone();
                                        let year = year_disp.clone();
                                        let interests = interests_disp.clone();
                                        view! {
                                            <dl class="mt-5 grid grid-cols-1 gap-4 sm:grid-cols-3 text-sm">
                                                <div>
                                                    <dt class="font-medium text-[#64748B]">"Department"</dt>
                                                    <dd class="mt-0.5 text-[#0F172A]">{dept}</dd>
                                                </div>
                                                <div>
                                                    <dt class="font-medium text-[#64748B]">"Academic Year"</dt>
                                                    <dd class="mt-0.5 text-[#0F172A]">{year}</dd>
                                                </div>
                                                <div>
                                                    <dt class="font-medium text-[#64748B]">"Email Verification"</dt>
                                                    <dd class="mt-0.5 text-[#0F172A]">
                                                        {if s.email_confirmed { "Verified" } else { "Pending" }}
                                                    </dd>
                                                </div>
                                            </dl>
                                            <div class="mt-5">
                                                <p class="text-sm font-medium text-[#64748B] mb-2">"Interests"</p>
                                                {if interests.is_empty() {
                                                    view! { <p class="text-sm text-[#64748B]">"None added yet."</p> }.into_any()
                                                } else {
                                                    view! {
                                                        <div class="flex flex-wrap gap-2">
                                                            {interests.into_iter().map(|tag| view! {
                                                                <Badge tone=BadgeTone::Navy>{tag}</Badge>
                                                            }).collect_view()}
                                                        </div>
                                                    }.into_any()
                                                }}
                                            </div>
                                        }
                                    }
                                >
                                    <form class="mt-5 space-y-4" on:submit=on_save>
                                        <Show when=move || edit_error.get().is_some()>
                                            <Alert tone=AlertTone::Error>{move || edit_error.get().unwrap_or_default()}</Alert>
                                        </Show>

                                        <FormField label="Full Name" id="edit-full-name">
                                            <input
                                                id="edit-full-name"
                                                type="text"
                                                required
                                                class=INPUT_CLASS
                                                prop:value=move || full_name.get()
                                                on:input=move |ev| full_name.set(event_target_value(&ev))
                                            />
                                        </FormField>

                                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                                            <FormField label="Department" id="edit-dept">
                                                <select
                                                    id="edit-dept"
                                                    class=INPUT_CLASS
                                                    prop:value=move || department.get()
                                                    on:change=move |ev| department.set(event_target_value(&ev))
                                                >
                                                    {DEPARTMENTS.iter().map(|d| view! { <option value=*d>{*d}</option> }).collect_view()}
                                                </select>
                                            </FormField>
                                            <FormField label="Academic Year" id="edit-year">
                                                <select
                                                    id="edit-year"
                                                    class=INPUT_CLASS
                                                    prop:value=move || academic_year.get()
                                                    on:change=move |ev| academic_year.set(event_target_value(&ev))
                                                >
                                                    {ACADEMIC_YEARS.iter().map(|y| view! { <option value=*y>{*y}</option> }).collect_view()}
                                                </select>
                                            </FormField>
                                        </div>

                                        <FormField label="Short Biography" id="edit-bio" hint="Maximum 600 characters.">
                                            <textarea
                                                id="edit-bio"
                                                rows="3"
                                                class=INPUT_CLASS
                                                prop:value=move || bio.get()
                                                on:input=move |ev| bio.set(event_target_value(&ev))
                                            ></textarea>
                                        </FormField>

                                        <FormField label="Interests" id="edit-interests" hint="Comma-separated, e.g., Rust, AI/ML, Hackathons, UI/UX">
                                            <input
                                                id="edit-interests"
                                                type="text"
                                                class=INPUT_CLASS
                                                prop:value=move || interests_text.get()
                                                on:input=move |ev| interests_text.set(event_target_value(&ev))
                                            />
                                        </FormField>

                                        <label class="flex items-center gap-2.5 text-sm text-[#0F172A] cursor-pointer">
                                            <input
                                                type="checkbox"
                                                class="h-4 w-4 rounded border-[#E2E8F0] accent-[#172554]"
                                                prop:checked=move || collab_available.get()
                                                on:change=move |ev| collab_available.set(event_target_checked(&ev))
                                            />
                                            <span>"Available to collaborate on hackathons and student projects"</span>
                                        </label>

                                        <div class="flex flex-wrap gap-2 pt-2">
                                            <Button button_type="submit" loading=saving>"Save Changes"</Button>
                                            <Button
                                                variant=ButtonVariant::Secondary
                                                on:click=move |_| editing.set(false)
                                            >
                                                "Cancel"
                                            </Button>
                                        </div>
                                    </form>
                                </Show>
                            </Card>

                            // Skills management card (shared with Skill Finder in Phase 3)
                            <Card>
                                <h3 class="text-base font-semibold text-[#0F172A]">"Technical & Creative Skills"</h3>
                                <p class="mt-0.5 text-sm text-[#64748B]">
                                    "Add skills so teammates can discover you in Skill Finder."
                                </p>

                                <form class="mt-4 flex flex-col sm:flex-row gap-2.5" on:submit=on_add_skill>
                                    <input
                                        type="text"
                                        placeholder="e.g., Rust, Python, UI/UX, IoT..."
                                        class=format!("{INPUT_CLASS} flex-1")
                                        prop:value=move || new_skill.get()
                                        on:input=move |ev| new_skill.set(event_target_value(&ev))
                                    />
                                    <select
                                        class=format!("{INPUT_CLASS} sm:w-40")
                                        prop:value=move || new_proficiency.get()
                                        on:change=move |ev| new_proficiency.set(event_target_value(&ev))
                                    >
                                        <option value="beginner">"Beginner"</option>
                                        <option value="intermediate">"Intermediate"</option>
                                        <option value="advanced">"Advanced"</option>
                                    </select>
                                    <Button button_type="submit" loading=skill_saving>
                                        <Icon name="plus" class="w-4 h-4" />
                                        "Add Skill"
                                    </Button>
                                </form>

                                <div class="mt-4">
                                    <Show
                                        when=move || !skills_loading.get()
                                        fallback=|| view! { <Spinner label="Loading skills..." /> }
                                    >
                                        {move || {
                                            let list = skills.get();
                                            if list.is_empty() {
                                                view! {
                                                    <p class="text-sm text-[#64748B]">"No skills added yet."</p>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="flex flex-wrap gap-2">
                                                        {list.into_iter().map(|sk| {
                                                            let id = sk.id.clone();
                                                            view! {
                                                                <span class="inline-flex items-center gap-1.5 rounded-full border border-[#E2E8F0] bg-[#F8FAFC] px-3 py-1 text-xs font-medium text-[#0F172A]">
                                                                    <span>{sk.skill_name}</span>
                                                                    <span class="text-[#64748B]">"· " {sk.proficiency}</span>
                                                                    <button
                                                                        type="button"
                                                                        class="ml-0.5 rounded-full p-0.5 text-[#64748B] hover:bg-rose-100 hover:text-rose-700 cursor-pointer"
                                                                        aria-label="Remove skill"
                                                                        on:click=move |_| remove_skill.run(id.clone())
                                                                    >
                                                                        <Icon name="x" class="w-3 h-3" />
                                                                    </button>
                                                                </span>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }
                                        }}
                                    </Show>
                                </div>
                            </Card>
                        </div>
                    }.into_any()
                }
            }
        }}
    }
}

#[component]
pub fn PublicProfilePage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let navigate = use_navigate();
    let params = use_params_map();
    let profile = RwSignal::new(Option::<Profile>::None);
    let skills = RwSignal::new(Vec::<Skill>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let conn_busy = RwSignal::new(false);
    let conn_sent = RwSignal::new(false);

    Effect::new(move |_| {
        let id = params.get().get("id").unwrap_or_default();
        if id.is_empty() {
            loading.set(false);
            error.set(Some("Invalid profile ID.".into()));
            return;
        }
        loading.set(true);
        error.set(None);
        conn_sent.set(false);
        spawn_local(async move {
            match supabase::get_public_profile(&id).await {
                Ok(Some(p)) => {
                    profile.set(Some(p));
                    if let Ok(sk) = supabase::list_skills_for_user(&id).await {
                        skills.set(sk);
                    }
                }
                Ok(None) => profile.set(None),
                Err(err) => error.set(Some(err)),
            }
            loading.set(false);
        });
    });

    let on_connect = Callback::new(move |receiver_id: String| {
        conn_busy.set(true);
        spawn_local(async move {
            match supabase::send_connection_request(&receiver_id, "Hi! Let's connect on Campus Connect.").await {
                Ok(_) => {
                    conn_sent.set(true);
                    toast.success("Connection request sent!");
                }
                Err(err) => toast.error(err),
            }
            conn_busy.set(false);
        });
    });

    let on_message = Callback::new(move |other_id: String| {
        let nav = navigate.clone();
        conn_busy.set(true);
        spawn_local(async move {
            match supabase::open_conversation_with(&other_id).await {
                Ok(cid) => nav(&format!("/messages?chat={cid}"), Default::default()),
                Err(err) => toast.error(err),
            }
            conn_busy.set(false);
        });
    });

    view! {
        <PageHeader
            title="Student Profile"
            subtitle="Public campus profile (private details like email are hidden)."
        />
        <Show
            when=move || !loading.get()
            fallback=|| view! { <Spinner label="Loading profile..." /> }
        >
            <Show when=move || error.get().is_some()>
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </Show>

            {move || match profile.get() {
                None => view! {
                    <EmptyState
                        icon="user"
                        title="Profile not found"
                        description="This profile may not exist, or you may need to sign in to view student profiles."
                    >
                        <A href=app_href("/") attr:class="rounded-lg bg-[#172554] px-4 py-2 text-sm font-medium text-white">"Back Home"</A>
                    </EmptyState>
                }.into_any(),
                Some(p) => {
                    let initials = p.initials();
                    let role_label = p.role_label();
                    let is_ver_teacher = p.is_verified_teacher();
                    let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                    let is_other = !my_id.is_empty() && my_id != p.id;
                    let pid_conn = p.id.clone();
                    let pid_msg = p.id.clone();
                    view! {
                        <Card>
                            <div class="flex flex-col sm:flex-row sm:items-center gap-4 border-b border-[#E2E8F0] pb-5">
                                {match p.avatar_url {
                                    Some(url) if !url.is_empty() => view! {
                                        <img src=url alt="Avatar" class="h-16 w-16 rounded-2xl object-cover border border-[#E2E8F0]" />
                                    }.into_any(),
                                    _ => view! {
                                        <div class="flex h-16 w-16 items-center justify-center rounded-2xl bg-[#172554] text-xl font-bold text-white">
                                            {initials}
                                        </div>
                                    }.into_any(),
                                }}
                                <div class="min-w-0 flex-1">
                                    <div class="flex flex-wrap items-center gap-2">
                                        <h2 class="text-xl font-bold text-[#0F172A]">{p.full_name}</h2>
                                        {if is_ver_teacher {
                                            view! { <VerifiedTeacherBadge /> }.into_any()
                                        } else {
                                            view! { <Badge tone=BadgeTone::Blue>{role_label}</Badge> }.into_any()
                                        }}
                                        {if p.collaboration_available {
                                            view! { <Badge tone=BadgeTone::Sky>"Open to Collaborate"</Badge> }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                    </div>
                                    <p class="mt-0.5 text-sm text-[#64748B]">
                                        {format!("{} · {}", if p.department.is_empty() { "Department unset" } else { &p.department }, if p.academic_year.is_empty() { "Year unset" } else { &p.academic_year })}
                                    </p>
                                </div>
                                {if is_other {
                                    view! {
                                        <div class="flex flex-wrap gap-2 shrink-0">
                                            <Button
                                                variant=ButtonVariant::Primary
                                                class="py-2 px-3 text-xs"
                                                disabled=Signal::derive(move || conn_busy.get() || conn_sent.get())
                                                on:click=move |_| on_connect.run(pid_conn.clone())
                                            >
                                                <Icon name="user-plus" class="w-4 h-4" />
                                                {move || if conn_sent.get() { "Request Sent" } else { "Connect" }}
                                            </Button>
                                            <Button
                                                variant=ButtonVariant::Secondary
                                                class="py-2 px-3 text-xs"
                                                disabled=conn_busy
                                                on:click=move |_| on_message.run(pid_msg.clone())
                                            >
                                                <Icon name="message" class="w-4 h-4" />
                                                "Message"
                                            </Button>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                            </div>

                            <div class="mt-5 space-y-5">
                                <div>
                                    <h3 class="text-sm font-semibold text-[#0F172A]">"About"</h3>
                                    <p class="mt-1 text-sm text-[#64748B]">
                                        {if p.bio.is_empty() { "No biography added yet.".to_string() } else { p.bio }}
                                    </p>
                                </div>

                                <div>
                                    <h3 class="text-sm font-semibold text-[#0F172A] mb-2">"Skills"</h3>
                                    {move || {
                                        let list = skills.get();
                                        if list.is_empty() {
                                            view! { <p class="text-sm text-[#64748B]">"No skills listed yet."</p> }.into_any()
                                        } else {
                                            view! {
                                                <div class="flex flex-wrap gap-2">
                                                    {list.into_iter().map(|sk| view! {
                                                        <Badge tone=BadgeTone::Blue>{format!("{} · {}", sk.skill_name, sk.proficiency)}</Badge>
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }
                                    }}
                                </div>

                                {if !p.interests.is_empty() {
                                    view! {
                                        <div>
                                            <h3 class="text-sm font-semibold text-[#0F172A] mb-2">"Interests"</h3>
                                            <div class="flex flex-wrap gap-2">
                                                {p.interests.into_iter().map(|tag| view! {
                                                    <Badge tone=BadgeTone::Navy>{tag}</Badge>
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <div></div> }.into_any()
                                }}
                            </div>
                        </Card>
                    }.into_any()
                }
            }}
        </Show>
    }
}
