use serde::Deserialize;
use serde_json::Value;
use std::io::{BufRead, Write};

#[derive(Deserialize)]
pub struct JsonRpcRequest {
    #[allow(dead_code)]
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

pub fn read_message(reader: &mut impl BufRead) -> Option<JsonRpcRequest> {
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => return None,
            Ok(_) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(request) = serde_json::from_str::<JsonRpcRequest>(trimmed) {
                    return Some(request);
                }
                continue;
            }
            Err(_) => return None,
        }
    }
}

pub fn write_response(writer: &mut impl Write, id: Value, result: Value) {
    let response = serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    });
    let json = serde_json::to_string(&response).unwrap();
    let _ = writeln!(writer, "{}", json);
    let _ = writer.flush();
}

pub fn write_error(writer: &mut impl Write, id: Value, code: i32, message: &str) {
    let response = serde_json::json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    });
    let json = serde_json::to_string(&response).unwrap();
    let _ = writeln!(writer, "{}", json);
    let _ = writer.flush();
}
