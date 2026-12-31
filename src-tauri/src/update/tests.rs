use super::*;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
};
use tauri::{
    async_runtime::block_on,
    test::{mock_builder, mock_context, noop_assets, MockRuntime},
};

const FILE: &[u8] = b"not a real installer";
/// Signed for version 9.9.9 with a key that was thrown away.
const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDFCREZCOThFODEwQzdGODQKUldTRWZ3eUJqcm5mR3hLMjR1T2F2NGhqVGlFUndxeFRhTW9kYXlYc3cyam03TllwRUpuL05xdHkK";
const SIGNATURE: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVTRWZ3eUJqcm5mRzVzOE01Unl5Ujk3YVV4d0UyZjFkaUUrOTN2QmtTRVUzQitIQnFCOXRkUFN1N0VYTU1zUlVpQUZlWlRMN1FkZCtiaUVRODBXcDlqYjZGRERQVnRJc0FrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk4MzA4NDg5CWZpbGU6cGF5bG9hZAl2ZXJzaW9uOjkuOS45CkI4b1lWZXJnb0gxbVVEd0RnUGZFY1RSY1hVNlBkNXZVY2V0Uzh2Y3VrMzNZVHY5SGZycXhIMTY3S2d6K2EvaFRZUU95MG9kbTJNZ2tWclQwMWJ3QUJBPT0K";

/// Answers every request for "/latest.json" and "/file", and gives its address.
fn serve(manifest: impl Fn(&str) -> String, file: &'static [u8]) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let manifest = manifest(&address);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            while !lines.next().unwrap().unwrap().is_empty() {}
            let (status, body) = match request.split(' ').nth(1).unwrap() {
                "/latest.json" if manifest.is_empty() => ("404 Not Found", &b""[..]),
                "/latest.json" => ("200 OK", manifest.as_bytes()),
                _ => ("200 OK", file),
            };
            let length = body.len();
            let head = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.write_all(&[head.as_bytes(), body].concat());
        }
    });
    address
}

fn release(version: &str, signature: &str) -> impl Fn(&str) -> String {
    let (version, signature) = (version.to_owned(), signature.to_owned());
    move |address| {
        let file = json!({ "url": format!("{address}/file"), "signature": signature });
        let targets = [
            "linux-x86_64",
            "windows-x86_64",
            "darwin-aarch64",
            "darwin-x86_64",
        ];
        let platforms: Value = targets
            .map(|t| (t.to_owned(), file.clone()))
            .into_iter()
            .collect();
        json!({ "version": version, "notes": "- Better", "platforms": platforms }).to_string()
    }
}

fn app(address: &str) -> tauri::App<MockRuntime> {
    let mut context = mock_context(noop_assets());
    context.package_info_mut().version = "1.0.0".parse().unwrap();
    // Everything else is as in the real app.
    let real: Value = serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let mut updater = real["plugins"]["updater"].clone();
    updater["endpoints"] = json!([format!("{address}/latest.json")]);
    updater["pubkey"] = json!(KEY);
    updater["dangerousInsecureTransportProtocol"] = json!(true);
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), updater);
    mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)
        .unwrap()
}

fn look(address: &str) -> Result<Option<Update>, &'static str> {
    block_on(find(app(address).handle())).map_err(|error| explain(&error))
}

#[test]
fn finds_a_newer_version_and_downloads_it() {
    let address = serve(release("9.9.9", SIGNATURE), FILE);
    let update = look(&address).unwrap().unwrap();
    assert_eq!(
        (update.version.as_str(), update.body.as_deref()),
        ("9.9.9", Some("- Better"))
    );
    let mut seen = vec![];
    let file = block_on(download(&update, |percent| seen.push(percent))).unwrap();
    assert_eq!(file, FILE);
    assert_eq!(seen.last(), Some(&Some(100)));
}

