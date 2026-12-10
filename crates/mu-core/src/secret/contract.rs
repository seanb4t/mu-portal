//! The contract of [`SecretStore`]: the behavior that every implementation must have.
//!
//! An implementation runs [`secret_store_contract`] in a test of its own crate. The contract
//! needs the feature `contract` of this crate.
#![expect(
    clippy::missing_panics_doc,
    reason = "the contract panics when its store breaks the contract"
)]

use super::{SecretRef, SecretStore, load_password};

/// Checks that `store` gives `value` for `held`, and that its error for `missing` names
/// `missing` and holds no value. `value` must be a password that the mask can hide.
pub async fn secret_store_contract(
    store: &dyn SecretStore,
    held: &SecretRef,
    value: &str,
    missing: &SecretRef,
) {
    let secret = load_password(store, held)
        .await
        .expect("the held reference reads");
    assert_eq!(secret.expose(), value, "the value of {held}");

    let error = load_password(store, missing)
        .await
        .expect_err("the missing reference fails");
    let text = error.to_string();
    assert!(
        text.contains(&missing.to_string()),
        "{text:?} names {missing}"
    );
    assert!(!text.contains(value), "{text:?} holds the value");
    assert!(
        !format!("{error:?}").contains(value),
        "the Debug of the error holds the value"
    );
}
