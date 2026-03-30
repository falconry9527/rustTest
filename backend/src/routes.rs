use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde_json::json;
use sqlx::MySqlPool;
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth,
    models::{
        AuthType, CommunityStaffMeResponse, CommunityStaffProfile, CommunityStaffRegisterRequest,
        LoginRequest, MemberMeResponse, MemberProfile, MemberRegisterRequest, PlatformStaffMeResponse,
        PlatformStaffProfile, PlatformStaffRegisterRequest, RegisterResponse,
    },
};

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/member/register", post(member_register))
        .route("/api/member/login", post(member_login))
        .route("/api/member/logout", post(member_logout))
        .route("/api/member/me", get(member_me))
        .route(
            "/api/community-staff/register",
            post(community_staff_register),
        )
        .route("/api/community-staff/login", post(community_staff_login))
        .route("/api/community-staff/logout", post(community_staff_logout))
        .route("/api/community-staff/me", get(community_staff_me))
        .route(
            "/api/platform-staff/register",
            post(platform_staff_register),
        )
        .route("/api/platform-staff/login", post(platform_staff_login))
        .route("/api/platform-staff/logout", post(platform_staff_logout))
        .route("/api/platform-staff/me", get(platform_staff_me))
}

fn type_str(auth_type: AuthType) -> &'static str {
    match auth_type {
        AuthType::Member => "member",
        AuthType::CommunityStaff => "community_staff",
        AuthType::PlatformStaff => "platform_staff",
    }
}

async fn get_person_by_email(pool: &MySqlPool, email: &str) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT id, email FROM person WHERE email = ?"
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(id_str, email)| {
        let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::nil());
        (id, email)
    }))
}

async fn ensure_person(pool: &MySqlPool, email: &str) -> Result<Uuid, sqlx::Error> {
    if let Some((id, _)) = get_person_by_email(pool, email).await? {
        return Ok(id);
    }
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO person (id, email) VALUES (?, ?)")
        .bind(id.to_string())
        .bind(email)
        .execute(pool)
        .await?;
    Ok(id)
}

