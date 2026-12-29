use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use std::collections::HashMap;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, FormField, Modal,
    Spinner, INPUT_CLASS,
};
use crate::models::{project_category_label, Project, ProjectApplication};
use crate::supabase::{self, app_href};

const PROJECT_CATEGORIES: &[&str] = &[
    "all",
    "software",
    "ai_ml",
    "iot_hardware",
    "design",
    "research",
    "hackathon",
    "other",
];

#[component]
pub fn ProjectsPanel() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();

    let tab = RwSignal::new("all".to_string()); // all | mine | applied
    let category = RwSignal::new("all".to_string());
    let search = RwSignal::new(String::new());
    let projects = RwSignal::new(Vec::<Project>::new());
    let my_apps = RwSignal::new(HashMap::<String, ProjectApplication>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);
    let reload_key = RwSignal::new(0u32);

    // Detail + applications modal
    let detail_open = RwSignal::new(false);
    let selected = RwSignal::new(Option::<Project>::None);
    let project_apps = RwSignal::new(Vec::<ProjectApplication>::new());
    let apps_loading = RwSignal::new(false);
    let apply_role = RwSignal::new(String::new());
    let apply_msg = RwSignal::new(String::new());
    let action_loading = RwSignal::new(false);

    // Create project modal
    let create_open = RwSignal::new(false);
    let p_title = RwSignal::new(String::new());
    let p_desc = RwSignal::new(String::new());
    let p_cat = RwSignal::new("software".to_string());
    let p_skills = RwSignal::new(String::new());
    let p_roles = RwSignal::new(String::new());
    let p_positions = RwSignal::new("2".to_string());
    let p_deadline = RwSignal::new(String::new());
    let p_saving = RwSignal::new(false);
    let p_error = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        let _ = reload_key.get();
        let cat = category.get();
        let q = search.get();
        let only_mine = tab.get() == "mine";
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::list_projects(&cat, &q, only_mine).await {
                Ok(list) => projects.set(list),
                Err(err) => error.set(Some(err)),
            }
            if let Ok(list) = supabase::list_my_applications().await {
                let map: HashMap<String, ProjectApplication> =
                    list.into_iter().map(|a| (a.project_id.clone(), a)).collect();
                my_apps.set(map);
            }
            loading.set(false);
        });
    });

    let open_detail = Callback::new(move |proj: Project| {
        let pid = proj.id.clone();
        selected.set(Some(proj));
        apply_role.set(String::new());
        apply_msg.set(String::new());
        project_apps.set(Vec::new());
        detail_open.set(true);
        apps_loading.set(true);
        spawn_local(async move {
            if let Ok(list) = supabase::list_applications_for_project(&pid).await {
                project_apps.set(list);
            }
            apps_loading.set(false);
        });
    });

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let title = p_title.get().trim().to_string();
        let desc = p_desc.get().trim().to_string();
        if title.len() < 3 {
            p_error.set(Some("Project title must be at least 3 characters.".into()));
            return;
        }
        if desc.len() < 10 {
            p_error.set(Some("Description must be at least 10 characters.".into()));
            return;
        }
        let positions: i32 = match p_positions.get().trim().parse::<i32>() {
            Ok(v) if (1..=50).contains(&v) => v,
            _ => {
                p_error.set(Some("Available positions must be between 1 and 50.".into()));
                return;
            }
        };
        let skills: Vec<String> = p_skills
            .get()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let roles: Vec<String> = p_roles
            .get()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let deadline = {
            let d = p_deadline.get().trim().to_string();
            if d.is_empty() {
                serde_json::Value::Null
            } else {
                serde_json::Value::String(format!("{d}:00Z"))
            }
        };

        let payload = serde_json::json!({
            "title": title,
            "description": desc,
            "category": p_cat.get(),
            "required_skills": skills,
            "required_roles": roles,
            "available_positions": positions,
            "application_deadline": deadline,
            "status": "open",
        });

        p_saving.set(true);
        p_error.set(None);
        spawn_local(async move {
            match supabase::create_project(&payload).await {
                Ok(_) => {
                    p_title.set(String::new());
                    p_desc.set(String::new());
                    p_skills.set(String::new());
                    p_roles.set(String::new());
                    create_open.set(false);
                    toast.success("Project posted!");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => p_error.set(Some(err)),
            }
            p_saving.set(false);
        });
    };

    let on_apply = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(proj) = selected.get_untracked() else {
            return;
        };
        let role = apply_role.get().trim().to_string();
        let msg = apply_msg.get().trim().to_string();
        action_loading.set(true);
        spawn_local(async move {
            match supabase::apply_to_project(&proj.id, &role, &msg).await {
                Ok(app) => {
                    my_apps.update(|m| {
                        m.insert(proj.id.clone(), app.clone());
                    });
                    project_apps.update(|l| l.insert(0, app));
                    apply_role.set(String::new());
                    apply_msg.set(String::new());
                    toast.success("Application submitted!");
                }
                Err(err) => toast.error(err),
            }
            action_loading.set(false);
        });
    };

    let on_app_status = Callback::new(move |(app_id, proj_id, status): (String, String, &'static str)| {
        action_loading.set(true);
        spawn_local(async move {
            match supabase::update_application_status(&app_id, status).await {
                Ok(_) => {
                    project_apps.update(|l| {
                        for a in l.iter_mut() {
                            if a.id == app_id {
                                a.status = status.to_string();
                            }
                        }
                    });
                    my_apps.update(|m| {
                        if let Some(a) = m.get_mut(&proj_id) {
                            a.status = status.to_string();
                        }
                    });
                    toast.info(format!("Application marked {status}."));
                }
                Err(err) => toast.error(err),
            }
            action_loading.set(false);
        });
    });

    let on_project_status = Callback::new(move |(pid, status): (String, &'static str)| {
        spawn_local(async move {
            match supabase::update_project_status(&pid, status).await {
                Ok(_) => {
                    detail_open.set(false);
                    toast.info(format!("Project marked {status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let on_delete_project = Callback::new(move |pid: String| {
        spawn_local(async move {
            match supabase::delete_project(&pid).await {
                Ok(_) => {
                    detail_open.set(false);
                    toast.info("Project deleted.");
                    reload_key.update(|k| *k += 1);
                }
                Err(err) => toast.error(err),
            }
        });
    });

    let filtered = move || {
        let all = projects.get();
        if tab.get() == "applied" {
            let apps = my_apps.get();
            all.into_iter().filter(|p| apps.contains_key(&p.id)).collect()
        } else {
            all
        }
    };

    view! {
        <div class="space-y-5">
            <Card class="space-y-4">
                <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
                    <div class="flex flex-wrap gap-2">
                        {[("all", "All Projects"), ("mine", "My Projects"), ("applied", "My Applications")]
                            .into_iter()
                            .map(|(id, label)| {
                                let active = move || tab.get() == id;
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| tab.set(id.to_string())
                                        class=move || {
                                            if active() {
                                                "rounded-lg bg-[#172554] px-3.5 py-1.5 text-xs font-medium text-white cursor-pointer"
                                            } else {
                                                "rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] px-3.5 py-1.5 text-xs font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                                            }
                                        }
                                    >
                                        {label}
                                    </button>
                                }
                            }).collect_view()}
                    </div>
                    <Button on:click=move |_| {
                        p_error.set(None);
                        create_open.set(true);
                    }>
                        <Icon name="plus" class="w-4 h-4" />
                        "New Project"
                    </Button>
                </div>

                <div class="flex flex-col sm:flex-row gap-3">
                    <div class="relative flex-1">
                        <Icon name="search" class="w-4 h-4 text-[#64748B] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            type="search"
                            placeholder="Search projects by title or description..."
                            class=format!("{INPUT_CLASS} pl-9")
                            prop:value=move || search.get()
                            on:input=move |ev| search.set(event_target_value(&ev))
                        />
                    </div>
                    <select
                        aria-label="Filter by project category"
                        class=format!("{INPUT_CLASS} sm:w-44")
                        prop:value=move || category.get()
                        on:change=move |ev| category.set(event_target_value(&ev))
                    >
                        {PROJECT_CATEGORIES.iter().map(|c| {
                            let label = if *c == "all" { "All Categories" } else { project_category_label(c) };
                            view! { <option value=*c>{label}</option> }
                        }).collect_view()}
                    </select>
                </div>
            </Card>

            <Show when=move || error.get().is_some()>
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </Show>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-10 flex justify-center"><Spinner label="Loading projects..." /></div> }
            >
                {move || {
                    let list = filtered();
                    let apps_map = my_apps.get();
                    if list.is_empty() {
                        view! {
                            <EmptyState
                                icon="folder"
                                title="No projects found"
                                description="Start a new student project or hackathon team to recruit collaborators."
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
                                {list.into_iter().map(|proj| {
                                    let proj_for_open = proj.clone();
                                    let app_status = apps_map.get(&proj.id).map(|a| a.status.clone());
                                    let cat_label = proj.category_label();
                                    let status_tone = match proj.status.as_str() {
                                        "open" => BadgeTone::Success,
                                        "in_progress" => BadgeTone::Blue,
                                        _ => BadgeTone::Neutral,
                                    };
                                    let owner_name = proj.owner.as_ref().map(|o| o.full_name.clone()).unwrap_or_else(|| "Student".to_string());
                                    let title = proj.title;
                                    let desc = proj.description;
                                    let skills = proj.required_skills;
                                    let roles = proj.required_roles;
                                    let positions = proj.available_positions;
                                    let status = proj.status;
                                    view! {
                                        <Card class="flex flex-col gap-3 hover:shadow-md">
                                            <div class="flex flex-wrap items-center justify-between gap-2">
                                                <div class="flex flex-wrap gap-1.5">
                                                    <Badge tone=BadgeTone::Blue>{cat_label}</Badge>
                                                    <Badge tone=status_tone>{status}</Badge>
                                                </div>
                                                {app_status.map(|st| view! {
                                                    <Badge tone=BadgeTone::Navy>{format!("Applied: {st}")}</Badge>
                                                })}
                                            </div>
                                            <div>
                                                <h3 class="text-lg font-semibold text-[#0F172A]">{title}</h3>
                                                <p class="mt-1 text-sm text-[#475569] line-clamp-2">{desc}</p>
                                            </div>
                                            {if !roles.is_empty() {
                                                view! {
                                                    <p class="text-xs text-[#64748B]">
                                                        <span class="font-medium text-[#0F172A]">"Roles: "</span>
                                                        {roles.join(", ")}
                                                    </p>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            {if !skills.is_empty() {
                                                view! {
                                                    <div class="flex flex-wrap gap-1.5">
                                                        {skills.into_iter().take(6).map(|sk| view! {
                                                            <Badge tone=BadgeTone::Neutral>{sk}</Badge>
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            <div class="mt-auto pt-3 border-t border-[#E2E8F0] flex items-center justify-between text-xs">
                                                <span class="text-[#64748B]">
                                                    "By " {owner_name} " · " {positions} " open"
                                                </span>
                                                <Button
                                                    variant=ButtonVariant::Secondary
                                                    class="py-1.5 px-3 text-xs"
                                                    on:click=move |_| open_detail.run(proj_for_open.clone())
                                                >
                                                    "View & Apply"
                                                </Button>
                                            </div>
                                        </Card>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </Show>

            // Project Detail + Applications Modal
            <Modal open=detail_open title="Project Details">
                {move || match selected.get() {
                    None => view! { <div></div> }.into_any(),
                    Some(proj) => {
                        let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                        let is_owner = proj.owner_id == my_id;
                        let is_admin = auth.session.get().and_then(|s| s.profile).map(|p| p.is_admin()).unwrap_or(false);
                        let existing_app = my_apps.get().get(&proj.id).cloned();
                        let cat_label = proj.category_label();
                        let owner_href = app_href(&format!("/profiles/{}", proj.owner_id));
                        let owner_name = proj.owner.as_ref().map(|o| o.full_name.clone()).unwrap_or_else(|| "Student".to_string());
                        let pid_close = proj.id.clone();
                        let pid_del = proj.id.clone();
                        let is_open = proj.status == "open";
                        let status = proj.status;
                        let title = proj.title;
                        let desc = proj.description;
                        let roles = proj.required_roles;
                        let skills = proj.required_skills;
                        view! {
                            <div class="space-y-4 text-sm max-h-[75vh] overflow-y-auto pr-1">
                                <div class="flex flex-wrap gap-1.5">
                                    <Badge tone=BadgeTone::Blue>{cat_label}</Badge>
                                    <Badge tone=BadgeTone::Navy>{status}</Badge>
                                </div>
                                <div>
                                    <h3 class="text-lg font-bold text-[#0F172A]">{title}</h3>
                                    <p class="mt-0.5 text-xs text-[#64748B]">
                                        "Led by "
                                        <A href=owner_href attr:class="text-[#2563EB] hover:underline">{owner_name}</A>
                                    </p>
                                    <p class="mt-2 whitespace-pre-line text-[#475569]">{desc}</p>
                                </div>
                                {if !roles.is_empty() {
                                    view! {
                                        <div>
                                            <p class="text-xs font-semibold text-[#0F172A] mb-1">"Open Roles"</p>
                                            <p class="text-xs text-[#64748B]">{roles.join(" · ")}</p>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                                {if !skills.is_empty() {
                                    view! {
                                        <div class="flex flex-wrap gap-1.5">
                                            {skills.into_iter().map(|sk| view! {
                                                <Badge tone=BadgeTone::Neutral>{sk}</Badge>
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}

                                // Applicant view vs Owner view
                                {if is_owner || is_admin {
                                    view! {
                                        <div class="border-t border-[#E2E8F0] pt-4 space-y-3">
                                            <div class="flex flex-wrap items-center justify-between gap-2">
                                                <h4 class="font-semibold text-[#0F172A]">"Applications & Team"</h4>
                                                <div class="flex gap-2">
                                                    {if is_open {
                                                        view! {
                                                            <Button
                                                                variant=ButtonVariant::Secondary
                                                                class="py-1 px-2.5 text-xs"
                                                                on:click=move |_| on_project_status.run((pid_close.clone(), "closed"))
                                                            >"Close Project"</Button>
                                                        }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                    <Button
                                                        variant=ButtonVariant::Danger
                                                        class="py-1 px-2.5 text-xs"
                                                        on:click=move |_| on_delete_project.run(pid_del.clone())
                                                    >"Delete"</Button>
                                                </div>
                                            </div>
                                            <Show
                                                when=move || !apps_loading.get()
                                                fallback=|| view! { <Spinner label="Loading applications..." /> }
                                            >
                                                {move || {
                                                    let list = project_apps.get();
                                                    if list.is_empty() {
                                                        view! { <p class="text-xs text-[#64748B]">"No applications yet."</p> }.into_any()
                                                    } else {
                                                        view! {
                                                            <div class="space-y-2.5">
                                                                {list.into_iter().map(|app| {
                                                                    let app_name = app.applicant.as_ref().map(|a| a.full_name.clone()).unwrap_or_else(|| "Student".to_string());
                                                                    let app_dept = app.applicant.as_ref().map(|a| a.department.clone()).unwrap_or_default();
                                                                    let a_id_acc = app.id.clone();
                                                                    let p_id_acc = app.project_id.clone();
                                                                    let a_id_rej = app.id.clone();
                                                                    let p_id_rej = app.project_id.clone();
                                                                    let is_pending = app.status == "pending";
                                                                    let st = app.status;
                                                                    let role = app.role_applied;
                                                                    let msg = app.message;
                                                                    let tone = match st.as_str() {
                                                                        "accepted" => BadgeTone::Success,
                                                                        "rejected" | "withdrawn" => BadgeTone::Danger,
                                                                        _ => BadgeTone::Warning,
                                                                    };
                                                                    view! {
                                                                        <div class="rounded-lg border border-[#E2E8F0] bg-[#F8FAFC] p-3 text-xs space-y-1.5">
                                                                            <div class="flex items-center justify-between gap-2">
                                                                                <span class="font-semibold text-[#0F172A]">{app_name} " · " {app_dept}</span>
                                                                                <Badge tone=tone>{st}</Badge>
                                                                            </div>
                                                                            {if !role.is_empty() { view! { <p class="text-[#2563EB] font-medium">"Role: " {role}</p> }.into_any() } else { view! { <span></span> }.into_any() }}
                                                                            {if !msg.is_empty() { view! { <p class="text-[#475569]">{msg}</p> }.into_any() } else { view! { <span></span> }.into_any() }}
                                                                            {if is_pending {
                                                                                view! {
                                                                                    <div class="flex gap-2 pt-1">
                                                                                        <button
                                                                                            type="button"
                                                                                            class="rounded bg-emerald-600 px-2.5 py-1 text-white hover:bg-emerald-700 cursor-pointer"
                                                                                            on:click=move |_| on_app_status.run((a_id_acc.clone(), p_id_acc.clone(), "accepted"))
                                                                                        >"Accept"</button>
                                                                                        <button
                                                                                            type="button"
                                                                                            class="rounded bg-rose-600 px-2.5 py-1 text-white hover:bg-rose-700 cursor-pointer"
                                                                                            on:click=move |_| on_app_status.run((a_id_rej.clone(), p_id_rej.clone(), "rejected"))
                                                                                        >"Reject"</button>
                                                                                    </div>
                                                                                }.into_any()
                                                                            } else {
                                                                                view! { <span></span> }.into_any()
                                                                            }}
                                                                        </div>
                                                                    }
                                                                }).collect_view()}
                                                            </div>
                                                        }.into_any()
                                                    }
                                                }}
                                            </Show>
                                        </div>
                                    }.into_any()
                                } else if let Some(app) = existing_app {
                                    let aid = app.id;
                                    let pid = app.project_id;
                                    let st = app.status;
                                    view! {
                                        <div class="border-t border-[#E2E8F0] pt-4 flex items-center justify-between">
                                            <Badge tone=BadgeTone::Navy>{format!("Your application: {st}")}</Badge>
                                            {if st == "pending" {
                                                view! {
                                                    <Button
                                                        variant=ButtonVariant::Danger
                                                        class="py-1.5 px-3 text-xs"
                                                        loading=action_loading
                                                        on:click=move |_| on_app_status.run((aid.clone(), pid.clone(), "withdrawn"))
                                                    >"Withdraw"</Button>
                                                }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                        </div>
                                    }.into_any()
                                } else if is_open {
                                    view! {
                                        <form class="border-t border-[#E2E8F0] pt-4 space-y-3" on:submit=on_apply>
                                            <h4 class="font-semibold text-[#0F172A]">"Apply to Join"</h4>
                                            <FormField label="Role You Are Applying For" id="apply-role">
                                                <input id="apply-role" type="text" placeholder="e.g., Frontend Developer" class=INPUT_CLASS
                                                    prop:value=move || apply_role.get()
                                                    on:input=move |ev| apply_role.set(event_target_value(&ev)) />
                                            </FormField>
                                            <FormField label="Short Message" id="apply-msg">
                                                <textarea id="apply-msg" rows="2" placeholder="Share relevant experience or why you want to join..." class=INPUT_CLASS
                                                    prop:value=move || apply_msg.get()
                                                    on:input=move |ev| apply_msg.set(event_target_value(&ev))></textarea>
                                            </FormField>
                                            <Button button_type="submit" loading=action_loading>"Submit Application"</Button>
                                        </form>
                                    }.into_any()
                                } else {
                                    view! { <p class="text-xs text-[#64748B] border-t border-[#E2E8F0] pt-3">"This project is no longer accepting applications."</p> }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                }}
            </Modal>

            // Create Project Modal
            <Modal open=create_open title="Create Project">
                <form class="space-y-3.5 max-h-[75vh] overflow-y-auto pr-1" on:submit=on_create>
                    <Show when=move || p_error.get().is_some()>
                        <Alert tone=AlertTone::Error>{move || p_error.get().unwrap_or_default()}</Alert>
                    </Show>
                    <FormField label="Project Title" id="proj-title">
                        <input id="proj-title" type="text" required placeholder="e.g., Campus Safety System" class=INPUT_CLASS
                            prop:value=move || p_title.get()
                            on:input=move |ev| p_title.set(event_target_value(&ev)) />
                    </FormField>
                    <div class="grid grid-cols-2 gap-3">
                        <FormField label="Category" id="proj-cat">
                            <select id="proj-cat" class=INPUT_CLASS
                                prop:value=move || p_cat.get()
                                on:change=move |ev| p_cat.set(event_target_value(&ev))>
                                {PROJECT_CATEGORIES.iter().filter(|c| **c != "all").map(|c| view! {
                                    <option value=*c>{project_category_label(c)}</option>
                                }).collect_view()}
                            </select>
                        </FormField>
                        <FormField label="Open Positions" id="proj-pos">
                            <input id="proj-pos" type="number" min="1" max="50" required class=INPUT_CLASS
                                prop:value=move || p_positions.get()
                                on:input=move |ev| p_positions.set(event_target_value(&ev)) />
                        </FormField>
                    </div>
                    <FormField label="Description" id="proj-desc">
                        <textarea id="proj-desc" rows="3" required class=INPUT_CLASS
                            prop:value=move || p_desc.get()
                            on:input=move |ev| p_desc.set(event_target_value(&ev))></textarea>
                    </FormField>
                    <FormField label="Required Skills (comma-separated)" id="proj-skills">
                        <input id="proj-skills" type="text" placeholder="Rust, Leptos, IoT, UI/UX" class=INPUT_CLASS
                            prop:value=move || p_skills.get()
                            on:input=move |ev| p_skills.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="Required Roles (comma-separated)" id="proj-roles">
                        <input id="proj-roles" type="text" placeholder="Frontend Developer, IoT Developer" class=INPUT_CLASS
                            prop:value=move || p_roles.get()
                            on:input=move |ev| p_roles.set(event_target_value(&ev)) />
                    </FormField>
                    <FormField label="Application Deadline (optional)" id="proj-deadline">
                        <input id="proj-deadline" type="datetime-local" class=INPUT_CLASS
                            prop:value=move || p_deadline.get()
                            on:input=move |ev| p_deadline.set(event_target_value(&ev)) />
                    </FormField>
                    <div class="flex justify-end gap-2 pt-2">
                        <Button variant=ButtonVariant::Secondary on:click=move |_| create_open.set(false)>"Cancel"</Button>
                        <Button button_type="submit" loading=p_saving>"Post Project"</Button>
                    </div>
                </form>
            </Modal>
        </div>
    }
}
