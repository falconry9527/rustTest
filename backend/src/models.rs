use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthType {
    Member,
    CommunityStaff,
    PlatformStaff,
}

impl AuthType {
    pub fn cookie_name(self) -> &'static str {
        match self {
            AuthType::Member => "member_sid",
            AuthType::CommunityStaff => "community_staff_sid",
            AuthType::PlatformStaff => "platform_staff_sid",
        }
    }

    pub fn auth_table(self) -> &'static str {
        match self {
            AuthType::Member => "member_auth",
            AuthType::CommunityStaff => "community_staff_auth",
            AuthType::PlatformStaff => "platform_staff_auth",
        }
    }

    pub fn profile_table(self) -> &'static str {
        match self {
            AuthType::Member => "member_profile",
            AuthType::CommunityStaff => "community_staff_profile",
            AuthType::PlatformStaff => "platform_staff_profile",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PersonInfo {
    pub id: Uuid,
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberProfile {
    pub display_name: String,
    pub bio: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunityStaffProfile {
    pub team_name: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformStaffProfile {
    pub organization: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberMeResponse {
    pub person: PersonInfo,
    pub profile: MemberProfile,
    pub auth_type: AuthType,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommunityStaffMeResponse {
    pub person: PersonInfo,
    pub profile: CommunityStaffProfile,
    pub auth_type: AuthType,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlatformStaffMeResponse {
    pub person: PersonInfo,
    pub profile: PlatformStaffProfile,
    pub auth_type: AuthType,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterResponse {
    pub person_id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MemberRegisterRequest {
    pub email: String,
    pub password: String,
    pub display_name: String,
    pub bio: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommunityStaffRegisterRequest {
    pub email: String,
    pub password: String,
    pub team_name: String,
    pub title: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PlatformStaffRegisterRequest {
    pub email: String,
    pub password: String,
    pub organization: String,
    pub role: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

