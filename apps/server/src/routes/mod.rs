pub mod auth;
pub mod catchers;
pub mod devices;
pub mod exchange_rates;
pub mod health;
pub mod json_only;
pub mod realtime;
pub mod session_cookie;
pub mod settings;

use rocket::Route;

pub fn api_routes() -> Vec<Route> {
    rocket::routes![
        health::get_health,
        auth::post_activate,
        auth::post_login,
        json_only::activate_not_json,
        json_only::login_not_json,
        json_only::link_not_json,
        auth::get_session,
        auth::post_logout,
        auth::post_password,
        devices::post_link_code,
        devices::post_link,
        devices::get_devices,
        devices::patch_device,
        devices::delete_device,
        realtime::get_realtime,
        settings::get,
        settings::put,
        exchange_rates::get,
        exchange_rates::get_history,
        exchange_rates::post_refresh,
        exchange_rates::put_manual,
        exchange_rates::put_mode
    ]
}
