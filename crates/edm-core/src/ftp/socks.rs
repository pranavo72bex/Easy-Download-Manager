// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The SOCKS handshakes FTP goes through (RFC 1928 and 1929 for version 5,
//! the "SOCKS 4" and "4a" notes for version 4): a few bytes each way on a
//! socket already open to the proxy, after which the stream is the server's
//! own (gaps row P4: EDM's own, in place of a package). The words of a
//! refusal are those a proxy's answer has always been shown in.

use std::net::Ipv4Addr;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

fn io(e: std::io::Error) -> String {
    e.to_string()
}

/// How the target is named to the proxy: an address, or a name the proxy
/// looks up itself.
enum Named<'a> {
    V4(Ipv4Addr),
    V6(std::net::Ipv6Addr),
    Domain(&'a str),
}

fn named(host: &str) -> Named<'_> {
    match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => Named::V4(ip),
        Ok(std::net::IpAddr::V6(ip)) => Named::V6(ip),
        Err(_) => Named::Domain(host),
    }
}

/// SOCKS 5: no sign-in when `login` is `None`, user and password when given.
pub(super) async fn socks5<S>(
    socket: &mut S,
    host: &str,
    port: u16,
    login: Option<(&str, &str)>,
) -> Result<(), String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let greeting: &[u8] = if login.is_some() {
        &[5, 2, 0, 2]
    } else {
        &[5, 1, 0]
    };
    socket.write_all(greeting).await.map_err(io)?;
    let mut chosen = [0u8; 2];
    socket.read_exact(&mut chosen).await.map_err(io)?;
    if chosen[0] != 5 {
        return Err("Invalid response version".into());
    }
    match chosen[1] {
        0 => {}
        2 => {
            let Some((user, password)) = login else {
                return Err("Authorization required".into());
            };
            let (user, password) = (user.as_bytes(), password.as_bytes());
            if user.is_empty() || user.len() > 255 || password.len() > 255 {
                return Err("Invalid auth values: user and password must be 1 to 255 bytes".into());
            }
            let mut ask = vec![1, user.len() as u8];
            ask.extend_from_slice(user);
            ask.push(password.len() as u8);
            ask.extend_from_slice(password);
            socket.write_all(&ask).await.map_err(io)?;
            let mut said = [0u8; 2];
            socket.read_exact(&mut said).await.map_err(io)?;
            if said[0] != 1 {
                return Err("Invalid response version".into());
            }
            if said[1] != 0 {
                return Err(format!("Password auth failure, code: {}", said[1]));
            }
        }
        0xff => return Err("No acceptable auth methods".into()),
        _ => return Err("Unknown auth method".into()),
    }

    let mut ask = vec![5, 1, 0];
    match named(host) {
        Named::V4(ip) => {
            ask.push(1);
            ask.extend_from_slice(&ip.octets());
        }
        Named::V6(ip) => {
            ask.push(4);
            ask.extend_from_slice(&ip.octets());
        }
        Named::Domain(name) => {
            let Ok(len) = u8::try_from(name.len()) else {
                return Err("Target address is invalid: domain too long".into());
            };
            ask.push(3);
            ask.push(len);
            ask.extend_from_slice(name.as_bytes());
        }
    }
    ask.extend_from_slice(&port.to_be_bytes());
    socket.write_all(&ask).await.map_err(io)?;

    let mut head = [0u8; 4];
    socket.read_exact(&mut head).await.map_err(io)?;
    if head[0] != 5 {
        return Err("Invalid response version".into());
    }
    if head[2] != 0 {
        return Err("Invalid reserved byte".into());
    }
    match head[1] {
        0 => {}
        1 => return Err("General SOCKS server failure".into()),
        2 => return Err("Connection not allowed by ruleset".into()),
        3 => return Err("Network unreachable".into()),
        4 => return Err("Host unreachable".into()),
        5 => return Err("Connection refused".into()),
        6 => return Err("TTL expired".into()),
        7 => return Err("Command not supported".into()),
        8 => return Err("Address type not supported".into()),
        _ => return Err("Unknown auth method".into()),
    }
    // The address the proxy bound for us: read, so none of it is left in the
    // stream, and not used.
    let rest = match head[3] {
        1 => 4 + 2,
        4 => 16 + 2,
        3 => {
            let mut len = [0u8; 1];
            socket.read_exact(&mut len).await.map_err(io)?;
            usize::from(len[0]) + 2
        }
        _ => return Err("Unknown address type".into()),
    };
    let mut bound = vec![0u8; rest];
    socket.read_exact(&mut bound).await.map_err(io)?;
    Ok(())
}

/// SOCKS 4, or 4a for a name: the user id is sent as it is (empty when none).
pub(super) async fn socks4<S>(
    socket: &mut S,
    host: &str,
    port: u16,
    user: &str,
) -> Result<(), String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut ask = vec![4, 1];
    ask.extend_from_slice(&port.to_be_bytes());
    match named(host) {
        Named::V4(ip) => {
            ask.extend_from_slice(&ip.octets());
            ask.extend_from_slice(user.as_bytes());
            ask.push(0);
        }
        Named::V6(_) => return Err("Address type not supported".into()),
        Named::Domain(name) => {
            ask.extend_from_slice(&[0, 0, 0, 1]);
            ask.extend_from_slice(user.as_bytes());
            ask.push(0);
            ask.extend_from_slice(name.as_bytes());
            ask.push(0);
        }
    }
    socket.write_all(&ask).await.map_err(io)?;
    let mut said = [0u8; 8];
    socket.read_exact(&mut said).await.map_err(io)?;
    if said[0] != 0 {
        return Err("Invalid response version".into());
    }
    match said[1] {
        0x5A => Ok(()),
        0x5B => Err("General SOCKS server failure".into()),
        0x5C => Err(
            "Request rejected because SOCKS server cannot connect to identd on the client".into(),
        ),
        0x5D => Err(
            "Request rejected because the client program and identd report different user-ids"
                .into(),
        ),
        _ => Err("Unknown error".into()),
    }
}

#[cfg(test)]
mod tests;
