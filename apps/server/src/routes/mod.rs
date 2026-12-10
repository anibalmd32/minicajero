pub mod auth;
pub mod catchers;
pub mod health;

use rocket::Route;

pub fn api_routes() -> Vec<Route> {
    rocket::routes![health::get_health, auth::post_activate]
}
