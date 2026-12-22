use octocrab::models::search::SearchResultTextMatch;
use serde::Deserialize;

fn print_text_matches(label: &str, matches: Option<&[SearchResultTextMatch]>) {
    println!("=== {label} ===");
    for m in matches.into_iter().flatten() {
        println!(
            "  property={:?} fragment={:?}",
            m.property.as_deref().unwrap_or(""),
            m.fragment.as_deref().unwrap_or("")
        );
        for hit in m.matches.iter().flatten() {
            println!("    match={:?} indices={:?}", hit.text, hit.indices);
        }
    }
}

#[derive(Debug, Deserialize)]
struct CustomCodeMatch {
    name: String,
    path: String,
    text_matches: Option<Vec<SearchResultTextMatch>>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut builder = octocrab::Octocrab::builder();
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        builder = builder.personal_token(token);
    }
    let octocrab = builder.build()?;

    // 1. Repositories
    let repos = octocrab
        .search()
        .repositories("octocrab language:rust")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for repo in &repos.items {
        print_text_matches(&repo.name, repo.text_matches.as_deref());
    }

    // 2. Code
    let code = octocrab
        .search()
        .code("QueryHandler repo:XAMPPRocky/octocrab")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for item in &code.items {
        print_text_matches(&item.path, item.text_matches.as_deref());
    }

    // 3. Issues and pull requests
    let issues = octocrab
        .search()
        .issues_and_pull_requests("text_match repo:XAMPPRocky/octocrab")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for issue in &issues.items {
        print_text_matches(&issue.title, issue.text_matches.as_deref());
    }

    // 4. Commits
    let commits = octocrab
        .search()
        .commits("search repo:XAMPPRocky/octocrab")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for commit in &commits.items {
        print_text_matches(&commit.sha, commit.text_matches.as_deref());
    }

    // 5. Users
    let users = octocrab
        .search()
        .users("XAMPPRocky")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for user in &users.items {
        print_text_matches(&user.login, user.text_matches.as_deref());
    }

    // 6. Labels (260152030 = XAMPPRocky/octocrab)
    let labels = octocrab
        .search()
        .labels(260152030u64, "bug")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for label in &labels.items {
        print_text_matches(&label.name, label.text_matches.as_deref());
    }

    // 7. Topics
    let topics = octocrab
        .search()
        .topics("rust")
        .per_page(1)
        .text_match(true)
        .send()
        .await?;
    for topic in &topics.items {
        print_text_matches(&topic.name, topic.text_matches.as_deref());
    }

    // 8. Custom result type via `with_result_type`
    let custom = octocrab
        .search()
        .code("QueryHandler repo:XAMPPRocky/octocrab")
        .per_page(1)
        .text_match(true)
        .with_result_type::<CustomCodeMatch>()
        .send()
        .await?;
    for item in &custom.items {
        print_text_matches(
            &format!("{} ({})", item.name, item.path),
            item.text_matches.as_deref(),
        );
    }

    Ok(())
}
