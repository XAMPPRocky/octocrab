use bytes::Bytes;
use octocrab::models::repos::{Asset, Release};
use octocrab::{Error, Octocrab};
use serde_json::json;
use wiremock::{
    matchers::{body_bytes, header, method, path},
    Mock, MockServer, ResponseTemplate,
};

const OWNER: &str = "XAMPPRocky";
const REPO: &str = "octocrab";
const RELEASE_ID: u64 = 148681297;

fn sample_release(upload_base_uri: &str) -> Release {
    let mut release: Release =
        serde_json::from_str(include_str!("../resources/repos_releases_get_by_id.json")).unwrap();
    release.upload_url = format!(
        "{upload_base_uri}/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets{{?name,label}}"
    );
    release
}

fn sample_asset(name: &str, label: Option<&str>, content_type: &str, size: usize) -> Asset {
    serde_json::from_value(json!({
        "url": format!("https://api.github.com/repos/{OWNER}/{REPO}/releases/assets/1"),
        "browser_download_url": format!("https://github.com/{OWNER}/{REPO}/releases/download/v0.37.0/{name}"),
        "id": 1,
        "node_id": "RA_kwDOAA",
        "name": name,
        "label": label,
        "state": "uploaded",
        "content_type": content_type,
        "size": size,
        "digest": null,
        "download_count": 0,
        "created_at": "2024-03-27T13:57:58Z",
        "updated_at": "2024-03-27T13:57:59Z",
        "uploader": null
    }))
    .unwrap()
}

fn setup_octocrab(api_uri: &str, upload_uri: &str) -> Octocrab {
    Octocrab::builder()
        .base_uri(api_uri)
        .unwrap()
        .upload_uri(upload_uri)
        .unwrap()
        .personal_token("test-token".to_string())
        .build()
        .unwrap()
}

