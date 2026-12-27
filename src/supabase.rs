use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::models::{
    AdminStats, AuthSession, BridgeResponse, CampusEvent, ConnectionRequest, ConversationSummary,
    EventRegistration, LostFoundItem, MessageItem, ModerationReport, Notice, NotificationItem,
    Profile, Project, ProjectApplication, SignUpResult, Skill, SkillDirectoryEntry,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = isConfigured)]
    fn js_is_configured() -> bool;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getCurrentSession)]
    async fn js_get_current_session() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = signUp)]
    async fn js_sign_up(
        full_name: &str,
        email: &str,
        password: &str,
        department: &str,
        academic_year: &str,
    ) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = signIn)]
    async fn js_sign_in(email: &str, password: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = signOut)]
    async fn js_sign_out() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = requestPasswordReset)]
    async fn js_request_password_reset(email: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = updatePassword)]
    async fn js_update_password(new_password: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = resendVerification)]
    async fn js_resend_verification(email: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = uploadFile)]
    async fn js_upload_file(
        bucket: &str,
        file: &web_sys::File,
        allowed_types_csv: &str,
        max_bytes: u32,
    ) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = updateProfile)]
    async fn js_update_profile(
        full_name: &str,
        department: &str,
        academic_year: &str,
        bio: &str,
        interests_json: &str,
        collaboration_available: bool,
        avatar_url: &str,
    ) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getPublicProfile)]
    async fn js_get_public_profile(profile_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listSkillsForUser)]
    async fn js_list_skills_for_user(user_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = addSkill)]
    async fn js_add_skill(skill_name: &str, proficiency: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = deleteSkill)]
    async fn js_delete_skill(skill_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listEvents)]
    async fn js_list_events(category: &str, search_query: &str, only_mine: bool) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listMyRegistrations)]
    async fn js_list_my_registrations() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = registerEvent)]
    async fn js_register_event(event_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = cancelEventRegistration)]
    async fn js_cancel_event_registration(event_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = toggleSaveEvent)]
    async fn js_toggle_save_event(event_id: &str, is_saved: bool) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = createEvent)]
    async fn js_create_event(payload_json: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = deleteEvent)]
    async fn js_delete_event(event_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listNotices)]
    async fn js_list_notices(category: &str, search_query: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = createNotice)]
    async fn js_create_notice(payload_json: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = togglePinNotice)]
    async fn js_toggle_pin_notice(notice_id: &str, is_pinned: bool) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = deleteNotice)]
    async fn js_delete_notice(notice_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listLostFound)]
    async fn js_list_lost_found(report_type: &str, status_filter: &str, search_query: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = createLostFound)]
    async fn js_create_lost_found(payload_json: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = updateLostFoundStatus)]
    async fn js_update_lost_found_status(item_id: &str, status: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = deleteLostFound)]
    async fn js_delete_lost_found(item_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = searchStudentsBySkill)]
    async fn js_search_students_by_skill(skill_query: &str, department: &str, academic_year: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listProjects)]
    async fn js_list_projects(category: &str, search_query: &str, only_mine: bool) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = createProject)]
    async fn js_create_project(payload_json: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = updateProjectStatus)]
    async fn js_update_project_status(project_id: &str, status: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = deleteProject)]
    async fn js_delete_project(project_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listApplicationsForProject)]
    async fn js_list_applications_for_project(project_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listMyApplications)]
    async fn js_list_my_applications() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = applyToProject)]
    async fn js_apply_to_project(project_id: &str, role_applied: &str, message: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = updateApplicationStatus)]
    async fn js_update_application_status(application_id: &str, status: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = submitReport)]
    async fn js_submit_report(target_type: &str, target_id: &str, reason: &str, details: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listConnectionRequests)]
    async fn js_list_connection_requests() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = sendConnectionRequest)]
    async fn js_send_connection_request(receiver_id: &str, message: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = respondConnectionRequest)]
    async fn js_respond_connection_request(request_id: &str, status: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = cancelConnectionRequest)]
    async fn js_cancel_connection_request(request_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = openConversationWith)]
    async fn js_open_conversation_with(other_user_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listConversations)]
    async fn js_list_conversations() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listMessages)]
    async fn js_list_messages(conversation_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = sendMessage)]
    async fn js_send_message(conversation_id: &str, content: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listNotifications)]
    async fn js_list_notifications() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = markNotificationRead)]
    async fn js_mark_notification_read(notification_id: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = markAllNotificationsRead)]
    async fn js_mark_all_notifications_read() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = unreadNotificationCount)]
    async fn js_unread_notification_count() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getAdminStats)]
    async fn js_get_admin_stats() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListUsers)]
    async fn js_admin_list_users(search_query: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminUpdateUser)]
    async fn js_admin_update_user(user_id: &str, role: &str, is_verified: bool, is_suspended: bool) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListAllEvents)]
    async fn js_admin_list_all_events() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminSetEventStatus)]
    async fn js_admin_set_event_status(event_id: &str, status: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListReports)]
    async fn js_admin_list_reports() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminUpdateReport)]
    async fn js_admin_update_report(report_id: &str, status: &str, resolution_note: &str) -> JsValue;
}

