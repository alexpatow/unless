use super::*;

const BOB: &str = "github:2345";
const KAI: &str = "github:3456";

fn roster() -> Value {
    json!({
        "members":[{"id":ADA,"name":"Ada"},{"id":BOB,"name":"Bob"},{"id":KAI,"name":"Kai"}],
        "workspaces":[
            {"id":"lab","kind":"team","name":"Research","editors":[ADA,BOB]},
            {"id":"firm","kind":"institution","name":"Archive","editors":[ADA,BOB],"readers":[KAI]}
        ]
    })
}

async fn rejected(app: &Application, token: &str, name: &str, args: Value, code: &str) -> Value {
    let v = value(call(app, token, request(name, args)).await).await;
    assert_eq!(v["result"]["isError"], true, "{v}");
    let result = &v["result"]["structuredContent"];
    assert_eq!(result["code"], code, "{v}");
    result.clone()
}

fn observation(space: &str, text: &str) -> Value {
    json!({"workspace":space,"expected_revision":0,"request_id":"same","edits":[
        {"op":"claim","key":"rate","text":text},
        {"op":"reason","key":"report","claim":"rate","source":"Rate report","side":"for"}
    ]})
}

#[tokio::test]
async fn identical_keys_are_isolated_across_people_teams_search_and_citations() {
    let app = setup_with(roster()).await;
    let ada = authorize(&app).await.unwrap();
    let bob = authorize_as(&app, "2345").await.unwrap();
    let kai = authorize_as(&app, "3456").await.unwrap();
    assert_eq!(
        authorize_as(&app, "4567").await.unwrap_err(),
        StatusCode::FORBIDDEN
    );
    let list = tool(&app, &kai, "list_workspaces", json!({})).await;
    assert_eq!(list["member"]["id"], KAI);
    assert_eq!(list["workspaces"].as_array().unwrap().len(), 2);
    assert!(!list.to_string().contains("Research"));

    for (token, space, text) in [
        (&ada, "personal", "Ada private rate"),
        (&bob, "personal", "Bob private rate"),
        (&bob, "lab", "Lab rate"),
        (&ada, "firm", "Published rate"),
    ] {
        let r = tool(&app, token, "apply_edits", observation(space, text)).await;
        assert_eq!(r["revision"], 2);
        assert_eq!(r["workspace"], space);
    }
    let private = tool(&app, &ada, "explain", json!({"claim":"rate"})).await;
    assert_eq!(private["text"], "Ada private rate");
    assert_eq!(private["author"]["id"], ADA);
    let search = tool(&app, &ada, "search", json!({"query":"rate"})).await;
    let hits = search["results"].as_array().unwrap();
    assert_eq!(hits.len(), 3);
    assert!(!search.to_string().contains("Bob private"));
    let find = |space: &str| {
        hits.iter()
            .find(|h| h["metadata"]["workspace"] == space)
            .unwrap()["id"]
            .as_str()
            .unwrap()
    };
    for (token, id) in [(&bob, find("personal")), (&kai, find("lab"))] {
        rejected(&app, token, "fetch", json!({"id":id}), "unknown_citation").await;
        assert_eq!(
            get_path(&app, &format!("/claims/{id}"), token)
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
    }
    let shared = tool(&app, &kai, "fetch", json!({"id":find("firm")})).await;
    assert_eq!(shared["title"], "Published rate");
    assert_eq!(shared["metadata"]["author"]["name"], "Ada");
    let bad_revision = format!("{}.99", find("firm").rsplit_once('.').unwrap().0);
    rejected(
        &app,
        &kai,
        "fetch",
        json!({"id":bad_revision}),
        "unknown_citation",
    )
    .await;
    let results = tool(&app, &kai, "search", json!({"query":"rate"})).await;
    assert_eq!(results["results"].as_array().unwrap().len(), 1);
    let hit = tool(
        &app,
        &bob,
        "search",
        json!({"workspace":"lab","query":"rate"}),
    )
    .await;
    assert_eq!(hit["results"][0]["id"], find("lab"));
    let changes = json!({"workspace":"firm","expected_revision":2,"edits":[{"op":"claim","key":"x","text":"x"}]});
    let preview = tool(&app, &kai, "preview_edits", changes.clone()).await;
    assert_eq!(preview["before"], 2);
    rejected(&app, &kai, "apply_edits", changes, "read_only").await;
    assert_eq!(
        tool(&app, &ada, "list_claims", json!({"workspace":"firm"})).await["revision"],
        2
    );
}

#[tokio::test]
async fn inaccessible_workspaces_reveal_neither_existence_nor_revision() {
    let app = setup_with(roster()).await;
    let kai = authorize_as(&app, "3456").await.unwrap();
    let ada = authorize(&app).await.unwrap();
    tool(
        &app,
        &ada,
        "apply_edits",
        observation("lab", "confidential"),
    )
    .await;
    for (method, mut args) in [
        ("list_claims", json!({})),
        ("review_decisions", json!({})),
        ("search", json!({"query":"rate"})),
        ("explain", json!({"claim":"rate"})),
        ("dependents", json!({"claim":"rate"})),
        ("critical_evidence", json!({"claim":"rate"})),
        ("impact", json!({"before":0,"revision":2})),
        ("changes_since", json!({"claim":"rate","after":1})),
        (
            "what_if_withdraw",
            json!({"claim":"rate","reasons":["report"]}),
        ),
        ("apply_edits", observation("lab", "x")),
        (
            "preview_edits",
            json!({"edits":[{"op":"withdraw","reason":"report"}]}),
        ),
        (
            "draft_conditions",
            json!({"decision":{"key":"go","text":"Go"},"conditions":[{"key":"x","text":"x"}],"rule_key":"why","rationale":"a reason"}),
        ),
    ] {
        args["workspace"] = json!("lab");
        let denied = rejected(&app, &kai, method, args.clone(), "unknown_workspace").await;
        assert!(denied.get("current_revision").is_none());
        args["workspace"] = json!("missing");
        assert_eq!(
            denied,
            rejected(&app, &kai, method, args, "unknown_workspace").await
        );
    }
}

fn position(key: &str, side: &str, revision: usize) -> Value {
    json!({"workspace":"lab","expected_revision":revision,"request_id":"review","edits":[
        {"op":"decision","key":key,"text":"Approve the investment"},
        {"op":"reason","key":format!("{key}.rule"),"claim":key,"side":side,"source":"My interpretation","premises":["rate"]}
    ]})
}

#[tokio::test]
async fn a_draft_can_depend_on_a_colleagues_decision_without_taking_ownership() {
    let app = setup_with(roster()).await;
    let ada = authorize(&app).await.unwrap();
    let bob = authorize_as(&app, "2345").await.unwrap();
    tool(
        &app,
        &ada,
        "apply_edits",
        observation("lab", "A rate report"),
    )
    .await;
    tool(&app, &ada, "apply_edits", position("ada.case", "for", 2)).await;
    let mut args = json!({
        "workspace":"lab",
        "decision":{"key":"bob.review","text":"Start diligence"},
        "conditions":[
            {"key":"ada.case","text":"Approve the investment"},
            {"key":"rate","text":"A rate report"}
        ],
        "rule_key":"bob.rule","rationale":"Approval and the underlying rate"
    });
    let question = tool(&app, &bob, "draft_conditions", args.clone()).await;
    assert_eq!(question["workspace"], "lab");
    assert!(question["question"].as_str().unwrap().contains("Research"));
    args["mode"] = json!("all");
    let draft = tool(&app, &bob, "draft_conditions", args.clone()).await;
    assert_eq!(draft["expected_revision"], 4);
    assert_eq!(draft["edits"].as_array().unwrap().len(), 2);
    assert_eq!(draft["edits"][1]["premises"], json!(["ada.case", "rate"]));
    args["conditions"][0]["text"] = json!("An unrelated conclusion");
    rejected(&app, &bob, "draft_conditions", args, "definition_conflict").await;
    tool(
        &app,
        &bob,
        "apply_edits",
        json!({
            "workspace":"lab","expected_revision":draft["expected_revision"],"edits":draft["edits"]
        }),
    )
    .await;
    let rows = tool(&app, &bob, "review_decisions", json!({"workspace":"lab"})).await;
    assert_eq!(rows["decisions"][0]["author"]["id"], ADA);
    assert_eq!(rows["decisions"][1]["author"]["id"], BOB);
    assert_eq!(rows["decisions"][1]["standing"], "Supported");
    // Ada can change her own judgment. The original observation still holds.
    tool(
        &app,
        &ada,
        "apply_edits",
        json!({"workspace":"lab","expected_revision":6,
        "edits":[{"op":"withdraw","reason":"ada.case.rule"}]}),
    )
    .await;
    let mine = tool(
        &app,
        &bob,
        "review_decisions",
        json!({"workspace":"lab","mine":true,"since":6}),
    )
    .await;
    assert_eq!(mine["decisions"][0]["standing"], "Unsupported");
    assert_eq!(
        mine["decisions"][0]["first_change"]["example_path"],
        json!(["ada.case", "bob.review"])
    );
}

#[tokio::test]
async fn two_people_disagree_then_review_one_change_to_their_shared_source() {
    let app = setup_with(roster()).await;
    let ada = authorize(&app).await.unwrap();
    let bob = authorize_as(&app, "2345").await.unwrap();
    tool(
        &app,
        &ada,
        "apply_edits",
        observation("lab", "A rate report"),
    )
    .await;
    let first = position("ada.case", "for", 2);
    let saved = tool(&app, &ada, "apply_edits", first.clone()).await;
    let second = position("bob.case", "against", 2);
    rejected(&app, &bob, "apply_edits", second, "revision_conflict").await;
    tool(
        &app,
        &bob,
        "apply_edits",
        position("bob.case", "against", 4),
    )
    .await;
    assert_eq!(tool(&app, &ada, "apply_edits", first).await, saved);
    let decisions = tool(&app, &ada, "review_decisions", json!({"workspace":"lab"})).await;
    assert_eq!(decisions["decisions"][0]["standing"], "Supported");
    assert_eq!(decisions["decisions"][1]["standing"], "Refuted");
    let evidence = tool(
        &app,
        &ada,
        "explain",
        json!({"workspace":"lab","claim":"bob.case"}),
    )
    .await;
    assert_eq!(evidence["grounds"][0]["author"]["id"], BOB);
    assert_eq!(evidence["upstream"][0]["author"]["id"], ADA);
    assert!(
        evidence["upstream"][0]["recorded_at"]
            .as_str()
            .unwrap()
            .ends_with('Z')
    );
    let proposal = json!({"workspace":"lab","edits":[{"op":"withdraw","reason":"report"}]});
    rejected(
        &app,
        &ada,
        "apply_edits",
        proposal.clone(),
        "revision_required",
    )
    .await;
    let preview = tool(&app, &ada, "preview_edits", proposal.clone()).await;
    assert_eq!(preview["affected_decisions"][0]["owner"]["id"], ADA);
    assert_eq!(preview["affected_decisions"][1]["owner"]["id"], BOB);
    assert_eq!(
        tool(
            &app,
            &bob,
            "review_decisions",
            json!({"workspace":"lab","since":6})
        )
        .await["decisions"],
        json!([])
    );
    let mut write = proposal;
    write["expected_revision"] = preview["before"].clone();
    rejected(&app, &bob, "apply_edits", write.clone(), "not_author").await;
    let saved = tool(&app, &ada, "apply_edits", write).await;
    assert_eq!(preview["affected_decisions"], saved["affected_decisions"]);
    let mine = tool(
        &app,
        &bob,
        "review_decisions",
        json!({"workspace":"lab","since":6,"mine":true}),
    )
    .await;
    assert_eq!(mine["decisions"].as_array().unwrap().len(), 1);
    let decision = &mine["decisions"][0];
    assert_eq!(decision["key"], "bob.case");
    assert_eq!(decision["standing"], "Unsupported");
    assert_eq!(decision["first_change"]["reason"], "report");
    assert_eq!(decision["first_change"]["cause"], "withdraw");
    assert_eq!(
        decision["first_change"]["example_path"],
        json!(["rate", "bob.case"])
    );
    assert_eq!(decision["first_change"]["author"]["id"], ADA);
    let events = tool(
        &app,
        &bob,
        "changes_since",
        json!({"workspace":"lab","claim":"bob.case","after":6}),
    )
    .await;
    assert_eq!(events["changes"][0]["author"]["id"], ADA);
    assert_eq!(
        events["changes"][0]["example_path"],
        json!(["rate", "bob.case"])
    );
}

async fn on_disk(path: &Path, config: Value) -> Application {
    let directory = Directory::parse(path, &config.to_string()).unwrap();
    let options = SqliteConnectOptions::new().filename(path.with_extension("oauth.sqlite3"));
    let app = application(HOST.into(), Accounts::new(directory), options)
        .await
        .unwrap();
    app.boot().await.unwrap();
    app
}

#[tokio::test]
async fn restart_rechecks_existing_grants_against_membership() {
    let root = tempfile::tempdir().unwrap();
    let db = root.path().join("test.sqlite3");
    let app = on_disk(&db, roster()).await;
    let ada = authorize(&app).await.unwrap();
    let bob = authorize_as(&app, "2345").await.unwrap();
    tool(&app, &ada, "apply_edits", observation("lab", "report")).await;
    let results = tool(&app, &bob, "search", json!({"query":"report"})).await;
    let id = results["results"][0]["id"].clone();
    drop(app);
    let mut updated = roster();
    updated["workspaces"][0]["editors"] = json!([ADA]);
    let app = on_disk(&db, updated.clone()).await;
    rejected(&app, &bob, "fetch", json!({"id":id}), "unknown_citation").await;
    assert_eq!(
        tool(&app, &ada, "fetch", json!({"id":id})).await["title"],
        "report"
    );
    drop(app);
    updated["members"].as_array_mut().unwrap().remove(1);
    updated["workspaces"][1]["editors"] = json!([ADA]);
    let app = on_disk(&db, updated).await;
    assert_eq!(
        call(&app, &bob, request("list_workspaces", json!({})))
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        authorize_as(&app, "2345").await.unwrap_err(),
        StatusCode::FORBIDDEN
    );
}

#[test]
fn roster_requires_unambiguous_membership_before_opening_sqlite() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("not-created.sqlite3");
    for (pointer, value) in [
        ("/members", json!([])),
        ("/members/1/id", json!(ADA)),
        ("/members/0/id", json!("github:user")),
        ("/members/0/id", json!("google:111")),
        ("/members/1/name", json!("  ")),
        ("/workspaces/0/editors", json!([])),
        ("/workspaces/0/editors", json!(["github:999"])),
        ("/workspaces/0/kind", json!("personal")),
        ("/workspaces/0/id", json!("firm")),
        ("/workspaces/0/id", json!("personal")),
        ("/workspaces/1/readers", json!([BOB])),
    ] {
        let mut cfg = roster();
        *cfg.pointer_mut(pointer).unwrap() = value;
        assert!(
            Directory::parse(&db, &cfg.to_string()).is_err(),
            "{pointer}"
        );
        assert!(!db.exists());
    }
}

