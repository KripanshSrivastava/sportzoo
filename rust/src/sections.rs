use super::*;
use std::sync::LazyLock;
static HTML: LazyLock<V> =
    LazyLock::new(|| serde_json::from_str(include_str!("../sections.json")).unwrap());
fn fill(template: &str, data: &V, items: &str, index: usize) -> String {
    let mut pieces = template.split("{{");
    let mut out = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        let Some((key, rest)) = piece.split_once("}}") else {
            continue;
        };
        let raw = val(data, key);
        match key {
            "items" | "cards" => out += items,
            "index" => out += &format!("{:02}", index + 1),
            "imageUrl" | "logo_url"
                if !raw.starts_with("https://") && !raw.starts_with("/images/") =>
            {
                out += "/images/logo.jpg"
            }
            "label" if data.is_string() => out += &esc(data.as_str().unwrap()),
            "eyebrow" if raw.is_empty() && template.contains("<details") => out += "FAQs",
            _ => out += &esc(raw),
        }
        out += rest;
    }
    out
}
fn cards(rows: &[V], prefix: &str) -> String {
    let mut out = String::new();
    for row in rows {
        let s = val(row, "slug");
        if !slug(s) || !slug(prefix) {
            continue;
        }
        if prefix != "case-studies" && val(row, "category") != prefix {
            continue;
        }
        let title = val(row, "name").to_string() + val(row, "title");
        let intro = val(row, "summary").to_string()
            + row["intro"].get(0).and_then(V::as_str).unwrap_or_default();
        let summary = intro.chars().take(100).collect::<String>();
        out += &format!(
            r#"<a class="block" href="/{prefix}/{s}"><div class="card elev-sm p-3.5"><p class="card-title">{}</p><p class="card-body">{}</p></div></a>"#,
            esc(&title),
            esc(&summary)
        )
    }
    out
}
async fn published(a: &Server, t: &str) -> Result<Vec<V>> {
    a.rows(
        t,
        &[
            ("published", "eq.true".into()),
            ("order", "sort_order.asc".into()),
        ],
    )
    .await
}
pub async fn render(a: &Server, blocks: &V, category: &str) -> Result<String> {
    let mut html = String::new();
    for b in blocks.as_array().into_iter().flatten() {
        if b["hidden"] == true {
            continue;
        }
        let kind = val(b, "type");
        let mut p = b["props"].clone();
        let mut items = String::new();
        let part = val(&HTML, &format!("{kind}Item"));
        match kind {
            "leadForm" => {
                p["eyebrow"] = json!("Get Started");
                p["title"] = json!("Plan your event or booking");
                p["description"] = json!(
                    "Tell us what you need and we'll get back to you with a tailored proposal."
                );
            }
            "categoryOverviewGrid" => {
                let (cats, services) = tokio::try_join!(
                    published(a, "service_categories"),
                    published(a, "service_pages")
                )?;
                for cat in cats {
                    let slug_value = val(&cat, "slug");
                    if slug(slug_value) {
                        items += &fill(part, &cat, &cards(&services, slug_value), 0)
                    }
                }
            }
            "clientLogos" => {
                let rows = a
                    .rows("client_logos", &[("order", "sort_order.asc".into())])
                    .await?;
                for r in rows {
                    items += &fill(part, &r, "", 0)
                }
                items = items.repeat(2);
            }
            "googleReviews" => {
                for row in a
                    .rows("google_reviews", &[("order", "sort_order.asc".into())])
                    .await?
                {
                    items += &format!(
                        "<article class=\"card p-4\"><h3>{}</h3><p>{}</p><p>{}</p></article>",
                        esc(val(&row, "author")),
                        "★".repeat(row["rating"].as_u64().unwrap_or(5).min(5) as usize),
                        esc(val(&row, "text"))
                    )
                }
            }
            "servicesGrid" => items = cards(&published(a, "service_pages").await?, category),
            "caseStudiesPreview" => {
                items = cards(&published(a, "case_studies").await?, "case-studies")
            }
            "serviceLocations" => {
                for row in published(a, "cities").await? {
                    if slug(val(&row, "slug")) {
                        items += &format!(
                            "<a class=\"card p-4\" href=\"/corporate-event-management/{}\">{}</a>",
                            val(&row, "slug"),
                            esc(val(&row, "name"))
                        )
                    }
                }
            }
            _ => {
                for (i, item) in p["items"].as_array().into_iter().flatten().enumerate() {
                    let output = fill(part, item, "", i);
                    items += &if kind == "faq" && i != 0 {
                        output.replace(" open=\"\"", "")
                    } else {
                        output
                    };
                }
            }
        }
        if let Some(template) = HTML[kind].as_str() {
            html += &fill(template, &p, &items, 0)
        } else if !items.is_empty() {
            html += &format!(
                r#"<section class="container-page py-14"><h6>{}</h6><h2>{}</h2><div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">{items}</div></section>"#,
                esc(val(&p, "eyebrow")),
                esc(val(&p, "title"))
            )
        } else {
            html += &format!(
                "<section class=\"container-page py-14\">{}</section>",
                pages::content(b)
            )
        }
    }
    Ok(html)
}
#[test]
fn escape_values() {
    assert_eq!(
        fill("{{title}}", &json!({"title":"<x>{{items}}"}), "html", 0),
        "&lt;x&gt;{{items}}"
    );
}
