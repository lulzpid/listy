use std::time::Duration;
use wreq::Client;
use wreq_util::Emulation;

pub fn client() -> Client {
    client_with_timeout(Duration::from_secs(30))
}

pub fn client_with_timeout(timeout: Duration) -> Client {
    Client::builder()
        .emulation(Emulation::Chrome149)
        .timeout(timeout)
        .connect_timeout(Duration::from_secs(15))
        .build()
        .expect("build wreq client")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::time::Instant;

    #[tokio::test]
    async fn request_times_out_against_hung_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            if let Ok((mut sock, _)) = listener.accept() {
                let mut buf = [0u8; 64];
                let _ = sock.read(&mut buf);
                std::thread::sleep(Duration::from_secs(10));
            }
        });

        let c = client_with_timeout(Duration::from_millis(300));
        let start = Instant::now();
        let res = c.get(format!("http://{addr}/")).send().await;
        assert!(res.is_err(), "hung server should time out");
        assert!(start.elapsed() < Duration::from_secs(3), "should fail fast, not hang");
    }
}
