use utoipa::OpenApi;
use uuid::Uuid;

use backend::routes::academic::AcademicApiDoc;
use backend::routes::auth::AuthApiDoc;
use backend::routes::ppdb_public::PpdbPublicApiDoc;
use backend::utils::jwt::{issue_access_token, verify_access_token};
use backend::utils::password::{hash_password, verify_password};

#[test]
fn auth_openapi_spec_contains_expected_paths() {
    let spec = AuthApiDoc::openapi();
    let json = serde_json::to_value(&spec).expect("serialize auth openapi");
    let paths = json["paths"].as_object().expect("paths object");

    assert!(paths.contains_key("/api/v1/auth/register"));
    assert!(paths.contains_key("/api/v1/auth/login"));
    assert!(paths.contains_key("/api/v1/auth/menus"));
    assert!(paths.contains_key("/api/v1/auth/menus/all"));
    assert!(paths.contains_key("/api/v1/auth/menus/tree"));
    assert!(paths.contains_key("/api/v1/auth/roles"));
    assert!(paths.contains_key("/api/v1/auth/roles/{id}"));
    assert!(paths.contains_key("/api/v1/auth/roles/{id}/menus"));
    assert!(paths.contains_key("/api/v1/auth/roles/{id}/permissions"));
    assert!(paths.contains_key("/api/v1/auth/permissions"));
    assert!(paths.contains_key("/api/v1/auth/permissions/{id}"));
    assert!(paths.contains_key("/api/v1/auth/permissions/{id}/roles"));
    assert!(paths.contains_key("/api/v1/auth/users"));
    assert!(paths.contains_key("/api/v1/auth/users/{id}"));
    assert!(paths.contains_key("/api/v1/auth/users/{id}/roles"));
    assert!(paths.contains_key("/api/v1/auth/users/{id}/reset-password"));
    assert!(paths.contains_key("/api/v1/auth/me"));
}

#[test]
fn academic_openapi_spec_contains_expected_paths() {
    let spec = AcademicApiDoc::openapi();
    let json = serde_json::to_value(&spec).expect("serialize academic openapi");
    let paths = json["paths"].as_object().expect("paths object");

    assert!(paths.contains_key("/api/v1/academic/admissions"));
    assert!(paths.contains_key("/api/v1/academic/enrollments"));
    assert!(paths.contains_key("/api/v1/academic/class-rooms/auto-assign"));
}

#[test]
fn ppdb_public_openapi_spec_contains_expected_paths() {
    let spec = PpdbPublicApiDoc::openapi();
    let json = serde_json::to_value(&spec).expect("serialize ppdb public openapi");
    let paths = json["paths"].as_object().expect("paths object");

    assert!(paths.contains_key("/api/v1/public/ppdb/academic-years"));
    assert!(paths.contains_key("/api/v1/public/ppdb/grade-levels"));
    assert!(paths.contains_key("/api/v1/public/ppdb/periods"));
    assert!(paths.contains_key("/api/v1/public/ppdb/periods/{id}/quotas"));
    assert!(paths.contains_key("/api/v1/public/ppdb/admissions"));
    assert!(paths.contains_key("/api/v1/public/ppdb/admissions/{id}/documents"));
    assert!(
        paths.contains_key("/api/v1/public/ppdb/registrations/{registration_number}/documents")
    );
    assert!(paths.contains_key("/api/v1/public/ppdb/status"));
}

#[test]
fn jwt_and_password_helpers_roundtrip() {
    let hash = hash_password("AlurDidik#2026").expect("hash password");
    assert!(verify_password("AlurDidik#2026", &hash).expect("verify correct"));
    assert!(!verify_password("Wrong#Pass123", &hash).expect("verify wrong"));

    let session_id = Uuid::new_v4();
    let roles = vec!["ADMIN".to_string(), "TEACHER".to_string()];
    let permissions = vec!["auth.users.read".to_string(), "grading.manage".to_string()];
    let (token, expires_in) = issue_access_token(
        42,
        "admin",
        "Admin AlurDidik",
        &roles,
        &permissions,
        session_id,
    )
    .expect("issue access token");
    assert!(expires_in > 0);

    let claims = verify_access_token(&token).expect("verify access token");
    assert_eq!(claims.sub, 42);
    assert_eq!(claims.username, "admin");
    assert_eq!(claims.roles, roles);
    assert_eq!(claims.permissions, permissions);
    assert_eq!(claims.sid, session_id.to_string());
}
