use super::*;
pub fn resolve(name: &str) -> String {
    match name {
        "settings" => "business_settings",
        "reviews" => "google_reviews",
        "logos" => "client_logos",
        "pages" => "page_blocks",
        "categories" => "service_categories",
        "service-pages" => "service_pages",
        "case-studies" => "case_studies",
        "blog" => "blog_posts",
        "gallery" => "gallery_images",
        x => x,
    }
    .into()
}
fn groups() -> Vec<V> {
    serde_json::from_str(include_str!("../GROUPS.json")).unwrap()
}
fn frame(title: &str, body: &str) -> Html<String> {
    Html(format!(
        r#"<!DOCTYPE html><html lang="en" class="barlow_3efa340c-module__nz_60G__variable barlow_condensed_9f2ed03-module__tc80ma__variable h-full antialiased"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="robots" content="noindex,nofollow"><title>{title} | Elephant Corporate</title><link rel="stylesheet" href="/assets/chunks/site.css"><script type="module" src="/assets/start.js"></script><style>.records details{{padding:1rem;margin:1rem 0;background:var(--color-surface);border:1px solid var(--color-divider);border-radius:12px}}.records summary{{cursor:pointer;font-weight:600}}.records label{{display:block;margin:1rem 0}}.records :is(input,textarea,select){{display:block;width:100%;padding:.65rem;margin-top:.25rem;border-radius:.5rem;border:1px solid var(--color-divider);background:var(--color-bg)}}.records button{{padding:.5rem .9rem;border-radius:.5rem;background:var(--color-accent-700);color:white;margin:.4rem .25rem .4rem 0;cursor:pointer}}.records pre{{white-space:pre-wrap;overflow-wrap:anywhere}}.records [draggable] summary{{cursor:grab}}.records [data-block]{{padding:.8rem;border-bottom:1px solid var(--color-divider)}}</style></head><body class="min-h-full flex flex-col">{body}</body></html>"#
    ))
}
pub async fn login() -> Html<String> {
    frame(
        "Admin Login",
        r#"<div class="flex min-h-screen items-center justify-center px-4" style="background:var(--color-bg)"><form method="post" class="dialog w-full max-w-sm"><h1 class="dialog-title m-0">Admin Login</h1><p class="dialog-body m-0">Enter the admin password to manage your site content.</p><div class="field"><label for="password">Password</label><input id="password" name="password" type="password" class="input" autocomplete="current-password" autofocus required></div><button type="submit" class="btn btn-primary btn-block">Sign In</button></form></div>"#,
    )
}
pub fn screen(title: &str, body: &str) -> Html<String> {
    let mut nav = String::new();
    let mut heading = title.to_string();
    let mut link = |href: &str, name: &str| {
        let active =
            title == name || resolve(href.trim_start_matches("/admin/")).replace('_', " ") == title;
        if active {
            heading = name.into()
        }
        let style = if active {
            "background:var(--color-accent-700);color:var(--color-neutral-100);font-weight:600"
        } else {
            "color:var(--color-neutral-700)"
        };
        nav += &format!(
            r#"<a href="{href}" class="rounded px-2.5 py-1.5" style="{style}">{name}</a>"#
        );
    };
    link("/admin", "Dashboard");
    for g in groups() {
        for item in g["items"].as_array().unwrap() {
            link(val(item, "href"), val(item, "title"))
        }
    }
    let content = if title == "Dashboard" {
        body.to_string()
    } else {
        format!(r#"<h1 class="m-0">{heading}</h1><div class="records">{body}</div>"#)
    };
    frame(
        &heading,
        &format!(
            r#"<div style="background:var(--color-bg);min-height:100vh"><header style="border-bottom:1px solid var(--color-divider);background:var(--color-surface)"><div class="container-page flex flex-col gap-3 py-3"><div class="flex items-center gap-4"><a href="/admin" class="text-lg font-semibold" style="font-family:var(--font-heading);text-decoration:none;color:var(--color-text)">Admin</a><div class="ml-auto flex items-center gap-3"><a href="/" target="_blank" class="text-sm" style="color:var(--color-neutral-600)">View site →</a><form method="post" action="/admin/logout"><button class="btn btn-secondary">Log out</button></form></div></div><nav class="flex flex-wrap gap-x-1 gap-y-1 text-sm">{nav}</nav></div></header><main class="container-page py-10">{content}</main></div>"#
        ),
    )
}
pub async fn dashboard() -> Html<String> {
    let mut out = String::from(
        r#"<div class="mb-8"><h1 class="m-0">Dashboard</h1><p class="text-muted text-sm">Everything on the website is edited from here. Pick an area below.</p></div><div class="flex flex-col gap-8">"#,
    );
    for g in groups() {
        out += &format!(
            r#"<div><h6 class="mb-3" style="color:var(--color-accent-700)">{}</h6><div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">"#,
            val(&g, "heading")
        );
        for item in g["items"].as_array().unwrap() {
            out += &format!(
                r#"<a class="card p-4 transition-shadow hover:shadow-md" style="text-decoration:none" href="{}"><p class="m-0 text-sm font-semibold" style="color:var(--color-text)">{} →</p><p class="text-muted m-0 mt-1 text-xs leading-relaxed">{}</p></a>"#,
                val(item, "href"),
                val(item, "title"),
                esc(val(item, "desc"))
            )
        }
        out += "</div></div>";
    }
    screen("Dashboard", &(out + "</div>"))
}
fn defs() -> V {
    serde_json::from_str(include_str!("../BLOCK_DEFS.json")).unwrap()
}
fn defaults() -> V {
    serde_json::from_str(include_str!("../DEFAULT_BLOCKS.json")).unwrap()
}
pub async fn page_list(a: &Server) -> Result<Html<String>> {
    let mut body = String::new();
    for key in defaults().as_object().unwrap().keys() {
        body += &format!(
            "<a class=\"card p-4 block mb-3\" href=\"/admin/pages/{key}\">{} →</a>",
            key.replace('-', " ")
        )
    }
    let hidden = a.rows("hidden_pages", &[]).await?;
    body += "<h2>Page visibility</h2>";
    for p in serde_json::from_str::<Vec<V>>(include_str!("../HIDEABLE_PAGES.json")).unwrap() {
        let path = val(&p, "path");
        let off = hidden.iter().any(|r| val(r, "path") == path);
        let action = if off {
            format!(
                "<input type=hidden name=_id value=\"{path}\"><input type=hidden name=confirm value=DELETE><button name=_action value=delete>Show</button>"
            )
        } else {
            format!(
                "<input type=hidden name=_id value=\"\"><input type=hidden name=path value=\"{path}\"><button name=_action value=save>Hide</button>"
            )
        };
        body += &format!(
            "<form method=post action=/admin/hidden_pages>{} {action}</form>",
            val(&p, "label")
        );
    }
    Ok(screen("Pages", &body))
}
async fn blocks(a: &Server, key: &str) -> Result<(bool, V)> {
    let fallback = &defaults()[key];
    if !slug(key) || fallback.is_null() {
        return Err(MISS);
    }
    let rows = a
        .rows("page_blocks", &[("page_key", format!("eq.{key}"))])
        .await?;
    Ok(match rows.first() {
        Some(r) => (true, r["blocks"].clone()),
        None => (false, fallback.clone()),
    })
}
pub async fn builder(State(a): State<App>, Path(key): Path<String>) -> Result<Html<String>> {
    let (_, v) = blocks(&a, &key).await?;
    let defs = defs();
    let mut s = format!(
        "<h2>{}</h2><form method=post><textarea name=blocks hidden>{}</textarea><button name=action value=save>Save changes</button>",
        key.replace('-', " "),
        esc(&v.to_string())
    );
    for (i, b) in v.as_array().ok_or(DOWN)?.iter().enumerate() {
        let def = &defs[val(b, "type")];
        s += &format!(
            "<details draggable=true data-block=\"{i}\"><summary>☰ {} · {} {}</summary>",
            esc(val(def, "label")),
            esc(val(&b["props"], "title")),
            if b["hidden"] == true { "(hidden)" } else { "" }
        );
        for field in def["fields"].as_array().into_iter().flatten() {
            let k = val(field, "key");
            let x = &b["props"][k];
            let name = format!("b{i}_{k}");
            let text = if x.is_null() {
                String::new()
            } else if let Some(v) = x.as_str() {
                esc(v)
            } else if val(field, "type") == "lines" {
                esc(&x
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(V::as_str)
                    .collect::<Vec<_>>()
                    .join("\n"))
            } else {
                esc(&serde_json::to_string_pretty(x).unwrap())
            };
            s += &format!("<label>{}", esc(val(field, "label")));
            if val(field, "type") == "image" {
                s += &format!("<input name={name} value=\"{text}\"><input type=file data-media>")
            } else {
                s += &format!("<textarea rows=3 name={name}>{text}</textarea>")
            }
            s += "</label>"
        }
        for (op, label) in [
            ("up", "Move up"),
            ("down", "Move down"),
            ("toggle", if b["hidden"] == true { "Show" } else { "Hide" }),
            ("copy", "Duplicate"),
        ] {
            s += &format!("<button name=action value={op}:{i}>{label}</button>")
        }
        s += &format!(
            "<details><summary>Remove section</summary><button name=action value=remove:{i}>Confirm removal</button></details></details>"
        );
    }
    s += "<select name=kind>";
    for (k, def) in defs.as_object().unwrap() {
        s += &format!("<option value={k}>{}</option>", esc(val(def, "label")))
    }
    s += "</select><button name=action value=add>Add section</button><button name=action value=save>Save changes</button></form>";
    Ok(screen("Pages", &s))
}
pub async fn update(
    State(a): State<App>,
    Path(key): Path<String>,
    Form(f): Form<Fields>,
) -> Result<Redirect> {
    let (exists, old) = blocks(&a, &key).await?;
    let mut v: V = serde_json::from_str(f.get("blocks").ok_or(BAD)?).map_err(|_| BAD)?;
    if v != old {
        return Err((Code::CONFLICT, "Page changed. Reload before saving."));
    }
    let items = v.as_array_mut().ok_or(BAD)?;
    let defs = defs();
    for (i, b) in items.iter_mut().enumerate() {
        for field in defs[val(b, "type")]["fields"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let k = val(field, "key");
            let Some(text) = f.get(&format!("b{i}_{k}")) else {
                continue;
            };
            b["props"][k] = match val(field, "type") {
                "lines" => json!(text.lines().collect::<Vec<_>>()),
                "pairs" | "triples" | "images" => {
                    if text.is_empty() {
                        json!([])
                    } else {
                        json!(serde_json::from_str::<Vec<V>>(text).map_err(|_| BAD)?)
                    }
                }
                _ => json!(text),
            }
        }
    }
    let op = f.get("action").ok_or(BAD)?;
    if op == "add" {
        let k = f.get("kind").ok_or(BAD)?;
        if defs[k].is_null() {
            return Err(BAD);
        }
        items
            .push(json!({"id":Uuid::new_v4().to_string(),"type":k,"props":defs[k]["defaultProps"]}))
    } else if op != "save" {
        let mut parts = op.split(':');
        let action = parts.next().ok_or(BAD)?;
        let i = parts.next().ok_or(BAD)?.parse::<usize>().map_err(|_| BAD)?;
        if i >= items.len() {
            return Err(BAD);
        }
        match action {
            "toggle" => items[i]["hidden"] = json!(items[i]["hidden"] != true),
            "up" if i > 0 => items.swap(i, i - 1),
            "down" if i + 1 < items.len() => items.swap(i, i + 1),
            "remove" => {
                items.remove(i);
            }
            "copy" => {
                let mut copy = items[i].clone();
                copy["id"] = json!(Uuid::new_v4().to_string());
                items.insert(i + 1, copy)
            }
            "move" => {
                let j = parts.next().ok_or(BAD)?.parse::<usize>().map_err(|_| BAD)?;
                if j >= items.len() {
                    return Err(BAD);
                }
                let x = items.remove(i);
                items.insert(j, x)
            }
            _ => return Err(BAD),
        }
    }
    a.write(
        "page_blocks",
        exists.then_some(("page_key", key.as_str())),
        Some(json!({"page_key":key,"blocks":v})),
    )
    .await?;
    Ok(Redirect::to(&format!("/admin/pages/{key}")))
}