#[tokio::test]
async fn authenticated_identity_cannot_be_chosen_by_a_tool_argument() {
    let app = setup_with(roster()).await;
    let bob = authorize_as(&app, "2345").await.unwrap();
    for field in ["author", "member", "recorded_at"] {
        let mut args = observation("lab", "test");
        args["edits"][0][field] = json!(ADA);
        let response = value(call(&app, &bob, request("apply_edits", args)).await).await;
        assert!(response.get("error").is_some() || response["result"]["isError"] == true);
    }
    let proposals = json!({"workspace":"lab","mode":"all","decision":{"key":"go","text":"Go"},
        "rule_key":"why","rationale":"An observation","conditions":[{"key":"x","text":"X"}]});
    let draft = tool(&app, &bob, "draft_conditions", proposals).await;
    assert_eq!(draft["workspace"], "lab");
    assert_eq!(draft["expected_revision"], 0);
    assert_eq!(draft["edits"][0]["op"], "decision");
    tool(
        &app,
        &bob,
        "apply_edits",
        json!({"workspace":"lab","expected_revision":0,"edits":draft["edits"]}),
    )
    .await;
    let list = tool(
        &app,
        &bob,
        "review_decisions",
        json!({"workspace":"lab","mine":true}),
    )
    .await;
    assert_eq!(list["decisions"][0]["author"]["id"], BOB);
    assert_eq!(
        tool(&app, &bob, "list_claims", json!({})).await["revision"],
        0
    );
}

