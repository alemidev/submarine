use crate::{Client, Parameter, SubsonicError};

#[derive(Debug, Default)]
pub struct StreamOptions<T: Into<String>> {
    pub id: T,
    pub max_bit_rate: Option<i32>,             // 0 for no limit
    pub format: Option<T>,                     // file ending, raw for disable
    pub time_offset: Option<i64>,              // video only
    pub size: Option<T>,                       // video only in "widthxheight" format
    pub estimate_content_length: Option<bool>, // restrict length
    pub converted: Option<bool>,               // video only
}

impl Client {
    /// reference: http://www.subsonic.org/pages/api.jsp#stream
    pub fn stream_url(
        &self,
        opts: StreamOptions<impl Into<String>>,
    ) -> Result<url::Url, url::ParseError> {
        let mut paras = Parameter::new();
        self.auth.add_parameter(&mut paras);
        paras.push("id", opts.id);
        if let Some(bit_rate) = opts.max_bit_rate {
            paras.push("maxBitRate", bit_rate.to_string());
        }
        if let Some(format) = opts.format {
            paras.push("format", format);
        }
        if let Some(offset) = opts.time_offset {
            paras.push("timeOffset", offset.to_string());
        }
        if let Some(size) = opts.size {
            paras.push("size", size);
        }
        if let Some(content_length) = opts.estimate_content_length {
            paras.push("estimateContentLength", content_length.to_string());
        }
        if let Some(converted) = opts.converted {
            paras.push("converted", converted.to_string());
        }

        url::Url::parse_with_params(&format!("{}/rest/stream", self.server_url), paras.0)
    }

    /// reference: http://www.subsonic.org/pages/api.jsp#stream
    pub async fn stream(
        &self,
        opts: StreamOptions<impl Into<String>>,
        timeout: Option<std::time::Duration>,
    ) -> Result<Vec<u8>, SubsonicError> {
        match reqwest::ClientBuilder::new()
            .timeout(timeout.unwrap_or(std::time::Duration::from_secs(30)))
            .build()
            .expect("could not build reqwest client with timeout")
            .get(self.stream_url(opts)?)
            .send()
            .await
        {
            Err(e) => Err(SubsonicError::Connection(e)),
            Ok(result) => match result.error_for_status() {
                Ok(result) => {
                    let bytes = result.bytes().await?.to_vec();
                    Ok(bytes)
                }
                Err(e) => Err(SubsonicError::Connection(e)),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{auth::AuthBuilder, Client};

    #[tokio::test]
    async fn create_stream_url() {
        let auth = AuthBuilder::new("peter", "v0.16.1")
            ._salt("")
            .hashed("change_me_password");
        let client = Client::new("https://target.com", auth);
        let url = client
            .stream_url(super::StreamOptions {
                id: "testId",
                ..Default::default()
            })
            .unwrap();

        assert_eq!("https://target.com/rest/stream?u=peter&v=v0.16.1&c=submarine-lib&t=d4a5b2db9781fba37ec95f0312ade67a&s=&f=json&id=testId", &url.to_string());
    }
}
