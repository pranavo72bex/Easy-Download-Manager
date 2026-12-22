// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The HTTP client every request is made with: TLS, timeouts and which redirects it follows.

use crate::USER_AGENT;

/// How every client this engine builds is configured.
///
/// One builder rather than two: the proxied client is the one that actually
/// runs downloads once a proxy is set, so anything added here and not there
/// would apply to everybody except the people who configured a proxy.
pub fn builder() -> reqwest::ClientBuilder {
    builder_with(READ_TIMEOUT, false)
}

/// `builder` given EDM's TLS: rustls with ring and the public roots, the
/// set-up the stream protocols use ([`tls_config`]). Every
/// client is built through this: reqwest is built without a TLS provider of
/// its own, so one without it could not reach an `https://` address. So every
/// client goes out from the one network downloads are held to, where they are
/// (`only_through`).
pub fn with_tls(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    let builder = crate::only_through::bind(builder);
    match tls_config() {
        Ok(config) => builder.tls_backend_preconfigured((*config).clone()),
        Err(_) => builder,
    }
}

/// How long a connection may send nothing before it is given up on, unless
/// a setting says otherwise. Long enough for a server assembling a file;
/// short enough that a pause is honoured within it.
pub const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// The least read timeout a setting may give: one second.
const READ_TIMEOUT_LEAST: std::time::Duration = std::time::Duration::from_secs(1);

/// How long a server is given to take a connection.
const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

/// How long an idle connection is kept for the next request to the same server.
const POOL_IDLE_FOR: std::time::Duration = std::time::Duration::from_secs(10);

/// What a refused downgrade says.
pub const INSECURE_REDIRECT: &str =
    "the secure address sent EDM on to an insecure (http) one, where the file could be swapped on the way, so EDM stopped";

/// What a refused inward redirect says.
pub const INWARD_REDIRECT: &str = "the address sent EDM on to one inside this computer or its own network, which a public site has no business reaching, so EDM stopped";

/// [`builder`], with the read timeout a setting: a server that takes a
/// minute to start sending a large archive is not a dead connection to the
/// person who knows it does that.
///
/// `system_proxy` has the client use the computer's proxy settings — the
/// environment's variables and, on macOS, the network settings. Off, the
/// client goes out directly whatever the environment says: a proxy EDM uses
/// is one chosen in its Options, and reading the system's settings costs
/// over a second on some Macs, which every client built paid until it was
/// made the choice of the one kind that wants it.
pub fn builder_with(
    read_timeout: std::time::Duration,
    system_proxy: bool,
) -> reqwest::ClientBuilder {
    let builder = with_tls(reqwest::Client::builder());
    let builder = if system_proxy {
        builder
    } else {
        builder.no_proxy()
    };
    builder
        // Redirects are EDM's to follow (`redirects`): reqwest wrote the
        // address each hop came from into `Referer`, for another host too.
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        // HTTP/1.1, on purpose, and this is the whole point of the program.
        //
        // Splitting a file into several ranges only beats a per-connection
        // throttle if the ranges travel on separate connections. Over HTTP/2
        // they do not: several requests to one host multiplex onto a single
        // TCP connection, sharing one congestion window and one throttle, so
        // eight ranges over h2 download at the speed of one. Modern CDNs
        // negotiate h2 by default (jsdelivr, Fastly, Cloudflare all do), so
        // without this pin the multi-connection feature quietly does nothing
        // on exactly the servers people download from most. Pinning h1 makes
        // each range a real connection again — and it helps the segmented
        // HLS and mirror paths for the same reason. A file server that spoke
        // only h2 would be refused, but for downloading files that server
        // does not exist; h2-only is API and gRPC territory.
        .http1_only()
        /* Bounded waits, or a pause is not.
         *
         * Every route honours pause and cancel between chunks, so a server
         * that accepts the connection, sends its headers and then sends
         * nothing holds the task forever with the flag never read: the row
         * says Paused because the queue said so, and a resume starts a second
         * writer on the same part files while the first still holds them. A
         * read that stalls this long is a dead connection, and the retry
         * policy already knows what to do with one of those. */
        .connect_timeout(CONNECT_TIMEOUT)
        // A name looked up once a minute, not once a connection (`dns`).
        .dns_resolver(crate::dns::resolver())
        // An idle connection, its buffers grown by a download, kept ten seconds
        // for the next request to the same server rather than reqwest's ninety
        //: long enough for the next file of a batch, short
        // enough that EDM at rest holds none of them.
        .pool_idle_timeout(POOL_IDLE_FOR)
        .read_timeout(read_timeout.max(READ_TIMEOUT_LEAST))
        .user_agent(USER_AGENT)
}

