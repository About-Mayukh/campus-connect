mod lost_found;
mod projects;
mod skill_finder;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::ui::{EmptyState, PageHeader};
use crate::supabase::app_href;

use lost_found::LostFoundPanel;
use projects::ProjectsPanel;
use skill_finder::SkillFinderPanel;

#[component]
pub fn CommunityPage() -> impl IntoView {
    let auth = use_auth();
    let query = use_query_map();
    let initial_tab = match query.get_untracked().get("tab").as_deref() {
        Some("skills") => "skills",
        Some("projects") => "projects",
        _ => "lost-found",
    };
    let active_tab = RwSignal::new(initial_tab.to_string());

    let tabs = [
        ("lost-found", "Lost & Found", "compass"),
        ("skills", "Skill Finder", "code"),
        ("projects", "Projects", "folder"),
        ("clubs", "Clubs", "users"),
    ];

    view! {
        <PageHeader
            title="Community"
            subtitle="Report lost belongings, discover skilled teammates, and collaborate on student projects."
        />

        // Sub-navigation tabs
        <div class="mb-6 flex flex-wrap gap-2 border-b border-[#E2E8F0] pb-3">
            {tabs.into_iter().map(|(id, label, icon)| {
                let active = move || active_tab.get() == id;
                view! {
                    <button
                        type="button"
                        on:click=move |_| active_tab.set(id.to_string())
                        class=move || {
                            if active() {
                                "inline-flex items-center gap-2 rounded-lg bg-[#172554] px-4 py-2 text-sm font-medium text-white shadow-sm cursor-pointer"
                            } else {
                                "inline-flex items-center gap-2 rounded-lg border border-[#E2E8F0] bg-white px-4 py-2 text-sm font-medium text-[#64748B] hover:text-[#0F172A] cursor-pointer"
                            }
                        }
                    >
                        <Icon name=icon class="w-4 h-4" />
                        <span>{label}</span>
                    </button>
                }
            }).collect_view()}
        </div>

        <Show
            when=move || auth.session.get().is_some()
            fallback=|| view! {
                <EmptyState
                    icon="shield"
                    title="Sign in to access Campus Community"
                    description="Lost & Found, Skill Finder, and Project Collaboration are restricted to verified campus accounts via Supabase Row Level Security."
                >
                    <A
                        href=app_href("/auth/login")
                        attr:class="inline-flex items-center gap-2 rounded-lg bg-[#172554] px-4 py-2.5 text-sm font-medium text-white hover:bg-[#1E3A8A]"
                    >
                        "Sign In"
                    </A>
                </EmptyState>
            }
        >
            {move || match active_tab.get().as_str() {
                "skills" => view! { <SkillFinderPanel /> }.into_any(),
                "projects" => view! { <ProjectsPanel /> }.into_any(),
                "clubs" => view! {
                    <EmptyState
                        icon="users"
                        title="Clubs Directory (Future Scope)"
                        description="Club management is planned as a future enhancement. Student clubs can currently publish activities via the Campus Event Hub."
                    />
                }.into_any(),
                _ => view! { <LostFoundPanel /> }.into_any(),
            }}
        </Show>
    }
}
