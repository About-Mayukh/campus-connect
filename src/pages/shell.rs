use leptos::prelude::*;
use leptos_router::components::A;

use crate::auth::use_auth;
use crate::components::ui::{Alert, AlertTone, EmptyState, PageHeader};

#[component]
pub fn AdminPage() -> impl IntoView {
    let auth = use_auth();
    let is_admin = move || {
        auth.session
            .get()
            .and_then(|s| s.profile)
            .map(|p| p.is_admin())
            .unwrap_or(false)
    };
    view! {
        <PageHeader
            title="Admin Dashboard"
            subtitle="Manage users, events, official notices, and moderation reports."
            badge="Phase 5"
        />
        <Show
            when=is_admin
            fallback=|| view! {
                <Alert tone=AlertTone::Error title="Access denied">
                    "This section is restricted to College Admin and Super Admin accounts. All admin operations are also enforced by PostgreSQL Row Level Security."
                </Alert>
            }
        >
            <EmptyState
                icon="shield"
                title="Admin tools scheduled for Phase 5"
                description="Your admin role is verified. Live user verification, event approvals, notice publishing, and moderation queues will be added in Phase 5."
            />
        </Show>
    }
}

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <EmptyState
            icon="alert-circle"
            title="Page not found"
            description="The page you requested does not exist."
        >
            <A
                href="/"
                attr:class="inline-flex items-center gap-2 rounded-lg bg-[#172554] px-4 py-2 text-sm font-medium text-white hover:bg-[#1E3A8A]"
            >
                "Return Home"
            </A>
        </EmptyState>
    }
}
