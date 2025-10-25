use std::io::{Read, Write};
use serde::{Deserialize, Serialize};
use crate::tunnel::tunnel_config::{TunnelConfig};

#[derive(Serialize, Deserialize, Debug)]
pub enum ActionResult {
    Success(String),
    NetworkError,
    InvalidConfig,
    Error(String),
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Stats {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum Action {
    Start(TunnelConfig),
    Stop,
    Quit,
}

#[derive(Serialize, Deserialize, Debug)]
pub enum Message {
    Config(TunnelConfig),
    StatsRequest,
    StatsResponse(Stats),
    Action(Action),
    ActionResult(ActionResult),
}

#[allow(dead_code)]
pub fn send_message<W: Write>(writer: &mut W, msg: &Message) -> Result<(), std::io::Error> {
    let data = bincode::serialize(msg)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    let len = data.len() as u32;
    writer.write_all(&len.to_le_bytes())?;
    writer.write_all(&data)?;
    Ok(())
}

#[allow(dead_code)]
pub fn recv_message<R: Read>(reader: &mut R) -> Result<Message, std::io::Error> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let len = u32::from_le_bytes(len_buf) as usize;

    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;

    let msg: Message = bincode::deserialize(&buf)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    Ok(msg)
}