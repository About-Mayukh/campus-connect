use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::models::{
    AdminStats, AuditLogEntry, AuthSession, BridgeResponse, CampusEvent, ConnectionRequest,
    ConversationSummary, EventRegistration, LostFoundItem, MessageItem, ModerationReport, Notice,
    NotificationItem, PlatformSettings, Profile, Project, ProjectApplication, SignUpResult, Skill,
    SkillDirectoryEntry, TeacherVerificationRequest,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = isConfigured)]
    fn js_is_configured() -> bool;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = consumeAuthHashNotice)]
    fn js_consume_auth_hash_notice() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getCurrentSession)]
    async fn js_get_current_session() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = signUp)]
    async fn js_sign_up(
        full_name: &str,
        email: &str,
        password: &str,
        department: &str,
        academic_year: &str,
        requested_role: &str,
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
    async fn js_upload_file(bucket: &str, file: &web_sys::File, allowed_types_csv: &str, max_bytes: u32) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getSignedPrivateDocUrl)]
    async fn js_get_signed_private_doc_url(path: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getPlatformSettings)]
    async fn js_get_platform_settings() -> JsValue;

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

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = submitTeacherVerification)]
    async fn js_submit_teacher_verification(
        institution_name: &str,
        department: &str,
        employee_id_note: &str,
        document_path: &str,
    ) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = listMyTeacherVerificationRequests)]
    async fn js_list_my_teacher_verification_requests() -> JsValue;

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
    async fn js_list_notices(category: &str, search_query: &str, only_mine: bool) -> JsValue;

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

    // --- Admin RPCs ---
    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getAdminStats)]
    async fn js_get_admin_stats() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListUsers)]
    async fn js_admin_list_users(search_query: &str, role_filter: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminSetAccountStatus)]
    async fn js_admin_set_account_status(user_id: &str, status: &str, reason: &str, expires_at: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminSetMessagingRestriction)]
    async fn js_admin_set_messaging_restriction(user_id: &str, suspend: bool, reason: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListTeacherVerifications)]
    async fn js_admin_list_teacher_verifications() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminSetTeacherVerification)]
    async fn js_admin_set_teacher_verification(request_id: &str, teacher_id: &str, status: &str, reason: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListAllNotices)]
    async fn js_admin_list_all_notices() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminReviewNotice)]
    async fn js_admin_review_notice(notice_id: &str, status: &str, reason: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListAllEvents)]
    async fn js_admin_list_all_events() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminModerateEvent)]
    async fn js_admin_moderate_event(event_id: &str, status: &str, registration_enabled: bool, reason: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminUpdatePlatformSettings)]
    async fn js_admin_update_platform_settings(
        student_notices: bool,
        official_notices: bool,
        events: bool,
        messaging: bool,
        reason: &str,
    ) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListReports)]
    async fn js_admin_list_reports() -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminUpdateReport)]
    async fn js_admin_update_report(report_id: &str, status: &str, resolution_note: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminReviewReportedMessage)]
    async fn js_admin_review_reported_message(report_id: &str, reason: &str) -> JsValue;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = adminListAuditLogs)]
    async fn js_admin_list_audit_logs() -> JsValue;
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
        Err(parsed.error.unwrap_or_else(|| "Request failed.".to_string()))
    }
}

pub fn is_configured() -> bool {
    js_is_configured()
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct AuthHashNotice {
    pub kind: String,
    pub message: String,
}

pub fn consume_auth_hash_notice() -> Option<AuthHashNotice> {
    parse_response::<AuthHashNotice>(js_consume_auth_hash_notice())
        .ok()
        .flatten()
}

/// Returns the deployment base path (e.g., "" locally/Cloudflare, "/campus-connect" on GitHub Pages).
pub fn base_path() -> &'static str {
    option_env!("CAMPUS_BASE_PATH").unwrap_or("").trim_end_matches('/')
}

