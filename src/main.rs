mod auth;
mod components;
mod models;
mod pages;
mod supabase;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use auth::{AuthContext, RequireAuth};
use components::layout::AppShell;
use components::toast::{ToastContext, ToastHost};
use pages::admin::AdminPage;
use pages::auth::{ForgotPasswordPage, LoginPage, RegisterPage, ResetPasswordPage};
use pages::community::CommunityPage;
use pages::events::EventsPage;
use pages::home::HomePage;
use pages::messages::MessagesPage;
use pages::notices::NoticesPage;
use pages::profile::{ProfilePage, PublicProfilePage};
use pages::shell::NotFoundPage;

#[component]
fn App() -> impl IntoView {
    ToastContext::provide();
    AuthContext::provide();

    view! {
        <Router>
            <ToastHost />
            <AppShell>
                <Routes fallback=NotFoundPage>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/events") view=EventsPage />
                    <Route path=path!("/notices") view=NoticesPage />
                    <Route path=path!("/community") view=CommunityPage />
                    <Route
                        path=path!("/messages")
                        view=|| view! { <RequireAuth><MessagesPage /></RequireAuth> }
                    />
                    <Route
                        path=path!("/profile")
                        view=|| view! { <RequireAuth><ProfilePage /></RequireAuth> }
                    />
                    <Route
                        path=path!("/profiles/:id")
                        view=|| view! { <RequireAuth><PublicProfilePage /></RequireAuth> }
                    />
                    <Route
                        path=path!("/admin")
                        view=|| view! { <RequireAuth><AdminPage /></RequireAuth> }
                    />
                    <Route path=path!("/auth/login") view=LoginPage />
                    <Route path=path!("/auth/register") view=RegisterPage />
                    <Route path=path!("/auth/forgot-password") view=ForgotPasswordPage />
                    <Route path=path!("/auth/reset-password") view=ResetPasswordPage />
                </Routes>
            </AppShell>
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
