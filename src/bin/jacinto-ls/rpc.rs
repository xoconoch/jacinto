//! Content-Length framed JSON-RPC transport over stdio or TCP.

use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::net::TcpStream;

use anyhow::{Context, Result, bail};
use serde_json::Value;

pub struct Transport {
    reader: Box<dyn BufRead>,
    writer: Box<dyn Write>,
}

impl Transport {
    pub fn stdio() -> Self {
        Self {
            reader: Box::new(BufReader::new(std::io::stdin())),
            writer: Box::new(BufWriter::new(std::io::stdout())),
        }
    }

    pub fn tcp(stream: TcpStream) -> Result<Self> {
        let writer_stream = stream.try_clone().context("clone TCP stream")?;
        Ok(Self {
            reader: Box::new(BufReader::new(stream)),
            writer: Box::new(BufWriter::new(writer_stream)),
        })
    }

    pub fn read_message(&mut self) -> Result<Option<Value>> {
        let mut content_length = None;
        let mut line = String::new();
        loop {
            line.clear();
            let read = self.reader.read_line(&mut line)?;
            if read == 0 {
                return Ok(None);
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                break;
            }
            if let Some((name, value)) = trimmed.split_once(':')
                && name.eq_ignore_ascii_case("Content-Length")
            {
                content_length = Some(value.trim().parse::<usize>()?);
            }
        }
        let Some(length) = content_length else {
            bail!("missing Content-Length header");
        };
        let mut body = vec![0u8; length];
        self.reader.read_exact(&mut body)?;
        Ok(Some(serde_json::from_slice(&body)?))
    }

    pub fn write_message(&mut self, message: &Value) -> Result<()> {
        let body = serde_json::to_vec(message)?;
        write!(self.writer, "Content-Length: {}\r\n\r\n", body.len())?;
        self.writer.write_all(&body)?;
        self.writer.flush()?;
        Ok(())
    }
}
