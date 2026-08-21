use std::env;
use torbox_api_rs::TorBoxClient;
use torbox_api_rs::models::user::UserStatsOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("TORBOX_API_KEY").unwrap_or_else(|_| "dummy_api_key".to_string());
    let client = TorBoxClient::new(api_key)?;

    println!("--- 1. Fetching User Profile ---");
    match client.user().me(true).await {
        Ok(profile) => {
            println!("User ID: {:?}", profile.id);
            println!("Email: {:?}", profile.email);
            println!("Plan: {:?}", profile.plan);
            println!("Customer: {:?}", profile.customer);
            if let Some(settings) = profile.settings {
                println!("Auto-delete: {:?}", settings.auto_delete);
            }
        }
        Err(e) => println!("Profile fetch error: {e}"),
    }

    println!("\n--- 2. Fetching Usage Stats ---");
    match client
        .user()
        .stats(UserStatsOptions::new().general(true).bandwidth(true))
        .await
    {
        Ok(stats) => {
            println!("Total downloaded: {:?}", stats.total_bytes_downloaded);
            println!(
                "Total downloaded month: {:?}",
                stats.total_bytes_downloaded_month
            );
        }
        Err(e) => println!("Stats fetch error: {e}"),
    }

    println!("\n--- 3. Fetching Subscriptions ---");
    match client.user().subscriptions().await {
        Ok(subs) => {
            println!("Found {} subscriptions", subs.len());
            for sub in subs {
                println!("Plan: {:?}, Active: {:?}", sub.plan, sub.active);
            }
        }
        Err(e) => println!("Subscriptions fetch error: {e}"),
    }

    Ok(())
}
