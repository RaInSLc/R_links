use super::*;
use tokio::sync::OwnedSemaphorePermit;

pub(crate) async fn send_request(
    context: &SearchContext<'_>,
    request: RequestBuilder,
) -> Result<LimitedResponse, String> {
    let request = request.build().map_err(|error| error.to_string())?;
    let host = request.url().host_str().ok_or("请求主机无效")?;
    let permit = Some(
        context
            .budget
            .acquire_host(host, context.cancelled, context.deadline)
            .await?,
    );
    let response = await_or_stop(
        context.client.execute(request),
        context.cancelled,
        context.budget,
        context.deadline,
    )
    .await?
    .map_err(|error| {
        context.record_failure(if error.is_timeout() {
            FailureKind::Timeout
        } else {
            FailureKind::Network
        });
        error.to_string()
    })?;
    Ok(LimitedResponse {
        response,
        _permit: permit,
    })
}

/// 许可与响应一起存活，直到响应体读取完成或调用方丢弃响应。
pub(crate) struct LimitedResponse {
    pub(super) response: reqwest::Response,
    pub(super) _permit: Option<OwnedSemaphorePermit>,
}

impl std::ops::Deref for LimitedResponse {
    type Target = reqwest::Response;
    fn deref(&self) -> &Self::Target {
        &self.response
    }
}

impl std::ops::DerefMut for LimitedResponse {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn dropping_response_releases_permit_without_reading_body() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            let _bytes_read = stream.read(&mut request).unwrap();
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n")
                .unwrap();
        });
        let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(1));
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let response = reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("http://{address}"))
            .send()
            .await
            .unwrap();
        let response = LimitedResponse {
            response,
            _permit: Some(permit),
        };
        assert_eq!(semaphore.available_permits(), 0);
        drop(response);
        assert_eq!(semaphore.available_permits(), 1);
        server.join().unwrap();
    }
}
