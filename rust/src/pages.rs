use super::*;
#[path = "templates.rs"]
mod templates;
use templates::PAGES;
fn layout(s: &str) -> String {
    s.replace("%%header%%", include_str!("../header.html"))
        .replace("%%footer%%", include_str!("../footer.html"))
}
fn wrap(content: &str) -> String {
    format!(
        r#"<style>.cms{{max-width:960px;margin:auto;padding:3rem 5%;line-height:1.7;overflow-wrap:anywhere}}.cms h1,.cms h2{{font-weight:700;font-size:clamp(1.6rem,4vw,2.8rem);line-height:1.2;margin:1em 0 .5em}}.cms h3{{font-size:1.35rem;font-weight:bold}}.cms p{{margin:.8em 0;white-space:pre-line}}.cms img,.cms video{{width:100%;max-height:520px;object-fit:contain;margin:1em auto}}.cms a{{text-decoration:underline;color:#18578c}}.cms input,.cms textarea{{display:block;width:100%;border:1px solid #899bad;padding:.6em;margin-bottom:1rem}}.cms article{{border-bottom:1px solid #ccd;padding:1.5em 0}}</style><section class=cms>{content}</section>"#
    )
}
pub fn shell(title: &str, content: &str) -> Html<String> {
    Html(
        layout(include_str!("../shell.html"))
            .replace("%%cities%%", "")
            .replace("%%TITLE%%", &esc(title))
            .replace("%%CMS%%", &wrap(content)),
    )
}
fn template(path: &str) -> Option<&'static str> {
    PAGES.iter().find(|(p, _)| *p == path).map(|x| x.1)
}
fn media(s: &str) -> String {
    if !s.starts_with("/images/") && !url::Url::parse(s).is_ok_and(|u| u.scheme() == "https") {
        return String::new();
    }
    if s.ends_with(".mp4") {
        format!("<video controls src=\"{}\"></video>", esc(s))
    } else {
        format!("<img loading=lazy alt=\"\" src=\"{}\">", esc(s))
    }
}
pub fn content(v: &V) -> String {
    match v {
        V::String(s) if !s.is_empty() => format!("<p>{}</p>", esc(s)),
        V::Array(items) => items.iter().map(content).collect(),
        V::Object(o) => {
            if v["hidden"] == true {
                return String::new();
            }
            if v.get("props").is_some() {
                let p = &v["props"];
                if val(v, "type") == "leadForm" {
                    return format!(
                        "<h2>{}</h2>{}",
                        esc(val(p, "title")),
                        include_str!("../quote.html")
                    );
                }
                let title = esc(val(p, "title"));
                let mut out = content(&p["eyebrow"]);
                if val(v, "type") == "hero" {
                    out += &format!("<h1>{title}</h1>")
                } else if !title.is_empty() {
                    out += &format!("<h2>{title}</h2>")
                }
                out += &content(&p["description"]);
                out += &media(val(p, "imageUrl"));
                for k in [
                    "body",
                    "items",
                    "caption",
                    "paragraphs",
                    "tags",
                    "steps",
                    "testimonials",
                    "faqs",
                ] {
                    out += &content(&p[k])
                }
                for k in ["instagramUrls", "youtubeUrls"] {
                    for link in p[k].as_array().into_iter().flatten().filter_map(V::as_str) {
                        if link.starts_with("https://") {
                            out += &format!("<p><a href=\"{}\">{}</a></p>", esc(link), esc(link))
                        }
                    }
                }
                if matches!(val(v, "type"), "leadForm" | "ctaBand" | "contactSplit") {
                    out += "<p><a href=/request-a-quote>Request a quote</a></p>"
                }
                return format!("<article>{out}</article>");
            }
            match val(v, "type") {
                "h2" => return format!("<h2>{}</h2>", esc(val(v, "text"))),
                "p" => return format!("<p>{}</p>", esc(val(v, "text"))),
                "ul" => {
                    return format!(
                        "<ul>{}</ul>",
                        v["items"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|x| format!("<li>{}</li>", esc(x.as_str().unwrap_or_default())))
                            .collect::<String>()
                    );
                }
                "image" if v.get("url").is_some() => return media(val(v, "url")),
                _ => {}
            }
            let mut html = String::new();
            if val(v, "type") == "leadForm" {
                return "<a href=/request-a-quote>Request a quote</a>".into();
            }
            for k in ["heading", "title", "question", "name", "author", "label"] {
                if let Some(s) = v[k].as_str() {
                    html += &format!("<h3>{}</h3>", esc(s))
                }
            }
            for (k, x) in o {
                if matches!(
                    k.as_str(),
                    "id" | "type"
                        | "hidden"
                        | "heading"
                        | "title"
                        | "question"
                        | "name"
                        | "author"
                        | "label"
                        | "variant"
                        | "icon"
                        | "href"
                        | "style"
                        | "color"
                        | "alignment"
                        | "background"
                        | "theme"
                ) {
                    continue;
                }
                if k.ends_with("Url") || k == "src" || k == "image" || k == "url" {
                    html += &media(x.as_str().unwrap_or(""))
                } else {
                    html += &content(x)
                }
            }
            html
        }
        _ => String::new(),
    }
}
fn detail(t: &str, r: &V) -> String {
    let title = ["h1", "title", "name"]
        .into_iter()
        .map(|k| val(r, k))
        .find(|s| !s.is_empty())
        .unwrap_or("");
    let mut body = format!("<h1>{}</h1>", esc(title));
    for k in ["hero_image_url", "cover_image_url"] {
        body += &media(val(r, k))
    }
    for k in [
        "city",
        "venue",
        "event_date",
        "event_time",
        "intro",
        "summary",
        "description",
        "challenge",
        "solution",
        "execution",
        "outcomes",
        "testimonial_quote",
        "problems",
        "inclusions",
        "process",
        "benefits",
        "use_cases",
        "faqs",
        "body",
    ] {
        body += &content(&r[k])
    }
    for k in ["gallery_image_urls", "gallery_media_urls"] {
        if let Some(items) = r[k].as_array() {
            for item in items {
                body += &media(item.as_str().unwrap_or(""))
            }
        }
    }
    if t == "events" && r["registration_open"] == true && slug(val(r, "slug")) {
        body += &format!(
            r#"<h2>Register</h2><p>{} {} per person</p><form method=post action="/api/events/{}/register"><label>Full name<input name=fullName required></label><label>Work email<input type=email name=email required></label><label>Phone<input type=tel name=phone required></label><label>Company<input name=companyName></label><label>Attendees<input type=number name=attendeeCount min=1 max=50 value=1 required></label><label>Notes<textarea name=notes></textarea></label><button class="btn btn-primary">Register</button></form>"#,
            esc(val(r, "currency")),
            esc(&r["price"].to_string()),
            val(r, "slug")
        )
    }
    body + "<p><a href=/request-a-quote>Request a quote</a></p>"
}
fn collection(prefix: &str) -> &'static str {
    match prefix {
        "blog" => "blog_posts",
        "events" => "events",
        "case-studies" => "case_studies",
        "corporate-event-management" => "cities",
        _ => "service_pages",
    }
}
async fn render(a: &Server, path: &str) -> Result<Html<String>> {
    let base = template(path);
    if !a.configured() {
        return base
            .map(|s| Html(layout(s).replace("%%CMS%%", "").replace("%%cities%%", "")))
            .ok_or(MISS);
    }
    let hidden_filter = [("path", format!("eq.{path}"))];
    let (hidden, business) = tokio::try_join!(
        a.rows("hidden_pages", &hidden_filter),
        a.rows("business_settings", &[])
    )?;
    if !hidden.is_empty() {
        return Err(MISS);
    }
    let mut extra = String::new();
    let mut rendered = None;
    let mut custom = None;
    let parts = path.trim_start_matches('/').split('/').collect::<Vec<_>>();
    let prefix = parts[0];
    let mut category = false;
    if parts.len() == 2
        || (parts.len() == 1
            && !prefix.is_empty()
            && !matches!(
                prefix,
                "about"
                    | "contact"
                    | "blog"
                    | "case-studies"
                    | "events"
                    | "gallery"
                    | "privacy-policy"
                    | "terms-and-conditions"
                    | "request-a-quote"
                    | "thank-you"
            ))
    {
        let t = if parts.len() == 2 {
            collection(prefix)
        } else {
            "service_categories"
        };
        let mut query = vec![("slug", format!("eq.{}", parts.last().unwrap()))];
        if t == "service_pages" {
            query.push(("category", format!("eq.{prefix}")))
        }
        if let Some(row) = a.rows(t, &query).await?.first() {
            if row["published"] != true {
                return Err(MISS);
            }
            category = t == "service_categories";
            rendered = Some((
                val(row, "title").to_owned() + val(row, "name"),
                detail(t, row),
            ));
        } else if prefix == "events" {
            return Err(MISS);
        }
    }
    if category
        || matches!(path, "/events" | "/case-studies" | "/blog" | "/gallery")
        || matches!(
            prefix,
            "artist-booking" | "corporate-events" | "venue-booking" | "event-rentals"
        ) && parts.len() == 1
    {
        let t = if prefix == "gallery" {
            "gallery_images"
        } else {
            collection(prefix)
        };
        let mut q = vec![("order", "sort_order.asc".into())];
        if t != "gallery_images" {
            q.push(("published", "eq.true".into()))
        }
        if t == "service_pages" {
            q.push(("category", format!("eq.{prefix}")))
        }
        let mut list = String::new();
        for row in a.rows(t, &q).await? {
            if t == "gallery_images" {
                list += &media(val(&row, "image_url"));
                continue;
            }
            let s = val(&row, "slug");
            if !slug(s) {
                continue;
            }
            list += &format!(
                "<article><h3><a href=\"/{prefix}/{s}\">{}{}</a></h3>{}{}{}</article>",
                esc(val(&row, "title")),
                esc(val(&row, "name")),
                media(val(&row, "cover_image_url")),
                content(&row["summary"]),
                content(&row["description"])
            );
        }
        if !list.is_empty() || matches!(path, "/events" | "/gallery" | "/case-studies" | "/blog") {
            if let Some((_, body)) = &mut rendered {
                *body += &list
            } else {
                let title = prefix.replace('-', " ");
                rendered = Some((title.clone(), format!("<h1>{title}</h1>{list}")))
            }
        }
    }
    if path == "/contact" {
        if let Some(row) = business.first() {
            for k in ["office_address", "business_hours", "phone", "email"] {
                extra += &content(&row[k])
            }
        }
    }
    if parts.len() == 1 {
        let key = match prefix {
            "" => "home".to_string(),
            "contact" | "about" => prefix.into(),
            _ => format!("{prefix}-overview"),
        };
        if let Some(r) = a
            .rows("page_blocks", &[("page_key", format!("eq.{key}"))])
            .await?
            .first()
        {
            let blocks = sections::render(a, &r["blocks"], prefix).await?;
            if !blocks.is_empty() {
                custom = Some(blocks)
            }
        }
    }
    let mut html = if let Some(blocks) = custom {
        let base = base.unwrap_or(include_str!("../shell.html"));
        let (before, rest) = base.split_once("<main").ok_or(DOWN)?;
        let (attrs, rest) = rest.split_once('>').ok_or(DOWN)?;
        let (_, after) = rest.split_once("</main>").ok_or(DOWN)?;
        layout(&format!("{before}<main{attrs}>{blocks}</main>{after}"))
            .replace("%%TITLE%%", &esc(prefix))
    } else if let Some((title, body)) = rendered {
        shell(&title, &(body + &extra)).0
    } else {
        layout(base.ok_or(MISS)?).replace("%%CMS%%", &wrap(&extra))
    };
    if let Some(r) = business.first() {
        for (k, old) in [
            ("brand", "Elephant Corporate"),
            ("email", "allinonesolutions.rs@gmail.com"),
            ("phone", "+91 96545 96149"),
        ] {
            let value = val(r, k);
            if !value.is_empty() {
                html = html.replace(old, &esc(value));
            }
        }
        for (k, old) in [("phone", "+919654596149"), ("whatsapp", "8679126961")] {
            let n: String = val(r, k).chars().filter(char::is_ascii_digit).collect();
            if n.len() >= 8 {
                html = html.replace(old, &if k == "phone" { format!("+{n}") } else { n })
            }
        }
    }
    if html.contains("%%cities%%") {
        let mut cities = String::new();
        for row in a
            .rows(
                "cities",
                &[
                    ("published", "eq.true".into()),
                    ("order", "sort_order.asc".into()),
                ],
            )
            .await?
        {
            let s = val(&row, "slug");
            if slug(s) {
                cities += &format!(
                    "<a style=\"color:var(--color-neutral-400)\" href=\"/corporate-event-management/{s}\">{}</a>",
                    esc(val(&row, "name"))
                )
            }
        }
        html = html.replace("%%cities%%", &cities);
    }
    Ok(Html(html))
}
pub async fn page(State(a): State<App>, uri: axum::http::Uri) -> Result<Html<String>> {
    let path = uri.path().trim_end_matches('/');
    let path = if path.is_empty() { "/" } else { path };
    if path != "/" && (!path[1..].split('/').all(slug) || path.matches('/').count() > 2) {
        return Err(MISS);
    }
    render(&a, path).await
}
#[test]
fn templates_are_portable() {
    assert_eq!(PAGES.len(), 36);
    for (p, s) in PAGES {
        assert!(s.contains("%%CMS%%"), "{p}");
        assert!(!s.contains("/_next/"), "{p}");
        assert!(!s.contains("self.__next_f"))
    }
}
#[test]
fn safe_content() {
    assert!(!content(&json!({"text":"<script>"})).contains("<script>"));
    assert_eq!(media("javascript:alert(1)"), "");
    assert_eq!(content(&json!({"hidden":true,"text":"secret"})), "")
}