/// Prefixes app-internal routes with `base_path()` so `<A href=...>` works under subpaths
/// (leptos_router 0.8's `use_resolved_path` skips `base` for paths starting with '/').
pub fn app_href(path: &str) -> String {
    let base = base_path();
    if base.is_empty() {
        return path.to_string();
    }
    if path == base || path.starts_with(&format!("{base}/")) || path.starts_with(&format!("{base}?")) {
        return path.to_string();
    }
    if path == "/" {
        format!("{base}/")
    } else if path.starts_with('/') {
        format!("{base}{path}")
    } else {
        format!("{base}/{path}")
    }
}

/// Strips `base_path()` from a browser pathname so active-link highlighting matches canonical routes.
pub fn strip_base(pathname: &str) -> String {
    let base = base_path();
    if base.is_empty() {
        return pathname.to_string();
    }
    if pathname == base || pathname == format!("{base}/") {
        "/".to_string()
    } else if let Some(rest) = pathname.strip_prefix(base) {
        if rest.starts_with('/') {
            rest.to_string()
        } else {
            format!("/{rest}")
        }
    } else {
        pathname.to_string()
    }
}

pub async fn get_current_session() -> Result<Option<AuthSession>, String> {
    parse_response::<AuthSession>(js_get_current_session().await)
}

pub async fn sign_up(
    full_name: &str,
    email: &str,
    password: &str,
    department: &str,
    academic_year: &str,
    requested_role: &str,
) -> Result<SignUpResult, String> {
    parse_response::<SignUpResult>(
        js_sign_up(full_name, email, password, department, academic_year, requested_role).await,
    )?
    .ok_or_else(|| "Sign-up returned empty.".to_string())
}

pub async fn sign_in(email: &str, password: &str) -> Result<AuthSession, String> {
    parse_response::<AuthSession>(js_sign_in(email, password).await)?
        .ok_or_else(|| "Sign-in returned empty.".to_string())
}

pub async fn sign_out() -> Result<(), String> {
    let _ = parse_response::<bool>(js_sign_out().await)?;
    Ok(())
}

pub async fn request_password_reset(email: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_request_password_reset(email).await)?;
    Ok(())
}

pub async fn update_password(new_password: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_update_password(new_password).await)?;
    Ok(())
}

pub async fn resend_verification(email: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_resend_verification(email).await)?;
    Ok(())
}

pub async fn upload_file(
    bucket: &str,
    file: &web_sys::File,
    allowed_types_csv: &str,
    max_bytes: u32,
) -> Result<String, String> {
    parse_response::<String>(js_upload_file(bucket, file, allowed_types_csv, max_bytes).await)?
        .ok_or_else(|| "Upload returned empty.".to_string())
}

pub async fn get_signed_private_doc_url(path: &str) -> Result<String, String> {
    parse_response::<String>(js_get_signed_private_doc_url(path).await)?
        .ok_or_else(|| "Could not generate signed URL.".to_string())
}

pub async fn get_platform_settings() -> Result<PlatformSettings, String> {
    Ok(parse_response::<PlatformSettings>(js_get_platform_settings().await)?.unwrap_or_default())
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
    parse_response::<Profile>(
        js_update_profile(
            full_name,
            department,
            academic_year,
            bio,
            &interests_json,
            collaboration_available,
            avatar_url.unwrap_or(""),
        )
        .await,
    )?
    .ok_or_else(|| "Profile update returned empty.".to_string())
}

pub async fn get_public_profile(profile_id: &str) -> Result<Option<Profile>, String> {
    parse_response::<Profile>(js_get_public_profile(profile_id).await)
}

pub async fn submit_teacher_verification(
    institution_name: &str,
    department: &str,
    employee_id_note: &str,
    document_path: &str,
) -> Result<TeacherVerificationRequest, String> {
    parse_response::<TeacherVerificationRequest>(
        js_submit_teacher_verification(institution_name, department, employee_id_note, document_path)
            .await,
    )?
    .ok_or_else(|| "Verification submission failed.".to_string())
}