async fn get_auth_password_hash(
    pool: &MySqlPool,
    auth_type: AuthType,
    person_id: &Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let table = auth_type.auth_table();
    let sql = format!("SELECT password_hash FROM {} WHERE person_id = ?", table);
    let row = sqlx::query_scalar::<_, String>(&sql)
        .bind(person_id.to_string())
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

async fn set_auth_password_hash(
    pool: &MySqlPool,
    auth_type: AuthType,
    person_id: &Uuid,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    let table = auth_type.auth_table();
    let sql = format!("INSERT INTO {} (person_id, password_hash) VALUES (?, ?)", table);
    sqlx::query(&sql)
        .bind(person_id.to_string())
        .bind(password_hash)
        .execute(pool)
        .await?;
    Ok(())
}

async fn set_profile(
    pool: &MySqlPool,
    auth_type: AuthType,
    person_id: &Uuid,
    // minimal: use different SQL based on auth_type
    payload: serde_json::Value,
) -> Result<(), sqlx::Error> {
    match auth_type {
        AuthType::Member => {
            let display_name = payload["display_name"].as_str().unwrap_or_default();
            let bio = payload["bio"].as_str().unwrap_or_default();
            let sql = format!(
                "INSERT INTO {} (person_id, display_name, bio) VALUES (?, ?, ?)",
                auth_type.profile_table()
            );
            sqlx::query(&sql)
                .bind(person_id.to_string())
                .bind(display_name)
                .bind(bio)
                .execute(pool)
                .await?;
        }
        AuthType::CommunityStaff => {
            let team_name = payload["team_name"].as_str().unwrap_or_default();
            let title = payload["title"].as_str().unwrap_or_default();
            let sql = format!(
                "INSERT INTO {} (person_id, team_name, title) VALUES (?, ?, ?)",
                auth_type.profile_table()
            );
            sqlx::query(&sql)
                .bind(person_id.to_string())
                .bind(team_name)
                .bind(title)
                .execute(pool)
                .await?;
        }
        AuthType::PlatformStaff => {
            let organization = payload["organization"].as_str().unwrap_or_default();
            let role = payload["role"].as_str().unwrap_or_default();
            let sql = format!(
                "INSERT INTO {} (person_id, organization, role) VALUES (?, ?, ?)",
                auth_type.profile_table()
            );
            sqlx::query(&sql)
                .bind(person_id.to_string())
                .bind(organization)
                .bind(role)
                .execute(pool)
                .await?;
        }
    }
    Ok(())
}

async fn get_me(
    pool: &MySqlPool,
    auth_type: AuthType,
    sid: &str,
) -> Result<Option<(Uuid, String, serde_json::Value)>, sqlx::Error> {
    // Validate session for this auth_type only.
    let sql = r#"
        SELECT s.person_id, p.email
        FROM auth_sessions s
        JOIN person p ON p.id = s.person_id
        WHERE s.sid = ? AND s.auth_type = ? AND s.revoked_at IS NULL AND s.expires_at > ?
    "#;

    let row = sqlx::query(&format!(
        "{sql}"
    ))
    .bind(sid)
    .bind(type_str(auth_type))
    .bind(auth::now_naive())
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else { return Ok(None) };
    let person_id_str: String = row.get("person_id");
    let email: String = row.get("email");
    let person_id = Uuid::parse_str(&person_id_str).unwrap_or_else(|_| Uuid::nil());

    // Update last_used_at on success
    sqlx::query("UPDATE auth_sessions SET last_used_at = ? WHERE sid = ?")
        .bind(auth::now_naive())
        .bind(sid)
        .execute(pool)
        .await?;

    // Load profile
    let profile_value = match auth_type {
        AuthType::Member => {
            let sql = format!(
                "SELECT display_name, bio FROM {} WHERE person_id = ?",
                auth_type.profile_table()
            );
            let row = sqlx::query(&sql)
                .bind(person_id.to_string())
                .fetch_one(pool)
                .await?;
            json!({
                "display_name": row.get::<String,_>("display_name"),
                "bio": row.get::<String,_>("bio")
            })
        }
        AuthType::CommunityStaff => {
            let sql = format!(
                "SELECT team_name, title FROM {} WHERE person_id = ?",
                auth_type.profile_table()
            );
            let row = sqlx::query(&sql)
                .bind(person_id.to_string())
                .fetch_one(pool)
                .await?;
            json!({
                "team_name": row.get::<String,_>("team_name"),
                "title": row.get::<String,_>("title")
            })
        }
        AuthType::PlatformStaff => {
            let sql = format!(
                "SELECT organization, role FROM {} WHERE person_id = ?",
                auth_type.profile_table()
            );
            let row = sqlx::query(&sql)
                .bind(person_id.to_string())
                .fetch_one(pool)
                .await?;
            json!({
                "organization": row.get::<String,_>("organization"),
                "role": row.get::<String,_>("role")
            })
        }
    };

    Ok(Some((person_id, email, profile_value)))
}

fn set_cookie(jar: CookieJar, name: &'static str, value: String) -> CookieJar {
    jar.add(
        Cookie::build((name, value))
            .http_only(true)
            .same_site(SameSite::Lax)
            .path("/")
            .build(),
    )
}

fn clear_cookie(jar: CookieJar, name: &'static str) -> CookieJar {
    // Use same path as cookie setup (`/`) so CookieJar generates a correct removal cookie.
    jar.remove(Cookie::build(name).path("/"))
}

async fn insert_session(
    pool: &MySqlPool,
    auth_type: AuthType,
    person_id: &Uuid,
) -> Result<String, sqlx::Error> {
    let sid = auth::new_sid();
    let created_at = auth::now_naive();
    let expires_at = auth::expires_in_days(7);

    sqlx::query(
        "INSERT INTO auth_sessions (sid, auth_type, person_id, created_at, last_used_at, expires_at, revoked_at)
         VALUES (?, ?, ?, ?, ?, ?, NULL)",
    )
    .bind(&sid)
    .bind(type_str(auth_type))
    .bind(person_id.to_string())
    .bind(created_at)
    .bind(created_at)
    .bind(expires_at)
    .execute(pool)
    .await?;

    Ok(sid)
}

async fn revoke_session(pool: &MySqlPool, auth_type: AuthType, sid: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM auth_sessions WHERE sid = ? AND auth_type = ?")
        .bind(sid)
        .bind(type_str(auth_type))
        .execute(pool)
        .await?;
    Ok(())
}

async fn register_common(
    pool: &MySqlPool,
    auth_type: AuthType,
    email: &str,
    password: &str,
    profile_payload: serde_json::Value,
) -> Result<Uuid, (StatusCode, axum::Json<serde_json::Value>)> {
    let person_id = ensure_person(pool, email)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    // Prevent duplicate registration for the same auth_type.
    if let Ok(Some(_)) = get_auth_password_hash(pool, auth_type, &person_id).await {
        return Err((StatusCode::BAD_REQUEST, axum::Json(json!({ "error": "already registered for this auth_type" }))));
    }

    let password_hash = auth::hash_password(password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    set_auth_password_hash(pool, auth_type, &person_id, &password_hash)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    set_profile(pool, auth_type, &person_id, profile_payload)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    Ok(person_id)
}

async fn login_common(
    pool: &MySqlPool,
    auth_type: AuthType,
    jar: CookieJar,
    req: LoginRequest,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    let person_row = get_person_by_email(pool, &req.email)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;
    let Some((person_id, _email)) = person_row else {
        return Err((StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": "invalid email or password" }))));
    };

    let Some(password_hash) = get_auth_password_hash(pool, auth_type, &person_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?
    else {
        return Err((StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": "invalid email or password" }))));
    };

    let ok = auth::verify_password(&req.password, &password_hash)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;
    if !ok {
        return Err((StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": "invalid email or password" }))));
    }

    let sid = insert_session(pool, auth_type, &person_id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    let jar = set_cookie(jar, auth_type.cookie_name(), sid);
    Ok((jar, Json(RegisterResponse { person_id })))
}

async fn logout_common(
    pool: &MySqlPool,
    auth_type: AuthType,
    jar: CookieJar,
) -> Result<(CookieJar, Json<serde_json::Value>), (StatusCode, axum::Json<serde_json::Value>)> {
    let cookie_name = auth_type.cookie_name();
    let sid = jar.get(cookie_name).map(|c| c.value().to_string());

    if let Some(sid) = sid {
        let _ = revoke_session(pool, auth_type, &sid).await;
    }

    let jar = clear_cookie(jar, cookie_name);
    Ok((jar, Json(json!({ "ok": true }))))
}

async fn me_common(
    pool: &MySqlPool,
    auth_type: AuthType,
    jar: CookieJar,
) -> Result<Json<serde_json::Value>, (StatusCode, axum::Json<serde_json::Value>)> {
    let cookie_name = auth_type.cookie_name();
    let sid = jar
        .get(cookie_name)
        .map(|c| c.value().to_string())
        .ok_or_else(|| (StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": "not logged in2" }))))?;

    let me = get_me(pool, auth_type, &sid)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, axum::Json(json!({ "error": e.to_string() }))))?;

    let Some((person_id, email, profile_json)) = me else {
        return Err((StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": "not logged in" }))));
    };

    // Build typed response; easier for frontend.
    let resp = match auth_type {
        AuthType::Member => {
            let display_name = profile_json["display_name"].as_str().unwrap_or_default().to_string();
            let bio = profile_json["bio"].as_str().unwrap_or_default().to_string();
            let profile = MemberProfile { display_name, bio };
            let person = auth::person_info_from_row(email, person_id);
            let r = MemberMeResponse {
                person,
                profile,
                auth_type,
            };
            Json(serde_json::to_value(r).unwrap())
        }
        AuthType::CommunityStaff => {
            let team_name = profile_json["team_name"].as_str().unwrap_or_default().to_string();
            let title = profile_json["title"].as_str().unwrap_or_default().to_string();
            let profile = CommunityStaffProfile { team_name, title };
            let person = auth::person_info_from_row(email, person_id);
            let r = CommunityStaffMeResponse {
                person,
                profile,
                auth_type,
            };
            Json(serde_json::to_value(r).unwrap())
        }
        AuthType::PlatformStaff => {
            let organization = profile_json["organization"].as_str().unwrap_or_default().to_string();
            let role = profile_json["role"].as_str().unwrap_or_default().to_string();
            let profile = PlatformStaffProfile { organization, role };
            let person = auth::person_info_from_row(email, person_id);
            let r = PlatformStaffMeResponse {
                person,
                profile,
                auth_type,
            };
            Json(serde_json::to_value(r).unwrap())
        }
    };

    Ok(resp)
}

async fn member_register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<MemberRegisterRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    let payload = json!({
        "display_name": req.display_name,
        "bio": req.bio
    });
    let person_id =
        register_common(&state.pool, AuthType::Member, &req.email, &req.password, payload).await?;
    Ok((jar, Json(RegisterResponse { person_id })))
}

async fn member_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    login_common(&state.pool, AuthType::Member, jar, req).await
}

async fn member_logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<serde_json::Value>), (StatusCode, axum::Json<serde_json::Value>)> {
    logout_common(&state.pool, AuthType::Member, jar).await
}

async fn member_me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<serde_json::Value>, (StatusCode, axum::Json<serde_json::Value>)> {
    me_common(&state.pool, AuthType::Member, jar).await
}

async fn community_staff_register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<CommunityStaffRegisterRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    let payload = json!({
        "team_name": req.team_name,
        "title": req.title
    });
    let person_id = register_common(
        &state.pool,
        AuthType::CommunityStaff,
        &req.email,
        &req.password,
        payload,
    )
    .await?;
    Ok((jar, Json(RegisterResponse { person_id })))
}

async fn community_staff_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    login_common(&state.pool, AuthType::CommunityStaff, jar, req).await
}

async fn community_staff_logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<serde_json::Value>), (StatusCode, axum::Json<serde_json::Value>)> {
    logout_common(&state.pool, AuthType::CommunityStaff, jar).await
}

async fn community_staff_me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<serde_json::Value>, (StatusCode, axum::Json<serde_json::Value>)> {
    me_common(&state.pool, AuthType::CommunityStaff, jar).await
}

async fn platform_staff_register(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<PlatformStaffRegisterRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    let payload = json!({
        "organization": req.organization,
        "role": req.role
    });
    let person_id = register_common(
        &state.pool,
        AuthType::PlatformStaff,
        &req.email,
        &req.password,
        payload,
    )
    .await?;
    Ok((jar, Json(RegisterResponse { person_id })))
}

async fn platform_staff_login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(req): Json<LoginRequest>,
) -> Result<(CookieJar, Json<RegisterResponse>), (StatusCode, axum::Json<serde_json::Value>)> {
    login_common(&state.pool, AuthType::PlatformStaff, jar, req).await
}

async fn platform_staff_logout(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Json<serde_json::Value>), (StatusCode, axum::Json<serde_json::Value>)> {
    logout_common(&state.pool, AuthType::PlatformStaff, jar).await
}

async fn platform_staff_me(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<Json<serde_json::Value>, (StatusCode, axum::Json<serde_json::Value>)> {
    me_common(&state.pool, AuthType::PlatformStaff, jar).await
}

// Ensure CookieJar type is usable as an extractor input.
// axum-extra CookieJar is already an extractor, but this dummy function keeps Rust from warnings.
#[allow(dead_code)]
async fn _cookie_jar_dummy(_: CookieJar) -> impl IntoResponse {
    StatusCode::OK
}

