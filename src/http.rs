use wreq::Client;
use wreq_util::Emulation;

pub fn client() -> Client {
    Client::builder()
        .emulation(Emulation::Chrome149)
        .build()
        .expect("build wreq client")
}
