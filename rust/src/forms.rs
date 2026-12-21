use super::*;
fn field<'a>(f: &'a Fields, k: &str, min: usize, max: usize) -> Result<&'a str> {
    let v = f.get(k).map(|v| v.trim()).unwrap_or("");
    if !(min..=max).contains(&v.chars().count()) {
        return Err(BAD);
    }
    Ok(v)
}
fn person<'a>(f: &'a Fields, k: &str) -> Result<(&'a str, &'a str, &'a str)> {
    field(f, "website", 0, 0)?;
    let email = field(f, k, 5, 150)?;
    let (user, domain) = email.split_once('@').ok_or(BAD)?;
    if user.is_empty()
        || domain.contains('@')
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || email.contains(char::is_whitespace)
    {
        return Err(BAD);
    }
    let phone = field(f, "phone", 8, 16)?;
    let digits = phone.trim_start_matches('+');
    if digits.len() > 15
        || digits.bytes().filter(u8::is_ascii_digit).count() < 8
        || !digits
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b' ' || b == b'-')
    {
        return Err(BAD);
    }
    Ok((field(f, "fullName", 2, 100)?, email, phone))
}
async fn notify(a: &Server, payload: &V, lead: bool) -> bool {
    let mut ok = false;
    let hook = env("LEAD_WEBHOOK_URL");
    if lead && hook.starts_with("https://") {
        ok = a
            .client
            .post(hook)
            .json(payload)
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    }
    let token = env("RESEND_API_KEY");
    let to = env("LEAD_NOTIFY_EMAIL");
    let from = env("RESEND_FROM_EMAIL");
    if !token.is_empty() && !to.is_empty() && !from.is_empty() {
        let subject = if lead {
            "New quote request"
        } else {
            "New event registration"
        };
        ok|=a.client.post("https://api.resend.com/emails").bearer_auth(token).json(&json!({"from":from,"to":[to],"subject":subject,"text":serde_json::to_string_pretty(payload).unwrap()})).send().await.is_ok_and(|r|r.status().is_success());
    }
    ok
}
fn choice(list: &str, value: &str) -> bool {
    serde_json::from_str::<Vec<String>>(list)
        .unwrap()
        .iter()
        .any(|s| s == value)
}
pub async fn lead(State(a): State<App>, Form(f): Form<Fields>) -> Result<Redirect> {
    let (name, email, phone) = person(&f, "workEmail")?;
    let service = field(&f, "service", 1, 120)?;
    let budget = field(&f, "budget", 0, 100)?;
    if !choice(include_str!("../service.json"), service)
        || !choice(include_str!("../budget.json"), budget)
        || !matches!(field(&f, "consent", 1, 5)?, "on" | "true")
    {
        return Err(BAD);
    }
    let mut data = json!({"fullName":name,"workEmail":email,"phone":phone,"companyName":field(&f,"companyName",2,120)?,"consent":true,"service":service,"budget":budget});
    for (k, n) in [
        ("eventType", 150),
        ("preferredDate", 40),
        ("attendeeCount", 20),
        ("destinationOrCity", 120),
        ("requirements", 2000),
        ("utmSource", 200),
        ("utmMedium", 200),
        ("utmCampaign", 200),
        ("referrer", 500),
        ("landingPage", 500),
    ] {
        data[k] = json!(field(&f, k, 0, n)?)
    }
    if !notify(&a, &data, true).await {
        return Err(DOWN);
    }
    Ok(Redirect::to("/thank-you"))
}
pub async fn register(
    State(a): State<App>,
    Path(s): Path<String>,
    Form(f): Form<Fields>,
) -> Result<Html<String>> {
    if !slug(&s) {
        return Err(MISS);
    }
    let (name, email, phone) = person(&f, "email")?;
    let n = field(&f, "attendeeCount", 1, 2)?
        .parse::<u32>()
        .map_err(|_| BAD)?;
    if !(1..=50).contains(&n) {
        return Err(BAD);
    }
    let rows = a
        .rows(
            "events",
            &[
                ("slug", format!("eq.{s}")),
                ("published", "eq.true".into()),
                ("registration_open", "eq.true".into()),
            ],
        )
        .await?;
    let event = rows.first().ok_or(MISS)?;
    let amount = (event["price"].as_f64().ok_or(DOWN)? * 100.).round() * n as f64 / 100.;
    if amount < 0. || event["capacity"].as_u64().is_some_and(|c| c < n as u64) {
        return Err(BAD);
    }
    let status = if amount == 0. { "free" } else { "pending" };
    let data = json!({"event_id":event["id"],"full_name":name,"email":email,"phone":phone,"attendee_count":n,"company_name":field(&f,"companyName",0,120)?,"notes":field(&f,"notes",0,1000)?,"amount":amount,"currency":event["currency"],"payment_status":status});
    a.write("event_registrations", None, Some(data.clone()))
        .await?;
    #[cfg(not(test))]
    notify(&a, &data, false).await;
    Ok(pages::shell(
        "Registration received",
        &format!(
            "<h1>Registration received</h1><p>{}</p>",
            if amount > 0. {
                "Payment is pending. No payment has been taken."
            } else {
                "Your free registration was recorded."
            }
        ),
    ))
}
#[test]
fn validate_contact() {
    let mut f = Fields::from([
        ("fullName".into(), "Test Person".into()),
        ("email".into(), "test@example.org".into()),
        ("phone".into(), "+911234567890".into()),
    ]);
    assert!(person(&f, "email").is_ok());
    f.insert("website".into(), "spam".into());
    assert!(person(&f, "email").is_err());
}
