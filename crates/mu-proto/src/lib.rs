//! API schema and generated code for `mu`.

#[expect(
    missing_docs,
    clippy::pedantic,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    reason = "connectrpc-build generates this module, and its style is not ours"
)]
mod generated {
    connectrpc::include_generated!();
}

pub use generated::mu::v1::*;

#[cfg(test)]
mod tests {
    use super::__buffa::oneof::new_login::Password;
    use super::*;

    const VALUE: &str = "s3cret-pw";

    #[test]
    fn the_debug_text_of_a_request_holds_no_value() {
        let texts = [
            format!(
                "{:?}",
                AddWorldRequest {
                    login: Some(NewLogin {
                        name: "Aria".to_owned(),
                        password: Some(Password::Given(VALUE.to_owned())),
                        ..Default::default()
                    })
                    .into(),
                    ..Default::default()
                }
            ),
            format!(
                "{:?}",
                SetWorldPasswordRequest {
                    world: "alpha/aria".to_owned(),
                    password: VALUE.to_owned(),
                    ..Default::default()
                }
            ),
            format!(
                "{:?}",
                SetServerSecretRequest {
                    name: "tok".to_owned(),
                    value: VALUE.to_owned(),
                    ..Default::default()
                }
            ),
        ];
        for text in texts {
            assert!(!text.contains(VALUE), "{text}");
        }
    }
}
