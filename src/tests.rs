use super::*;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use tower::ServiceExt;

fn fixture(pool: MySqlPool, base: &str) -> Shared {
    Arc::new(App {
        db: pool,
        http: client().unwrap(),
        site: public_url(base).unwrap(),
        steam_key: String::new(),
        sessions: Default::default(),
        media: media::Media::load().unwrap(),
        index: include_str!("../index.html").replace("__WP_CDN__", ""),
    })
}
fn offline() -> MySqlPool {
    MySqlPoolOptions::new()
        .connect_lazy("mysql://localhost/offline")
        .unwrap()
}
async fn call(
    app: &Shared,
    method: &str,
    url: &str,
    token: &str,
    body: Value,
) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(url)
        .header("cookie", format!("wp_session={token}"))
        .header("content-type", "application/json")
        .header("origin", app.site.origin().ascii_serialization())
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = router(app.clone()).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = to_bytes(res.into_body(), 10_000_000).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn routes_and_private_resources() {
    let app = fixture(offline(), "https://game.example.com/paints/");
    let service = router(app.clone());
    for uri in [
        "/paints/",
        "/paints/js/app.js",
        "/paints/assets/vendor/mdi.css",
        "/paints/data/zh-CN/images/no.png",
        "/paints/.env",
        "/paints/src/main.rs",
    ] {
        let res = service
            .clone()
            .oneshot(Request::get(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            res.status(),
            if uri.ends_with('/') || uri.ends_with(".css") || uri.ends_with(".js") {
                200
            } else {
                404
            },
            "{uri}"
        );
    }
    let res = service
        .clone()
        .oneshot(Request::get("/paints/login").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(res.status().is_redirection());
    let url = Url::parse(res.headers()["location"].to_str().unwrap()).unwrap();
    assert_eq!(url.host_str(), Some("steamcommunity.com"));
    assert!(url.query_pairs().any(|(k, v)| k == "openid.return_to"
        && v.starts_with("https://game.example.com/paints/login?state=")));
    assert!(
        res.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .contains("Secure")
    );
    let (status, guest) = call(&app, "GET", "/paints/api/?action=check", "", Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(guest["steamid"], "");
    assert_eq!(
        call(&app, "POST", "/paints/api/?action=set-pin", "", json!({}))
            .await
            .0,
        401
    );
    let token = app
        .sessions
        .create(auth::Player {
            id: "76561198000000001".into(),
            ..Default::default()
        })
        .unwrap();
    let req = Request::post("/paints/api/?action=set-pin")
        .header("cookie", format!("wp_session={token}"))
        .header("origin", "https://other.example.com")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    assert_eq!(service.oneshot(req).await.unwrap().status(), 403);
    assert!(
        call(&app, "POST", "/paints/logout", &token, Value::Null)
            .await
            .0
            .is_redirection()
    );
    assert_eq!(
        call(
            &app,
            "GET",
            "/paints/api/?action=check",
            &token,
            Value::Null
        )
        .await
        .1["steamid"],
        ""
    );
}

#[tokio::test]
async fn catalogs_and_image_allowlist() {
    let app = fixture(offline(), "http://localhost:8080/");
    let service = router(app.clone());
    for name in ["skins", "pins", "musics", "agents", "stickers", "keychains"] {
        let uri = format!("/api/?action=get-{name}&lang=zh-CN");
        let resp = service
            .clone()
            .oneshot(
                Request::get(&uri)
                    .header("accept-encoding", "gzip")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.headers()["content-encoding"], "gzip");
        let cached = service
            .clone()
            .oneshot(
                Request::get(&uri)
                    .header("if-none-match", &resp.headers()["etag"])
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cached.status(), 304);
        assert!(
            call(&app, "GET", &uri, "", Value::Null)
                .await
                .1
                .as_array()
                .unwrap()
                .len()
                > 1
        );
    }
    assert_eq!(
        call(&app, "GET", "/image.php?k=unknown", "", Value::Null)
            .await
            .0,
        404
    );
    assert_eq!(
        call(
            &app,
            "GET",
            "/api/?action=get-skins&lang=bad",
            "",
            Value::Null
        )
        .await
        .0,
        400
    );
}

// Explicitly opt in with a separate, disposable database containing the plugin schema.
#[tokio::test]
#[ignore]
async fn mysql_loadouts() {
    let url = env::var("WP_TEST_DATABASE_URL").expect("Provide WP_TEST_DATABASE_URL");
    let db = MySqlPool::connect(&url).await.unwrap();
    let name: String = sqlx::query_scalar("SELECT DATABASE()")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(name, "wp_rs_test");
    db::check_schema(&db).await.unwrap();
    let app = fixture(db.clone(), "http://localhost:8080/");
    let id = "76561198000000000";
    let login = |s: &str| {
        app.sessions
            .create(auth::Player {
                id: s.to_string(),
                ..Default::default()
            })
            .unwrap()
    };
    let token = login(id);
    let other = login("76561198000000001");
    let guest = call(&app, "GET", "/api/?action=check", &other, Value::Null)
        .await
        .1;
    let t = "terrorists";
    let ct = "counter-terrorists";
    for (action, mut body) in [
        ("pin", json!({"pin_id":"874"})),
        ("music", json!({"music_id":"11"})),
        ("knife", json!({"knife":"weapon_knife_cord"})),
        (
            "agent",
            json!({"model":"tm_professional/tm_professional_varf5"}),
        ),
        ("glove", json!({"defIndex":5030,"paint":"10006"})),
        ("glove", json!({"defIndex":5030,"paint":"10006"})),
    ] {
        body["steamid"] = json!("76561198000000001");
        for team in [t, ct] {
            body["team"] = json!(team);
            assert_eq!(
                call(
                    &app,
                    "POST",
                    &format!("/api/?action=set-{action}"),
                    &token,
                    body.clone()
                )
                .await
                .0,
                200
            );
        }
    }
    let mut skin = json!({"team":t,"defIndex":9,"wear":"0.02","paint":"395","seed":"27","nametag":"测试🤝","stattrack":1,
        "sticker0":"1;0;0;0;0;0;0","sticker1":"0;0;0;0;0;0;0","sticker2":"0;0;0;0;0;0;0","sticker3":"0;0;0;0;0;0;0",
        "sticker4":"5;1;0.2;0.3;0.24;1;45","keychain":"4;1;2;3;4"});
    let save = "/api/?action=set-skin";
    assert_eq!(call(&app, "POST", save, &token, skin.clone()).await.0, 200);
    sqlx::query("UPDATE wp_player_skins SET weapon_stattrak_count=123 WHERE steamid=? AND weapon_team=2 AND weapon_defindex=9").bind(id).execute(&db).await.unwrap();
    let fifth = skin.as_object_mut().unwrap().remove("sticker4").unwrap();
    assert_eq!(call(&app, "POST", save, &token, skin.clone()).await.0, 200);
    skin["team"] = json!(ct);
    skin["paint"] = json!(1026);
    assert_eq!(call(&app, "POST", save, &token, skin.clone()).await.0, 200);
    skin["wear"] = json!("NaN");
    assert_eq!(call(&app, "POST", save, &token, skin).await.0, 400);
    for (action, body) in [
        ("agent", json!({"team":ct,"model":"null"})),
        ("glove", json!({"team":ct,"paint":-1,"defIndex":-1})),
        ("music", json!({"team":ct,"music_id":-1})),
        ("pin", json!({"team":ct,"pin_id":-1})),
    ] {
        assert_eq!(
            call(
                &app,
                "POST",
                &format!("/api/?action=set-{action}"),
                &token,
                body
            )
            .await
            .0,
            200
        );
    }
    let (status, out) = call(&app, "GET", "/api/?action=check", &token, Value::Null).await;
    assert_eq!(status, 200);
    assert_eq!(out["selected_pin"], json!({"t":874,"ct":-1}));
    assert_eq!(out["selected_glove"], json!({"t":10006,"ct":-1}));
    assert_eq!(out["selected_music"], json!({"t":11,"ct":-1}));
    assert_eq!(out["selected_knife"]["ct"], "weapon_knife_cord");
    assert_eq!(out["selected_agents"]["ct"], "");
    assert_eq!(
        out["selected_agents"]["t"],
        "tm_professional/tm_professional_varf5"
    );
    let paints = &out["selected_skins"];
    assert_eq!(paints["t"]["9"]["weapon_sticker_4"], fifth);
    assert_eq!(paints["t"]["9"]["weapon_nametag"], "测试🤝");
    assert_eq!(paints["t"]["9"]["weapon_paint_id"], 395);
    assert_eq!(paints["ct"]["9"]["weapon_paint_id"], 1026);
    let count:i32=sqlx::query_scalar("SELECT weapon_stattrak_count FROM wp_player_skins WHERE steamid=? AND weapon_team=2 AND weapon_defindex=9")
        .bind(id).fetch_one(&db).await.unwrap();
    assert_eq!(count, 123);
    assert_eq!(
        call(&app, "GET", "/api/?action=check", &other, Value::Null)
            .await
            .1,
        guest
    );

    // Optional compatibility fixture written by the original PHP deployment.
    if std::env::var_os("WP_TEST_PHP_FIXTURE").is_some() {
        assert_eq!(paints["t"]["7"]["weapon_nametag"], "旧版验证");
        assert_eq!(paints["t"]["7"]["weapon_seed"], 777);
        assert_eq!(paints["t"]["7"]["weapon_sticker_4"], "5;1;0.22;0;0.1;1;45");
    }
    // The second glove statement must not leave a new glove selected if it fails.
    sqlx::query("CREATE TRIGGER wp_rs_fail_insert BEFORE INSERT ON wp_player_skins FOR EACH ROW SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='fixture'")
        .execute(&db).await.unwrap();
    let failed = call(
        &app,
        "POST",
        "/api/?action=set-glove",
        &token,
        json!({"team":t,"paint":15000,"defIndex":5031}),
    )
    .await;
    sqlx::query("DROP TRIGGER wp_rs_fail_insert")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(failed.0, 500);
    assert_eq!(
        call(&app, "GET", "/api/?action=check", &token, Value::Null)
            .await
            .1,
        out
    );
}
