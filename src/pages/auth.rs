use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{Alert, AlertTone, Button, ButtonVariant, Card, FormField, INPUT_CLASS};
use crate::models::{ACADEMIC_YEARS, DEPARTMENTS};
use crate::supabase::{self, app_href};

#[component]
fn AuthCardFrame(title: &'static str, subtitle: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="mx-auto max-w-md py-6 sm:py-10">
            <div class="mb-6 text-center">
                <div class="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-2xl bg-[#172554] text-white shadow-sm">
                    <Icon name="graduation-cap" class="w-6 h-6" />
                </div>
                <h1 class="text-2xl font-bold tracking-tight text-[#0F172A]">{title}</h1>
                <p class="mt-1 text-sm text-[#64748B]">{subtitle}</p>
            </div>
            <Card>{children()}</Card>
        </div>
    }
}

#[component]
pub fn LoginPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let navigate = use_navigate();

    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);
    let resend_loading = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let email_val = email.get().trim().to_string();
        let pass_val = password.get();

        if email_val.is_empty() || !email_val.contains('@') {
            error.set(Some("Please enter a valid college email address.".into()));
            return;
        }
        if pass_val.is_empty() {
            error.set(Some("Please enter your password.".into()));
            return;
        }

        error.set(None);
        loading.set(true);
        let nav = navigate.clone();
        spawn_local(async move {
            match supabase::sign_in(&email_val, &pass_val).await {
                Ok(session) => {
                    let dest = match session.profile.as_ref() {
                        Some(p) if p.is_admin() => "/admin",
                        Some(p) if p.is_teacher() => "/teacher",
                        _ => "/",
                    };
                    auth.db_error.set(session.profile_warning.clone());
                    auth.session.set(Some(session));
                    toast.success("Welcome back to Campus Connect.");
                    nav(dest, Default::default());
                }
                Err(msg) => error.set(Some(msg)),
            }
            loading.set(false);
        });
    };

    let on_resend = move |_| {
        let email_val = email.get().trim().to_string();
        if email_val.is_empty() || !email_val.contains('@') {
            error.set(Some("Enter your email above to resend the verification link.".into()));
            return;
        }
        resend_loading.set(true);
        spawn_local(async move {
            match supabase::resend_verification(&email_val).await {
                Ok(_) => toast.success("Verification email sent. Check your inbox."),
                Err(msg) => toast.error(msg),
            }
            resend_loading.set(false);
        });
    };

    view! {
        <AuthCardFrame
            title="Sign in to Campus Connect"
            subtitle="One Campus. One Community."
        >
            <form class="space-y-4" on:submit=on_submit>
                <Show when=move || error.get().is_some()>
                    <Alert tone=AlertTone::Error>
                        {move || error.get().unwrap_or_default()}
                    </Alert>
                </Show>

                <FormField label="College Email" id="login-email">
                    <input
                        id="login-email"
                        type="email"
                        required
                        autocomplete="email"
                        placeholder="you@college.edu"
                        class=INPUT_CLASS
                        prop:value=move || email.get()
                        on:input=move |ev| email.set(event_target_value(&ev))
                    />
                </FormField>

                <FormField label="Password" id="login-password">
                    <input
                        id="login-password"
                        type="password"
                        required
                        autocomplete="current-password"
                        placeholder="Enter your password"
                        class=INPUT_CLASS
                        prop:value=move || password.get()
                        on:input=move |ev| password.set(event_target_value(&ev))
                    />
                </FormField>

                <div class="flex items-center justify-between text-xs">
                    <button
                        type="button"
                        disabled=move || resend_loading.get()
                        on:click=on_resend
                        class="font-medium text-[#64748B] hover:text-[#2563EB] cursor-pointer"
                    >
                        "Resend verification email"
                    </button>
                    <A href=app_href("/auth/forgot-password") attr:class="font-medium text-[#2563EB] hover:underline">
                        "Forgot password?"
                    </A>
                </div>

                <Button
                    button_type="submit"
                    loading=loading
                    class="w-full"
                >
                    "Sign In"
                </Button>
            </form>

            <p class="mt-5 border-t border-[#E2E8F0] pt-4 text-center text-sm text-[#64748B]">
                "New to Campus Connect? "
                <A href=app_href("/auth/register") attr:class="font-semibold text-[#2563EB] hover:underline">
                    "Create a student account"
                </A>
            </p>
        </AuthCardFrame>
    }
}

