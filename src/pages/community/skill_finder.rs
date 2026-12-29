use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

use crate::components::icons::Icon;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Card, EmptyState, Spinner, INPUT_CLASS,
};
use crate::models::{SkillDirectoryEntry, ACADEMIC_YEARS, DEPARTMENTS, POPULAR_SKILLS};
use crate::supabase::{self, app_href};

#[component]
pub fn SkillFinderPanel() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let department = RwSignal::new("all".to_string());
    let year = RwSignal::new("all".to_string());

    let results = RwSignal::new(Vec::<SkillDirectoryEntry>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(Option::<String>::None);

    Effect::new(move |_| {
        let q = query.get();
        let dept = department.get();
        let yr = year.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match supabase::search_students_by_skill(&q, &dept, &yr).await {
                Ok(list) => results.set(list),
                Err(err) => error.set(Some(err)),
            }
            loading.set(false);
        });
    });

    view! {
        <div class="space-y-5">
            <Card class="space-y-4">
                <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
                    <p class="text-sm text-[#64748B]">
                        "Search students by skill to find hackathon teammates and project collaborators."
                    </p>
                    <A
                        href=app_href("/profile")
                        attr:class="inline-flex items-center gap-1.5 text-xs font-medium text-[#2563EB] hover:underline shrink-0"
                    >
                        <Icon name="plus" class="w-3.5 h-3.5" />
                        "Add your skills"
                    </A>
                </div>

                <div class="flex flex-col sm:flex-row gap-3">
                    <div class="relative flex-1">
                        <Icon name="search" class="w-4 h-4 text-[#64748B] absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                        <input
                            type="search"
                            placeholder="Search by skill (e.g., Rust, UI/UX, Python) or name..."
                            class=format!("{INPUT_CLASS} pl-9")
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                    </div>
                    <select
                        aria-label="Filter by department"
                        class=format!("{INPUT_CLASS} sm:w-52")
                        prop:value=move || department.get()
                        on:change=move |ev| department.set(event_target_value(&ev))
                    >
                        <option value="all">"All Departments"</option>
                        {DEPARTMENTS.iter().map(|d| view! { <option value=*d>{*d}</option> }).collect_view()}
                    </select>
                    <select
                        aria-label="Filter by academic year"
                        class=format!("{INPUT_CLASS} sm:w-40")
                        prop:value=move || year.get()
                        on:change=move |ev| year.set(event_target_value(&ev))
                    >
                        <option value="all">"All Years"</option>
                        {ACADEMIC_YEARS.iter().map(|y| view! { <option value=*y>{*y}</option> }).collect_view()}
                    </select>
                </div>

                <div class="flex flex-wrap gap-1.5">
                    {POPULAR_SKILLS.iter().map(|sk| {
                        let sk = *sk;
                        let is_selected = move || query.get().eq_ignore_ascii_case(sk);
                        view! {
                            <button
                                type="button"
                                on:click=move |_| {
                                    if is_selected() {
                                        query.set(String::new());
                                    } else {
                                        query.set(sk.to_string());
                                    }
                                }
                                class=move || {
                                    if is_selected() {
                                        "rounded-full bg-[#172554] px-3 py-1 text-xs font-medium text-white cursor-pointer"
                                    } else {
                                        "rounded-full border border-[#E2E8F0] bg-[#F8FAFC] px-3 py-1 text-xs font-medium text-[#64748B] hover:border-[#2563EB] hover:text-[#2563EB] cursor-pointer"
                                    }
                                }
                            >
                                {sk}
                            </button>
                        }
                    }).collect_view()}
                </div>
            </Card>

            <Show when=move || error.get().is_some()>
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </Show>

            <Show
                when=move || !loading.get()
                fallback=|| view! { <div class="py-10 flex justify-center"><Spinner label="Searching students..." /></div> }
            >
                {move || {
                    let list = results.get();
                    if list.is_empty() {
                        view! {
                            <EmptyState
                                icon="code"
                                title="No matching students found"
                                description="Try clearing a filter or searching for a broader skill tag."
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                                {list.into_iter().map(|p| {
                                    let initials = p.initials();
                                    let profile_href = app_href(&format!("/profiles/{}", p.id));
                                    let name = p.full_name;
                                    let dept = if p.department.is_empty() { "Department unset".to_string() } else { p.department };
                                    let yr = if p.academic_year.is_empty() { "Year unset".to_string() } else { p.academic_year };
                                    let bio = p.bio;
                                    let collab = p.collaboration_available;
                                    let avatar = p.avatar_url;
                                    let skills = p.skills;
                                    view! {
                                        <Card class="flex flex-col gap-3 hover:shadow-md">
                                            <div class="flex items-start gap-3">
                                                {match avatar.filter(|u| !u.is_empty()) {
                                                    Some(url) => view! {
                                                        <img src=url alt=name.clone() class="h-12 w-12 rounded-xl object-cover border border-[#E2E8F0] shrink-0" loading="lazy" />
                                                    }.into_any(),
                                                    None => view! {
                                                        <div class="flex h-12 w-12 shrink-0 items-center justify-center rounded-xl bg-[#172554] text-sm font-bold text-white">
                                                            {initials}
                                                        </div>
                                                    }.into_any(),
                                                }}
                                                <div class="min-w-0 flex-1">
                                                    <h3 class="truncate text-base font-semibold text-[#0F172A]">{name}</h3>
                                                    <p class="truncate text-xs text-[#64748B]">{dept} " · " {yr}</p>
                                                    {if collab {
                                                        view! { <div class="mt-1"><Badge tone=BadgeTone::Success>"Open to Collaborate"</Badge></div> }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                </div>
                                            </div>
                                            {if !bio.is_empty() {
                                                view! { <p class="text-xs text-[#475569] line-clamp-2">{bio}</p> }.into_any()
                                            } else {
                                                view! { <span></span> }.into_any()
                                            }}
                                            <div class="flex flex-wrap gap-1.5">
                                                {if skills.is_empty() {
                                                    view! { <span class="text-xs text-[#94A3B8]">"No skills listed yet"</span> }.into_any()
                                                } else {
                                                    skills.into_iter().take(6).map(|sk| view! {
                                                        <Badge tone=BadgeTone::Blue>{sk.skill_name}</Badge>
                                                    }).collect_view().into_any()
                                                }}
                                            </div>
                                            <div class="mt-auto pt-2 border-t border-[#E2E8F0]">
                                                <A
                                                    href=profile_href
                                                    attr:class="text-xs font-medium text-[#2563EB] hover:underline"
                                                >
                                                    "View Public Profile →"
                                                </A>
                                            </div>
                                        </Card>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </Show>
        </div>
    }
}
