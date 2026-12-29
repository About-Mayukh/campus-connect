use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_query_map;

use crate::auth::use_auth;
use crate::components::icons::Icon;
use crate::components::toast::use_toast;
use crate::components::ui::{
    Alert, AlertTone, Badge, BadgeTone, Button, ButtonVariant, Card, EmptyState, PageHeader,
    Spinner, INPUT_CLASS,
};
use crate::models::{ConnectionRequest, ConversationSummary, MessageItem, NotificationItem};
use crate::supabase::{self, app_href};

#[component]
pub fn MessagesPage() -> impl IntoView {
    let auth = use_auth();
    let toast = use_toast();
    let query = use_query_map();

    let initial_tab = match query.get_untracked().get("tab").as_deref() {
        Some("connections") => "connections",
        Some("notifications") => "notifications",
        _ => "chats",
    };
    let active_tab = RwSignal::new(initial_tab.to_string());
    let active_conv_id = RwSignal::new(query.get_untracked().get("chat").filter(|s| !s.is_empty()));

    let convs = RwSignal::new(Vec::<ConversationSummary>::new());
    let requests = RwSignal::new(Vec::<ConnectionRequest>::new());
    let notifications = RwSignal::new(Vec::<NotificationItem>::new());
    let messages = RwSignal::new(Vec::<MessageItem>::new());

    let loading = RwSignal::new(true);
    let msgs_loading = RwSignal::new(false);
    let sending = RwSignal::new(false);
    let error = RwSignal::new(Option::<String>::None);
    let draft = RwSignal::new(String::new());
    let reload_key = RwSignal::new(0u32);

    // Load overview data when tab/reload changes
    Effect::new(move |_| {
        let _ = reload_key.get();
        let tab = active_tab.get();
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            match tab.as_str() {
                "connections" => match supabase::list_connection_requests().await {
                    Ok(list) => requests.set(list),
                    Err(e) => error.set(Some(e)),
                },
                "notifications" => match supabase::list_notifications().await {
                    Ok(list) => notifications.set(list),
                    Err(e) => error.set(Some(e)),
                },
                _ => match supabase::list_conversations().await {
                    Ok(list) => convs.set(list),
                    Err(e) => error.set(Some(e)),
                },
            }
            loading.set(false);
        });
    });

    // Load messages when active conversation changes
    Effect::new(move |_| {
        if let Some(cid) = active_conv_id.get() {
            msgs_loading.set(true);
            spawn_local(async move {
                match supabase::list_messages(&cid).await {
                    Ok(list) => messages.set(list),
                    Err(e) => toast.error(e),
                }
                msgs_loading.set(false);
            });
        } else {
            messages.set(Vec::new());
        }
    });

    let on_send_message = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Some(cid) = active_conv_id.get_untracked() else {
            return;
        };
        let text = draft.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        if text.len() > 2000 {
            toast.error("Message cannot exceed 2000 characters.");
            return;
        }
        sending.set(true);
        spawn_local(async move {
            match supabase::send_message(&cid, &text).await {
                Ok(msg) => {
                    messages.update(|list| list.push(msg));
                    draft.set(String::new());
                }
                Err(e) => toast.error(e),
            }
            sending.set(false);
        });
    };

    let on_refresh_chat = move |_| {
        if let Some(cid) = active_conv_id.get_untracked() {
            msgs_loading.set(true);
            spawn_local(async move {
                if let Ok(list) = supabase::list_messages(&cid).await {
                    messages.set(list);
                }
                msgs_loading.set(false);
            });
        }
    };

    let on_respond_req = Callback::new(move |(req_id, status): (String, &'static str)| {
        spawn_local(async move {
            match supabase::respond_connection_request(&req_id, status).await {
                Ok(_) => {
                    toast.success(format!("Connection request {status}."));
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let on_cancel_req = Callback::new(move |req_id: String| {
        spawn_local(async move {
            match supabase::cancel_connection_request(&req_id).await {
                Ok(_) => {
                    toast.info("Request cancelled.");
                    reload_key.update(|k| *k += 1);
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let on_open_chat = Callback::new(move |other_id: String| {
        spawn_local(async move {
            match supabase::open_conversation_with(&other_id).await {
                Ok(cid) => {
                    active_conv_id.set(Some(cid));
                    active_tab.set("chats".to_string());
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let on_mark_read = Callback::new(move |nid: String| {
        spawn_local(async move {
            match supabase::mark_notification_read(&nid).await {
                Ok(_) => {
                    notifications.update(|list| {
                        for n in list.iter_mut() {
                            if n.id == nid {
                                n.is_read = true;
                            }
                        }
                    });
                }
                Err(e) => toast.error(e),
            }
        });
    });

    let on_mark_all_read = move |_| {
        spawn_local(async move {
            match supabase::mark_all_notifications_read().await {
                Ok(_) => {
                    notifications.update(|list| {
                        for n in list.iter_mut() {
                            n.is_read = true;
                        }
                    });
                    toast.success("All notifications marked as read.");
                }
                Err(e) => toast.error(e),
            }
        });
    };

    view! {
        <div class="mb-6 flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <PageHeader
                title="Messages & Notifications"
                subtitle="Manage connection requests, private one-to-one conversations, and campus alerts."
            />
            <Button
                variant=ButtonVariant::Secondary
                on:click=move |_| reload_key.update(|k| *k += 1)
            >
                <Icon name="refresh" class="w-4 h-4" />
                "Refresh"
            </Button>
        </div>

        <div class="mb-6 flex flex-wrap gap-2 border-b border-[#E2E8F0] pb-3">
            {[("chats", "Conversations", "message"), ("connections", "Connections", "users"), ("notifications", "Notifications", "bell")]
                .into_iter()
                .map(|(id, label, icon)| {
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

        <Show when=move || error.get().is_some()>
            <div class="mb-4">
                <Alert tone=AlertTone::Error>{move || error.get().unwrap_or_default()}</Alert>
            </div>
        </Show>

        <Show
            when=move || !loading.get()
            fallback=|| view! { <div class="py-12 flex justify-center"><Spinner label="Loading..." /></div> }
        >
            {move || match active_tab.get().as_str() {
                "connections" => {
                    let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                    let list = requests.get();
                    if list.is_empty() {
                        view! {
                            <EmptyState
                                icon="users"
                                title="No connections yet"
                                description="Visit Skill Finder or a student's public profile to send a connection request."
                            >
                                <A
                                    href=app_href("/community?tab=skills")
                                    attr:class="rounded-lg bg-[#172554] px-4 py-2 text-sm font-medium text-white"
                                >
                                    "Open Skill Finder"
                                </A>
                            </EmptyState>
                        }.into_any()
                    } else {
                        view! {
                            <div class="space-y-3">
                                {list.into_iter().map(|req| {
                                    let is_incoming = req.receiver_id == my_id;
                                    let other = if is_incoming { req.sender } else { req.receiver };
                                    let other_id = if is_incoming { req.sender_id } else { req.receiver_id };
                                    let other_name = other.as_ref().map(|o| o.full_name.clone()).unwrap_or_else(|| "Student".to_string());
                                    let other_dept = other.as_ref().map(|o| o.department.clone()).unwrap_or_default();
                                    let other_initials = other.as_ref().map(|o| o.initials()).unwrap_or_else(|| "ST".to_string());
                                    let req_id_acc = req.id.clone();
                                    let req_id_rej = req.id.clone();
                                    let req_id_can = req.id.clone();
                                    let st = req.status;
                                    let is_pending = st == "pending";
                                    let is_accepted = st == "accepted";
                                    let msg = req.message;
                                    let tone = match st.as_str() {
                                        "accepted" => BadgeTone::Success,
                                        "rejected" => BadgeTone::Danger,
                                        _ => BadgeTone::Warning,
                                    };
                                    view! {
                                        <Card class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                                            <div class="flex items-start gap-3 min-w-0">
                                                <div class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-[#172554]/10 text-xs font-bold text-[#172554]">
                                                    {other_initials}
                                                </div>
                                                <div class="min-w-0">
                                                    <div class="flex flex-wrap items-center gap-2">
                                                        <A href=app_href(&format!("/profiles/{other_id}")) attr:class="text-sm font-semibold text-[#0F172A] hover:underline">{other_name}</A>
                                                        <Badge tone=tone>{st}</Badge>
                                                        <span class="text-xs text-[#64748B]">{if is_incoming { "Incoming" } else { "Sent" }}</span>
                                                    </div>
                                                    <p class="text-xs text-[#64748B]">{other_dept}</p>
                                                    {if !msg.is_empty() { view! { <p class="mt-1 text-xs text-[#475569]">{msg}</p> }.into_any() } else { view! { <span></span> }.into_any() }}
                                                </div>
                                            </div>
                                            <div class="flex flex-wrap gap-2 shrink-0">
                                                {if is_accepted {
                                                    view! {
                                                        <Button
                                                            variant=ButtonVariant::Primary
                                                            class="py-1.5 px-3 text-xs"
                                                            on:click=move |_| on_open_chat.run(other_id.clone())
                                                        >
                                                            <Icon name="message" class="w-3.5 h-3.5" />
                                                            "Message"
                                                        </Button>
                                                    }.into_any()
                                                } else if is_pending && is_incoming {
                                                    view! {
                                                        <>
                                                            <Button
                                                                variant=ButtonVariant::Primary
                                                                class="py-1.5 px-3 text-xs"
                                                                on:click=move |_| on_respond_req.run((req_id_acc.clone(), "accepted"))
                                                            >"Accept"</Button>
                                                            <Button
                                                                variant=ButtonVariant::Secondary
                                                                class="py-1.5 px-3 text-xs"
                                                                on:click=move |_| on_respond_req.run((req_id_rej.clone(), "rejected"))
                                                            >"Reject"</Button>
                                                        </>
                                                    }.into_any()
                                                } else if is_pending {
                                                    view! {
                                                        <Button
                                                            variant=ButtonVariant::Ghost
                                                            class="py-1.5 px-3 text-xs"
                                                            on:click=move |_| on_cancel_req.run(req_id_can.clone())
                                                        >"Cancel"</Button>
                                                    }.into_any()
                                                } else {
                                                    view! { <span></span> }.into_any()
                                                }}
                                            </div>
                                        </Card>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }
                "notifications" => {
                    let list = notifications.get();
                    if list.is_empty() {
                        view! {
                            <EmptyState
                                icon="bell"
                                title="All caught up"
                                description="Notifications for event registrations, project applications, and connection requests will appear here."
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="space-y-4">
                                <div class="flex justify-end">
                                    <Button variant=ButtonVariant::Secondary class="py-1.5 px-3 text-xs" on:click=on_mark_all_read>
                                        <Icon name="check" class="w-3.5 h-3.5" />
                                        "Mark all as read"
                                    </Button>
                                </div>
                                <div class="space-y-2.5">
                                    {list.into_iter().map(|n| {
                                        let is_read = n.is_read;
                                        let nid = n.id.clone();
                                        let date = n.short_date();
                                        let label = n.type_label();
                                        let link = n.link_url;
                                        let title = n.title;
                                        let body = n.body;
                                        view! {
                                            <Card class=if is_read { "p-4 opacity-80" } else { "p-4 border-l-4 border-l-[#2563EB]" }>
                                                <div class="flex flex-col sm:flex-row sm:items-start justify-between gap-3">
                                                    <div class="min-w-0">
                                                        <div class="flex flex-wrap items-center gap-2 mb-1">
                                                            <Badge tone=if is_read { BadgeTone::Neutral } else { BadgeTone::Blue }>{label}</Badge>
                                                            <span class="text-xs text-[#64748B]">{date}</span>
                                                            {if !is_read {
                                                                view! { <span class="h-2 w-2 rounded-full bg-[#2563EB]" aria-label="Unread"></span> }.into_any()
                                                            } else {
                                                                view! { <span></span> }.into_any()
                                                            }}
                                                        </div>
                                                        <p class="text-sm font-semibold text-[#0F172A]">{title}</p>
                                                        <p class="text-xs text-[#475569] mt-0.5">{body}</p>
                                                    </div>
                                                    <div class="flex items-center gap-2 shrink-0 text-xs">
                                                        {link.map(|href| view! {
                                                            <A href=app_href(&href) attr:class="font-medium text-[#2563EB] hover:underline">"Open"</A>
                                                        })}
                                                        {if !is_read {
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    class="rounded-md border border-[#E2E8F0] px-2.5 py-1 text-[#0F172A] hover:bg-slate-50 cursor-pointer"
                                                                    on:click=move |_| on_mark_read.run(nid.clone())
                                                                >"Mark read"</button>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span></span> }.into_any()
                                                        }}
                                                    </div>
                                                </div>
                                            </Card>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }.into_any()
                    }
                }
                _ => {
                    let conv_list = convs.get();
                    if conv_list.is_empty() && active_conv_id.get().is_none() {
                        view! {
                            <EmptyState
                                icon="message"
                                title="No conversations yet"
                                description="Accept a connection request first to start a private, RLS-protected 1-to-1 conversation."
                            >
                                <Button on:click=move |_| active_tab.set("connections".to_string())>
                                    "View Connections"
                                </Button>
                            </EmptyState>
                        }.into_any()
                    } else {
                        view! {
                            <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
                                // Conversation list
                                <Card class="p-3 lg:col-span-1 space-y-1 max-h-[65vh] overflow-y-auto">
                                    <p class="px-2 py-1 text-xs font-semibold uppercase tracking-wide text-[#64748B]">"Chats"</p>
                                    {conv_list.into_iter().map(|c| {
                                        let cid = c.id.clone();
                                        let cid_sel = c.id.clone();
                                        let name = c.other_user.as_ref().map(|u| u.full_name.clone()).unwrap_or_else(|| "Student".to_string());
                                        let initials = c.other_user.as_ref().map(|u| u.initials()).unwrap_or_else(|| "ST".to_string());
                                        let preview = c.last_message.unwrap_or_else(|| "No messages yet".to_string());
                                        let is_active = Signal::derive(move || active_conv_id.get().as_deref() == Some(cid_sel.as_str()));
                                        view! {
                                            <button
                                                type="button"
                                                on:click=move |_| active_conv_id.set(Some(cid.clone()))
                                                class=move || {
                                                    if is_active.get() {
                                                        "w-full text-left flex items-center gap-3 rounded-lg bg-[#172554] px-3 py-2.5 text-white cursor-pointer"
                                                    } else {
                                                        "w-full text-left flex items-center gap-3 rounded-lg px-3 py-2.5 hover:bg-[#F8FAFC] text-[#0F172A] cursor-pointer"
                                                    }
                                                }
                                            >
                                                <div class=move || {
                                                    if is_active.get() {
                                                        "flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-white/15 text-xs font-bold text-white"
                                                    } else {
                                                        "flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-[#172554]/10 text-xs font-bold text-[#172554]"
                                                    }
                                                }>
                                                    {initials}
                                                </div>
                                                <div class="min-w-0 flex-1">
                                                    <p class="truncate text-sm font-semibold">{name}</p>
                                                    <p class="truncate text-xs opacity-75">{preview}</p>
                                                </div>
                                            </button>
                                        }
                                    }).collect_view()}
                                </Card>

                                // Active message thread
                                <Card class="p-0 lg:col-span-2 flex flex-col h-[65vh] overflow-hidden">
                                    <Show
                                        when=move || active_conv_id.get().is_some()
                                        fallback=|| view! {
                                            <div class="flex flex-1 items-center justify-center p-6 text-sm text-[#64748B]">
                                                "Select a conversation to read and send messages."
                                            </div>
                                        }
                                    >
                                        <div class="flex items-center justify-between border-b border-[#E2E8F0] px-4 py-3">
                                            <p class="text-sm font-semibold text-[#0F172A]">"Private Conversation"</p>
                                            <button
                                                type="button"
                                                on:click=on_refresh_chat
                                                class="inline-flex items-center gap-1 rounded-lg px-2.5 py-1 text-xs text-[#64748B] hover:bg-slate-100 cursor-pointer"
                                            >
                                                <Icon name="refresh" class="w-3.5 h-3.5" />
                                                "Sync"
                                            </button>
                                        </div>

                                        <div class="flex-1 overflow-y-auto p-4 space-y-2.5 bg-[#F8FAFC]">
                                            <Show
                                                when=move || !msgs_loading.get()
                                                fallback=|| view! { <div class="flex justify-center py-8"><Spinner label="Loading messages..." /></div> }
                                            >
                                                {move || {
                                                    let my_id = auth.session.get().map(|s| s.user_id).unwrap_or_default();
                                                    let list = messages.get();
                                                    if list.is_empty() {
                                                        view! {
                                                            <p class="text-center text-xs text-[#64748B] py-8">"Say hello to start collaborating!"</p>
                                                        }.into_any()
                                                    } else {
                                                        list.into_iter().map(|m| {
                                                            let mine = m.sender_id == my_id;
                                                            let ts = m.short_timestamp();
                                                            view! {
                                                                <div class=if mine { "flex justify-end" } else { "flex justify-start" }>
                                                                    <div class=if mine {
                                                                        "max-w-[78%] rounded-2xl rounded-br-sm bg-[#172554] px-3.5 py-2 text-sm text-white shadow-sm"
                                                                    } else {
                                                                        "max-w-[78%] rounded-2xl rounded-bl-sm bg-white border border-[#E2E8F0] px-3.5 py-2 text-sm text-[#0F172A] shadow-sm"
                                                                    }>
                                                                        <p class="whitespace-pre-wrap break-words">{m.content}</p>
                                                                        <p class=if mine { "mt-1 text-[10px] text-slate-300 text-right" } else { "mt-1 text-[10px] text-[#64748B]" }>
                                                                            {ts}
                                                                        </p>
                                                                    </div>
                                                                </div>
                                                            }
                                                        }).collect_view().into_any()
                                                    }
                                                }}
                                            </Show>
                                        </div>

                                        <form class="flex gap-2 border-t border-[#E2E8F0] bg-white p-3" on:submit=on_send_message>
                                            <input
                                                type="text"
                                                placeholder="Write a message..."
                                                class=format!("{INPUT_CLASS} flex-1")
                                                prop:value=move || draft.get()
                                                on:input=move |ev| draft.set(event_target_value(&ev))
                                            />
                                            <Button button_type="submit" loading=sending>
                                                <Icon name="send" class="w-4 h-4" />
                                                "Send"
                                            </Button>
                                        </form>
                                    </Show>
                                </Card>
                            </div>
                        }.into_any()
                    }
                }
            }}
        </Show>
    }
}
