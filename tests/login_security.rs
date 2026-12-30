use app::models::{Branch, User};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn login_page_minimizes_branch_payload_and_sets_security_headers() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let res = app.get("/login").await;
    res.assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header("permissions-policy", "camera=(self), microphone=(), geolocation=()")
        .assert_header(
            "content-security-policy-report-only",
            "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval' https://static.cloudflareinsights.com; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net data:; img-src 'self' data: blob: https:; connect-src 'self' https://cloudflareinsights.com ws: wss:; frame-ancestors 'self'",
        )
        .assert_inertia()
        .component("auth/Login")
        .missing("branches.0.address")
        .missing("branches.0.phone")
        .missing("branches.0.email")
        .missing("branches.0.company_id");

    // L-07: GET /logout redirects cleanly to /login instead of 405 Method Not Allowed.
    app.get("/logout").await.assert_redirect_to("/login");

    // Health check endpoint must stay minimal without leaking env/DB credentials.
    let up = app.get("/up").await;
    up.assert_ok()
        .assert_dont_see("POSTGRES")
        .assert_dont_see("APP_KEY")
        .assert_dont_see("DATABASE_URL");

    Ok(())
}

#[laravel::test]
async fn login_validates_in_indonesian_and_enforces_branch_authorization() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    // L-02: empty login fields return Indonesian validation messages.
    app.post("/login")
        .json(json!({ "identifier": "", "password": "" }))
        .await
        .assert_invalid(&["identifier", "password"])
        .assert_see("Email atau username wajib diisi.")
        .assert_see("Password wajib diisi.");

    let (other_branch_id, multi_branch_user) = app
        .scope(async || -> laravel::Result<_> {
            let b1 = Branch::query().filter(Branch::code.eq("01")).first().await?.unwrap();
            let b2 = laravel::model::create!(Branch {
                company_id: b1.company_id,
                code: "L02".to_string(),
                name: "Cabang Dua".to_string(),
                office_type: "branch".to_string(),
                timezone: "Asia/Jakarta".to_string(),
                is_active: true,
            })
            .await?;

            let user = User::query()
                .filter(User::username.eq("kasir.cerme"))
                .first()
                .await?
                .unwrap();

            // Grant kasir.cerme a second branch so branch selection is required when omitted.
            let now = laravel::now();
            db::query!(
                "INSERT INTO user_branches (id, user_id, branch_id, is_default, created_at)
                 VALUES (gen_random_uuid(), {user.id}, {b2.id}, FALSE, {now})"
            )
            .update()
            .await?;

            // Create a third branch kasir.cerme does NOT have access to.
            let b3 = laravel::model::create!(Branch {
                company_id: b1.company_id,
                code: "L03".to_string(),
                name: "Cabang Tiga".to_string(),
                office_type: "branch".to_string(),
                timezone: "Asia/Jakarta".to_string(),
                is_active: true,
            })
            .await?;

            Ok((b3.id, user))
        })
        .await?;

    // L-13: unauthorized branch_id is rejected.
    app.post("/login")
        .json(json!({
            "identifier": multi_branch_user.username,
            "password": "password",
            "branch_id": other_branch_id,
        }))
        .await
        .assert_invalid(&["branch_id"]);

    // L-13: multi-branch user omitting branch_id must choose a branch.
    app.post("/login")
        .json(json!({
            "identifier": multi_branch_user.username,
            "password": "password",
        }))
        .await
        .assert_invalid(&["branch_id"]);

    Ok(())
}

#[laravel::test]
async fn login_rejects_long_xss_sqli_and_emoji_identifiers_safely() -> laravel::Result<()> {
    let app = app::testing::create();
    app.seed(app::seeders::database).await;

    let long_id = "a".repeat(500);
    for payload in [
        long_id.as_str(),
        "<script>alert(1)</script>",
        "' OR '1'='1",
        "dokter_👩‍⚕️🏥",
    ] {
        let res = app
            .post("/login")
            .json(json!({
                "identifier": payload,
                "password": "wrong-password-1234",
            }))
            .await;
        assert!(
            matches!(res.status().as_u16(), 422 | 429),
            "Unexpected status {} for payload {payload}",
            res.status()
        );
    }

    Ok(())
}
