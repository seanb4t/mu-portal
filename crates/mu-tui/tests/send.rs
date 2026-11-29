//! The reply of one send: a refusal when the call fails or gives no answer in time.

use std::time::Duration;

use mu_client::ClientError;
use mu_tui::{CALL_LIMIT, ControlError, Msg, Reply, control_error, control_of, reply_of, within};

const LIMIT: Duration = Duration::from_secs(3);

#[tokio::test(start_paused = true)]
async fn send_with_no_answer_is_refused() {
    let call = std::future::pending::<Result<(), String>>();
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    let Reply::Refused { reason, text, .. } = reply else {
        panic!("not refused: {reply:?}");
    };
    assert_eq!(text, "one");
    assert!(reason.contains("no answer in 30 s"), "{reason}");
}

#[tokio::test]
async fn failed_send_is_refused_with_its_reason() {
    let call = async { Err::<(), _>("not connected".to_owned()) };
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), LIMIT).await;
    assert_eq!(
        reply,
        Reply::Refused {
            world: "alpha/aria".to_owned(),
            text: "one".to_owned(),
            reason: "not connected".to_owned(),
        }
    );
}

#[tokio::test]
async fn answered_send_is_sent() {
    let reply = reply_of(
        async { Ok(()) },
        "alpha/aria".to_owned(),
        "one".to_owned(),
        LIMIT,
    )
    .await;
    assert_eq!(
        reply,
        Reply::Sent {
            world: "alpha/aria".to_owned(),
            text: "one".to_owned(),
        }
    );
}

/// A call that answers `Ok` after `delay` on the clock of the runtime.
async fn answer_after(delay: Duration) -> Result<(), String> {
    tokio::time::sleep(delay).await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn answer_just_inside_the_limit_is_sent() {
    let call = answer_after(CALL_LIMIT.saturating_sub(Duration::from_millis(1)));
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    assert!(matches!(reply, Reply::Sent { .. }), "{reply:?}");
}

#[tokio::test(start_paused = true)]
async fn answer_just_past_the_limit_is_refused() {
    let call = answer_after(CALL_LIMIT + Duration::from_millis(1));
    let reply = reply_of(call, "alpha/aria".to_owned(), "one".to_owned(), CALL_LIMIT).await;
    assert!(matches!(reply, Reply::Refused { .. }), "{reply:?}");
}

#[tokio::test(start_paused = true)]
async fn list_with_no_answer_fails() {
    let call = std::future::pending::<Result<(), String>>();
    let listed = within(call, CALL_LIMIT, "").await;
    assert_eq!(listed, Err("the server gave no answer in 30 s".to_owned()));
}

/// A notice takes the time of the clock at its own message, not the time of the last tick. The
/// clock is the virtual time of tokio, so the test does not wait.
#[tokio::test(start_paused = true)]
async fn a_notice_takes_the_time_of_its_message() {
    let start = tokio::time::Instant::now();
    let clock = move || i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
    let mut model = mu_tui::Model::new(["alpha/aria".to_owned()]);
    mu_tui::update_at(&mut model, clock(), mu_tui::Msg::Clock(clock()));
    // A quiet minute with no message.
    tokio::time::advance(Duration::from_secs(60)).await;
    let refused = Reply::Refused {
        world: "alpha/aria".to_owned(),
        text: "hi".to_owned(),
        reason: "down".to_owned(),
    };
    mu_tui::update_at(&mut model, clock(), mu_tui::Msg::Reply(refused));
    tokio::time::advance(Duration::from_millis(9_999)).await;
    mu_tui::update_at(&mut model, clock(), mu_tui::Msg::Tick(clock()));
    let before = model.shows_an_alert();
    tokio::time::advance(Duration::from_millis(1)).await;
    mu_tui::update_at(&mut model, clock(), mu_tui::Msg::Tick(clock()));
    assert_eq!((before, model.shows_an_alert()), (true, false));
}

#[tokio::test(start_paused = true)]
async fn a_control_with_no_answer_failed() {
    let call = std::future::pending::<Result<(), ControlError>>();
    let Msg::Control { result, .. } = control_of(call, "alpha/aria".to_owned(), CALL_LIMIT).await
    else {
        panic!("not a control");
    };
    assert_eq!(
        result,
        Err(ControlError::Failed(
            "the server gave no answer in 30 s".to_owned()
        ))
    );
}

#[test]
fn the_code_of_a_control_error_names_a_refusal_or_a_failure() {
    let of = |code| {
        control_error(&ClientError {
            code,
            message: "m".to_owned(),
        })
    };
    let refusals = [
        "not_found",
        "failed_precondition",
        "invalid_argument",
        "out_of_range",
        "already_exists",
    ];
    for code in refusals {
        assert_eq!(of(code), ControlError::Refused(format!("{code}: m")));
    }
    for code in ["unavailable", "internal", "unknown", "deadline_exceeded"] {
        assert_eq!(of(code), ControlError::Failed(format!("{code}: m")));
    }
}
