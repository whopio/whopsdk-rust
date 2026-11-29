mod common;

use common::{Reply, Server};
use whop_sdk::{ClientConfig, ForumsListQueryRequest, Whop};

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

// Each endpoint's prelude puts the version in the request's headers and the client's defaults
// carry it for the paginators; the request's value replaces the default, so it goes once.
#[tokio::test]
async fn a_paginated_list_sends_the_api_version_its_single_page_list_does_once() {
    let page = r#"{"data":[],"page_info":{"end_cursor":null,"start_cursor":null,"has_next_page":false,"has_previous_page":false}}"#;
    let server = Server::start(vec![Reply::status(200, page), Reply::status(200, page)]).await;
    let whop = Whop::new(ClientConfig {
        base_url: server.url(),
        token: Some("whop-token".to_string()),
        max_retries: 0,
        ..Default::default()
    })
    .unwrap();
    let request = ForumsListQueryRequest {
        account_id: "biz_xxxxxxxxxxxxxx".to_string(),
        ..Default::default()
    };

    let _ = whop.forums.list(&request, None).await;
    let mut pages = whop.forums.list_paginated(&request, None).await.unwrap();
    pages.next_page().await.unwrap();

    let [list, paginated] = server.requests().try_into().unwrap();
    let [version] = list.header_values("api-version-date")[..] else {
        panic!("list sends one API version: {:?}", list.headers)
    };
    assert!(!version.contains(','), "{version}");
    assert_eq!(paginated.header_values("api-version-date"), vec![version]);
}
