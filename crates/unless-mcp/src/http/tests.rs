use super::*;
use axum::response::Response;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use oauth_resource_server::testing::TestAuthority;
use serde_json::Value;
use tower::ServiceExt;
use unless_sqlite::Store;

const HOST: &str = "unless.example.org";
const OWNER: &str = "one-owner";

async fn call(app: &Router, token: &str, message: Value) -> Response {
    app.clone()
        .oneshot(
            Request::post("/mcp")
                .header("host", HOST)
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream")
                .header("mcp-protocol-version", "2025-11-25")
                .header("authorization", token)
                .body(Body::from(message.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn value(res: Response) -> Value {
    assert_eq!(res.status(), StatusCode::OK, "{res:?}");
    let body = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

const RESOURCE: &str = "https://unless.example.org/mcp";

async fn setup() -> (TestAuthority, Router) {
    let authority = TestAuthority::start().await;
    let config = policy(HOST, authority.issuer().into(), OWNER.into()).unwrap();
    let app = router(Store::open(":memory:").unwrap(), HOST.into(), config)
        .await
        .unwrap();
    (authority, app)
}

async fn get_path(app: &Router, path: &str, token: &str) -> Response {
    app.clone()
        .oneshot(
            Request::get(path)
                .header("authorization", token)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn only_the_owner_can_use_the_graph() {
    let (authority, app) = setup().await;
    let metadata =
        value(get_path(&app, "/.well-known/oauth-protected-resource/mcp", "").await).await;
    assert_eq!(metadata["resource"], RESOURCE);
    assert_eq!(
        metadata["authorization_servers"],
        json!([authority.issuer()])
    );
    assert_eq!(
        get_path(&app, "/healthz", "").await.status(),
        StatusCode::OK
    );
    let list = json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}});
    let challenge = call(&app, "", list.clone()).await;
    assert_eq!(challenge.status(), StatusCode::UNAUTHORIZED);
    assert!(
        challenge.headers()["www-authenticate"]
            .to_str()
            .unwrap()
            .contains("https://unless.example.org/.well-known/oauth-protected-resource/mcp")
    );
    let token = || {
        authority
            .token()
            .subject(OWNER)
            .audience(RESOURCE)
            .scopes(["unless"])
    };
    for bad in [
        token().issuer("https://other.example.org"),
        token().audience("another-api"),
        token().subject("someone-else"),
        token().expired(),
        token().not_before_in(600),
    ] {
        let auth = format!("Bearer {}", bad.sign());
        assert_eq!(
            call(&app, &auth, list.clone()).await.status(),
            StatusCode::UNAUTHORIZED
        );
    }
    let unscoped = format!("Bearer {}", token().scopes(["unless-other"]).sign());
    assert_eq!(
        call(&app, &unscoped, list.clone()).await.status(),
        StatusCode::FORBIDDEN
    );
    let valid = format!("Bearer {}", token().sign());
    assert_eq!(
        call(&app, &format!("{valid}invalid"), list.clone())
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let tools = value(call(&app, &valid, list).await).await;
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 9);
}

fn request(name: &str, args: Value) -> Value {
    json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}})
}

async fn tool(app: &Router, token: &str, name: &str, args: Value) -> Value {
    let res = value(call(app, token, request(name, args)).await).await;
    let result = &res["result"];
    assert_eq!(result["isError"], false, "{res}");
    let encoded: Value =
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(encoded, result["structuredContent"]);
    encoded
}

#[tokio::test]
async fn citations_preserve_the_explanation_at_search_time() {
    let (authority, app) = setup().await;
    let token = format!(
        "Bearer {}",
        authority
            .token()
            .subject(OWNER)
            .audience(RESOURCE)
            .scopes(["unless"])
            .sign()
    );
    let edit = json!({"expected_revision":0,"edits":[
        {"op":"claim","key":"particle","text":"A new particle"},
        {"op":"reason","claim":"particle","key":"atlas","side":"for","source":"ATLAS"}
    ]});
    assert_eq!(
        call(&app, "", request("apply_edits", edit.clone()))
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(tool(&app, &token, "apply_edits", edit).await["revision"], 2);
    let search = tool(&app, &token, "search", json!({"query":"atlas particle"})).await;
    let hit = &search["results"][0];
    assert_eq!(hit["url"], "https://unless.example.org/claims/1-2");
    tool(
        &app,
        &token,
        "apply_edits",
        json!({"edits":[{"op":"withdraw","reason":"atlas"}]}),
    )
    .await;
    let fetched = tool(&app, &token, "fetch", json!({"id":hit["id"]})).await;
    assert_eq!(hit["url"], fetched["url"]);
    let snapshot: Value = serde_json::from_str(fetched["text"].as_str().unwrap()).unwrap();
    assert_eq!(snapshot["standing"], "Supported");
    assert_eq!(snapshot["revision"], 2);
    assert_eq!(
        get_path(&app, "/claims/1-2", "").await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        value(get_path(&app, "/claims/1-2", &token).await).await,
        fetched
    );
}