/// A client that speaks HTTP/2 from its first byte, for a server that refuses HTTP/1.1: every other
/// server keeps HTTP/1.1, whose ranges are connections of their own
/// ([`builder_with`]'s pin). Over it a download's ranges share one connection, which is all
/// such a server offers.
// As `client`: only a build without a TLS backend fails here.
#[allow(clippy::expect_used)]
pub fn http2_client() -> reqwest::Client {
    builder()
        .http2_prior_knowledge()
        .build()
        .expect("a client with no TLS backend cannot be built")
}

/// Whether `why` is a server refusing HTTP/1.1: it answered 505, answered an HTTP/1.1 request
/// with HTTP/2's own preface or a GOAWAY, would agree only on HTTP/2 in the TLS handshake, or
/// reset the connection outright — Windows surfaces an HTTP/2-only server's refusal of the
/// HTTP/1.1 request as a reset ("forcibly closed"), where others give a readable protocol error;
/// other systems word a reset "connection reset". A reset is only a refusal before any answer:
/// a reset while a body is being read is a download cut short, so the caller asks again over
/// HTTP/2 only when no response had begun ([`crate::error::Error::after_a_response_began`]) — a
/// mid-body reset is resumed the same way and never fails in HTTP/2's words. The words alone,
/// not the address in them: a 404 from `http://127.0.0.1:50587/…` would read as a 505 and be
/// asked again over HTTP/2, which that server does not speak (human QA on macOS).
pub fn refuses_http1(why: &str) -> bool {
    let why: String = why
        .split_whitespace()
        .filter(|word| !word.contains("://"))
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    [
        "answered 505",
        "http version not supported",
        "invalid http version",
        "noapplicationprotocol",
        "no application protocol",
        // An HTTP/2 server's own preface, read as an HTTP/1.1 answer.
        "unexpectedmessage",
        "unexpected message",
        "parse(version)",
        "goaway",
    ]
    .iter()
    .any(|said| why.contains(said))
        || is_reset(&why)
}

/// Whether `why` is a connection reset (Windows' "forcibly closed", others' "connection
/// reset"). Before any answer it may be an HTTP/2-only server's refusal or only a dropped line,
/// so an HTTP/2 retry that gets no answer either reports this first failure, not HTTP/2's.
pub fn is_reset(why: &str) -> bool {
    let why = why.to_ascii_lowercase();
    why.contains("forcibly closed") || why.contains("connection reset")
}

/// A client configured the way a download manager wants one: the program's one shared client
/// where [`share_one_client`] has made it, so the one-off requests (a playlist's page, a
/// video's reading, a checksum file) share its connections, DNS answers and TLS sessions
/// rather than each building its own; else a new one.
///
/// The shared one is made again where the network downloads are held to has changed since
/// (`only_through::generation`): bound to an address the adapter no longer
/// has, it could reach nothing.
pub fn client() -> reqwest::Client {
    let now = crate::only_through::generation();
    let mut shared = crate::lock(&SHARED);
    let Some(made) = shared.as_mut() else {
        return fresh_client();
    };
    if made.0 != now {
        *made = (now, fresh_client());
    }
    made.1.clone()
}

/// The shared client [`client`] hands out, once made, and the generation of the network
/// it was made bound to.
static SHARED: std::sync::Mutex<Option<(u64, reqwest::Client)>> = std::sync::Mutex::new(None);

/// Makes the one client [`client`] hands out from now on, for a program with one runtime: EDM
/// itself at its start. Not for tests, each with a runtime of its own: a pooled connection
/// lives on the runtime that opened it, and is dead to the next.
pub fn share_one_client() {
    let mut shared = crate::lock(&SHARED);
    if shared.is_none() {
        *shared = Some((crate::only_through::generation(), fresh_client()));
    }
}

// The one `expect` EDM ships: rustls is compiled in, so the only way this
// fails is a build without a TLS backend, which is a build bug.
#[allow(clippy::expect_used)]
fn fresh_client() -> reqwest::Client {
    builder()
        .build()
        .expect("a client with no TLS backend cannot be built")
}

/// reqwest's own defaults (every redirect followed, no timeouts, the
/// computer's proxy) with EDM's TLS, for the tests that talk to a server of
/// their own. `reqwest::Client::new()` cannot stand in for it: reqwest is
/// built without a TLS provider of its own, and a client built
/// with none panics unless a process-wide default was installed first.
// As `client`: only a build without a TLS backend fails here.
#[allow(clippy::expect_used)]
pub fn reqwest_defaults() -> reqwest::Client {
    with_tls(reqwest::Client::builder())
        .build()
        .expect("a client with no TLS backend cannot be built")
}

