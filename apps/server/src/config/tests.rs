use super::*;

fn config_from(pairs: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
    AppConfig::from_lookup(|key| {
        pairs
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| (*value).to_owned())
    })
}

#[test]
fn usa_valores_por_defecto() {
    let config = config_from(&[]).unwrap();
    assert_eq!(config.port, 4100);
    assert_eq!(config.env, AppEnv::Development);
    assert_eq!(config.database_url, None);
    assert!(config.allowed_origins.is_empty());
}

#[test]
fn lee_las_variables() {
    let config = config_from(&[
        ("MC_PORT", "5000"),
        ("MC_ENV", "production"),
        ("MC_DATABASE_URL", "postgres://x"),
        ("MC_ALLOWED_ORIGINS", "https://a.com, tauri://localhost,"),
    ])
    .unwrap();
    assert_eq!(config.port, 5000);
    assert_eq!(config.address(), IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    assert_eq!(config.database_url.as_deref(), Some("postgres://x"));
    assert_eq!(config.allowed_origins, ["https://a.com", "tauri://localhost"]);
}

#[test]
fn rechaza_puerto_y_entorno_invalidos() {
    assert!(matches!(
        config_from(&[("MC_PORT", "0")]),
        Err(ConfigError::InvalidPort(_))
    ));
    assert!(matches!(
        config_from(&[("MC_PORT", "x")]),
        Err(ConfigError::InvalidPort(_))
    ));
    assert!(matches!(
        config_from(&[("MC_ENV", "staging")]),
        Err(ConfigError::InvalidEnv(_))
    ));
}

#[test]
fn lee_los_proxies_de_confianza() {
    let config = config_from(&[("MC_TRUSTED_PROXIES", "172.18.0.2, ::1")]).unwrap();
    assert_eq!(config.trusted_proxies.len(), 2);
    assert!(matches!(
        config_from(&[("MC_TRUSTED_PROXIES", "caddy")]),
        Err(ConfigError::InvalidProxy(_))
    ));
}

#[test]
fn el_salto_maximo_de_la_tasa_es_50_por_defecto_y_admite_cero() {
    assert_eq!(config_from(&[]).unwrap().rate_max_jump_percent, 50);
    let disabled = config_from(&[("MC_RATE_MAX_JUMP_PERCENT", " 0 ")]).unwrap();
    assert_eq!(disabled.rate_max_jump_percent, 0);
    for invalid in ["-1", "1001", "x"] {
        assert!(matches!(
            config_from(&[("MC_RATE_MAX_JUMP_PERCENT", invalid)]),
            Err(ConfigError::InvalidRateJump(_))
        ));
    }
}
