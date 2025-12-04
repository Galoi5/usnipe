use reqwest::Client;
use std::fs::File;
use std::io::{BufRead, BufReader};

const BASE_URL: &str = "https://api.mojang.com/users/profiles/minecraft/";

pub fn load_usernames_from_csv(path: &str) -> Result<Vec<String>, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut usernames = Vec::new();
    for line in reader.lines() {
        usernames.push(line?);
    }
    Ok(usernames)
}

pub fn calc_interval_seconds(usernames: &[String]) -> u64 {
    usernames.len() as u64
}

pub async fn check_usernames(client: &Client, usernames: &[String]) {
    for username in usernames {
        let response = match client.get(format!("{}{}", BASE_URL, username)).send().await {
            Ok(resp) => resp,
            Err(e) => {
                println!("Error checking {}: {}", username, e);
                continue;
            }
        };
        // if response.status() == 200 {
        //     println!("{} is NOT available", username);
        // }
        if response.status() == 404 {
            println!("{} IS AVAILABLE", username);
            notify_available_username(username);
        }
    }
}

fn notify_available_username(username: &str) {
    println!("Notifying available username: {}", username);
}
