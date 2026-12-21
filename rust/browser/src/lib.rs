use serde_json::json;
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Document, DragEvent, Element, Event, HtmlInputElement};
fn doc() -> Document {
    web_sys::window().unwrap().document().unwrap()
}
fn one(s: &str) -> Option<Element> {
    doc().query_selector(s).ok().flatten()
}
fn on(target: &web_sys::EventTarget, kind: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    target
        .add_event_listener_with_callback(kind, cb.as_ref().unchecked_ref())
        .unwrap();
    cb.forget()
}
fn closest(e: &Event, s: &str) -> Option<Element> {
    e.target()?
        .dyn_into::<Element>()
        .ok()?
        .closest(s)
        .ok()
        .flatten()
}
fn attr(el: &Element, k: &str) -> String {
    el.get_attribute(k).unwrap_or_default()
}
fn toggle(el: &Element, hide: bool) {
    if hide {
        let _ = el.set_attribute("hidden", "");
    } else {
        let _ = el.remove_attribute("hidden");
    }
}
fn attribution() -> Result<(), JsValue> {
    let w = web_sys::window().unwrap();
    let l = w.location();
    if l.pathname()?.starts_with("/admin") {
        return Ok(());
    }
    let q = web_sys::UrlSearchParams::new_with_str(&l.search()?)?;
    let storage = w.session_storage().ok().flatten();
    let mut values = json!({"landingPage":l.pathname()?,"referrer":doc().referrer()});
    let mut fresh = false;
    for (key, field) in [
        ("utm_source", "utmSource"),
        ("utm_medium", "utmMedium"),
        ("utm_campaign", "utmCampaign"),
    ] {
        if let Some(s) = q.get(key) {
            values[field] = json!(s);
            fresh = true
        }
    }
    if let Some(s) = storage {
        if !fresh {
            if let Ok(Some(old)) = s.get_item("elephant_attribution") {
                values = serde_json::from_str(&old).unwrap_or(values)
            }
        }
        let _ = s.set_item("elephant_attribution", &values.to_string());
    }
    if let Some(form) = one("form[action='/api/lead']") {
        for k in [
            "landingPage",
            "referrer",
            "utmSource",
            "utmMedium",
            "utmCampaign",
        ] {
            let input = doc().create_element("input")?;
            input.set_attribute("type", "hidden")?;
            input.set_attribute("name", k)?;
            input.set_attribute(
                "value",
                &values[k]
                    .as_str()
                    .unwrap_or("")
                    .chars()
                    .take(if k.starts_with("utm") { 200 } else { 500 })
                    .collect::<String>(),
            )?;
            form.append_child(&input)?;
        }
    }
    Ok(())
}
fn track(kind: &str, src: &str) {
    let w = web_sys::window().unwrap();
    let k = JsValue::from_str("dataLayer");
    let list = js_sys::Reflect::get(&w, &k)
        .ok()
        .and_then(|v| v.dyn_into::<js_sys::Array>().ok())
        .unwrap_or_default();
    let _ = js_sys::Reflect::set(&w, &k, &list);
    if let Ok(v) = js_sys::JSON::parse(&json!({"event":kind,"source":src}).to_string()) {
        list.push(&v);
    }
}
fn drag(e: Event) {
    let Some(item) = closest(&e, "[data-block]") else {
        return;
    };
    let Some(d) = e.dyn_ref::<DragEvent>().and_then(|evt| evt.data_transfer()) else {
        return;
    };
    match e.type_().as_str() {
        "dragstart" => {
            let _ = d.set_data("text/plain", &attr(&item, "data-block"));
        }
        "dragover" => e.prevent_default(),
        "drop" => {
            e.prevent_default();
            let Some(form) = item.closest("form").ok().flatten() else {
                return;
            };
            let Ok(i) = d
                .get_data("text/plain")
                .unwrap_or_default()
                .parse::<usize>()
            else {
                return;
            };
            let Ok(j) = attr(&item, "data-block").parse::<usize>() else {
                return;
            };
            if i != j {
                if let Ok(Some(button)) = form.query_selector("button[value=save]") {
                    let _ = button.set_attribute("value", &format!("move:{i}:{j}"));
                    button.unchecked_into::<web_sys::HtmlElement>().click();
                }
            }
        }
        _ => {}
    }
}
async fn upload(input: HtmlInputElement) -> Result<(), JsValue> {
    let file = input.files().and_then(|v| v.item(0)).ok_or(JsValue::NULL)?;
    let body = web_sys::FormData::new()?;
    body.append_with_blob("file", &file)?;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&body);
    let w = web_sys::window().unwrap();
    let res =
        wasm_bindgen_futures::JsFuture::from(w.fetch_with_str_and_init("/admin/media", &init))
            .await?
            .dyn_into::<web_sys::Response>()?;
    if !res.ok() {
        return Err(JsValue::NULL);
    }
    let url = wasm_bindgen_futures::JsFuture::from(res.text()?)
        .await?
        .as_string()
        .ok_or(JsValue::NULL)?;
    let field = input
        .previous_element_sibling()
        .ok_or(JsValue::NULL)?
        .dyn_into::<HtmlInputElement>()?;
    field.set_value(&url);
    Ok(())
}
#[wasm_bindgen(start)]
pub fn start() {
    let _ = attribution();
    let d = doc();
    let _ = d
        .document_element()
        .unwrap()
        .set_attribute("data-wasm", "ready");
    on(&d, "click", |e| {
        if let Some(button) = closest(&e, "[data-toggle]") {
            let id = attr(&button, "data-toggle");
            if let Some(panel) = doc().get_element_by_id(&id) {
                let open = panel.has_attribute("hidden");
                if id.starts_with("sub-") {
                    if let Some(old) = one("[data-toggle^='sub-'][aria-expanded=true]") {
                        if let Some(p) = doc().get_element_by_id(&attr(&old, "data-toggle")) {
                            toggle(&p, true)
                        }
                        old.set_text_content(Some("+"));
                        let _ = old.set_attribute("aria-expanded", "false");
                    }
                    button.set_text_content(Some(if open { "−" } else { "+" }));
                }
                toggle(&panel, !open);
                let _ = button.set_attribute("aria-expanded", if open { "true" } else { "false" });
                if id == "mobile" {
                    if let Some(p) = one("[data-toggle=mobile] path") {
                        let _ = p.set_attribute(
                            "d",
                            if open {
                                "M6 6l12 12M6 18L18 6"
                            } else {
                                "M4 7h16M4 12h16M4 17h16"
                            },
                        );
                    }
                }
            }
        }
        if let Some(el) = closest(&e, "[data-cta]") {
            let k = attr(&el, "data-cta");
            track(
                if k == "quote" {
                    "quote_button_click".into()
                } else {
                    format!("{k}_click")
                }
                .as_str(),
                &attr(&el, "data-location"),
            )
        }
    });
    on(&d, "change", |e| {
        if let Some(el) = closest(&e, "input[data-media]") {
            wasm_bindgen_futures::spawn_local(async move {
                if upload(el.unchecked_into()).await.is_err() {
                    let _ = web_sys::window()
                        .unwrap()
                        .alert_with_message("Upload failed. Check file type, size and login.");
                }
            })
        }
    });
    for k in ["dragstart", "dragover", "drop"] {
        on(&d, k, drag)
    }
    on(&d, "scroll", |_| {
        if let (Some(footer), Some(bar)) = (one("#site-footer"), one(".fixed.inset-x-0.bottom-0")) {
            let height = web_sys::window()
                .unwrap()
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.);
            let _ = bar
                .unchecked_into::<web_sys::HtmlElement>()
                .style()
                .set_property(
                    "transform",
                    if footer.get_bounding_client_rect().top() < height * 0.9 {
                        "translateY(100%)"
                    } else {
                        "none"
                    },
                );
        }
    });
    if web_sys::window()
        .unwrap()
        .location()
        .pathname()
        .unwrap_or_default()
        == "/thank-you"
    {
        track("form_submit", "quote")
    }
}
