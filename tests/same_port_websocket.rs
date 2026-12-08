use std::net::TcpStream;
use std::time::Duration;

use w_gui::{Context, ContextOptions};

#[test]
fn websocket_on_http_port_receives_snapshot() {
    let context = Context::with_options(ContextOptions {
        start_port: 19280,
        ..Default::default()
    });
    let stream = TcpStream::connect(("127.0.0.1", context.http_port())).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let url = format!("ws://127.0.0.1:{}/ws", context.http_port());
    let (mut ws, response) = tungstenite::client(url, stream).unwrap();
    assert_eq!(response.status(), 101);

    let message = ws.read().unwrap();
    let text = message.to_text().unwrap();
    assert!(text.contains("\"snapshot\""), "first message is not a snapshot: {text}");
}

#[test]
fn plain_get_on_ws_path_is_not_upgraded() {
    use std::io::{Read, Write};

    let context = Context::with_options(ContextOptions {
        start_port: 19380,
        ..Default::default()
    });
    let mut stream = TcpStream::connect(("127.0.0.1", context.http_port())).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    stream.write_all(b"GET /ws HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 404"), "{response}");
}