async fn mount_release_get(api_server: &MockServer, upload_base_uri: &str) {
    Mock::given(method("GET"))
        .and(path(format!("/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(sample_release(upload_base_uri)))
        .expect(1)
        .mount(api_server)
        .await;
}

#[tokio::test]
async fn upload_asset_defaults_to_octet_stream_and_fetches_release() {
    let api_server = MockServer::start().await;
    let upload_server = MockServer::start().await;
    let payload = Bytes::from_static(b"hello-bytes");

    mount_release_get(&api_server, &upload_server.uri()).await;
    Mock::given(method("POST"))
        .and(path(format!(
            "/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets"
        )))
        .and(header("content-type", "application/octet-stream"))
        .and(header("content-length", payload.len().to_string()))
        .and(header("authorization", "Bearer test-token"))
        .and(body_bytes(payload.as_ref()))
        .respond_with(ResponseTemplate::new(201).set_body_json(sample_asset(
            "asset.bin",
            None,
            "application/octet-stream",
            payload.len(),
        )))
        .expect(1)
        .mount(&upload_server)
        .await;

    let client = setup_octocrab(&api_server.uri(), &upload_server.uri());
    let asset = client
        .repos(OWNER, REPO)
        .releases()
        .upload_asset(RELEASE_ID, "asset.bin", payload)
        .send()
        .await
        .unwrap();

    assert_eq!(asset.name, "asset.bin");
    assert_eq!(asset.content_type, "application/octet-stream");
}

#[tokio::test]
async fn upload_asset_uses_custom_content_type() {
    let api_server = MockServer::start().await;
    let upload_server = MockServer::start().await;
    let payload = Bytes::from_static(b"hello text");

    mount_release_get(&api_server, &upload_server.uri()).await;
    Mock::given(method("POST"))
        .and(path(format!(
            "/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets"
        )))
        .and(header("content-type", "text/plain"))
        .respond_with(ResponseTemplate::new(201).set_body_json(sample_asset(
            "notes.txt",
            None,
            "text/plain",
            payload.len(),
        )))
        .expect(1)
        .mount(&upload_server)
        .await;

    let client = setup_octocrab(&api_server.uri(), &upload_server.uri());
    let asset = client
        .repos(OWNER, REPO)
        .releases()
        .upload_asset(RELEASE_ID, "notes.txt", payload)
        .content_type("text/plain")
        .send()
        .await
        .unwrap();

    assert_eq!(asset.content_type, "text/plain");
}

#[tokio::test]
async fn upload_asset_rejects_invalid_content_type_header() {
    let api_server = MockServer::start().await;
    let upload_server = MockServer::start().await;

    let client = setup_octocrab(&api_server.uri(), &upload_server.uri());
    let result = client
        .repos(OWNER, REPO)
        .releases()
        .upload_asset(RELEASE_ID, "notes.txt", Bytes::from_static(b"hi"))
        .upload_url(format!(
            "{}/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets",
            upload_server.uri()
        ))
        .content_type("text/plain\r\nBad: 1")
        .send()
        .await;

    assert!(
        matches!(result, Err(Error::Http { .. })),
        "expected Error::Http, got: {:?}",
        result
    );
}

#[tokio::test]
async fn upload_asset_percent_encodes_name_and_label_without_injection() {
    let cases: &[(&str, Option<&str>)] = &[
        ("probe notes.txt", Some("Probe & label")),
        ("a#b.txt", None),
        ("probe.txt", Some("x&name=evil.exe")),
        ("a.txt&label=injected", None),
    ];

    for (asset_name, asset_label) in cases {
        let api_server = MockServer::start().await;
        let upload_server = MockServer::start().await;
        let payload = Bytes::from_static(b"data");

        mount_release_get(&api_server, &upload_server.uri()).await;
        Mock::given(method("POST"))
            .and(path(format!(
                "/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets"
            )))
            .respond_with(ResponseTemplate::new(201).set_body_json(sample_asset(
                asset_name,
                *asset_label,
                "application/octet-stream",
                payload.len(),
            )))
            .expect(1)
            .mount(&upload_server)
            .await;

        let client = setup_octocrab(&api_server.uri(), &upload_server.uri());
        let repo = client.repos(OWNER, REPO);
        let releases = repo.releases();
        let mut builder = releases.upload_asset(RELEASE_ID, asset_name, payload);
        if let Some(label) = asset_label {
            builder = builder.label(label);
        }
        builder.send().await.unwrap();

        let requests = upload_server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].url.fragment().is_none());

        let pairs: Vec<(String, String)> = requests[0]
            .url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let mut expected = vec![("name".to_string(), (*asset_name).to_string())];
        if let Some(label) = asset_label {
            expected.push(("label".to_string(), (*label).to_string()));
        }
        assert_eq!(pairs, expected);
    }
}

#[tokio::test]
async fn upload_asset_with_upload_url_skips_release_fetch() {
    let upload_path = format!("/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets");
    let cases = [format!("{upload_path}{{?name,label}}"), upload_path.clone()];

    for suffix in cases {
        let api_server = MockServer::start().await;
        let upload_server = MockServer::start().await;
        let payload = Bytes::from_static(b"fast-upload");

        Mock::given(method("GET"))
            .and(path(format!("/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}")))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&api_server)
            .await;

        Mock::given(method("POST"))
            .and(path(&upload_path))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(201).set_body_json(sample_asset(
                "fast.bin",
                None,
                "application/octet-stream",
                payload.len(),
            )))
            .expect(1)
            .mount(&upload_server)
            .await;

        let client = setup_octocrab(&api_server.uri(), &upload_server.uri());
        let full_upload_url = format!("{}{}", upload_server.uri(), suffix);
        let asset = client
            .repos(OWNER, REPO)
            .releases()
            .upload_asset(RELEASE_ID, "fast.bin", payload)
            .upload_url(full_upload_url)
            .send()
            .await
            .unwrap();

        assert_eq!(asset.name, "fast.bin");
        assert!(api_server.received_requests().await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn upload_asset_skip_release_fetch_uses_configured_upload_uri() {
    let cases = ["", "/api/uploads"];

    for prefix in cases {
        let api_server = MockServer::start().await;
        let upload_server = MockServer::start().await;
        let payload = Bytes::from_static(b"direct-upload");
        let expected_path = format!("{prefix}/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}/assets");

        Mock::given(method("GET"))
            .and(path(format!("/repos/{OWNER}/{REPO}/releases/{RELEASE_ID}")))
            .respond_with(ResponseTemplate::new(500))
            .expect(0)
            .mount(&api_server)
            .await;

        Mock::given(method("POST"))
            .and(path(&expected_path))
            .and(header("authorization", "Bearer test-token"))
            .respond_with(ResponseTemplate::new(201).set_body_json(sample_asset(
                "direct.bin",
                None,
                "application/octet-stream",
                payload.len(),
            )))
            .expect(1)
            .mount(&upload_server)
            .await;

        let upload_uri = format!("{}{}", upload_server.uri(), prefix);
        let client = setup_octocrab(&api_server.uri(), &upload_uri);
        let asset = client
            .repos(OWNER, REPO)
            .releases()
            .upload_asset(RELEASE_ID, "direct.bin", payload)
            .skip_release_fetch()
            .send()
            .await
            .unwrap();

        assert_eq!(asset.name, "direct.bin");
        assert!(api_server.received_requests().await.unwrap().is_empty());
    }
}
