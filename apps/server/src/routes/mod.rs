pub mod auth;
pub mod catchers;
pub mod customers;
pub mod dashboard;
pub mod devices;
pub mod exchange_rates;
pub mod export;
pub mod health;
pub mod imports;
pub mod invoices;
pub mod json_only;
pub mod payments;
pub mod products;
pub mod realtime;
pub mod session_cookie;
pub mod settings;
pub mod stock;

use rocket::Route;

fn platform_routes() -> Vec<Route> {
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
        realtime::get_realtime
    ]
}

fn business_routes() -> Vec<Route> {
    rocket::routes![
        settings::get,
        settings::put,
        exchange_rates::get,
        exchange_rates::get_history,
        exchange_rates::post_refresh,
        exchange_rates::put_manual,
        exchange_rates::put_mode,
        customers::list,
        customers::create,
        customers::get,
        customers::update,
        customers::remove,
        products::list,
        products::by_code,
        products::create,
        products::get,
        products::update,
        products::remove,
        stock::patch_stock,
        stock::product_history,
        stock::business_history
    ]
}

fn sales_routes() -> Vec<Route> {
    rocket::routes![
        invoices::list,
        invoices::create,
        invoices::get,
        invoices::void,
        invoices::pay,
        payments::pay_customer,
        payments::remove,
        payments::statement,
        dashboard::get,
        export::get,
        imports::legacy
    ]
}

/// Todas las rutas de `/api/v1`: plataforma (salud, acceso, dispositivos, tiempo real) y negocio.
pub fn api_routes() -> Vec<Route> {
    let mut routes = platform_routes();
    routes.extend(business_routes());
    routes.extend(sales_routes());
    routes
}