pub async fn list_my_teacher_verification_requests() -> Result<Vec<TeacherVerificationRequest>, String> {
    Ok(parse_response::<Vec<TeacherVerificationRequest>>(
        js_list_my_teacher_verification_requests().await,
    )?
    .unwrap_or_default())
}

pub async fn list_skills_for_user(user_id: &str) -> Result<Vec<Skill>, String> {
    Ok(parse_response::<Vec<Skill>>(js_list_skills_for_user(user_id).await)?.unwrap_or_default())
}

pub async fn add_skill(skill_name: &str, proficiency: &str) -> Result<Skill, String> {
    parse_response::<Skill>(js_add_skill(skill_name, proficiency).await)?
        .ok_or_else(|| "Failed to add skill.".to_string())
}

pub async fn delete_skill(skill_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_delete_skill(skill_id).await)?;
    Ok(())
}

pub async fn list_events(category: &str, search_query: &str, only_mine: bool) -> Result<Vec<CampusEvent>, String> {
    Ok(parse_response::<Vec<CampusEvent>>(js_list_events(category, search_query, only_mine).await)?
        .unwrap_or_default())
}

pub async fn list_my_registrations() -> Result<Vec<EventRegistration>, String> {
    Ok(parse_response::<Vec<EventRegistration>>(js_list_my_registrations().await)?
        .unwrap_or_default())
}

pub async fn register_event(event_id: &str) -> Result<EventRegistration, String> {
    parse_response::<EventRegistration>(js_register_event(event_id).await)?
        .ok_or_else(|| "Registration failed.".to_string())
}

pub async fn cancel_event_registration(event_id: &str) -> Result<EventRegistration, String> {
    parse_response::<EventRegistration>(js_cancel_event_registration(event_id).await)?
        .ok_or_else(|| "Cancellation failed.".to_string())
}

pub async fn toggle_save_event(event_id: &str, is_saved: bool) -> Result<EventRegistration, String> {
    parse_response::<EventRegistration>(js_toggle_save_event(event_id, is_saved).await)?
        .ok_or_else(|| "Failed to update saved state.".to_string())
}

pub async fn create_event(payload: &serde_json::Value) -> Result<CampusEvent, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    parse_response::<CampusEvent>(js_create_event(&json).await)?
        .ok_or_else(|| "Event creation failed.".to_string())
}

pub async fn delete_event(event_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_delete_event(event_id).await)?;
    Ok(())
}

pub async fn list_notices(category: &str, search_query: &str, only_mine: bool) -> Result<Vec<Notice>, String> {
    Ok(parse_response::<Vec<Notice>>(js_list_notices(category, search_query, only_mine).await)?
        .unwrap_or_default())
}

pub async fn create_notice(payload: &serde_json::Value) -> Result<Notice, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    parse_response::<Notice>(js_create_notice(&json).await)?
        .ok_or_else(|| "Notice submission failed.".to_string())
}

pub async fn toggle_pin_notice(notice_id: &str, is_pinned: bool) -> Result<(), String> {
    let _ = parse_response::<bool>(js_toggle_pin_notice(notice_id, is_pinned).await)?;
    Ok(())
}

pub async fn delete_notice(notice_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_delete_notice(notice_id).await)?;
    Ok(())
}

pub async fn list_lost_found(report_type: &str, status_filter: &str, search_query: &str) -> Result<Vec<LostFoundItem>, String> {
    Ok(parse_response::<Vec<LostFoundItem>>(js_list_lost_found(report_type, status_filter, search_query).await)?
        .unwrap_or_default())
}

pub async fn create_lost_found(payload: &serde_json::Value) -> Result<LostFoundItem, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    parse_response::<LostFoundItem>(js_create_lost_found(&json).await)?
        .ok_or_else(|| "Report failed.".to_string())
}

pub async fn update_lost_found_status(item_id: &str, status: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_update_lost_found_status(item_id, status).await)?;
    Ok(())
}