fn parse_response<T: DeserializeOwned>(value: JsValue) -> Result<Option<T>, String> {
    let raw = value
        .as_string()
        .ok_or_else(|| "Unexpected response from Supabase bridge.".to_string())?;
    let parsed: BridgeResponse<T> = serde_json::from_str(&raw)
        .map_err(|e| format!("Failed to parse Supabase response: {e}"))?;
    if parsed.ok {
        Ok(parsed.data)
    } else {
        Err(parsed
            .error
            .unwrap_or_else(|| "Request failed. Please try again.".to_string()))
    }
}

pub fn is_configured() -> bool {
    js_is_configured()
}

pub async fn get_current_session() -> Result<Option<AuthSession>, String> {
    let val = js_get_current_session().await;
    parse_response::<AuthSession>(val)
}

pub async fn sign_up(
    full_name: &str,
    email: &str,
    password: &str,
    department: &str,
    academic_year: &str,
) -> Result<SignUpResult, String> {
    let val = js_sign_up(full_name, email, password, department, academic_year).await;
    parse_response::<SignUpResult>(val)?
        .ok_or_else(|| "Sign-up returned an empty response.".to_string())
}

pub async fn sign_in(email: &str, password: &str) -> Result<AuthSession, String> {
    let val = js_sign_in(email, password).await;
    parse_response::<AuthSession>(val)?
        .ok_or_else(|| "Sign-in returned an empty response.".to_string())
}

