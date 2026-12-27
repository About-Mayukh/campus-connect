use leptos::prelude::*;

use crate::components::icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[component]
pub fn Button(
    #[prop(default = ButtonVariant::Primary)] variant: ButtonVariant,
    #[prop(default = "button")] button_type: &'static str,
    #[prop(into, default = false.into())] disabled: Signal<bool>,
    #[prop(into, default = false.into())] loading: Signal<bool>,
    #[prop(default = "")] class: &'static str,
    children: Children,
) -> impl IntoView {
    let base = "inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2.5 text-sm font-medium cursor-pointer disabled:cursor-not-allowed disabled:opacity-60";
    let style = match variant {
        ButtonVariant::Primary => "bg-[#172554] text-white hover:bg-[#1E3A8A] shadow-sm",
        ButtonVariant::Secondary => {
            "bg-white text-[#0F172A] border border-[#E2E8F0] hover:bg-[#F8FAFC] shadow-sm"
        }
        ButtonVariant::Ghost => "text-[#64748B] hover:bg-[#F1F5F9] hover:text-[#0F172A]",
        ButtonVariant::Danger => "bg-rose-600 text-white hover:bg-rose-700 shadow-sm",
    };

    view! {
        <button
            type=button_type
            disabled=move || disabled.get() || loading.get()
            class=format!("{base} {style} {class}")
        >
            <Show when=move || loading.get()>
                <span class="h-4 w-4 animate-spin rounded-full border-2 border-current border-t-transparent" aria-hidden="true"></span>
            </Show>
            {children()}
        </button>
    }
}

#[component]
pub fn Card(
    #[prop(default = "")] class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=format!("rounded-xl border border-[#E2E8F0] bg-white p-5 sm:p-6 shadow-sm {class}")>
            {children()}
        </div>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Navy,
    Blue,
    Sky,
    Success,
    Warning,
    Danger,
    Neutral,
}