#[tokio::test]
async fn two_editors_racing_on_one_preview_get_one_commit_and_one_conflict() {
    let app = setup_with(roster()).await;
    let ada = authorize(&app).await.unwrap();
    let bob = authorize_as(&app, "2345").await.unwrap();
    let (a, b) = tokio::join!(
        call(&app, &ada, request("apply_edits", observation("lab", "A"))),
        call(&app, &bob, request("apply_edits", observation("lab", "B")))
    );
    let (a, b) = (value(a).await, value(b).await);
    let winner = if a["result"]["isError"] == false {
        assert_eq!(
            b["result"]["structuredContent"]["code"],
            "revision_conflict"
        );
        ADA
    } else {
        assert_eq!(
            a["result"]["structuredContent"]["code"],
            "revision_conflict"
        );
        assert_eq!(b["result"]["isError"], false);
        BOB
    };
    for token in [&ada, &bob] {
        let view = tool(
            &app,
            token,
            "explain",
            json!({"workspace":"lab","claim":"rate"}),
        )
        .await;
        assert_eq!(view["author"]["id"], winner);
        assert_eq!(view["revision"], 2);
    }
}

#[tokio::test]
async fn decision_paging_stays_on_the_original_revision() {
    let app = setup_with(roster()).await;
    let ada = authorize(&app).await.unwrap();
    let edits = (0..51)
        .map(|i| json!({"op":"decision","key":format!("d{i:02}"),"text":"Go"}))
        .collect::<Vec<_>>();
    tool(
        &app,
        &ada,
        "apply_edits",
        json!({"workspace":"lab","expected_revision":0,"edits":edits}),
    )
    .await;
    let first = tool(
        &app,
        &ada,
        "review_decisions",
        json!({"workspace":"lab","since":0}),
    )
    .await;
    assert_eq!(first["decisions"].as_array().unwrap().len(), 50);
    assert_eq!(first["next_after"], "d49");
    tool(
        &app,
        &ada,
        "apply_edits",
        json!({"workspace":"lab","expected_revision":51,
        "edits":[{"op":"decision","key":"d51","text":"Go"}]}),
    )
    .await;
    let last = tool(
        &app,
        &ada,
        "review_decisions",
        json!({"workspace":"lab","since":0,
        "through":first["revision"],"after":first["next_after"]}),
    )
    .await;
    assert_eq!(last["decisions"].as_array().unwrap().len(), 1);
    assert_eq!(last["decisions"][0]["key"], "d50");
    assert_eq!(last["next_after"], Value::Null);
    let next = tool(
        &app,
        &ada,
        "review_decisions",
        json!({"workspace":"lab","since":last["revision"]}),
    )
    .await;
    assert_eq!(next["decisions"][0]["key"], "d51");
}