#[cfg(test)]
mod refusal_tests {
    use super::refuses_http1;

    #[test]
    fn a_505_is_a_refusal_and_an_address_with_505_in_it_is_not() {
        assert!(refuses_http1(
            "the server answered 505 HTTP Version Not Supported for http://e.com/a"
        ));
        assert!(!refuses_http1(
            "the server answered 404 Not Found for http://127.0.0.1:50587/files/missing.bin"
        ));
        assert!(!refuses_http1(
            "the server answered 404 Not Found for https://e.com/goaway/505.bin"
        ));
        assert!(refuses_http1("connection error: GOAWAY received"));
    }

    #[test]
    fn a_reset_reads_as_a_refusal_before_any_answer() {
        // Windows' word for an HTTP/2-only server resetting the HTTP/1.1 request.
        assert!(refuses_http1(
            "error sending request: client error (SendRequest): connection error: \
             An existing connection was forcibly closed by the remote host. (os error 10054)"
        ));
        // Others' word for the same reset.
        assert!(refuses_http1(
            "error sending request: connection reset by peer"
        ));
    }
}

#[cfg(test)]
mod redirect_tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_rustls::rustls;

    /// A secure server that sends every request on to `to`.
    pub(super) async fn sending_on(to: String) -> (u16, Vec<u8>) {
        let made = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
        let cert = made.cert.der().to_vec();
        let key =
            rustls::pki_types::PrivateKeyDer::try_from(made.signing_key.serialize_der()).unwrap();
        let config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![made.cert.der().clone()], key)
        .unwrap();
        let acceptor = tokio_rustls::TlsAcceptor::from(std::sync::Arc::new(config));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let (acceptor, to) = (acceptor.clone(), to.clone());
                tokio::spawn(async move {
                    let Ok(mut tls) = acceptor.accept(tcp).await else {
                        return;
                    };
                    let mut asked = [0u8; 2048];
                    let _ = tls.read(&mut asked).await;
                    let answer = format!(
                        "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                    let _ = tls.write_all(answer.as_bytes()).await;
                    let _ = tls.shutdown().await;
                });
            }
        });
        (port, cert)
    }

    #[tokio::test]
    async fn a_secure_address_is_not_followed_to_a_plain_one() {
        let plain = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let plain_port = plain.local_addr().unwrap().port();
        let (port, cert) = sending_on(format!("http://127.0.0.1:{plain_port}/f.bin")).await;
        // EDM's own set-up, but trusting this server's certificate alone.
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(rustls::pki_types::CertificateDer::from(cert))
            .unwrap();
        let trusting = rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
        let client = super::builder()
            .tls_backend_preconfigured(trusting)
            .build()
            .unwrap();
        let refused = crate::redirects::send(client.get(format!("https://localhost:{port}/f.bin")))
            .await
            .unwrap_err();
        let said = format!("{refused:?}");
        assert!(said.contains("insecure (http)"), "{said}");
        // The plain server was never asked.
        let asked =
            tokio::time::timeout(std::time::Duration::from_millis(200), plain.accept()).await;
        assert!(asked.is_err(), "the plain address was fetched");
    }

    /// Every client EDM builds has its TLS (reqwest is built without a
    /// provider of its own): a secure server answers it, and one whose
    /// certificate the public roots do not vouch for is refused.
    #[tokio::test]
    async fn a_client_edm_builds_speaks_tls_with_the_public_roots_alone() {
        let (port, _) = sending_on("http://127.0.0.1:9/x".into()).await;
        let client = super::builder().build().unwrap();
        let said = format!(
            "{:?}",
            client
                .get(format!("https://localhost:{port}/f.bin"))
                .send()
                .await
                .unwrap_err()
        );
        assert!(said.contains("UnknownIssuer"), "{said}");
    }
}

#[cfg(test)]
mod trust_tests {
    use tokio_rustls::rustls::pki_types::CertificateDer;

    /// The roots are the public ones EDM is built with, and only those: nothing of the system's
    /// store, whatever this computer holds.
    #[test]
    fn the_roots_are_the_public_ones_alone() {
        assert_eq!(
            super::root_store(Vec::new()).len(),
            webpki_roots::TLS_SERVER_ROOTS.len()
        );
    }