pub async fn delete_lost_found(item_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_delete_lost_found(item_id).await)?;
    Ok(())
}

pub async fn search_students_by_skill(skill_query: &str, department: &str, academic_year: &str) -> Result<Vec<SkillDirectoryEntry>, String> {
    Ok(parse_response::<Vec<SkillDirectoryEntry>>(js_search_students_by_skill(skill_query, department, academic_year).await)?
        .unwrap_or_default())
}

pub async fn list_projects(category: &str, search_query: &str, only_mine: bool) -> Result<Vec<Project>, String> {
    Ok(parse_response::<Vec<Project>>(js_list_projects(category, search_query, only_mine).await)?
        .unwrap_or_default())
}

pub async fn create_project(payload: &serde_json::Value) -> Result<Project, String> {
    let json = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    parse_response::<Project>(js_create_project(&json).await)?
        .ok_or_else(|| "Project creation failed.".to_string())
}

pub async fn update_project_status(project_id: &str, status: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_update_project_status(project_id, status).await)?;
    Ok(())
}

pub async fn delete_project(project_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_delete_project(project_id).await)?;
    Ok(())
}

pub async fn list_applications_for_project(project_id: &str) -> Result<Vec<ProjectApplication>, String> {
    Ok(parse_response::<Vec<ProjectApplication>>(js_list_applications_for_project(project_id).await)?
        .unwrap_or_default())
}

pub async fn list_my_applications() -> Result<Vec<ProjectApplication>, String> {
    Ok(parse_response::<Vec<ProjectApplication>>(js_list_my_applications().await)?
        .unwrap_or_default())
}

pub async fn apply_to_project(project_id: &str, role_applied: &str, message: &str) -> Result<ProjectApplication, String> {
    parse_response::<ProjectApplication>(js_apply_to_project(project_id, role_applied, message).await)?
        .ok_or_else(|| "Application failed.".to_string())
}

pub async fn update_application_status(application_id: &str, status: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_update_application_status(application_id, status).await)?;
    Ok(())
}

pub async fn submit_report(target_type: &str, target_id: &str, reason: &str, details: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_submit_report(target_type, target_id, reason, details).await)?;
    Ok(())
}

pub async fn list_connection_requests() -> Result<Vec<ConnectionRequest>, String> {
    Ok(parse_response::<Vec<ConnectionRequest>>(js_list_connection_requests().await)?
        .unwrap_or_default())
}

pub async fn send_connection_request(receiver_id: &str, message: &str) -> Result<String, String> {
    parse_response::<String>(js_send_connection_request(receiver_id, message).await)?
        .ok_or_else(|| "Request failed.".to_string())
}

pub async fn respond_connection_request(request_id: &str, status: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_respond_connection_request(request_id, status).await)?;
    Ok(())
}

pub async fn cancel_connection_request(request_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_cancel_connection_request(request_id).await)?;
    Ok(())
}

pub async fn open_conversation_with(other_user_id: &str) -> Result<String, String> {
    parse_response::<String>(js_open_conversation_with(other_user_id).await)?
        .ok_or_else(|| "Could not open conversation.".to_string())
}

pub async fn list_conversations() -> Result<Vec<ConversationSummary>, String> {
    Ok(parse_response::<Vec<ConversationSummary>>(js_list_conversations().await)?
        .unwrap_or_default())
}

pub async fn list_messages(conversation_id: &str) -> Result<Vec<MessageItem>, String> {
    Ok(parse_response::<Vec<MessageItem>>(js_list_messages(conversation_id).await)?
        .unwrap_or_default())
}

pub async fn send_message(conversation_id: &str, content: &str) -> Result<MessageItem, String> {
    parse_response::<MessageItem>(js_send_message(conversation_id, content).await)?
        .ok_or_else(|| "Message send failed.".to_string())
}

