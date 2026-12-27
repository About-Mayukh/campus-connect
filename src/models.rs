use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub academic_year: String,
    #[serde(default)]
    pub bio: String,
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub interests: Vec<String>,
    #[serde(default = "default_true")]
    pub collaboration_available: bool,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default)]
    pub is_verified: bool,
    #[serde(default)]
    pub is_suspended: bool,
    pub created_at: Option<String>,
}

fn default_true() -> bool {
    true
}

fn default_role() -> String {
    "student".to_string()
}

impl Profile {
    pub fn role_label(&self) -> &'static str {
        match self.role.as_str() {
            "club_admin" => "Club Admin",
            "faculty" => "Faculty",
            "college_admin" => "College Admin",
            "super_admin" => "Super Admin",
            _ => "Student",
        }
    }

    pub fn is_admin(&self) -> bool {
        matches!(self.role.as_str(), "college_admin" | "super_admin")
    }

    pub fn can_publish_notices(&self) -> bool {
        matches!(
            self.role.as_str(),
            "faculty" | "college_admin" | "super_admin"
        )
    }

    pub fn can_create_events(&self) -> bool {
        matches!(
            self.role.as_str(),
            "club_admin" | "faculty" | "college_admin" | "super_admin"
        )
    }

    pub fn initials(&self) -> String {
        let parts: Vec<&str> = self.full_name.split_whitespace().collect();
        match parts.len() {
            0 => "CC".to_string(),
            1 => parts[0]
                .chars()
                .take(2)
                .collect::<String>()
                .to_uppercase(),
            _ => format!(
                "{}{}",
                parts[0].chars().next().unwrap_or('C'),
                parts[parts.len() - 1].chars().next().unwrap_or('C')
            )
            .to_uppercase(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthSession {
    pub user_id: String,
    pub email: String,
    #[serde(default)]
    pub email_confirmed: bool,
    pub profile: Option<Profile>,
    pub profile_warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SignUpResult {
    pub has_session: bool,
    pub needs_email_verification: bool,
    pub user_id: Option<String>,
    pub email: String,
    #[serde(default)]
    pub email_confirmed: bool,
    pub profile: Option<Profile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Skill {
    pub id: String,
    pub user_id: String,
    pub skill_name: String,
    #[serde(default = "default_proficiency")]
    pub proficiency: String,
    pub created_at: Option<String>,
}

fn default_proficiency() -> String {
    "intermediate".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CampusEvent {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub event_date: String,
    pub start_time: String,
    pub end_time: String,
    pub venue: String,
    pub organizer_id: String,
    pub organizer_name: String,
    pub banner_url: Option<String>,
    pub registration_deadline: Option<String>,
    pub max_participants: Option<i32>,
    pub status: String,
    pub created_at: Option<String>,
}

impl CampusEvent {
    pub fn category_label(&self) -> &'static str {
        event_category_label(&self.category)
    }

    pub fn short_time(&self) -> String {
        let s = self.start_time.get(..5).unwrap_or(&self.start_time);
        let e = self.end_time.get(..5).unwrap_or(&self.end_time);
        format!("{s} – {e}")
    }
}

pub fn event_category_label(cat: &str) -> &'static str {
    match cat {
        "hackathon" => "Hackathon",
        "workshop" => "Workshop",
        "technical" => "Technical",
        "cultural" => "Cultural",
        "sports" => "Sports",
        "seminar" => "Seminar",
        "club" => "Club",
        _ => "Event",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventRegistration {
    pub id: String,
    pub event_id: String,
    pub user_id: String,
    pub status: String,
    #[serde(default)]
    pub is_saved: bool,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoticeAuthor {
    pub full_name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub is_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Notice {
    pub id: String,
    pub title: String,
    pub content: String,
    pub category: String,
    #[serde(default)]
    pub is_pinned: bool,
    pub attachment_url: Option<String>,
    pub attachment_name: Option<String>,
    pub author_id: String,
    pub published_at: String,
    pub author: Option<NoticeAuthor>,
}

impl Notice {
    pub fn category_label(&self) -> &'static str {
        notice_category_label(&self.category)
    }

    pub fn short_date(&self) -> String {
        self.published_at.get(..10).unwrap_or(&self.published_at).to_string()
    }
}

pub fn notice_category_label(cat: &str) -> &'static str {
    match cat {
        "examination" => "Examination",
        "academic" => "Academic",
        "department" => "Department",
        "placement" => "Placement",
        "holiday" => "Holiday",
        "emergency" => "Emergency",
        _ => "General",
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct BridgeResponse<T> {
    pub ok: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

pub const DEPARTMENTS: &[&str] = &[
    "Computer Science & Engineering",
    "Information Technology",
    "Electronics & Communication",
    "Electrical Engineering",
    "Mechanical Engineering",
    "Civil Engineering",
    "Data Science & AI",
    "Business & Management",
    "Other",
];

pub const ACADEMIC_YEARS: &[&str] = &[
    "1st Year",
    "2nd Year",
    "3rd Year",
    "4th Year",
    "Postgraduate",
    "Faculty / Staff",
];

// --- Phase 3: Community models ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LostFoundItem {
    pub id: String,
    pub item_name: String,
    pub item_category: String,
    pub report_type: String,
    pub description: String,
    pub photo_url: Option<String>,
    pub location: String,
    pub item_date: String,
    #[serde(default)]
    pub contact_method: String,
    pub status: String,
    pub reporter_id: String,
    pub created_at: Option<String>,
}

impl LostFoundItem {
    pub fn category_label(&self) -> &'static str {
        lost_found_category_label(&self.item_category)
    }
}

pub fn lost_found_category_label(cat: &str) -> &'static str {
    match cat {
        "electronics" => "Electronics",
        "books" => "Books",
        "keys" => "Keys",
        "clothing" => "Clothing",
        "accessories" => "Accessories",
        "bag" => "Bag",
        "documents_redacted" => "Documents (Redacted)",
        _ => "Other",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkillDirectoryEntry {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub academic_year: String,
    #[serde(default)]
    pub bio: String,
    pub avatar_url: Option<String>,
    #[serde(default = "default_true")]
    pub collaboration_available: bool,
    #[serde(default)]
    pub skills: Vec<Skill>,
}

impl SkillDirectoryEntry {
    pub fn initials(&self) -> String {
        let parts: Vec<&str> = self.full_name.split_whitespace().collect();
        match parts.len() {
            0 => "CC".to_string(),
            1 => parts[0].chars().take(2).collect::<String>().to_uppercase(),
            _ => format!(
                "{}{}",
                parts[0].chars().next().unwrap_or('C'),
                parts[parts.len() - 1].chars().next().unwrap_or('C')
            )
            .to_uppercase(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectOwner {
    pub full_name: String,
    #[serde(default)]
    pub department: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    #[serde(default)]
    pub required_skills: Vec<String>,
    #[serde(default)]
    pub required_roles: Vec<String>,
    #[serde(default = "default_positions")]
    pub available_positions: i32,
    pub owner_id: String,
    pub application_deadline: Option<String>,
    pub status: String,
    pub created_at: Option<String>,
    pub owner: Option<ProjectOwner>,
}

fn default_positions() -> i32 {
    1
}

impl Project {
    pub fn category_label(&self) -> &'static str {
        project_category_label(&self.category)
    }
}

pub fn project_category_label(cat: &str) -> &'static str {
    match cat {
        "software" => "Software",
        "ai_ml" => "AI / ML",
        "iot_hardware" => "IoT / Hardware",
        "design" => "Design",
        "research" => "Research",
        "hackathon" => "Hackathon",
        _ => "Other",
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApplicantProfile {
    pub full_name: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub academic_year: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectApplication {
    pub id: String,
    pub project_id: String,
    pub applicant_id: String,
    #[serde(default)]
    pub role_applied: String,
    #[serde(default)]
    pub message: String,
    pub status: String,
    pub created_at: Option<String>,
    pub applicant: Option<ApplicantProfile>,
}

pub const POPULAR_SKILLS: &[&str] = &[
    "Rust",
    "Python",
    "JavaScript",
    "React",
    "Java",
    "C",
    "UI/UX",
    "IoT",
    "Cybersecurity",
    "Machine Learning",
];

// --- Phase 4: Communication & Notification models ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MiniProfile {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub academic_year: String,
    pub avatar_url: Option<String>,
}

impl MiniProfile {
    pub fn initials(&self) -> String {
        let parts: Vec<&str> = self.full_name.split_whitespace().collect();
        match parts.len() {
            0 => "CC".to_string(),
            1 => parts[0].chars().take(2).collect::<String>().to_uppercase(),
            _ => format!(
                "{}{}",
                parts[0].chars().next().unwrap_or('C'),
                parts[parts.len() - 1].chars().next().unwrap_or('C')
            )
            .to_uppercase(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConnectionRequest {
    pub id: String,
    pub sender_id: String,
    pub receiver_id: String,
    #[serde(default)]
    pub message: String,
    pub status: String,
    pub created_at: Option<String>,
    pub sender: Option<MiniProfile>,
    pub receiver: Option<MiniProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConversationSummary {
    pub id: String,
    pub updated_at: String,
    pub other_user: Option<MiniProfile>,
    pub last_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MessageItem {
    pub id: String,
    pub conversation_id: String,
    pub sender_id: String,
    pub content: String,
    pub created_at: String,
}

impl MessageItem {
    pub fn short_timestamp(&self) -> String {
        let date = self.created_at.get(..10).unwrap_or("");
        let time = self.created_at.get(11..16).unwrap_or("");
        if time.is_empty() {
            date.to_string()
        } else {
            format!("{date} {time}")
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NotificationItem {
    pub id: String,
    pub user_id: String,
    pub notification_type: String,
    pub title: String,
    pub body: String,
    pub link_url: Option<String>,
    #[serde(default)]
    pub is_read: bool,
    pub created_at: String,
}

impl NotificationItem {
    pub fn short_date(&self) -> String {
        self.created_at.get(..10).unwrap_or(&self.created_at).to_string()
    }

    pub fn type_label(&self) -> &'static str {
        match self.notification_type.as_str() {
            "event_registration" => "Event",
            "project_application" => "Application",
            "application_status" => "Project",
            "notice" => "Notice",
            "event_reminder" => "Reminder",
            "connection_request" => "Connection",
            _ => "System",
        }
    }
}

// --- Phase 5: Admin Dashboard models ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AdminStats {
    pub profiles_count: i32,
    pub events_count: i32,
    pub pending_events_count: i32,
    pub notices_count: i32,
    pub lost_found_count: i32,
    pub applications_count: i32,
    pub pending_reports_count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModerationReport {
    pub id: String,
    pub reporter_id: String,
    pub target_type: String,
    pub target_id: String,
    pub reason: String,
    #[serde(default)]
    pub details: String,
    pub status: String,
    pub resolution_note: Option<String>,
    pub created_at: String,
}

impl ModerationReport {
    pub fn short_date(&self) -> String {
        self.created_at.get(..10).unwrap_or(&self.created_at).to_string()
    }
}
