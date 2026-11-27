use whop_sdk::ClientConfig;

#[test]
fn a_default_client_reports_the_crate_version() {
    let config = ClientConfig::default();
    assert_eq!(
        config
            .custom_headers
            .get("X-Fern-SDK-Version")
            .map(String::as_str),
        Some(env!("CARGO_PKG_VERSION"))
    );
}