#[component]
pub fn RegisterPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let navigate = use_navigate();

    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let role = RwSignal::new("student".to_string());
    let department = RwSignal::new(DEPARTMENTS[0].to_string());
    let academic_year = RwSignal::new(ACADEMIC_YEARS[0].to_string());
    let password = RwSignal::new(String::new());
    let confirm_password = RwSignal::new(String::new());

    let error = RwSignal::new(Option::<String>::None);
    let success = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name_val = full_name.get().trim().to_string();
        let email_val = email.get().trim().to_string();
        let dept_val = department.get();
        let year_val = academic_year.get();
        let role_val = role.get();
        let pass_val = password.get();
        let confirm_val = confirm_password.get();

        if name_val.len() < 2 {
            error.set(Some("Full name must be at least 2 characters.".into()));
            return;
        }
        if !email_val.contains('@') || !email_val.contains('.') {
            error.set(Some("Please enter a valid college email address.".into()));
            return;
        }
        if pass_val.len() < 8 {
            error.set(Some("Password must be at least 8 characters long.".into()));
            return;
        }
        if pass_val != confirm_val {
            error.set(Some("Passwords do not match.".into()));
            return;
        }

        error.set(None);
        success.set(None);
        loading.set(true);
        let nav = navigate.clone();

        spawn_local(async move {
            match supabase::sign_up(&name_val, &email_val, &pass_val, &dept_val, &year_val, &role_val).await {
                Ok(res) => {
                    if res.has_session {
                        let dest = if role_val == "teacher" { "/teacher" } else { "/profile" };
                        auth.refresh();
                        toast.success(if role_val == "teacher" {
                            "Teacher account created! Submit verification to unlock publishing."
                        } else {
                            "Account created! Welcome to Campus Connect."
                        });
                        nav(dest, Default::default());
                    } else if res.needs_email_verification {
                        success.set(Some(format!(
                            "Account created for {}. Please check your inbox and verify your email before signing in.",
                            res.email
                        )));
                        toast.info("Verification email sent.");
                    } else {
                        success.set(Some(
                            "Registration submitted. Please sign in to continue.".into(),
                        ));
                    }
                }
                Err(msg) => error.set(Some(msg)),
            }
            loading.set(false);
        });
    };

    view! {
        <AuthCardFrame
            title="Create Student Account"
            subtitle="Join your campus community in one place"
        >
            <form class="space-y-4" on:submit=on_submit>
                <Show when=move || error.get().is_some()>
                    <Alert tone=AlertTone::Error>
                        {move || error.get().unwrap_or_default()}
                    </Alert>
                </Show>

                <Show when=move || success.get().is_some()>
                    <Alert tone=AlertTone::Success title="Check your email">
                        {move || success.get().unwrap_or_default()}
                    </Alert>
                </Show>

                <FormField label="Account Type" id="reg-role">
                    <div class="grid grid-cols-2 gap-2">
                        <button
                            type="button"
                            on:click=move |_| role.set("student".to_string())
                            class=move || if role.get() == "student" {
                                "rounded-lg border-2 border-[#172554] bg-[#172554]/5 px-3 py-2 text-sm font-semibold text-[#172554] cursor-pointer"
                            } else {
                                "rounded-lg border border-[#E2E8F0] bg-white px-3 py-2 text-sm font-medium text-[#64748B] cursor-pointer"
                            }
                        >"Student"</button>
                        <button
                            type="button"
                            on:click=move |_| role.set("teacher".to_string())
                            class=move || if role.get() == "teacher" {
                                "rounded-lg border-2 border-[#172554] bg-[#172554]/5 px-3 py-2 text-sm font-semibold text-[#172554] cursor-pointer"
                            } else {
                                "rounded-lg border border-[#E2E8F0] bg-white px-3 py-2 text-sm font-medium text-[#64748B] cursor-pointer"
                            }
                        >"Teacher"</button>
                    </div>
                </FormField>

                <FormField label="Full Name" id="reg-name">
                    <input
                        id="reg-name"
                        type="text"
                        required
                        autocomplete="name"
                        placeholder="e.g., Priya Sharma"
                        class=INPUT_CLASS
                        prop:value=move || full_name.get()
                        on:input=move |ev| full_name.set(event_target_value(&ev))
                    />
                </FormField>

                <FormField label="College Email" id="reg-email">
                    <input
                        id="reg-email"
                        type="email"
                        required
                        autocomplete="email"
                        placeholder="you@college.edu"
                        class=INPUT_CLASS
                        prop:value=move || email.get()
                        on:input=move |ev| email.set(event_target_value(&ev))
                    />
                </FormField>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <FormField label="Department" id="reg-dept">
                        <select
                            id="reg-dept"
                            class=INPUT_CLASS
                            prop:value=move || department.get()
                            on:change=move |ev| department.set(event_target_value(&ev))
                        >
                            {DEPARTMENTS.iter().map(|d| view! { <option value=*d>{*d}</option> }).collect_view()}
                        </select>
                    </FormField>

                    <FormField label="Academic Year" id="reg-year">
                        <select
                            id="reg-year"
                            class=INPUT_CLASS
                            prop:value=move || academic_year.get()
                            on:change=move |ev| academic_year.set(event_target_value(&ev))
                        >
                            {ACADEMIC_YEARS.iter().map(|y| view! { <option value=*y>{*y}</option> }).collect_view()}
                        </select>
                    </FormField>
                </div>

                <FormField
                    label="Password"
                    id="reg-password"
                    hint="At least 8 characters. Handled securely by Supabase Auth."
                >
                    <input
                        id="reg-password"
                        type="password"
                        required
                        autocomplete="new-password"
                        placeholder="Create a strong password"
                        class=INPUT_CLASS
                        prop:value=move || password.get()
                        on:input=move |ev| password.set(event_target_value(&ev))
                    />
                </FormField>

                <FormField label="Confirm Password" id="reg-confirm">
                    <input
                        id="reg-confirm"
                        type="password"
                        required
                        autocomplete="new-password"
                        placeholder="Re-enter your password"
                        class=INPUT_CLASS
                        prop:value=move || confirm_password.get()
                        on:input=move |ev| confirm_password.set(event_target_value(&ev))
                    />
                </FormField>

                <p class="text-xs text-[#64748B]">
                    {move || if role.get() == "teacher" {
                        "Teacher accounts start unverified (Pending Verification). An administrator must verify your institutional identity before you can publish official notices or events."
                    } else {
                        "Student accounts get immediate access. Admin accounts cannot be self-registered."
                    }}
                </p>

                <Button
                    button_type="submit"
                    loading=loading
                    class="w-full"
                >
                    "Create Account"
                </Button>
            </form>

            <p class="mt-5 border-t border-[#E2E8F0] pt-4 text-center text-sm text-[#64748B]">
                "Already have an account? "
                <A href=app_href("/auth/login") attr:class="font-semibold text-[#2563EB] hover:underline">
                    "Sign in"
                </A>
            </p>
        </AuthCardFrame>
    }
}

