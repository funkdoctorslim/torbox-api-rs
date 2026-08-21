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
                println!("Email Notifications: {:?}", settings.email_notifications);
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
            if let Some(general) = stats.general {
                println!("Total downloaded: {:?}", general.total_downloaded);
                println!("Total uploaded: {:?}", general.total_uploaded);
            }
        }
        Err(e) => println!("Stats fetch error: {e}"),
    }

    println!("\n--- 3. Fetching Subscriptions ---");
    match client.user().subscriptions().await {
        Ok(subs) => {
            println!("Found {} subscriptions", subs.len());
            for sub in subs {
                println!("Plan: {:?}, Status: {:?}", sub.plan_name, sub.status);
            }
        }
        Err(e) => println!("Subscriptions fetch error: {e}"),
    }

    Ok(())
}
