pub mod auth;
pub mod catchers;
pub mod health;
pub mod session_cookie;

use rocket::Route;

pub fn api_routes() -> Vec<Route> {
    rocket::routes![
        health::get_health,
        auth::post_activate,
        auth::post_login,
        auth::get_session,
        auth::post_logout,
        auth::post_password
    ]
}
