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
