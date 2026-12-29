use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUserDto {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub role_name: String,
    pub clinic_ids: Vec<String>,
    pub all_clinics: bool,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub user: AuthUserDto,
}