#[component]
pub fn ForgotPasswordPage() -> impl IntoView {
    let toast = use_toast();
    let email = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let sent = RwSignal::new(false);
    let loading = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let email_val = email.get().trim().to_string();
        if email_val.is_empty() || !email_val.contains('@') {
            error.set(Some("Please enter a valid email address.".into()));
            return;
        }
        error.set(None);
        loading.set(true);
        spawn_local(async move {
            match supabase::request_password_reset(&email_val).await {
                Ok(_) => {
                    sent.set(true);
                    toast.success("Password reset link sent if the account exists.");
                }
                Err(msg) => error.set(Some(msg)),
            }
            loading.set(false);
        });
    };

    view! {
        <AuthCardFrame
            title="Reset Password"
            subtitle="We will send a secure reset link to your email"
        >
            <form class="space-y-4" on:submit=on_submit>
                <Show when=move || error.get().is_some()>
                    <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
                </Show>
                <Show when=move || sent.get()>
                    <Alert tone=AlertTone::Success title="Reset link sent">
                        "Check your inbox and follow the link to set a new password."
                    </Alert>
                </Show>

                <FormField label="College Email" id="reset-email">
                    <input
                        id="reset-email"
                        type="email"
                        required
                        placeholder="you@college.edu"
                        class=INPUT_CLASS
                        prop:value=move || email.get()
                        on:input=move |ev| email.set(event_target_value(&ev))
                    />
                </FormField>

                <Button button_type="submit" loading=loading class="w-full">
                    "Send Reset Link"
                </Button>
            </form>

            <p class="mt-5 border-t border-[#E2E8F0] pt-4 text-center text-sm">
                <A href=app_href("/auth/login") attr:class="font-medium text-[#2563EB] hover:underline">
                    "Back to Sign In"
                </A>
            </p>
        </AuthCardFrame>
    }
}

#[component]
pub fn ResetPasswordPage() -> impl IntoView {
    let toast = use_toast();
    let navigate = use_navigate();
    let password = RwSignal::new(String::new());
    let confirm = RwSignal::new(String::new());
    let error = RwSignal::new(Option::<String>::None);
    let loading = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let p = password.get();
        if p.len() < 8 {
            error.set(Some("Password must be at least 8 characters.".into()));
            return;
        }
        if p != confirm.get() {
            error.set(Some("Passwords do not match.".into()));
            return;
        }
        error.set(None);
        loading.set(true);
        let nav = navigate.clone();
        spawn_local(async move {
            match supabase::update_password(&p).await {
                Ok(_) => {
                    toast.success("Password updated successfully.");
                    nav("/", Default::default());
                }
                Err(msg) => error.set(Some(msg)),
            }
            loading.set(false);
        });
    };

    view! {
        <AuthCardFrame
            title="Set New Password"
            subtitle="Choose a new password for your Campus Connect account"
        >
            <form class="space-y-4" on:submit=on_submit>
                <Show when=move || error.get().is_some()>
                    <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
                </Show>

                <FormField label="New Password" id="new-pass">
                    <input
                        id="new-pass"
                        type="password"
                        required
                        class=INPUT_CLASS
                        prop:value=move || password.get()
                        on:input=move |ev| password.set(event_target_value(&ev))
                    />
                </FormField>

                <FormField label="Confirm New Password" id="confirm-pass">
                    <input
                        id="confirm-pass"
                        type="password"
                        required
                        class=INPUT_CLASS
                        prop:value=move || confirm.get()
                        on:input=move |ev| confirm.set(event_target_value(&ev))
                    />
                </FormField>

                <Button button_type="submit" loading=loading class="w-full" variant=ButtonVariant::Primary>
                    "Update Password"
                </Button>
            </form>
        </AuthCardFrame>
    }
}
