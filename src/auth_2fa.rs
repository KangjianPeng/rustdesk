#[cfg(test)]
use hbb_common::password_security::encrypt_vec_or_original;
use hbb_common::{
    anyhow::anyhow, bail, config::Config, password_security::decrypt_vec_or_original, tls::TlsType,
    ResultType,
};
use serde_derive::{Deserialize, Serialize};
use std::{fmt, time::Duration};
use totp_rs::{Algorithm, TOTP};

const ISSUER: &str = "RustDesk";
const TAG_LOGIN: &str = "Connection";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TOTPInfo {
    pub name: String,
    pub secret: Vec<u8>,
    pub digits: usize,
    pub created_at: i64,
}

impl TOTPInfo {
    fn new_totp(&self) -> ResultType<TOTP> {
        let totp = TOTP::new(
            Algorithm::SHA1,
            self.digits,
            1,
            30,
            self.secret.clone(),
            Some(format!("{} {}", ISSUER, TAG_LOGIN)),
            self.name.clone(),
        )?;
        Ok(totp)
    }

    #[cfg(test)]
    pub fn into_string(&self) -> ResultType<String> {
        let secret = encrypt_vec_or_original(self.secret.as_slice(), "00", 1024);
        let totp_info = TOTPInfo {
            secret,
            ..self.clone()
        };
        let s = serde_json::to_string(&totp_info)?;
        Ok(s)
    }

    pub fn from_str(data: &str) -> ResultType<TOTP> {
        let mut totp_info = serde_json::from_str::<TOTPInfo>(data)?;
        let (secret, success, _) = decrypt_vec_or_original(&totp_info.secret, "00");
        if success {
            totp_info.secret = secret;
            return Ok(totp_info.new_totp()?);
        } else {
            bail!("decrypt_vec_or_original 2fa secret failed")
        }
    }
}

pub fn get_2fa(raw: Option<String>) -> Option<TOTP> {
    TOTPInfo::from_str(&raw.unwrap_or(Config::get_option("2fa")))
        .map(|x| Some(x))
        .unwrap_or_default()
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct TelegramBot {
    #[serde(skip)]
    pub token_str: String,
    pub token: Vec<u8>,
    pub chat_id: String,
}

impl fmt::Debug for TelegramBot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TelegramBot")
            .field("token_str", &"[redacted]")
            .field("token", &"[redacted]")
            .field("chat_id", &self.chat_id)
            .finish()
    }
}

impl TelegramBot {
    pub fn get() -> ResultType<Option<TelegramBot>> {
        let data = Config::get_option("bot");
        if data.is_empty() {
            return Ok(None);
        }
        let mut bot = serde_json::from_str::<TelegramBot>(&data)?;
        let (token, success, _) = decrypt_vec_or_original(&bot.token, "00");
        if success {
            bot.token_str = String::from_utf8(token)?;
            return Ok(Some(bot));
        }
        bail!("decrypt_vec_or_original telegram bot token failed")
    }
}

// The URL carries the bot token: never fall back to accepting an invalid certificate, and drop
// the URL from errors so the token stays out of the log.
async fn post_telegram(url: String, body: String) -> ResultType<String> {
    let resp = crate::hbbs_http::create_http_client_async(TlsType::Rustls, false)
        .post(url)
        .header("Content-Type", "application/json")
        .body(body)
        .timeout(Duration::from_secs(12))
        .send()
        .await
        .map_err(|e| anyhow!("{:?}", e.without_url()))?;
    resp.text()
        .await
        .map_err(|e| anyhow!("{:?}", e.without_url()))
}

// https://gist.github.com/dideler/85de4d64f66c1966788c1b2304b9caf1
pub async fn send_2fa_code_to_telegram(text: &str, bot: TelegramBot) -> ResultType<()> {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", bot.token_str);
    let params = serde_json::json!({"chat_id": bot.chat_id, "text": text});
    post_telegram(url, params.to_string()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{post_telegram, TelegramBot};
    use hbb_common::tokio::{self, net::TcpListener};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    #[test]
    fn telegram_bot_debug_redacts_both_token_fields() {
        let bot = TelegramBot {
            token_str: "test-telegram-token".to_owned(),
            token: vec![17, 29, 43],
            chat_id: "test-chat".to_owned(),
        };
        let debug = format!("{bot:?}");

        assert!(!debug.contains(&bot.token_str));
        assert!(!debug.contains(&format!("{:?}", bot.token)));
        assert!(debug.contains(&bot.chat_id));
    }

    #[tokio::test]
    async fn telegram_request_has_no_tls_fallback_and_hides_the_token() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let attempts = Arc::new(AtomicUsize::new(0));
        let counter = attempts.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                counter.fetch_add(1, Ordering::SeqCst);
                drop(stream);
            }
        });
        let token = "123456:test-telegram-token";
        let url = format!("https://127.0.0.1:{port}/bot{token}/sendMessage");

        let err = post_telegram(url, String::new()).await.unwrap_err();

        assert!(!err.to_string().contains(token), "{err}");
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }
}
