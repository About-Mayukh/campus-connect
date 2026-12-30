use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::Redirect;

use crate::components::toast::ToastContext;
use crate::components::ui::Spinner;
use crate::models::AuthSession;
use crate::supabase;

#[derive(Clone, Copy)]
pub struct AuthContext {
    pub session: RwSignal<Option<AuthSession>>,
    pub loading: RwSignal<bool>,
    pub configured: RwSignal<bool>,
    pub db_error: RwSignal<Option<String>>,
}

impl AuthContext {
    pub fn provide() -> Self {
        let configured = RwSignal::new(supabase::is_configured());
        let ctx = Self {
            session: RwSignal::new(None),
            loading: RwSignal::new(true),
            configured,
            db_error: RwSignal::new(None),
        };
        provide_context(ctx);
        ctx.refresh();
        ctx
    }

    pub fn refresh(self) {
        if !self.configured.get_untracked() {
            self.session.set(None);
            self.loading.set(false);
            return;
        }
        self.loading.set(true);
        spawn_local(async move {
            match supabase::get_current_session().await {
                Ok(maybe_session) => {
                    if let Some(ref s) = maybe_session {
                        self.db_error.set(s.profile_warning.clone());
                    } else {
                        self.db_error.set(None);
                    }
                    self.session.set(maybe_session);
                }
                Err(err) => {
                    self.db_error.set(Some(err));
                    self.session.set(None);
                }
            }
            if let Some(notice) = supabase::consume_auth_hash_notice() {
                if let Some(toast) = use_context::<ToastContext>() {
                    if notice.kind == "error" {
                        toast.error(notice.message);
                    } else {
                        toast.success(notice.message);
                    }
                }
            }
            self.loading.set(false);
        });
    }
}

pub fn use_auth() -> AuthContext {
    expect_context::<AuthContext>()
}

#[component]
pub fn RequireAuth(children: ChildrenFn) -> impl IntoView {
    let auth = use_auth();
    let children = StoredValue::new(children);
    view! {
        <Show
            when=move || !auth.loading.get()
            fallback=|| view! {
                <div class="flex min-h-[50vh] items-center justify-center">
                    <Spinner label="Checking your session..." />
                </div>
            }
        >
            <Show
                when=move || auth.session.get().is_some()
                fallback=|| view! { <Redirect path="/auth/login" /> }
            >
                {children.with_value(|c| c())}
            </Show>
        </Show>
    }
}