#[test]
fn someone_who_skipped_versions_sees_what_changed_in_each() {
    let shown = |changes: Value| {
        let manifest = release("1.10.0", SIGNATURE);
        let with_changes = move |address: &str| {
            let mut all: Value = serde_json::from_str(&manifest(address)).unwrap();
            all["changes"] = changes.clone();
            all.to_string()
        };
        changes_of(&serve(with_changes, FILE))
    };
    let change = |version: &str| json!({ "version": version, "notes": format!("- {version}\n") });
    let some = |versions: &[&str]| versions.iter().map(|v| change(v)).collect::<Value>();
    // This is 1.0.0. The order is that of the numbers, and nothing newer than the offer counts.
    assert_eq!(
        shown(some(&["1.2.0", "1.10.0", "0.9.0", "1.0.0", "1.11.0", "?"])),
        "New in 1.10.0\n- 1.10.0\n\nNew in 1.2.0\n- 1.2.0"
    );
    assert_eq!(shown(some(&["1.10.0", "1.0.0"])).trim(), "- 1.10.0");
    for nothing in [
        json!(null),
        json!([]),
        json!("?"),
        json!([{ "version": 2 }]),
    ] {
        assert_eq!(shown(nothing), "- Better");
    }
}

fn changes_of(address: &str) -> String {
    changes(&look(address).unwrap().unwrap())
}

/// The files that the next release is made of, as the script puts them together.
#[cfg(target_os = "linux")]
#[test]
fn the_script_gives_what_the_app_can_read() {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/changes.sh");
    let output = std::process::Command::new(script).output().unwrap();
    assert!(output.status.success());
    let all: Vec<Change> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(all[0].version, env!("CARGO_PKG_VERSION"));
    assert!(all.len() > 7 && all.iter().all(|change| numbers(&change.version).is_some()));
    assert!(all.iter().all(|change| change.notes.starts_with("- ")));
    assert!(all.iter().all(|change| !change.notes.contains("New in ")));
}

#[test]
fn never_offers_the_same_or_an_older_version() {
    for version in ["1.0.0", "0.9.9"] {
        assert!(look(&serve(release(version, SIGNATURE), FILE))
            .unwrap()
            .is_none());
    }
}

#[test]
fn refuses_a_file_that_was_changed() {
    let address = serve(release("9.9.9", SIGNATURE), b"something else entirely");
    let update = look(&address).unwrap().unwrap();
    let error = block_on(download(&update, |_| {})).unwrap_err();
    assert_eq!(explain(&error), UNSAFE);
}

#[test]
fn refuses_a_signature_that_makes_no_sense() {
    for signature in ["", "bm90IGEgc2lnbmF0dXJl", "?"] {
        let update = look(&serve(release("9.9.9", signature), FILE))
            .unwrap()
            .unwrap();
        let error = block_on(download(&update, |_| {})).unwrap_err();
        assert_eq!(explain(&error), UNSAFE, "{signature}");
    }
}

/// Someone could offer an old release, which is signed too, under a new number.
#[test]
fn refuses_an_old_version_that_pretends_to_be_new() {
    let update = look(&serve(release("10.0.0", SIGNATURE), FILE))
        .unwrap()
        .unwrap();
    let error = block_on(download(&update, |_| {})).unwrap_err();
    assert_eq!(explain(&error), UNSAFE);
}

#[test]
fn explains_what_went_wrong() {
    let free = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    assert_eq!(look(&format!("http://{free}")).err(), Some(OFFLINE));
    // As before the first release that has update information.
    assert_eq!(look(&serve(|_| String::new(), FILE)).err(), Some(NO_ANSWER));
    assert_eq!(
        look(&serve(|_| "<html>".into(), FILE)).err(),
        Some(NO_ANSWER)
    );
    assert_eq!(look(&serve(|_| "{}".into(), FILE)).err(), Some(NO_ANSWER));
}

#[test]
fn installs_only_what_was_found_and_only_once() {
    let updates = Updates::default();
    assert!(updates.begin().is_none());
    updates.lock().found = look(&serve(release("9.9.9", SIGNATURE), FILE)).unwrap();
    assert!(updates.begin().is_some());
    assert!(updates.begin().is_none());
}

/// The page depends on these names.
#[test]
fn tells_the_page_in_a_fixed_form() {
    let form = |status| serde_json::to_value(status).unwrap();
    assert_eq!(form(Status::ByHand), json!({ "state": "byHand" }));
    assert_eq!(
        form(Status::Downloading { percent: Some(5) }),
        json!({ "state": "downloading", "percent": 5 })
    );
    assert_eq!(
        form(problem("x")),
        json!({ "state": "problem", "message": "x" })
    );
}
