use reqwest::header::{HeaderMap, HeaderValue};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut headers = HeaderMap::new();
    headers.insert("X-RapidAPI-Key", HeaderValue::from_static("YOUR_RAPIDAPI_KEY"));
    headers.insert("X-RapidAPI-Host", HeaderValue::from_static("email-mailbox-verification-api-smtp-handshake.p.rapidapi.com"));

    let client = reqwest::Client::new();
    let res = client.get("https://email-mailbox-verification-api-smtp-handshake.p.rapidapi.com/verify?email=jane.doe%40gmail.com").headers(headers).send().await?;
    println!("{}", res.text().await?);
    Ok(())
}
