use super::*;
use subtle::ConstantTimeEq;
fn cookie(h: &HeaderMap) -> &str {
    h.get(header::COOKIE)
        .and_then(|x| x.to_str().ok())
        .unwrap_or("")
        .split(';')
        .find_map(|s| s.trim().strip_prefix("sportzoo="))
        .unwrap_or("")
}
pub fn valid(a: &Server, h: &HeaderMap) -> bool {
    let mut sessions = a.sessions.lock().unwrap();
    sessions.retain(|_, t| t.elapsed().as_secs() < 28800);
    sessions.contains_key(&session_id(cookie(h)))
}
use crate::dashboard::{resolve, screen};
pub async fn signin(State(a): State<App>, Form(f): Form<Fields>) -> Result<Response> {
    let pw = env("ADMIN_PASSWORD");
    if pw.len() < 12 {
        return Err(DOWN);
    }
    if !bool::from(
        pw.as_bytes()
            .ct_eq(f.get("password").ok_or(BAD)?.as_bytes()),
    ) {
        return Err((Code::UNAUTHORIZED, "Invalid login"));
    }
    let token = Uuid::new_v4().simple().to_string();
    a.sessions
        .lock()
        .unwrap()
        .insert(session_id(&token), Instant::now());
    let secure = if env("SITE_ORIGIN").starts_with("https://") {
        "; Secure"
    } else {
        ""
    };
    Ok((
        [(
            header::SET_COOKIE,
            format!("sportzoo={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=28800{secure}"),
        )],
        Redirect::to("/admin"),
    )
        .into_response())
}
pub async fn logout(State(a): State<App>, h: HeaderMap) -> impl IntoResponse {
    a.sessions.lock().unwrap().remove(&session_id(cookie(&h)));
    (
        [(
            header::SET_COOKIE,
            "sportzoo=; Path=/; Max-Age=0; HttpOnly; SameSite=Strict",
        )],
        Redirect::to("/admin/login"),
    )
}
fn schema() -> V {
    serde_json::from_str(include_str!("../schema.json")).unwrap()
}
fn key(t: &str) -> &str {
    match t {
        "hidden_pages" => "path",
        "page_blocks" => "page_key",
        _ => "id",
    }
}
fn editor(t: &str, fields: &V, row: &V) -> String {
    let id = row[key(t)]
        .as_str()
        .map(str::to_string)
        .or_else(|| row[key(t)].as_i64().map(|i| i.to_string()))
        .unwrap_or_default();
    let title = [
        "title",
        "name",
        "slug",
        "author",
        "path",
        "page_key",
        "image_url",
        "brand",
        "full_name",
    ]
    .iter()
    .find_map(|k| row[*k].as_str())
    .unwrap_or(if id.is_empty() { "New record" } else { &id });
    let mut s = if t == "business_settings" {
        "<details open><summary>Business Info</summary>".into()
    } else {
        format!("<details><summary>{}</summary>", esc(title))
    };
    if t == "event_registrations" {
        return format!(
            "{s}<pre>{}</pre></details>",
            esc(&serde_json::to_string_pretty(row).unwrap())
        );
    }
    s += &format!(
        "<form method=post><input type=hidden name=_id value=\"{}\">",
        esc(&id)
    );
    for (k, kind) in fields.as_object().unwrap() {
        if k == key(t) && !id.is_empty() {
            continue;
        }
        let v = &row[k];
        let text = if v.is_null() {
            String::new()
        } else if let Some(x) = v.as_str() {
            esc(x)
        } else {
            esc(&serde_json::to_string_pretty(v).unwrap())
        };
        s += &format!(
            "<label>{} ({})",
            k.replace('_', " "),
            kind.as_str().unwrap()
        );
        s += &match kind.as_str().unwrap() {
            "boolean" => format!(
                "<select name={k}><option>false</option><option {}>true</option></select>",
                if text == "true" { "selected" } else { "" }
            ),
            "jsonb" | "text[]" => format!("<textarea name={k} rows=7>{text}</textarea>"),
            _ if text.len() > 100
                || matches!(k.as_str(), "description" | "intro" | "text" | "summary") =>
            {
                format!("<textarea name={k} rows=4>{text}</textarea>")
            }
            _ => format!("<input name={k} value=\"{text}\">"),
        };
        if k.ends_with("_url") && (k.contains("image") || k.contains("logo")) {
            s += "<input type=file data-media accept=\"image/png,image/jpeg,image/webp,video/mp4\">"
        }
        s += "</label>";
    }
    s += "<button name=_action value=save>Save</button>";
    if let Some(blocks) = row["blocks"].as_array() {
        for (i, b) in blocks.iter().enumerate() {
            s += &format!(
                "<p>{} · {} {}</p>",
                i + 1,
                esc(val(b, "type")),
                esc(val(&b["props"], "title"))
            );
            for (op, label) in [
                ("up", "Move up"),
                ("down", "Move down"),
                ("toggle", if b["hidden"] == true { "Show" } else { "Hide" }),
            ] {
                if op == "up" && i == 0 || op == "down" && i + 1 == blocks.len() {
                    continue;
                }
                s += &format!("<button name=_action value=\"{op}:{i}\">{label}</button> ");
            }
        }
    }
    s += "</form>";
    if !id.is_empty() && t != "business_settings" {
        s += &format!(
            "<form method=post><input type=hidden name=_id value=\"{}\"><label>Type DELETE to confirm<input name=confirm required pattern=DELETE></label><button name=_action value=delete>Delete</button></form>",
            esc(&id)
        )
    }
    s + "</details>"
}
pub async fn table(State(a): State<App>, Path(t): Path<String>) -> Result<Html<String>> {
    if t == "pages" {
        return dashboard::page_list(&a).await;
    }
    let t = resolve(&t);
    let fields = &schema()[&t];
    if fields.is_null() {
        return Err(MISS);
    }
    let rows = a.rows(&t, &[]).await?;
    let mut body = String::new();
    if t == "events" {
        body += "<a href=/admin/event_registrations>View registrations</a>"
    }
    if t != "event_registrations" && (t != "business_settings" || rows.is_empty()) {
        body += &editor(&t, fields, &V::Null)
    }
    for r in rows {
        body += &editor(&t, fields, &r)
    }
    Ok(screen(&t.replace('_', " "), &body))
}
pub async fn save(
    State(a): State<App>,
    Path(t): Path<String>,
    Form(f): Form<Fields>,
) -> Result<Redirect> {
    let name = t;
    let t = resolve(&name);
    let schema = schema();
    let fields = schema[&t].as_object().ok_or(MISS)?;
    if t == "event_registrations" {
        return Err(BAD);
    }
    let id = f.get("_id").ok_or(BAD)?;
    let filter = (!id.is_empty()).then_some((key(&t), id.as_str()));
    let body = match f.get("_action").map(String::as_str) {
        Some("delete")
            if filter.is_some()
                && t != "business_settings"
                && f.get("confirm").is_some_and(|x| x == "DELETE") =>
        {
            None
        }
        Some(op) if t == "page_blocks" && filter.is_some() && op.contains(':') => {
            let mut blocks: Vec<V> =
                serde_json::from_str(f.get("blocks").ok_or(BAD)?).map_err(|_| BAD)?;
            let (op, n) = op.split_once(':').ok_or(BAD)?;
            let i = n.parse::<usize>().map_err(|_| BAD)?;
            if i >= blocks.len() || !blocks[i].is_object() {
                return Err(BAD);
            }
            match op {
                "up" if i > 0 => blocks.swap(i, i - 1),
                "down" if i + 1 < blocks.len() => blocks.swap(i, i + 1),
                "toggle" => blocks[i]["hidden"] = json!(blocks[i]["hidden"] != true),
                _ => return Err(BAD),
            }
            Some(json!({"blocks":blocks}))
        }
        Some("save") => {
            let mut data = json!({});
            for (k, ty) in fields {
                let Some(v) = f.get(k).map(|x| x.trim()) else {
                    continue;
                };
                if k == key(&t) && filter.is_some() {
                    continue;
                }
                if k == "slug" && !slug(v) {
                    return Err(BAD);
                }
                if v.is_empty() && filter.is_none() {
                    continue;
                }
                data[k] = match ty.as_str().unwrap() {
                    "text" => json!(v),
                    _ if v.is_empty() => V::Null,
                    "boolean" | "jsonb" | "int" | "numeric" | "text[]" => {
                        serde_json::from_str(v).map_err(|_| BAD)?
                    }
                    _ => json!(v),
                };
            }
            Some(data)
        }
        _ => return Err(BAD),
    };
    a.write(&t, filter, body).await?;
    Ok(Redirect::to(&format!(
        "/admin/{}",
        if name == "hidden_pages" {
            "pages"
        } else {
            &name
        }
    )))
}
pub async fn upload(State(a): State<App>, mut parts: Multipart) -> Result<String> {
    let bytes = parts
        .next_field()
        .await
        .map_err(|_| BAD)?
        .ok_or(BAD)?
        .bytes()
        .await
        .map_err(|_| BAD)?;
    let (ext, mime) = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        ("png", "image/png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        ("jpg", "image/jpeg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        ("webp", "image/webp")
    } else if bytes.get(4..8) == Some(b"ftyp") {
        ("mp4", "video/mp4")
    } else {
        return Err(BAD);
    };
    let name = format!("{}.{}", Uuid::new_v4(), ext);
    a.api(
        reqwest::Method::POST,
        &format!("/storage/v1/object/media/{name}"),
    )?
    .header(header::CONTENT_TYPE, mime)
    .body(bytes)
    .send()
    .await
    .map_err(|_| DOWN)?
    .error_for_status()
    .map_err(|_| DOWN)?;
    Ok(format!("{}/storage/v1/object/public/media/{name}", a.db))
}
fn session_id(token: &str) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let mut mac =
        Hmac::<Sha256>::new_from_slice(env("ADMIN_SESSION_SECRET").as_bytes()).expect("HMAC key");
    mac.update(token.as_bytes());
    format!("{:x}", mac.finalize().into_bytes())
}
