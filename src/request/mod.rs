use serde::de::DeserializeOwned;
use serde_json::Value;

pub async fn send_raw_request(url: String) -> reqwest::Result<String> {
    let response = reqwest::get(url).await?;
    response.text().await
}

pub async fn send_json_request(url: String) -> reqwest::Result<Value> {
    send_serialized_request::<Value>(url).await
}

pub async fn send_serialized_request<A: DeserializeOwned>(url: String) -> reqwest::Result<A> {
    let response = reqwest::get(url).await?;
    response.json::<A>().await
}
