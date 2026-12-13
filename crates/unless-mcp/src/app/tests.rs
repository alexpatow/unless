mod workspaces;
use super::*;
use axum::http::StatusCode;
use axum::response::Response;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use laravel::auth::social;
use serde_json::Value;
use serde_json::json;
use tower::ServiceExt;
use url::form_urlencoded::Serializer;

const HOST: &str = "unless.example.org";
const ADA: &str = "github:1234";

async fn call(app: &Application, token: &str, message: Value) -> Response {
    app.clone()
        .into_router()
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

async fn setup(subject: &str) -> Application {
    let config = json!({"members":[{"id":subject,"name":"Ada"}]});
    setup_with(config).await
}

async fn setup_with(config: Value) -> Application {
    let directory = Directory::parse(Path::new(":memory:"), &config.to_string()).unwrap();
    let app = application(
        HOST.into(),
        Accounts::new(directory),
        sqlx::sqlite::SqliteConnectOptions::new()
            .filename(":memory:")
            .shared_cache(true),
    )
    .await
    .unwrap();
    app.boot().await.unwrap();
    app
}

async fn get_path(app: &Application, path: &str, token: &str) -> Response {
    app.clone()
        .into_router()
        .oneshot(
            Request::get(path)
                .header("host", HOST)
                .header("authorization", token)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn server_identity_matches_its_public_page_and_both_discovery_methods() {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let app = setup(ADA).await;
    let token = authorize(&app).await.unwrap();
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}
    }});
    let hello = value(call(&app, &token, init).await).await;
    let info = &hello["result"]["serverInfo"];
    assert_eq!(info["title"], "Unless");
    assert_eq!(info["websiteUrl"], env!("CARGO_PKG_HOMEPAGE"));
    let home = get_path(&app, "/", "").await;
    assert_eq!(home.status(), StatusCode::OK);
    let html = String::from_utf8(to_bytes(home.into_body(), 8192).await.unwrap().to_vec()).unwrap();
    assert!(html.contains(info["description"].as_str().unwrap()));
    assert!(html.contains(RESOURCE));
    assert!(html.contains(&format!("{}docs/mcp/", env!("CARGO_PKG_HOMEPAGE"))));
    let icon = &info["icons"][0];
    assert_eq!(icon["mimeType"], "image/png");
    assert_eq!(icon["sizes"], json!(["96x96"]));
    let png = get_path(&app, "/icon.png", "").await;
    assert_eq!(png.headers()["content-type"], "image/png");
    let bytes = to_bytes(png.into_body(), 8192).await.unwrap();
    assert_eq!(
        info["icons"][0]["src"],
        format!("data:image/png;base64,{}", STANDARD.encode(&bytes))
    );

    let discover = json!({"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{
        "io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{}
    }}});
    let res = send(
        &app,
        Request::post("/mcp")
            .header("authorization", &token)
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2026-07-28")
            .header("mcp-method", "server/discover"),
        discover.to_string(),
    )
    .await;
    let discovered = value(res).await;
    assert_eq!(
        &discovered["result"]["_meta"]["io.modelcontextprotocol/serverInfo"],
        info
    );
}

#[tokio::test]
async fn tools_have_titles_and_identify_the_only_write() {
    let app = setup(ADA).await;
    let token = authorize(&app).await.unwrap();
    let list = json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}});
    let result = value(call(&app, &token, list).await).await;
    let tools = result["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 14);
    for tool in tools {
        assert!(tool["title"].as_str().is_some_and(|s| !s.is_empty()));
        assert_eq!(
            tool["annotations"]["readOnlyHint"],
            tool["name"] != "apply_edits"
        );
        assert_eq!(tool["annotations"]["openWorldHint"], false);
    }
}

#[tokio::test]
async fn requires_membership_and_bearer() {
    let app = setup(ADA).await;
    let metadata =
        value(get_path(&app, "/.well-known/oauth-protected-resource/mcp", "").await).await;
    assert_eq!(metadata["resource"], RESOURCE);
    assert_eq!(
        metadata["authorization_servers"],
        json!(["https://unless.example.org"])
    );
    assert_eq!(
        get_path(&app, "/healthz", "").await.status(),
        StatusCode::OK
    );
    let list = json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}});
    for token in ["", "Bearer invalid"] {
        let res = call(&app, token, list.clone()).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert!(
            res.headers()["www-authenticate"]
                .to_str()
                .unwrap()
                .contains("/.well-known/oauth-protected-resource/mcp")
        );
    }
    let other = setup("github:2").await;
    assert_eq!(authorize(&other).await.unwrap_err(), StatusCode::FORBIDDEN);
}

