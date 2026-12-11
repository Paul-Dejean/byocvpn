use pretty_assertions::assert_eq;

use super::*;

#[test]
fn persists_the_first_update_when_it_carries_metrics() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let start = Instant::now();
    let persisted = Arc::new(StdMutex::new(Vec::new()));
    let recorder = Arc::clone(&persisted);
    let handler = build_persisting_handler(
        move || start,
        |_vpn_status| {},
        move |bytes_sent, bytes_received| {
            if let Ok(mut recorded) = recorder.lock() {
                recorded.push((bytes_sent, bytes_received));
            }
        },
    );

    // When
    handler(build_metrics_status(100, 200));

    // Then
    let persisted = persisted.lock().map_err(|error| error.to_string())?.clone();
    assert_eq!(persisted, vec![(100, 200)]);
    Ok(())
}

#[test]
fn skips_persisting_when_the_last_persist_is_within_the_interval()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let start = Instant::now();
    let elapsed_seconds = Arc::new(AtomicU64::new(0));
    let clock_seconds = Arc::clone(&elapsed_seconds);
    let persisted = Arc::new(StdMutex::new(Vec::new()));
    let recorder = Arc::clone(&persisted);
    let handler = build_persisting_handler(
        move || start + Duration::from_secs(clock_seconds.load(Ordering::SeqCst)),
        |_vpn_status| {},
        move |bytes_sent, bytes_received| {
            if let Ok(mut recorded) = recorder.lock() {
                recorded.push((bytes_sent, bytes_received));
            }
        },
    );
    handler(build_metrics_status(100, 200));
    elapsed_seconds.store(59, Ordering::SeqCst);

    // When
    handler(build_metrics_status(300, 400));

    // Then
    let persisted = persisted.lock().map_err(|error| error.to_string())?.clone();
    assert_eq!(persisted, vec![(100, 200)]);
    Ok(())
}

#[test]
fn persists_again_when_the_interval_has_elapsed() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let start = Instant::now();
    let elapsed_seconds = Arc::new(AtomicU64::new(0));
    let clock_seconds = Arc::clone(&elapsed_seconds);
    let persisted = Arc::new(StdMutex::new(Vec::new()));
    let recorder = Arc::clone(&persisted);
    let handler = build_persisting_handler(
        move || start + Duration::from_secs(clock_seconds.load(Ordering::SeqCst)),
        |_vpn_status| {},
        move |bytes_sent, bytes_received| {
            if let Ok(mut recorded) = recorder.lock() {
                recorded.push((bytes_sent, bytes_received));
            }
        },
    );
    handler(build_metrics_status(100, 200));
    elapsed_seconds.store(60, Ordering::SeqCst);

    // When
    handler(build_metrics_status(300, 400));

    // Then
    let persisted = persisted.lock().map_err(|error| error.to_string())?.clone();
    assert_eq!(persisted, vec![(100, 200), (300, 400)]);
    Ok(())
}

#[test]
fn persists_once_when_updates_within_the_interval_run_on_different_threads()
-> StdResult<(), Box<dyn StdError>> {
    // Given
    let start = Instant::now();
    let persisted = Arc::new(StdMutex::new(Vec::new()));
    let recorder = Arc::clone(&persisted);
    let handler = build_persisting_handler(
        move || start,
        |_vpn_status| {},
        move |bytes_sent, bytes_received| {
            if let Ok(mut recorded) = recorder.lock() {
                recorded.push((bytes_sent, bytes_received));
            }
        },
    );
    thread::scope(|scope| {
        scope
            .spawn(|| handler(build_metrics_status(100, 200)))
            .join()
    })
    .map_err(|_panic| "first update thread panicked")?;

    // When
    thread::scope(|scope| {
        scope
            .spawn(|| handler(build_metrics_status(300, 400)))
            .join()
    })
    .map_err(|_panic| "second update thread panicked")?;

    // Then
    let persisted = persisted.lock().map_err(|error| error.to_string())?.clone();
    assert_eq!(persisted, vec![(100, 200)]);
    Ok(())
}

#[test]
fn forwards_every_update_to_the_status_callback() -> StdResult<(), Box<dyn StdError>> {
    // Given
    let start = Instant::now();
    let forwarded = Arc::new(StdMutex::new(Vec::new()));
    let recorder = Arc::clone(&forwarded);
    let handler = build_persisting_handler(
        move || start,
        move |vpn_status| {
            if let Ok(mut recorded) = recorder.lock() {
                recorded.push(vpn_status);
            }
        },
        |_bytes_sent, _bytes_received| {},
    );
    handler(build_metrics_status(100, 200));

    // When
    handler(build_metrics_status(300, 400));

    // Then
    let forwarded = forwarded.lock().map_err(|error| error.to_string())?.clone();
    assert_eq!(
        forwarded,
        vec![
            build_metrics_status(100, 200),
            build_metrics_status(300, 400)
        ]
    );
    Ok(())
}
