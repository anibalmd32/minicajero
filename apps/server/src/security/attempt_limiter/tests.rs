use std::time::Duration;

use super::*;

#[test]
fn bloquea_al_llegar_al_limite_y_se_levanta_al_pasar_la_ventana() {
    let limiter = AttemptLimiter::new(3, Duration::from_millis(80));
    for _ in 0..2 {
        assert_eq!(limiter.try_reserve("10.0.0.1"), Ok(()));
    }
    assert_eq!(limiter.retry_after("10.0.0.1"), None);
    assert_eq!(limiter.try_reserve("10.0.0.1"), Ok(()));
    assert!(limiter.retry_after("10.0.0.1").is_some());
    assert_eq!(limiter.retry_after("10.0.0.2"), None);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(limiter.retry_after("10.0.0.1"), None);
}

#[test]
fn reservar_no_supera_el_limite_y_liberar_devuelve_el_intento() {
    let limiter = AttemptLimiter::new(2, Duration::from_secs(60));
    assert_eq!(limiter.try_reserve("a"), Ok(()));
    assert_eq!(limiter.try_reserve("a"), Ok(()));
    assert_eq!(limiter.try_reserve("a"), Err(60));
    limiter.release("a");
    assert_eq!(limiter.try_reserve("a"), Ok(()));
    limiter.release("a");
    limiter.release("a");
    limiter.release("a");
    assert_eq!(limiter.retry_after("a"), None);
}

#[test]
fn un_acierto_limpia_los_fallos() {
    let limiter = AttemptLimiter::new(2, Duration::from_secs(60));
    assert_eq!(limiter.try_reserve("a"), Ok(()));
    assert_eq!(limiter.try_reserve("a"), Ok(()));
    assert_eq!(limiter.retry_after("a"), Some(60));
    limiter.clear("a");
    assert_eq!(limiter.retry_after("a"), None);
}

#[test]
fn las_claves_vencidas_se_quitan_al_crecer_el_mapa() {
    let limiter = AttemptLimiter::new(3, Duration::from_millis(30));
    for key in 0..PRUNE_ABOVE_KEYS {
        assert_eq!(limiter.try_reserve(&key.to_string()), Ok(()));
    }
    assert_eq!(limiter.tracked_keys(), PRUNE_ABOVE_KEYS);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(limiter.try_reserve("nueva"), Ok(()));
    assert_eq!(limiter.tracked_keys(), 1);
}