    /// Every HTTP client in EDM's crates is built through `with_tls` (the roots above): one made
    /// with reqwest's own `Client::new()` or `Client::builder()` would check certificates with
    /// the system's store, which reqwest 0.13 builds in (`rustls-platform-verifier`).
    #[test]
    fn every_client_in_dms_crates_takes_dms_roots() {
        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        sources(&crates, &mut files);
        let mut own = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            for (n, line) in text.lines().enumerate() {
                let made = ["Client::new()", "Client::builder()", "ClientBuilder::new()"]
                    .iter()
                    .any(|m| line.contains(m));
                // Through EDM's TLS, or words about a client (a comment, this test's own list).
                let through = line.contains("with_tls(")
                    || line.trim_start().starts_with("//")
                    || line.contains("\"Client::");
                if made && !through {
                    own.push(format!("{}:{}", file.display(), n + 1));
                }
            }
        }
        assert!(
            own.is_empty(),
            "a client not built through with_tls: {own:?}"
        );
    }

    /// EDM's TLS made with a certificate trusted beside the public roots (the benchmark's,
    /// `EDM_BENCH_CA`): the server that shows it is answered, where the public roots alone
    /// refuse it (`a_client_edm_builds_speaks_tls_with_the_public_roots_alone`).
    #[tokio::test]
    async fn a_certificate_trusted_beside_the_public_roots_is_answered() {
        let (port, cert) = super::redirect_tests::sending_on("http://127.0.0.1:9/x".into()).await;
        let config = super::make_tls_config(vec![CertificateDer::from(cert)]).unwrap();
        let client = super::builder()
            .tls_backend_preconfigured((*config).clone())
            .build()
            .unwrap();
        let answer = client
            .get(format!("https://localhost:{port}/f.bin"))
            .send()
            .await
            .unwrap();
        // EDM follows no redirect itself here: the server's own answer, over TLS.
        assert_eq!(answer.status(), 302);
    }
}

/// TLS as a stream server is checked: the public roots, beside them any certificate
/// [`trust_also`](crate::trust::trust_also) was given before (the benchmark's, `EDM_BENCH_CA`),
/// no client certificate. Shared with edm-core's FTPS client and
/// every HTTP client ([`with_tls`]). Made once: the roots were read into a store again for every
/// client built, a one-off request's included.
pub fn tls_config() -> Result<std::sync::Arc<tokio_rustls::rustls::ClientConfig>, crate::Error> {
    static MADE: std::sync::OnceLock<
        Result<std::sync::Arc<tokio_rustls::rustls::ClientConfig>, String>,
    > = std::sync::OnceLock::new();
    MADE.get_or_init(|| make_tls_config(crate::trust::sealed_roots()).map_err(|e| e.to_string()))
        .clone()
        .map_err(crate::Error::Internal)
}

/// [`tls_config`] made, trusting `also` beside the public roots.
fn make_tls_config(
    also: Vec<tokio_rustls::rustls::pki_types::CertificateDer<'static>>,
) -> Result<std::sync::Arc<tokio_rustls::rustls::ClientConfig>, crate::Error> {
    let roots = root_store(also);
    // The provider named rather than taken from the process's default:
    // ring is the only one compiled in, but whether a default
    // is installed depends on whether a torrent session has started yet.
    let config = tokio_rustls::rustls::ClientConfig::builder_with_provider(std::sync::Arc::new(
        tokio_rustls::rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|e| crate::Error::Internal(format!("TLS: {e}")))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Ok(std::sync::Arc::new(config))
}

/// The roots EDM's TLS trusts: the public ones EDM is built with (`webpki-roots`) and `also`,
/// never the system's store: a root a person, a company's profile or another app
/// added to the computer or the phone vouches for no server to EDM (`docs/android.md`, "Which
/// certificates EDM trusts").
fn root_store(
    also: Vec<tokio_rustls::rustls::pki_types::CertificateDer<'static>>,
) -> tokio_rustls::rustls::RootCertStore {
    let mut roots = tokio_rustls::rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // Each was checked as a root when it was given (`trust::certificates`): none is left out.
    roots.add_parsable_certificates(also);
    roots
}

/// The `Retry-After` a refusal carried, if it carried a usable one.
pub fn retry_after(headers: &reqwest::header::HeaderMap) -> Option<std::time::Duration> {
    let value = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(std::time::Duration::from_secs(seconds));
    }
    /* The HTTP-date form, measured against the response's own `Date` rather
     * than this machine's clock: both are the server's, so a local clock
     * that is wrong cannot turn "in two minutes" into "a day ago" or "next
     * week". Without a `Date` there is nothing safe to measure from, and the
     * hint is left alone. */
    let at = crate::clock::rfc2822(value)?;
    let now = headers.get(reqwest::header::DATE)?.to_str().ok()?;
    let now = crate::clock::rfc2822(now.trim())?;
    let wait = at.seconds_since(now).max(0);
    Some(std::time::Duration::from_secs(wait as u64))
}
