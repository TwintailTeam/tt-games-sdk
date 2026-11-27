mod activity;
mod ipc;

use serde_json::{Value, json};

use crate::{Error, Result};
pub use activity::*;
use ipc::Ipc;
pub use ipc::Opcode;

pub struct Client {
    client_id: String,
    ipc: Option<Ipc>,
    nonce: u64,
}

impl Client {
    pub fn new(client_id: impl Into<String>) -> Client { Client { client_id: client_id.into(), ipc: None, nonce: 0 } }

    pub fn connect_or_fallback(client_id: &str, fallback_id: &str) -> Result<Client> {
        let mut client = Client::new(client_id);
        match client.connect() {
            Err(Error::Rpc { .. }) if client_id != fallback_id => {
                let mut fallback = Client::new(fallback_id);
                fallback.connect()?;
                Ok(fallback)
            }
            other => other.map(|()| client),
        }
    }

    pub fn client_id(&self) -> &str { &self.client_id }

    pub fn is_connected(&self) -> bool { self.ipc.is_some() }

    pub fn connect(&mut self) -> Result<()> {
        let mut ipc = Ipc::connect()?;
        ipc.send(Opcode::Handshake, &json!({ "v": 1, "client_id": self.client_id }))?;
        let (op, ready) = ipc.recv()?;
        check(op, &ready)?;
        self.ipc = Some(ipc);
        Ok(())
    }

    pub fn reconnect(&mut self) -> Result<()> {
        self.close();
        self.connect()
    }

    pub fn set_activity(&mut self, activity: &Activity) -> Result<Value> {
        self.command("SET_ACTIVITY", json!({ "pid": std::process::id(), "activity": activity }))
    }

    pub fn clear_activity(&mut self) -> Result<Value> { self.command("SET_ACTIVITY", json!({ "pid": std::process::id(), "activity": null })) }

    pub fn command(&mut self, cmd: &str, args: Value) -> Result<Value> {
        self.nonce += 1;
        let nonce = format!("{}-{}", std::process::id(), self.nonce);
        let result = self.exchange(&nonce, json!({ "cmd": cmd, "args": args, "nonce": nonce }));
        if matches!(result, Err(Error::Io(_))) {
            self.ipc = None;
        }
        result
    }

    fn exchange(&mut self, nonce: &str, frame: Value) -> Result<Value> {
        let ipc = self.ipc.as_mut().ok_or(Error::DiscordNotRunning)?;
        ipc.send(Opcode::Frame, &frame)?;
        loop {
            let (op, msg) = ipc.recv()?;
            if op == Opcode::Ping {
                ipc.send(Opcode::Pong, &msg)?;
                continue;
            }
            check(op, &msg)?;
            if msg.get("nonce").and_then(Value::as_str) == Some(nonce) {
                return Ok(msg);
            }
        }
    }

    pub fn close(&mut self) {
        if let Some(mut ipc) = self.ipc.take() {
            let _ = ipc.send(Opcode::Close, &json!({}));
            ipc.shutdown();
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) { self.close(); }
}

fn check(op: Opcode, msg: &Value) -> Result<()> {
    let is_error = msg.get("evt").and_then(Value::as_str) == Some("ERROR");
    if op == Opcode::Close || is_error {
        let data = msg.get("data").unwrap_or(msg);
        return Err(Error::Rpc {
            code: data.get("code").and_then(Value::as_i64).unwrap_or(-1),
            message: data.get("message").and_then(Value::as_str).unwrap_or("connection closed").to_owned(),
        });
    }
    Ok(())
}
