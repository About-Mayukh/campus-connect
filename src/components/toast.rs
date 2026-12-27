use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;

use crate::components::icons::Icon;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u32,
    pub kind: ToastKind,
    pub message: String,
}

#[derive(Clone, Copy)]
pub struct ToastContext {
    items: RwSignal<Vec<ToastItem>>,
    next_id: RwSignal<u32>,
}

impl ToastContext {
    pub fn provide() -> Self {
        let ctx = Self {
            items: RwSignal::new(Vec::new()),
            next_id: RwSignal::new(1),
        };
        provide_context(ctx);
        ctx
    }

    pub fn push(self, kind: ToastKind, message: impl Into<String>) {
        let id = self.next_id.get_untracked();
        self.next_id.set(id + 1);
        let item = ToastItem {
            id,
            kind,
            message: message.into(),
        };
        self.items.update(|list| list.push(item));

        let items = self.items;
        spawn_local(async move {
            let promise = js_sys::Promise::new(&mut |resolve, _| {
                if let Some(win) = web_sys::window() {
                    let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                        &resolve,
                        Duration::from_secs(4).as_millis() as i32,
                    );
                }
            });
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
            items.update(|list| list.retain(|t| t.id != id));
        });
    }

    pub fn success(self, msg: impl Into<String>) {
        self.push(ToastKind::Success, msg);
    }

    pub fn error(self, msg: impl Into<String>) {
        self.push(ToastKind::Error, msg);
    }

    pub fn info(self, msg: impl Into<String>) {
        self.push(ToastKind::Info, msg);
    }

    pub fn dismiss(self, id: u32) {
        self.items.update(|list| list.retain(|t| t.id != id));
    }
}

pub fn use_toast() -> ToastContext {
    expect_context::<ToastContext>()
}

#[component]
pub fn ToastHost() -> impl IntoView {
    let toast = use_toast();
    view! {
        <div
            class="fixed top-4 right-4 z-50 flex flex-col gap-2 w-full max-w-sm px-4 sm:px-0 pointer-events-none"
            aria-live="polite"
            role="region"
            aria-label="Notifications"
        >
            <For
                each=move || toast.items.get()
                key=|item| item.id
                children=move |item| {
                    let id = item.id;
                    let (container_cls, icon_name, label) = match item.kind {
                        ToastKind::Success => (
                            "bg-white border-emerald-200 text-slate-900",
                            "check-circle",
                            "Success",
                        ),
                        ToastKind::Error => (
                            "bg-white border-rose-200 text-slate-900",
                            "alert-circle",
                            "Error",
                        ),
                        ToastKind::Info => (
                            "bg-white border-sky-200 text-slate-900",
                            "info",
                            "Notice",
                        ),
                    };
                    let icon_cls = match item.kind {
                        ToastKind::Success => "w-5 h-5 text-emerald-600 shrink-0",
                        ToastKind::Error => "w-5 h-5 text-rose-600 shrink-0",
                        ToastKind::Info => "w-5 h-5 text-sky-600 shrink-0",
                    };
                    view! {
                        <div class=format!(
                            "pointer-events-auto flex items-start gap-3 rounded-xl border p-3.5 shadow-lg {container_cls}"
                        )>
                            <Icon name=icon_name class=icon_cls />
                            <div class="flex-1 min-w-0">
                                <p class="text-xs font-semibold uppercase tracking-wide text-slate-500">{label}</p>
                                <p class="text-sm text-slate-800 break-words">{item.message}</p>
                            </div>
                            <button
                                type="button"
                                class="rounded-lg p-1 text-slate-400 hover:bg-slate-100 hover:text-slate-700"
                                aria-label="Dismiss notification"
                                on:click=move |_| toast.dismiss(id)
                            >
                                <Icon name="x" class="w-4 h-4" />
                            </button>
                        </div>
                    }
                }
            />
        </div>
    }
}
