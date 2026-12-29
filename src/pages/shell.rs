use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::ui::EmptyState;
use crate::supabase::app_href;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <EmptyState
            icon="alert-circle"
            title="Page not found"
            description="The page you requested does not exist."
        >
            <A
                href=app_href("/")
                attr:class="inline-flex items-center gap-2 rounded-lg bg-[#172554] px-4 py-2 text-sm font-medium text-white hover:bg-[#1E3A8A]"
            >
                "Return Home"
            </A>
        </EmptyState>
    }
}
