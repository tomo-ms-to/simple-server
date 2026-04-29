use std::io::{prelude::*, BufReader, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    // 8080番ポートで待ち受け開始
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("サーバー起動中: http://127.0.0.1:8080");

    for stream in listener.incoming() {
        let stream = stream.unwrap();
        handle_connection(stream);
    }
}

fn handle_connection(mut stream: TcpStream) {
    let buf_reader = BufReader::new(&mut stream);
    
    // ブラウザが送ってきたリクエスト（バイト列）を一行ずつ読み出す
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty()) 
        .collect();

    println!("--- リクエストを受信！ ---");
    for line in &http_request {
        println!("{}", line);
    }
    println!("------------------------\n");

    // HTTPレスポンスの内容を作成
    // --- ここから返事を作る ---
    let response_body = "接続成功";
    let response = format!(
        "HTTP/1.1 200 OK\r\n\
        Content-Type: text/plain; charset=utf-8\r\n\
        Content-Length: {}\r\n\
        \r\n\
        {}",
        response_body.len(),
        response_body
    );

    // 相手に書き込む
    stream.write_all(response.as_bytes()).unwrap();
}