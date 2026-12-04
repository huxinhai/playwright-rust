use playwright_rs::{PLAYWRIGHT_VERSION, Playwright, server::driver::get_driver_executable};

#[tokio::test]
async fn bundled_patchright_drives_chromium() -> Result<(), Box<dyn std::error::Error>> {
    let (_, cli) = get_driver_executable()?;
    let manifest = serde_json::from_slice::<serde_json::Value>(&std::fs::read(
        cli.with_file_name("package.json"),
    )?)?;
    assert_eq!(manifest["name"], "patchright-core");
    assert_eq!(manifest["version"], PLAYWRIGHT_VERSION);

    let playwright = Playwright::launch().await?;
    let browser = playwright.chromium().launch().await?;
    let page = browser.new_page().await?;
    page.goto(
        "data:text/html,<title>Fixture</title><button onclick=\"this.textContent='Done'\">Run</button>",
        None,
    )
    .await?;
    assert_eq!(page.title().await?, "Fixture");
    let button = page.locator("button");
    button.click(None).await?;
    assert_eq!(button.text_content().await?.as_deref(), Some("Done"));
    browser.close().await?;
    Ok(())
}