#[component]
pub fn Badge(
    #[prop(default = BadgeTone::Neutral)] tone: BadgeTone,
    children: Children,
) -> impl IntoView {
    let cls = match tone {
        BadgeTone::Navy => "bg-[#172554]/10 text-[#172554] border-[#172554]/20",
        BadgeTone::Blue => "bg-[#2563EB]/10 text-[#2563EB] border-[#2563EB]/20",
        BadgeTone::Sky => "bg-[#38BDF8]/15 text-[#0369A1] border-[#38BDF8]/30",
        BadgeTone::Success => "bg-emerald-50 text-emerald-700 border-emerald-200",
        BadgeTone::Warning => "bg-amber-50 text-amber-800 border-amber-200",
        BadgeTone::Danger => "bg-rose-50 text-rose-700 border-rose-200",
        BadgeTone::Neutral => "bg-slate-100 text-[#64748B] border-[#E2E8F0]",
    };
    view! {
        <span class=format!("inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium {cls}")>
            {children()}
        </span>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertTone {
    Info,
    Success,
    Warning,
    Error,
}

#[component]
pub fn Alert(
    #[prop(default = AlertTone::Info)] tone: AlertTone,
    #[prop(optional)] title: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let (cls, icon, icon_cls) = match tone {
        AlertTone::Info => (
            "border-sky-200 bg-sky-50 text-slate-800",
            "info",
            "w-5 h-5 text-[#2563EB] shrink-0 mt-0.5",
        ),
        AlertTone::Success => (
            "border-emerald-200 bg-emerald-50 text-emerald-900",
            "check-circle",
            "w-5 h-5 text-emerald-600 shrink-0 mt-0.5",
        ),
        AlertTone::Warning => (
            "border-amber-200 bg-amber-50 text-amber-900",
            "alert-circle",
            "w-5 h-5 text-amber-600 shrink-0 mt-0.5",
        ),
        AlertTone::Error => (
            "border-rose-200 bg-rose-50 text-rose-900",
            "alert-circle",
            "w-5 h-5 text-rose-600 shrink-0 mt-0.5",
        ),
    };
    view! {
        <div role="alert" class=format!("flex items-start gap-3 rounded-xl border p-4 text-sm {cls}")>
            <Icon name=icon class=icon_cls />
            <div class="flex-1 min-w-0">
                {title.map(|t| view! { <p class="font-semibold mb-0.5">{t}</p> })}
                <div>{children()}</div>
            </div>
        </div>
    }
}

#[component]
pub fn Spinner(#[prop(default = "Loading...")] label: &'static str) -> impl IntoView {
    view! {
        <div class="inline-flex items-center gap-2.5 text-sm text-[#64748B]" role="status">
            <span class="h-5 w-5 animate-spin rounded-full border-2 border-[#E2E8F0] border-t-[#2563EB]" aria-hidden="true"></span>
            <span>{label}</span>
        </div>
    }
}

#[component]
pub fn EmptyState(
    icon: &'static str,
    title: &'static str,
    description: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-[#E2E8F0] bg-white px-6 py-12 text-center">
            <div class="mb-3 flex h-12 w-12 items-center justify-center rounded-full bg-[#172554]/5 text-[#172554]">
                <Icon name=icon class="w-6 h-6" />
            </div>
            <h3 class="text-base font-semibold text-[#0F172A]">{title}</h3>
            <p class="mt-1.5 max-w-md text-sm text-[#64748B]">{description}</p>
            {children.map(|c| view! { <div class="mt-5">{c()}</div> })}
        </div>
    }
}

#[component]
pub fn Modal(
    open: RwSignal<bool>,
    title: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || open.get()>
            <div
                class="fixed inset-0 z-50 flex items-center justify-center bg-[#0F172A]/40 p-4"
                role="dialog"
                aria-modal="true"
                aria-label=title
            >
                <div class="w-full max-w-lg rounded-2xl border border-[#E2E8F0] bg-white p-6 shadow-xl">
                    <div class="flex items-center justify-between border-b border-[#E2E8F0] pb-3 mb-4">
                        <h2 class="text-lg font-semibold text-[#0F172A]">{title}</h2>
                        <button
                            type="button"
                            class="rounded-lg p-1.5 text-[#64748B] hover:bg-slate-100 hover:text-[#0F172A]"
                            aria-label="Close modal"
                            on:click=move |_| open.set(false)
                        >
                            <Icon name="x" class="w-5 h-5" />
                        </button>
                    </div>
                    {children()}
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn PageHeader(
    title: &'static str,
    subtitle: &'static str,
    #[prop(optional)] badge: Option<&'static str>,
) -> impl IntoView {
    view! {
        <div class="mb-6 flex flex-col gap-1 sm:flex-row sm:items-center sm:justify-between">
            <div>
                <div class="flex items-center gap-2.5">
                    <h1 class="text-2xl font-bold tracking-tight text-[#0F172A]">{title}</h1>
                    {badge.map(|b| view! { <Badge tone=BadgeTone::Sky>{b}</Badge> })}
                </div>
                <p class="mt-1 text-sm text-[#64748B]">{subtitle}</p>
            </div>
        </div>
    }
}

#[component]
pub fn FormField(
    label: &'static str,
    id: &'static str,
    #[prop(optional)] hint: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="space-y-1.5">
            <label for=id class="block text-sm font-medium text-[#0F172A]">
                {label}
            </label>
            {children()}
            {hint.map(|h| view! { <p class="text-xs text-[#64748B]">{h}</p> })}
        </div>
    }
}

pub const INPUT_CLASS: &str = "w-full rounded-lg border border-[#E2E8F0] bg-white px-3.5 py-2.5 text-sm text-[#0F172A] placeholder:text-[#94A3B8] focus:border-[#2563EB] focus:ring-2 focus:ring-[#2563EB]/20 focus:outline-none";

/// Displays the official Verified Teacher badge (only rendered for admin-approved teachers).
#[component]
pub fn VerifiedTeacherBadge() -> impl IntoView {
    view! {
        <span class="inline-flex items-center gap-1 rounded-full border border-emerald-200 bg-emerald-50 px-2.5 py-0.5 text-xs font-semibold text-emerald-700">
            <Icon name="check-circle" class="w-3.5 h-3.5 text-emerald-600" />
            <span>"Verified Teacher"</span>
        </span>
    }
}

/// Reusable confirmation dialog for destructive or high-impact admin actions.
#[component]
pub fn ConfirmDialog(
    open: RwSignal<bool>,
    title: &'static str,
    description: Signal<String>,
    confirm_label: &'static str,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let reason = RwSignal::new(String::new());
    view! {
        <Modal open=open title=title>
            <div class="space-y-4 text-sm">
                <p class="text-[#475569]">{move || description.get()}</p>
                <div class="flex justify-end gap-2 pt-2">
                    <Button variant=ButtonVariant::Secondary on:click=move |_| {
                        reason.set(String::new());
                        open.set(false);
                    }>
                        "Cancel"
                    </Button>
                    <Button variant=ButtonVariant::Danger on:click=move |_| {
                        open.set(false);
                        on_confirm.run(());
                    }>
                        {confirm_label}
                    </Button>
                </div>
            </div>
        </Modal>
    }
}
