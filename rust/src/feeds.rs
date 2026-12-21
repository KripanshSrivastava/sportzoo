use super::*;
use std::collections::BTreeSet;
const DOMAIN: &str = "https://elephantcorporate.app";
async fn hidden(a: &Server) -> Result<BTreeSet<String>> {
    Ok(a.rows("hidden_pages", &[("select", "path".into())])
        .await?
        .iter()
        .map(|r| val(r, "path").to_string())
        .collect())
}
fn xml(body: String) -> Response {
    (
        [(header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        body,
    )
        .into_response()
}
pub async fn sitemap(State(a): State<App>) -> Result<Response> {
    let original = include_str!("../assets/sitemap.xml");
    if !a.configured() {
        return Ok(xml(original.into()));
    }
    let mut paths = original
        .split("<loc>")
        .skip(1)
        .filter_map(|x| x.split_once("</loc>")?.0.strip_prefix(DOMAIN))
        .map(|p| {
            if p.is_empty() {
                "/".into()
            } else {
                p.to_string()
            }
        })
        .collect::<BTreeSet<_>>();
    let hidden = hidden(&a).await?;
    for (t, prefix) in [
        ("blog_posts", "blog"),
        ("case_studies", "case-studies"),
        ("events", "events"),
        ("service_categories", ""),
        ("service_pages", ""),
        ("cities", "corporate-event-management"),
    ] {
        let fields = if t == "service_pages" {
            "slug,published,category"
        } else {
            "slug,published"
        };
        for row in a.rows(t, &[("select", fields.into())]).await? {
            let folder = if t == "service_pages" {
                val(&row, "category")
            } else {
                prefix
            };
            let s = val(&row, "slug");
            if !slug(s) || (!folder.is_empty() && !slug(folder)) {
                continue;
            }
            let path = if folder.is_empty() {
                format!("/{s}")
            } else {
                format!("/{folder}/{s}")
            };
            if row["published"] == true {
                paths.insert(path);
            } else {
                paths.remove(&path);
            }
        }
    }
    let mut body = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#,
    );
    for p in paths.difference(&hidden) {
        body += &format!("<url><loc>{DOMAIN}{}</loc></url>", esc(p))
    }
    Ok(xml(body + "</urlset>"))
}
pub async fn rss(State(a): State<App>) -> Result<Response> {
    let original = include_str!("../assets/rss.xml");
    if !a.configured() {
        return Ok(xml(original.into()));
    }
    let hidden = hidden(&a).await?;
    let rows = a
        .rows(
            "blog_posts",
            &[
                ("order", "date_published.desc".into()),
                ("select", "title,description,slug,published".into()),
            ],
        )
        .await?;
    let mut body = original.split("<item>").next().unwrap().to_string();
    if rows.is_empty() {
        for item in original.split("<item>").skip(1) {
            if let Some((item, _)) = item.split_once("</item>") {
                if !hidden
                    .iter()
                    .any(|p| item.contains(&format!("{DOMAIN}{p}</link>")))
                {
                    body += &format!("<item>{item}</item>")
                }
            }
        }
    }
    for r in rows {
        let s = val(&r, "slug");
        if !slug(s) || r["published"] != true || hidden.contains(&format!("/blog/{s}")) {
            continue;
        }
        body += &format!(
            "<item><title>{}</title><link>{DOMAIN}/blog/{s}</link><description>{}</description></item>",
            esc(val(&r, "title")),
            esc(val(&r, "description"))
        )
    }
    Ok(xml(body + "</channel></rss>"))
}
