use serde::de::DeserializeOwned;
use wasm_bindgen::prelude::*;

use crate::models::{
    AuthSession, BridgeResponse, CampusEvent, EventRegistration, Notice, Profile, SignUpResult,
    Skill,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = isConfigured)]
    fn js_is_configured() -> bool;

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = getProjectUrl)]
    fn js_get_project_url() -> String;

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

    #[wasm_bindgen(js_namespace = ["window", "CampusSupabase"], js_name = healthCheck)]
    async fn js_health_check() -> JsValue;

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

pub fn project_url() -> String {
    js_get_project_url()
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

pub async fn health_check() -> Result<bool, String> {
    let val = js_health_check().await;
    Ok(parse_response::<bool>(val)?.unwrap_or(false))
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