pub async fn list_notifications() -> Result<Vec<NotificationItem>, String> {
    Ok(parse_response::<Vec<NotificationItem>>(js_list_notifications().await)?
        .unwrap_or_default())
}

pub async fn mark_notification_read(notification_id: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_mark_notification_read(notification_id).await)?;
    Ok(())
}

pub async fn mark_all_notifications_read() -> Result<(), String> {
    let _ = parse_response::<bool>(js_mark_all_notifications_read().await)?;
    Ok(())
}

pub async fn unread_notification_count() -> Result<i32, String> {
    Ok(parse_response::<i32>(js_unread_notification_count().await)?.unwrap_or(0))
}

// --- Admin wrappers ---
pub async fn get_admin_stats() -> Result<AdminStats, String> {
    Ok(parse_response::<AdminStats>(js_get_admin_stats().await)?.unwrap_or_default())
}

pub async fn admin_list_users(search_query: &str, role_filter: &str) -> Result<Vec<Profile>, String> {
    Ok(parse_response::<Vec<Profile>>(js_admin_list_users(search_query, role_filter).await)?
        .unwrap_or_default())
}

pub async fn admin_set_account_status(user_id: &str, status: &str, reason: &str, expires_at: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_set_account_status(user_id, status, reason, expires_at).await)?;
    Ok(())
}

pub async fn admin_set_messaging_restriction(user_id: &str, suspend: bool, reason: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_set_messaging_restriction(user_id, suspend, reason).await)?;
    Ok(())
}

pub async fn admin_list_teacher_verifications() -> Result<Vec<TeacherVerificationRequest>, String> {
    Ok(parse_response::<Vec<TeacherVerificationRequest>>(js_admin_list_teacher_verifications().await)?
        .unwrap_or_default())
}

pub async fn admin_set_teacher_verification(request_id: &str, teacher_id: &str, status: &str, reason: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_set_teacher_verification(request_id, teacher_id, status, reason).await)?;
    Ok(())
}

pub async fn admin_list_all_notices() -> Result<Vec<Notice>, String> {
    Ok(parse_response::<Vec<Notice>>(js_admin_list_all_notices().await)?.unwrap_or_default())
}

pub async fn admin_review_notice(notice_id: &str, status: &str, reason: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_review_notice(notice_id, status, reason).await)?;
    Ok(())
}

pub async fn admin_list_all_events() -> Result<Vec<CampusEvent>, String> {
    Ok(parse_response::<Vec<CampusEvent>>(js_admin_list_all_events().await)?.unwrap_or_default())
}

pub async fn admin_moderate_event(event_id: &str, status: &str, registration_enabled: bool, reason: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_moderate_event(event_id, status, registration_enabled, reason).await)?;
    Ok(())
}

pub async fn admin_update_platform_settings(
    student_notices: bool,
    official_notices: bool,
    events: bool,
    messaging: bool,
    reason: &str,
) -> Result<(), String> {
    let _ = parse_response::<bool>(
        js_admin_update_platform_settings(student_notices, official_notices, events, messaging, reason).await,
    )?;
    Ok(())
}

pub async fn admin_list_reports() -> Result<Vec<ModerationReport>, String> {
    Ok(parse_response::<Vec<ModerationReport>>(js_admin_list_reports().await)?.unwrap_or_default())
}

pub async fn admin_update_report(report_id: &str, status: &str, resolution_note: &str) -> Result<(), String> {
    let _ = parse_response::<bool>(js_admin_update_report(report_id, status, resolution_note).await)?;
    Ok(())
}

pub async fn admin_review_reported_message(report_id: &str, reason: &str) -> Result<Option<MessageItem>, String> {
    parse_response::<MessageItem>(js_admin_review_reported_message(report_id, reason).await)
}

pub async fn admin_list_audit_logs() -> Result<Vec<AuditLogEntry>, String> {
    Ok(parse_response::<Vec<AuditLogEntry>>(js_admin_list_audit_logs().await)?.unwrap_or_default())
}