fn cookie(res: &Response) -> String {
    res.headers()
        .get_all("set-cookie")
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap())
        .collect::<Vec<_>>()
        .join("; ")
}

async fn send(app: &Application, builder: axum::http::request::Builder, body: String) -> Response {
    app.clone()
        .into_router()
        .oneshot(
            builder
                .header("host", HOST)
                .header("origin", "https://unless.example.org")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn authorize(app: &Application) -> std::result::Result<String, StatusCode> {
    authorize_as(app, "1234").await
}

async fn authorize_as(app: &Application, id: &str) -> std::result::Result<String, StatusCode> {
    let _mock = app
        .scope(async || social::fake().with(social::Provider::GITHUB, social::User::fake(id)))
        .await;
    let callback = "https://example.org/cb";
    let verifier = "a-pkce-verifier-that-is-long-enough-to-be-valid-0123456789";
    let registration = json!({"client_name":"Research","redirect_uris":[callback],"token_endpoint_auth_method":"none"});
    let reg = send(
        app,
        Request::post("/oauth/register").header("content-type", "application/json"),
        registration.to_string(),
    )
    .await;
    let client: Value =
        serde_json::from_slice(&to_bytes(reg.into_body(), 65536).await.unwrap()).unwrap();
    let client = client["client_id"].as_str().unwrap();
    let challenge = oauth_provider::token::pkce_challenge(verifier);
    let params = Serializer::new(String::new())
        .extend_pairs([
            ("client_id", client),
            ("redirect_uri", callback),
            ("response_type", "code"),
            ("scope", "mcp"),
            ("resource", RESOURCE),
            ("state", "testing"),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
        ])
        .finish();
    let initial = send(
        app,
        Request::get(format!("/oauth/authorize?{params}")),
        String::new(),
    )
    .await;
    assert!(initial.status().is_redirection(), "{initial:?}");
    let login = send(
        app,
        Request::get("/auth/github/callback").header("cookie", cookie(&initial)),
        String::new(),
    )
    .await;
    if login.status() == StatusCode::FORBIDDEN {
        return Err(login.status());
    }
    assert!(login.status().is_redirection(), "{login:?}");
    let consent = send(
        app,
        Request::get(login.headers()["location"].to_str().unwrap())
            .header("cookie", cookie(&login)),
        String::new(),
    )
    .await;
    assert_eq!(consent.status(), StatusCode::OK, "{consent:?}");
    let cookies = cookie(&consent);
    let html =
        String::from_utf8(to_bytes(consent.into_body(), 65536).await.unwrap().to_vec()).unwrap();
    let csrf = html
        .split_once("name=\"_token\" value=\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let post = || {
        Request::post("/oauth/authorize")
            .header("cookie", &cookies)
            .header("content-type", "application/x-www-form-urlencoded")
    };
    let forged = send(app, post(), format!("{params}&decision=approve")).await;
    assert!(
        forged.status().is_client_error(),
        "consent needs the Laravel CSRF token"
    );
    let approval = send(
        app,
        post(),
        format!("{params}&decision=approve&_token={csrf}"),
    )
    .await;
    assert!(approval.status().is_redirection(), "{approval:?}");
    let url = url::Url::parse(approval.headers()["location"].to_str().unwrap()).unwrap();
    let code = url.query_pairs().find(|(k, _)| k == "code").unwrap().1;
    let exchange = Serializer::new(String::new())
        .extend_pairs([
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("code_verifier", verifier),
            ("redirect_uri", callback),
            ("client_id", client),
            ("resource", RESOURCE),
        ])
        .finish();
    let issued = value(
        send(
            app,
            Request::post("/oauth/token")
                .header("content-type", "application/x-www-form-urlencoded"),
            exchange,
        )
        .await,
    )
    .await;
    Ok(format!(
        "Bearer {}",
        issued["access_token"].as_str().unwrap()
    ))
}

fn request(name: &str, args: Value) -> Value {
    json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":name,"arguments":args}})
}

async fn tool(app: &Application, token: &str, name: &str, args: Value) -> Value {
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
    let app = setup(ADA).await;
    let token = authorize(&app).await.unwrap();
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
    let path = format!("/claims/{}", hit["id"].as_str().unwrap());
    assert_eq!(hit["url"], format!("https://{HOST}{path}"));
    assert_eq!(hit["metadata"]["claim"], "particle");
    assert_eq!(hit["metadata"]["matches"][0]["field"], "direct");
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
        get_path(&app, &path, "").await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(value(get_path(&app, &path, &token).await).await, fetched);
}

#[tokio::test]
async fn social_login_uses_the_canonical_callback_for_each_provider() {
    for (provider, host) in [("github", "github.com"), ("google", "accounts.google.com")] {
        let app = setup(&format!("{provider}:1234")).await;
        let redirect = send(&app, Request::get("/auth/redirect"), String::new()).await;
        assert!(redirect.status().is_redirection(), "{}", redirect.status());
        let url = url::Url::parse(redirect.headers()["location"].to_str().unwrap()).unwrap();
        assert_eq!(url.host_str(), Some(host));
        let params: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(
            params["redirect_uri"],
            format!("https://{HOST}/auth/{provider}/callback")
        );
        assert!(!params["state"].is_empty());
    }
}

#[tokio::test]
async fn condition_forms_and_chat_fallback_are_read_only() {
    let app = setup(ADA).await;
    let token = authorize(&app).await.unwrap();
    let mut args = json!({
        "decision":{"key":"trip","text":"Book the expedition"},
        "conditions":[{"key":"buoy","text":"Buoy ready"},{"key":"forest","text":"Forest ready"}],
        "rule_key":"go","rationale":"Field plan"
    });
    let fallback = tool(&app, &token, "draft_conditions", args.clone()).await;
    assert_eq!(fallback["status"], "needs_clarification");
    assert_eq!(fallback["workspace"], "personal");
    assert!(fallback["question"].as_str().unwrap().contains("Personal"));
    let mut msg = request("draft_conditions", args.clone());
    msg["params"]["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientInfo":{"name":"test","version":"1"},
        "io.modelcontextprotocol/clientCapabilities":{"elicitation":{"form":{}}}
    });
    for action in ["ask", "accept", "decline", "cancel"] {
        if action != "ask" {
            let mut answer = json!({"action":action});
            if action == "accept" {
                answer["content"] = json!({"mode":"any"});
            }
            msg["params"]["inputResponses"] = json!({"conditions":answer});
        }
        let res = send(
            &app,
            Request::post("/mcp")
                .header("authorization", &token)
                .header("content-type", "application/json")
                .header("accept", "application/json, text/event-stream")
                .header("mcp-protocol-version", "2026-07-28")
                .header("mcp-method", "tools/call")
                .header("mcp-name", "draft_conditions"),
            msg.to_string(),
        )
        .await;
        let body = value(res).await;
        let result = &body["result"];
        let draft = &result["structuredContent"];
        match action {
            "ask" => assert_eq!(
                result["inputRequests"]["conditions"]["method"], "elicitation/create",
                "{body}"
            ),
            "accept" => {
                assert_eq!(draft["mode"], "any", "{body}");
                assert_eq!(draft["edits"].as_array().unwrap().len(), 5);
                assert_eq!(draft["edits"][3]["premises"], json!(["buoy"]));
                assert_eq!(draft["edits"][4]["premises"], json!(["forest"]));
            }
            _ => assert_eq!(draft["status"], action, "{body}"),
        }
    }
    args["mode"] = json!("all");
    let all = tool(&app, &token, "draft_conditions", args).await;
    assert_eq!(all["edits"][3]["premises"], json!(["buoy", "forest"]));
    assert_eq!(
        tool(&app, &token, "list_claims", json!({})).await["revision"],
        0
    );
}

#[tokio::test]
async fn concurrent_authenticated_reads_share_a_consistent_projection() {
    let app = setup(ADA).await;
    let token = authorize(&app).await.unwrap();
    let changes = json!({"edits":[
        {"op":"claim","key":"particle","text":"A new particle"},
        {"op":"reason","claim":"particle","key":"atlas","side":"for","source":"ATLAS"}
    ]});
    tool(&app, &token, "apply_edits", changes).await;
    let hits = tool(&app, &token, "search", json!({"query":"atlas"})).await;
    let mut reads = tokio::task::JoinSet::new();
    for i in 0..64 {
        let id = hits["results"][0]["id"].clone();
        let token = token.clone();
        let app = app.clone();
        reads.spawn(async move {
            let (name, args) = match i % 4 {
                0 => ("fetch", json!({"id":id})),
                1 => ("explain", json!({"claim":"particle","revision":2})),
                2 => (
                    "changes_since",
                    json!({"claim":"particle","from_creation":true}),
                ),
                _ => ("list_claims", json!({"query":"atlas"})),
            };
            let res = tool(&app, &token, name, args).await;
            let position = match name {
                "fetch" => &res["metadata"]["revision"],
                "changes_since" => &res["next_revision"],
                _ => &res["revision"],
            };
            assert_eq!(position, 2);
        });
    }
    while let Some(read) = reads.join_next().await {
        read.unwrap();
    }
}
