use super::*;
use axum::{Json, extract::Query};
#[tokio::test]
async fn cms_and_admin_round_trip() {
    let records = Arc::new(Mutex::new(Vec::<V>::new()));
    let saved = records.clone();
    let mock=Router::new().route("/rest/v1/{table}",get(|Path(table):Path<String>,Query(q):Query<Fields>,h:HeaderMap|async move{
 assert_eq!(h["apikey"],"fixture");
 Json(match table.as_str(){
 "events"=>json!([{"title":"Fixture event","id":"123","slug":"fixture","published":true,"registration_open":true,"price":25,"currency":"INR"}]),
 "hidden_pages" if q.get("path").is_some_and(|p|p=="eq./about")=>json!([{"path":"/about"}]),
 "page_blocks" if q.get("page_key").is_some_and(|p|p=="eq.home")=>json!([{"blocks":[{"type":"hero","props":{"title":"Welcome <visitor>"}}]}]),
 "blog_posts"=>json!([{"title":"Draft","slug":"draft","published":false}]),
 _=>json!([])
 })
 }).post(move|Path(table):Path<String>,Json(data):Json<V>|async move{saved.lock().unwrap().push(json!([table,data]));Code::CREATED}));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let db = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    let a = Arc::new(Server {
        client: reqwest::Client::builder().no_proxy().build().unwrap(),
        db,
        key: "fixture".into(),
        sessions: Default::default(),
        limits: Default::default(),
    });
    for (path, expected) in [
        ("/", "Welcome &lt;visitor&gt;"),
        ("/events", "Fixture event"),
        ("/events/fixture", "/api/events/fixture/register"),
    ] {
        let page = pages::page(State(a.clone()), path.parse().unwrap())
            .await
            .unwrap();
        assert!(page.0.contains(expected), "{path}");
    }
    for path in ["/about", "/blog/draft"] {
        assert_eq!(
            pages::page(State(a.clone()), path.parse().unwrap())
                .await
                .unwrap_err()
                .0,
            Code::NOT_FOUND
        )
    }
    let form = Fields::from([
        ("_id".into(), "".into()),
        ("_action".into(), "save".into()),
        ("title".into(), "Test".into()),
        ("price".into(), "30".into()),
        ("extra".into(), "ignored".into()),
    ]);
    let _ = admin::save(State(a.clone()), Path("events".into()), Form(form))
        .await
        .unwrap();
    assert_eq!(
        records.lock().unwrap()[0],
        json!(["events",{"title":"Test","price":30}])
    );
    let a2 = a.clone();
    let event_form = Fields::from([
        ("fullName".into(), "Fixture User".into()),
        ("phone".into(), "123456789".into()),
        ("email".into(), "test@example.org".into()),
        ("attendeeCount".into(), "2".into()),
    ]);
    let _ = forms::register(State(a), Path("fixture".into()), Form(event_form))
        .await
        .unwrap();
    assert_eq!(records.lock().unwrap()[1][1]["amount"], 50.0);
    assert_eq!(records.lock().unwrap()[1][1]["payment_status"], "pending");
    assert_eq!(records.lock().unwrap().len(), 2);
    let builder = dashboard::builder(State(a2.clone()), Path("home".into()))
        .await
        .unwrap();
    assert!(builder.0.contains("data-block="));
    assert!(builder.0.contains("Welcome &lt;visitor&gt;"));
    let changed = Fields::from([
        ("blocks".into(), "[]".into()),
        ("action".into(), "save".into()),
    ]);
    assert_eq!(
        dashboard::update(State(a2), Path("home".into()), Form(changed))
            .await
            .unwrap_err()
            .0,
        Code::CONFLICT
    );
    task.abort();
}
