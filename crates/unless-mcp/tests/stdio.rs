use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdout, Command, Stdio};
use tempfile::tempdir;

struct Client {
    child: Child,
    reader: BufReader<ChildStdout>,
    id: u64,
}

impl Client {
    fn connect(command: &mut Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self {
            child,
            reader,
            id: 0,
        };
        let init = client.call(
            "initialize",
            json!({
                "protocolVersion":"2025-11-25","capabilities":{},
                "clientInfo":{"name":"unless-test","version":"1"}
            }),
        );
        assert_eq!(init["serverInfo"]["name"], "unless-mcp");
        assert_eq!(init["serverInfo"]["title"], "Unless");
        assert_eq!(init["serverInfo"]["websiteUrl"], env!("CARGO_PKG_HOMEPAGE"));
        assert_eq!(
            init["serverInfo"]["description"],
            env!("CARGO_PKG_DESCRIPTION")
        );
        assert!(
            init["serverInfo"]["icons"][0]["src"]
                .as_str()
                .unwrap()
                .starts_with("data:image/png;base64,")
        );
        let notification = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
        writeln!(client.child.stdin.as_mut().unwrap(), "{notification}").unwrap();
        client
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.id += 1;
        let request = json!({"jsonrpc":"2.0","id":self.id,"method":method,"params":params});
        writeln!(self.child.stdin.as_mut().unwrap(), "{request}").unwrap();
        let mut line = String::new();
        assert_ne!(
            self.reader.read_line(&mut line).unwrap(),
            0,
            "unexpected server exit"
        );
        let response: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(response["id"], self.id);
        assert!(response.get("error").is_none(), "{response}");
        response["result"].clone()
    }

    fn tool(&mut self, name: &str, args: Value) -> Value {
        let result = self.call("tools/call", json!({"name":name,"arguments":args}));
        assert_eq!(result["isError"], false, "{result}");
        result["structuredContent"].clone()
    }

    fn close(mut self) {
        drop(self.child.stdin.take());
        assert!(self.child.wait().unwrap().success());
    }
}

fn cern(command: &mut Command) {
    let mut client = Client::connect(command);
    let list = client.call("tools/list", json!({}));
    assert_eq!(list["tools"].as_array().unwrap().len(), 14);
    let edit = json!({"expected_revision":0,"edits":[
        {"op":"claim","key":"particle","text":"A new particle near 125–126 GeV"},
        {"op":"reason","claim":"particle","key":"atlas","side":"for","source":"ATLAS · arXiv:1207.7214"},
        {"op":"reason","claim":"particle","key":"cms","side":"for","source":"CMS · arXiv:1207.7235"}
    ]});
    let receipt = client.tool("apply_edits", edit.clone());
    assert_eq!(receipt["revision"], 3);
    let stale = client.call("tools/call", json!({"name":"apply_edits","arguments":edit}));
    assert_eq!(stale["isError"], true);
    let target = json!({"claim":"particle"});
    assert_eq!(
        client.tool("critical_evidence", target.clone())["evidence"],
        json!([])
    );
    let preview = client.tool(
        "what_if_withdraw",
        json!({"claim":"particle","reasons":["atlas","cms"]}),
    );
    assert_eq!(preview["to"], "Unsupported");
    assert_eq!(
        client.tool("explain", target.clone())["standing"],
        "Supported"
    );
    client.close();

    let mut client = Client::connect(command);
    let claims = client.tool("list_claims", json!({"query":"GeV"}));
    assert_eq!(claims["claims"][0]["key"], "particle");
    assert_eq!(
        client.tool("dependents", target.clone())["claims"],
        json!([])
    );
    let then = client.tool("explain", json!({"claim":"particle","revision":2}));
    assert_eq!(then["grounds"].as_array().unwrap().len(), 1);
    assert_eq!(then["grounds"][0]["key"], "atlas");
    let changes = client.tool(
        "changes_since",
        json!({"claim":"particle","after":2,"audit":true}),
    );
    assert_eq!(changes["next_revision"], 3);
    assert_eq!(changes["changes"][0]["grounds_changed"], true);
    assert_eq!(changes["changes"][0]["standing_changed"], false);
    assert_eq!(changes["changes"][0]["before"]["grounds"], then["grounds"]);
    client.close();
}

#[test]
fn stdio_survives_restart() {
    let dir = tempdir().unwrap();
    cern(
        Command::new(env!("CARGO_BIN_EXE_unless-mcp"))
            .env_remove("UNLESS_ACCESS")
            .env("UNLESS_DB", dir.path().join("test.sqlite3")),
    );
}

#[test]
#[ignore = "requires the local Docker image"]
fn docker_survives_restart() {
    const IMAGE: &str = "unless-mcp:local";
    let volume = Command::new("docker")
        .args(["volume", "create"])
        .output()
        .unwrap();
    assert!(volume.status.success());
    let name = String::from_utf8(volume.stdout).unwrap();
    let name = name.trim();
    let result = std::panic::catch_unwind(|| {
        let run = || {
            let mut command = Command::new("docker");
            command.args([
                "run",
                "--rm",
                "-i",
                "--network",
                "none",
                "-v",
                &format!("{name}:/data"),
            ]);
            command
        };
        cern(run().arg(IMAGE));
        // The anonymous stdio graph must be invisible to both members.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.access.json");
        let config = json!({
            "members":[{"id":"github:01","name":"Ada"},{"id":"github:02","name":"Ravi"}],
            "workspaces":[{"id":"lab","name":"Lab","kind":"team",
                           "editors":["github:01"],"readers":["github:02"]}]
        });
        std::fs::write(&file, config.to_string()).unwrap();
        let connect = |member| {
            Client::connect(run().args([
                "-v",
                &format!("{}:/access.json:ro", file.display()),
                "-e",
                "UNLESS_ACCESS=/access.json",
                IMAGE,
                "/usr/local/bin/unless-mcp",
                "--member",
                member,
            ]))
        };
        let mut ada = connect("github:01");
        assert_eq!(ada.tool("list_claims", json!({}))["revision"], 0);
        ada.tool(
            "apply_edits",
            json!({"workspace":"lab","expected_revision":0,
            "edits":[{"op":"decision","key":"review","text":"Review the evidence"}]}),
        );
        ada.close();
        let mut ravi = connect("github:02");
        assert_eq!(ravi.tool("list_claims", json!({}))["revision"], 0);
        let review = ravi.tool("review_decisions", json!({"workspace":"lab"}));
        assert_eq!(review["decisions"][0]["author"]["name"], "Ada");
        assert_eq!(
            ravi.tool("review_decisions", json!({"workspace":"lab","mine":true}))["decisions"],
            json!([])
        );
        ravi.close();
    });
    let cleanup = Command::new("docker")
        .args(["volume", "rm", name])
        .status()
        .unwrap();
    assert!(cleanup.success());
    if let Err(failure) = result {
        std::panic::resume_unwind(failure)
    }
}
