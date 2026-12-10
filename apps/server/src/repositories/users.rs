use sqlx::PgConnection;

use crate::models::UserRole;
use crate::scope::{BusinessId, BusinessScope, UserId};

/// Datos para comprobar la contraseña al entrar.
#[derive(Debug, Clone)]
pub struct UserCredentials {
    pub id: UserId,
    pub business_id: BusinessId,
    pub password_hash: String,
}

/// Usuario visible en la sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRow {
    pub id: UserId,
    pub email: String,
    pub role: String,
}

/// Crea un usuario del negocio.
pub async fn insert(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    email: &str,
    password_hash: &str,
    role: UserRole,
) -> Result<UserId, sqlx::Error> {
    sqlx::query_scalar!(
        r#"INSERT INTO users (business_id, email, password_hash, role) VALUES ($1, $2, $3, $4)
           RETURNING id AS "id: UserId""#,
        scope.business_id() as _,
        email,
        password_hash,
        role.as_str()
    )
    .fetch_one(conn)
    .await
}

/// ¿Hay un usuario con ese correo en algún negocio? (sin distinguir mayúsculas).
pub async fn email_exists(conn: &mut PgConnection, email: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM users WHERE lower(email) = lower($1)) AS "exists!""#,
        email
    )
    .fetch_one(conn)
    .await
}

/// Credenciales por correo. Es global: al entrar aún no se conoce el negocio.
pub async fn find_credentials(conn: &mut PgConnection, email: &str) -> Result<Option<UserCredentials>, sqlx::Error> {
    sqlx::query_as!(
        UserCredentials,
        r#"SELECT id AS "id: UserId", business_id AS "business_id: BusinessId", password_hash
           FROM users WHERE lower(email) = lower($1)"#,
        email
    )
    .fetch_optional(conn)
    .await
}

/// Usuario del negocio por id.
pub async fn find(conn: &mut PgConnection, scope: &BusinessScope, id: UserId) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as!(
        UserRow,
        r#"SELECT id AS "id: UserId", email, role FROM users WHERE business_id = $1 AND id = $2"#,
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Hash de la contraseña de un usuario del negocio.
pub async fn find_password_hash(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: UserId,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar!(
        "SELECT password_hash FROM users WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id as _
    )
    .fetch_optional(conn)
    .await
}

/// Cambia el hash de la contraseña.
pub async fn update_password(
    conn: &mut PgConnection,
    scope: &BusinessScope,
    id: UserId,
    password_hash: &str,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query!(
        "UPDATE users SET password_hash = $3, updated_at = now() WHERE business_id = $1 AND id = $2",
        scope.business_id() as _,
        id as _,
        password_hash
    )
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Dueño del negocio (el primero creado).
pub async fn find_owner(conn: &mut PgConnection, scope: &BusinessScope) -> Result<Option<UserId>, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT id AS "id: UserId" FROM users WHERE business_id = $1 AND role = 'owner' ORDER BY created_at LIMIT 1"#,
        scope.business_id() as _
    )
    .fetch_optional(conn)
    .await
}