pub async fn sign_out() -> Result<(), String> {
    let val = js_sign_out().await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn request_password_reset(email: &str) -> Result<(), String> {
    let val = js_request_password_reset(email).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn update_password(new_password: &str) -> Result<(), String> {
    let val = js_update_password(new_password).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn resend_verification(email: &str) -> Result<(), String> {
    let val = js_resend_verification(email).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn upload_file(
    bucket: &str,
    file: &web_sys::File,
    allowed_types_csv: &str,
    max_bytes: u32,
) -> Result<String, String> {
    let val = js_upload_file(bucket, file, allowed_types_csv, max_bytes).await;
    parse_response::<String>(val)?.ok_or_else(|| "Upload returned no URL.".to_string())
}

pub async fn update_profile(
    full_name: &str,
    department: &str,
    academic_year: &str,
    bio: &str,
    interests: &[String],
    collaboration_available: bool,
    avatar_url: Option<&str>,
) -> Result<Profile, String> {
    let interests_json = serde_json::to_string(interests).unwrap_or_else(|_| "[]".to_string());
    let val = js_update_profile(
        full_name,
        department,
        academic_year,
        bio,
        &interests_json,
        collaboration_available,
        avatar_url.unwrap_or(""),
    )
    .await;
    parse_response::<Profile>(val)?.ok_or_else(|| "Profile update returned empty.".to_string())
}

pub async fn get_public_profile(profile_id: &str) -> Result<Option<Profile>, String> {
    let val = js_get_public_profile(profile_id).await;
    parse_response::<Profile>(val)
}

pub async fn list_skills_for_user(user_id: &str) -> Result<Vec<Skill>, String> {
    let val = js_list_skills_for_user(user_id).await;
    Ok(parse_response::<Vec<Skill>>(val)?.unwrap_or_default())
}

pub async fn add_skill(skill_name: &str, proficiency: &str) -> Result<Skill, String> {
    let val = js_add_skill(skill_name, proficiency).await;
    parse_response::<Skill>(val)?.ok_or_else(|| "Failed to add skill.".to_string())
}

pub async fn delete_skill(skill_id: &str) -> Result<(), String> {
    let val = js_delete_skill(skill_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn list_events(
    category: &str,
    search_query: &str,
    only_mine: bool,
) -> Result<Vec<CampusEvent>, String> {
    let val = js_list_events(category, search_query, only_mine).await;
    Ok(parse_response::<Vec<CampusEvent>>(val)?.unwrap_or_default())
}

pub async fn list_my_registrations() -> Result<Vec<EventRegistration>, String> {
    let val = js_list_my_registrations().await;
    Ok(parse_response::<Vec<EventRegistration>>(val)?.unwrap_or_default())
}

pub async fn register_event(event_id: &str) -> Result<EventRegistration, String> {
    let val = js_register_event(event_id).await;
    parse_response::<EventRegistration>(val)?.ok_or_else(|| "Registration failed.".to_string())
}

pub async fn cancel_event_registration(event_id: &str) -> Result<EventRegistration, String> {
    let val = js_cancel_event_registration(event_id).await;
    parse_response::<EventRegistration>(val)?.ok_or_else(|| "Cancellation failed.".to_string())
}

pub async fn toggle_save_event(
    event_id: &str,
    is_saved: bool,
) -> Result<EventRegistration, String> {
    let val = js_toggle_save_event(event_id, is_saved).await;
    parse_response::<EventRegistration>(val)?.ok_or_else(|| "Failed to update saved state.".to_string())
}

pub async fn create_event(payload: &serde_json::Value) -> Result<CampusEvent, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let val = js_create_event(&json).await;
    parse_response::<CampusEvent>(val)?.ok_or_else(|| "Event creation failed.".to_string())
}

pub async fn delete_event(event_id: &str) -> Result<(), String> {
    let val = js_delete_event(event_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn list_notices(category: &str, search_query: &str) -> Result<Vec<Notice>, String> {
    let val = js_list_notices(category, search_query).await;
    Ok(parse_response::<Vec<Notice>>(val)?.unwrap_or_default())
}

pub async fn create_notice(payload: &serde_json::Value) -> Result<Notice, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let val = js_create_notice(&json).await;
    parse_response::<Notice>(val)?.ok_or_else(|| "Notice publishing failed.".to_string())
}

pub async fn toggle_pin_notice(notice_id: &str, is_pinned: bool) -> Result<(), String> {
    let val = js_toggle_pin_notice(notice_id, is_pinned).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn delete_notice(notice_id: &str) -> Result<(), String> {
    let val = js_delete_notice(notice_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn list_lost_found(
    report_type: &str,
    status_filter: &str,
    search_query: &str,
) -> Result<Vec<LostFoundItem>, String> {
    let val = js_list_lost_found(report_type, status_filter, search_query).await;
    Ok(parse_response::<Vec<LostFoundItem>>(val)?.unwrap_or_default())
}

pub async fn create_lost_found(payload: &serde_json::Value) -> Result<LostFoundItem, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let val = js_create_lost_found(&json).await;
    parse_response::<LostFoundItem>(val)?.ok_or_else(|| "Failed to submit report.".to_string())
}

pub async fn update_lost_found_status(item_id: &str, status: &str) -> Result<(), String> {
    let val = js_update_lost_found_status(item_id, status).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn delete_lost_found(item_id: &str) -> Result<(), String> {
    let val = js_delete_lost_found(item_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn search_students_by_skill(
    skill_query: &str,
    department: &str,
    academic_year: &str,
) -> Result<Vec<SkillDirectoryEntry>, String> {
    let val = js_search_students_by_skill(skill_query, department, academic_year).await;
    Ok(parse_response::<Vec<SkillDirectoryEntry>>(val)?.unwrap_or_default())
}

pub async fn list_projects(
    category: &str,
    search_query: &str,
    only_mine: bool,
) -> Result<Vec<Project>, String> {
    let val = js_list_projects(category, search_query, only_mine).await;
    Ok(parse_response::<Vec<Project>>(val)?.unwrap_or_default())
}

pub async fn create_project(payload: &serde_json::Value) -> Result<Project, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let val = js_create_project(&json).await;
    parse_response::<Project>(val)?.ok_or_else(|| "Failed to create project.".to_string())
}

pub async fn update_project_status(project_id: &str, status: &str) -> Result<(), String> {
    let val = js_update_project_status(project_id, status).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn delete_project(project_id: &str) -> Result<(), String> {
    let val = js_delete_project(project_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn list_applications_for_project(
    project_id: &str,
) -> Result<Vec<ProjectApplication>, String> {
    let val = js_list_applications_for_project(project_id).await;
    Ok(parse_response::<Vec<ProjectApplication>>(val)?.unwrap_or_default())
}

pub async fn list_my_applications() -> Result<Vec<ProjectApplication>, String> {
    let val = js_list_my_applications().await;
    Ok(parse_response::<Vec<ProjectApplication>>(val)?.unwrap_or_default())
}

pub async fn apply_to_project(
    project_id: &str,
    role_applied: &str,
    message: &str,
) -> Result<ProjectApplication, String> {
    let val = js_apply_to_project(project_id, role_applied, message).await;
    parse_response::<ProjectApplication>(val)?.ok_or_else(|| "Application failed.".to_string())
}

pub async fn update_application_status(application_id: &str, status: &str) -> Result<(), String> {
    let val = js_update_application_status(application_id, status).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn submit_report(
    target_type: &str,
    target_id: &str,
    reason: &str,
    details: &str,
) -> Result<(), String> {
    let val = js_submit_report(target_type, target_id, reason, details).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn list_connection_requests() -> Result<Vec<ConnectionRequest>, String> {
    let val = js_list_connection_requests().await;
    Ok(parse_response::<Vec<ConnectionRequest>>(val)?.unwrap_or_default())
}

pub async fn send_connection_request(receiver_id: &str, message: &str) -> Result<String, String> {
    let val = js_send_connection_request(receiver_id, message).await;
    parse_response::<String>(val)?.ok_or_else(|| "Failed to send request.".to_string())
}

pub async fn respond_connection_request(request_id: &str, status: &str) -> Result<(), String> {
    let val = js_respond_connection_request(request_id, status).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn cancel_connection_request(request_id: &str) -> Result<(), String> {
    let val = js_cancel_connection_request(request_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn open_conversation_with(other_user_id: &str) -> Result<String, String> {
    let val = js_open_conversation_with(other_user_id).await;
    parse_response::<String>(val)?.ok_or_else(|| "Could not open conversation.".to_string())
}

pub async fn list_conversations() -> Result<Vec<ConversationSummary>, String> {
    let val = js_list_conversations().await;
    Ok(parse_response::<Vec<ConversationSummary>>(val)?.unwrap_or_default())
}

pub async fn list_messages(conversation_id: &str) -> Result<Vec<MessageItem>, String> {
    let val = js_list_messages(conversation_id).await;
    Ok(parse_response::<Vec<MessageItem>>(val)?.unwrap_or_default())
}

pub async fn send_message(conversation_id: &str, content: &str) -> Result<MessageItem, String> {
    let val = js_send_message(conversation_id, content).await;
    parse_response::<MessageItem>(val)?.ok_or_else(|| "Message send failed.".to_string())
}

pub async fn list_notifications() -> Result<Vec<NotificationItem>, String> {
    let val = js_list_notifications().await;
    Ok(parse_response::<Vec<NotificationItem>>(val)?.unwrap_or_default())
}

pub async fn mark_notification_read(notification_id: &str) -> Result<(), String> {
    let val = js_mark_notification_read(notification_id).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn mark_all_notifications_read() -> Result<(), String> {
    let val = js_mark_all_notifications_read().await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn unread_notification_count() -> Result<i32, String> {
    let val = js_unread_notification_count().await;
    Ok(parse_response::<i32>(val)?.unwrap_or(0))
}

pub async fn get_admin_stats() -> Result<AdminStats, String> {
    let val = js_get_admin_stats().await;
    Ok(parse_response::<AdminStats>(val)?.unwrap_or_default())
}

pub async fn admin_list_users(search_query: &str) -> Result<Vec<Profile>, String> {
    let val = js_admin_list_users(search_query).await;
    Ok(parse_response::<Vec<Profile>>(val)?.unwrap_or_default())
}

pub async fn admin_update_user(
    user_id: &str,
    role: &str,
    is_verified: bool,
    is_suspended: bool,
) -> Result<(), String> {
    let val = js_admin_update_user(user_id, role, is_verified, is_suspended).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn admin_list_all_events() -> Result<Vec<CampusEvent>, String> {
    let val = js_admin_list_all_events().await;
    Ok(parse_response::<Vec<CampusEvent>>(val)?.unwrap_or_default())
}

pub async fn admin_set_event_status(event_id: &str, status: &str) -> Result<(), String> {
    let val = js_admin_set_event_status(event_id, status).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}

pub async fn admin_list_reports() -> Result<Vec<ModerationReport>, String> {
    let val = js_admin_list_reports().await;
    Ok(parse_response::<Vec<ModerationReport>>(val)?.unwrap_or_default())
}

pub async fn admin_update_report(
    report_id: &str,
    status: &str,
    resolution_note: &str,
) -> Result<(), String> {
    let val = js_admin_update_report(report_id, status, resolution_note).await;
    let _ = parse_response::<bool>(val)?;
    Ok(())
}
