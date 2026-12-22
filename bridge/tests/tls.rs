//! The provider's certificate is checked against the system's CA
//! certificates. A binary of its own: the test sets the environment.

use std::io::{Read, Write};
use std::sync::Arc;

use faderz_bridge::auth;
use rcgen::{BasicConstraints, CertificateParams, CertifiedIssuer, IsCa, KeyPair};
use rustls::pki_types::PrivateKeyDer;

type Ca = CertifiedIssuer<'static, KeyPair>;

fn ca() -> Ca {
    let mut params = CertificateParams::default();
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    CertifiedIssuer::self_signed(params, KeyPair::generate().unwrap()).unwrap()
}

/// Serves a discovery document over HTTPS with a certificate `ca` signed;
/// its issuer URL.
#[allow(deprecated)] // ring's provider, as in bridge::tls
fn provider(ca: &Ca) -> String {
    let key = KeyPair::generate().unwrap();
    let cert = CertificateParams::new(vec!["127.0.0.1".into()])
        .unwrap()
        .signed_by(&key, ca)
        .unwrap();
    let ring = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(ring)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![cert.der().clone()],
            PrivateKeyDer::Pkcs8(key.serialize_der().into()),
        )
        .unwrap();
    let config = Arc::new(config);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let issuer = format!("https://{}", listener.local_addr().unwrap());
    let doc = format!(
        r#"{{"device_authorization_endpoint":"{issuer}/device","token_endpoint":"{issuer}/token"}}"#
    );
    std::thread::spawn(move || {
        for tcp in listener.incoming() {
            let session = rustls::ServerConnection::new(config.clone()).unwrap();
            let mut tls = rustls::StreamOwned::new(session, tcp.unwrap());
            let mut request = Vec::new();
            let mut byte = [0];
            // A client that does not trust the certificate ends the handshake.
            while !request.ends_with(b"\r\n\r\n") && matches!(tls.read(&mut byte), Ok(1)) {
                request.push(byte[0]);
            }
            write!(
                tls,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{doc}",
                doc.len()
            )
            .ok();
            tls.conn.send_close_notify();
            tls.flush().ok();
        }
    });
    issuer
}

/// Whether a client made while the system's CA certificates are `pem`
/// reads the provider's discovery document.
fn discovers(issuer: &str, pem: &str) -> bool {
    let path = std::env::temp_dir().join(format!("bridge-tls-{}.pem", std::process::id()));
    std::fs::write(&path, pem).unwrap();
    // SAFETY: the binary's only test, with no other thread reading the
    // environment: the provider's thread does not.
    unsafe {
        std::env::set_var("SSL_CERT_FILE", &path);
        std::env::set_var("NO_PROXY", "127.0.0.1");
    }
    let http = auth::client().expect("a client starts with any CA certificates");
    std::fs::remove_file(&path).unwrap();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(auth::discover(&http, issuer))
        .is_ok()
}

#[test]
fn the_provider_is_trusted_by_the_systems_ca_certificates_alone() {
    let private = ca();
    let issuer = provider(&private);
    assert!(discovers(&issuer, &private.pem()), "its own CA");
    assert!(!discovers(&issuer, &ca().pem()), "another CA");
    assert!(!discovers(&issuer, ""), "no CA");
    // The refusals were not a provider that stopped answering.
    assert!(discovers(&issuer, &private.pem()), "its own CA again");
}
