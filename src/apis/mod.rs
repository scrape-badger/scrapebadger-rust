use std::error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl <T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl <T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl <T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl <T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl <T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                },
                serde_json::Value::String(s) => params.push((format!("{}[{}]", prefix, key), s.clone())),
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

pub mod asos_api;
pub mod account_api;
pub mod airbnb_api;
pub mod ali_express_api;
pub mod allegro_api;
pub mod amazon_api;
pub mod apartments_api;
pub mod app_store_api;
pub mod auto_scout24_api;
pub mod baidu_api;
pub mod batch_api;
pub mod best_buy_api;
pub mod bing_api;
pub mod booking_api;
pub mod brave_api;
pub mod chat_gpt_api;
pub mod copilot_api;
pub mod depop_api;
pub mod duck_duck_go_api;
pub mod e_bay_api;
pub mod etsy_api;
pub mod facebook_api;
pub mod feedback_api;
pub mod gemini_api;
pub mod git_hub_api;
pub mod google_api;
pub mod google_play_api;
pub mod grok_api;
pub mod gumtree_api;
pub mod idealista_api;
pub mod immobiliare_api;
pub mod instagram_api;
pub mod leboncoin_api;
pub mod linked_in_api;
pub mod loop_net_api;
pub mod meta_ai_api;
pub mod naver_api;
pub mod perplexity_api;
pub mod quote_api;
pub mod realtor_api;
pub mod reddit_api;
pub mod redfin_api;
pub mod requests_api;
pub mod results_api;
pub mod rufus_api;
pub mod target_api;
pub mod tik_tok_api;
pub mod trustpilot_api;
pub mod twitter_api;
pub mod vinted_api;
pub mod wallapop_api;
pub mod walmart_api;
pub mod web_api;
pub mod yahoo_api;
pub mod yandex_api;
pub mod yelp_api;
pub mod you_tube_api;
pub mod zillow_api;

pub mod configuration;
