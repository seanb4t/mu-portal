//! The TLS transport: a TCP connection with a TLS handshake. With no pin, the roots of the
//! system decide the certificate. With a pin, the certificate must have that fingerprint.

use std::fmt;
use std::io;
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::future::BoxFuture;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme};
use sha2::{Digest as _, Sha256};
use tokio_rustls::TlsConnector;
use x509_parser::prelude::{FromDer as _, GeneralName, X509Certificate};

use crate::id::WorldId;
use crate::transport::{ByteStream, Transport, open_tcp};

/// The SHA-256 fingerprint of a whole certificate. Its text is the form of
/// `openssl x509 -fingerprint -sha256`: upper-case hex pairs joined by `:`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    /// The fingerprint of the certificate `der`, in its DER form.
    #[must_use]
    pub fn of(der: &[u8]) -> Self {
        Self(Sha256::digest(der).into())
    }

    /// The fingerprint whose hash is `bytes`.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, byte) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(":")?;
            }
            write!(f, "{byte:02X}")?;
        }
        Ok(())
    }
}

/// Text that is not 32 hex pairs joined by `:`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("is not a SHA-256 fingerprint: 32 hex pairs joined by `:`")]
pub struct FingerprintError;

impl FromStr for Fingerprint {
    type Err = FingerprintError;

    /// Reads 32 hex pairs joined by `:`, in either case.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut bytes = [0; 32];
        let mut pairs = text.split(':');
        for byte in &mut bytes {
            let pair = pairs.next().ok_or(FingerprintError)?;
            // `from_str_radix` also takes a sign, which a pair must not have.
            if pair.len() != 2 || !pair.bytes().all(|digit| digit.is_ascii_hexdigit()) {
                return Err(FingerprintError);
            }
            *byte = u8::from_str_radix(pair, 16).map_err(|_| FingerprintError)?;
        }
        if pairs.next().is_some() {
            return Err(FingerprintError);
        }
        Ok(Self(bytes))
    }
}

/// A certificate that the server refused. A connect that fails with it does not start a
/// reconnect wait, because only the user can change the answer. The text names the `host:port`
/// and the cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertificateRefused(pub String);

impl fmt::Display for CertificateRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CertificateRefused {}

/// The crypto provider of each TLS connection to a game.
#[must_use]
pub fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// A verifier of the roots, or the text of why it did not load.
pub type Roots = Result<Arc<dyn ServerCertVerifier>, String>;

/// The verifier of the roots of the system, with [`provider`].
///
/// # Errors
///
/// A text when the platform gives no verifier. On Linux this happens when the system has no
/// root certificate. A TLS world then fails each connect with the text, and the other worlds
/// connect.
pub fn platform_verifier() -> Roots {
    rustls_platform_verifier::Verifier::new(provider())
        .map(|verifier| Arc::new(verifier) as Arc<dyn ServerCertVerifier>)
        .map_err(|error| format!("the roots of the system did not load: {error}"))
}

/// The `host:port` of the game at `host` and `port`, for the text of an error. An IPv6 address
/// goes in brackets, so that the port stays apart from the address.
#[must_use]
pub fn host_port(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// The TLS connection to the game at `host` and `port`.
#[derive(Clone)]
pub struct TlsTransport {
    host: String,
    port: u16,
    base: Roots,
    pin: Option<Fingerprint>,
}

impl fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsTransport")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("pin", &self.pin)
            .finish_non_exhaustive()
    }
}

impl TlsTransport {
    /// A transport to `host` and `port`. `base` decides the trust of the roots when the world
    /// has no `pin`.
    #[must_use]
    pub fn new(host: impl Into<String>, port: u16, base: Roots, pin: Option<Fingerprint>) -> Self {
        Self {
            host: host.into(),
            port,
            base,
            pin,
        }
    }
}

impl Transport for TlsTransport {
    fn connect(&self, _world: &WorldId) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        let transport = self.clone();
        Box::pin(async move { transport.open().await })
    }
}

impl TlsTransport {
    async fn open(self) -> io::Result<Box<dyn ByteStream>> {
        let key = host_port(&self.host, self.port);
        let base = self
            .base
            .clone()
            .map_err(|error| io::Error::other(format!("{key}: {error}")))?;
        let server_name = ServerName::try_from(self.host.clone()).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidInput, format!("{key}: {error}"))
        })?;
        let provider = provider();
        let verifier = Arc::new(PinningVerifier::new(
            base,
            Target {
                host: self.host.clone(),
                key: key.clone(),
            },
            self.pin,
            provider.signature_verification_algorithms,
        ));
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::clone(&verifier) as Arc<dyn ServerCertVerifier>)
            .with_no_client_auth();
        let tcp = open_tcp(&self.host, self.port).await?;
        match TlsConnector::from(Arc::new(config))
            .connect(server_name, tcp)
            .await
        {
            Ok(stream) => Ok(Box::new(stream)),
            Err(error) => Err(match verifier.refusal() {
                Some(refused) => io::Error::other(refused),
                None => io::Error::new(error.kind(), format!("{key}: {error}")),
            }),
        }
    }
}

/// The game that a handshake reaches.
#[derive(Debug)]
pub struct Target {
    /// The `host` of the world, as its configuration names it.
    pub host: String,
    /// The `host:port` of the game, for the text of a refusal.
    pub key: String,
}

/// The verifier of one handshake: the roots, or the pin of the world. Each handshake has its
/// own, which keeps the reason of a refusal for the transport.
#[derive(Debug)]
pub struct PinningVerifier {
    base: Arc<dyn ServerCertVerifier>,
    target: Target,
    pin: Option<Fingerprint>,
    algorithms: WebPkiSupportedAlgorithms,
    refusal: Mutex<Option<CertificateRefused>>,
}

impl PinningVerifier {
    /// A verifier that asks `base` first. With a `pin`, it accepts only the certificate with that
    /// fingerprint. `algorithms` check each handshake signature.
    #[must_use]
    pub fn new(
        base: Arc<dyn ServerCertVerifier>,
        target: Target,
        pin: Option<Fingerprint>,
        algorithms: WebPkiSupportedAlgorithms,
    ) -> Self {
        Self {
            base,
            target,
            pin,
            algorithms,
            refusal: Mutex::new(None),
        }
    }

    /// The reason of a refused certificate, after a handshake.
    pub fn refusal(&self) -> Option<CertificateRefused> {
        self.refusal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn refuse<T>(&self, cause: impl fmt::Display) -> Result<T, rustls::Error> {
        let refused = CertificateRefused(format!("{}: {cause}", self.target.key));
        let error = rustls::Error::General(refused.0.clone());
        *self.refusal.lock().unwrap_or_else(PoisonError::into_inner) = Some(refused);
        Err(error)
    }

    /// Accepts `end_entity` when the world has no pin, or when its fingerprint is the pin. A pin
    /// stands for one certificate, so it refuses also a certificate that the roots trust.
    fn pinned(&self, end_entity: &CertificateDer<'_>) -> Result<ServerCertVerified, rustls::Error> {
        let Some(pin) = self.pin else {
            return Ok(ServerCertVerified::assertion());
        };
        let fingerprint = Fingerprint::of(end_entity);
        if fingerprint == pin {
            Ok(ServerCertVerified::assertion())
        } else {
            self.refuse(format_args!(
                "the certificate is not the pinned one: the pin is SHA-256 {pin}, and the game \
                 showed SHA-256 {fingerprint}"
            ))
        }
    }

    /// `result`, with a refusal recorded when the game did not sign with the key of its
    /// certificate. A pin never stands in for this signature.
    fn signature_checked(
        &self,
        result: Result<HandshakeSignatureValid, rustls::Error>,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        match result {
            Ok(valid) => Ok(valid),
            Err(error) => self.refuse(format_args!(
                "the game did not sign with the key of its certificate: {error}"
            )),
        }
    }

    /// The answer of the base for a certificate with a date error or an error of the platform,
    /// asked again at a time inside its dates. `webpki` checks the dates before the revocation,
    /// so a revoked certificate that also expired first shows only its dates. macOS gives an
    /// expired certificate as an error of the platform.
    fn inside_the_dates(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
    ) -> Result<(), rustls::Error> {
        let Ok((_, certificate)) = X509Certificate::from_der(end_entity) else {
            return Err(rustls::Error::InvalidCertificate(
                CertificateError::BadEncoding,
            ));
        };
        let validity = certificate.validity();
        let start = validity.not_before.timestamp();
        let end = validity.not_after.timestamp();
        let middle = start + (end - start) / 2;
        let middle = u64::try_from(middle).unwrap_or(0);
        let now = UnixTime::since_unix_epoch(Duration::from_secs(middle));
        self.base
            .verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
            .map(|_| ())
    }

    /// The fallback of a certificate that the roots rejected only for a fallback cause. The
    /// roots never checked its name, so the fallback checks it first. With no pin, the refusal
    /// shows the line that pins the certificate.
    fn fallback(
        &self,
        end_entity: &CertificateDer<'_>,
        server_name: &ServerName<'_>,
        error: &rustls::Error,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {
            return self.refuse(cause);
        }
        if self.pin.is_some() {
            return self.pinned(end_entity);
        }
        let fingerprint = Fingerprint::of(end_entity);
        self.refuse(format_args!(
            "the roots of the system do not trust the certificate: {error}. Its SHA-256 \
             fingerprint is {fingerprint}. To trust only this certificate, add the line \
             `pin = \"{fingerprint}\"` to the table `tls` of the world"
        ))
    }
}

/// Whether the roots rejected a certificate only for a cause that a pin can stand in for: an
/// unknown issuer, a certificate that signs itself, or the dates. `webpki` refuses a certificate
/// that signs itself and says that it is an authority with `CaUsedAsEndEntity`. Each other error
/// of `webpki` that rustls does not name, such as a broken name constraint, refuses the
/// certificate. The platform verifier gives each other error of the system only as text in
/// `Other`. On macOS that text carries an unknown root and an expired certificate, so it falls
/// back. It also carries a wrong key purpose, on Linux and on macOS, which then falls back too.
fn is_fallback_cause(error: &rustls::Error) -> bool {
    match error {
        rustls::Error::InvalidCertificate(
            CertificateError::UnknownIssuer
            | CertificateError::Expired
            | CertificateError::ExpiredContext { .. }
            | CertificateError::NotValidYet
            | CertificateError::NotValidYetContext { .. },
        ) => true,
        rustls::Error::InvalidCertificate(CertificateError::Other(other)) => {
            match other.0.downcast_ref::<webpki::Error>() {
                Some(webpki::Error::CaUsedAsEndEntity) | None => true,
                Some(_) => false,
            }
        }
        _ => false,
    }
}

/// Whether the error is an error of the platform that rustls does not name. It can hide an
/// expired certificate, as on macOS.
fn is_platform_error(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(CertificateError::Other(other))
            if other.0.downcast_ref::<webpki::Error>().is_none()
    )
}

fn is_date_error(error: &rustls::Error) -> bool {
    matches!(
        error,
        rustls::Error::InvalidCertificate(
            CertificateError::Expired
                | CertificateError::ExpiredContext { .. }
                | CertificateError::NotValidYet
                | CertificateError::NotValidYetContext { .. }
        )
    )
}

/// The cause of a refusal by the roots, in words.
fn cause(error: &rustls::Error) -> String {
    match error {
        rustls::Error::InvalidCertificate(CertificateError::Revoked) => {
            "the certificate is revoked".to_owned()
        }
        rustls::Error::InvalidCertificate(
            CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. },
        ) => "the certificate is not for this host".to_owned(),
        rustls::Error::InvalidCertificate(CertificateError::BadSignature) => {
            "the signature of the certificate is bad".to_owned()
        }
        other => format!("the certificate is refused: {other}"),
    }
}

impl ServerCertVerifier for PinningVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let Err(mut error) = self.base.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        ) else {
            return self.pinned(end_entity);
        };
        if is_date_error(&error) || is_platform_error(&error) {
            match self.inside_the_dates(end_entity, intermediates, server_name, ocsp_response) {
                // Only the dates are wrong.
                Ok(()) => return self.fallback(end_entity, server_name, &error),
                Err(inside) if is_date_error(&inside) => {}
                Err(inside) => error = inside,
            }
        }
        if is_fallback_cause(&error) {
            self.fallback(end_entity, server_name, &error)
        } else {
            self.refuse(cause(&error))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let result = rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algorithms);
        self.signature_checked(result)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let result = rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algorithms);
        self.signature_checked(result)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// Checks that `end_entity` is for `host`, the host of the world, which `server_name` holds
/// as a DNS name or an IP address. A certificate that falls back did not pass the roots, so the
/// roots never checked its name. A subject alternative name of the kind of the host decides.
/// With none of that kind, a common name must equal the host, with no regard to ASCII case.
///
/// # Errors
///
/// The cause of a refusal, which names the names of the certificate.
pub fn check_name(
    end_entity: &CertificateDer<'_>,
    server_name: &ServerName<'_>,
    host: &str,
) -> Result<(), String> {
    let Ok((_, certificate)) = X509Certificate::from_der(end_entity) else {
        return Err("the certificate does not parse".to_owned());
    };
    let alternative: Vec<&GeneralName<'_>> = match certificate.subject_alternative_name() {
        Ok(Some(extension)) => extension.value.general_names.iter().collect(),
        Ok(None) => Vec::new(),
        Err(_) => return Err("the names of the certificate do not parse".to_owned()),
    };
    let ip_host = matches!(server_name, ServerName::IpAddress(_));
    let has_kind = alternative.iter().any(|name| {
        matches!(
            (ip_host, name),
            (false, GeneralName::DNSName(_)) | (true, GeneralName::IPAddress(_))
        )
    });
    let common: Vec<String> = certificate
        .subject()
        .iter_common_name()
        .filter_map(|name| name.as_str().ok().map(str::to_owned))
        .collect();
    let valid = if has_kind {
        webpki::EndEntityCert::try_from(end_entity)
            .is_ok_and(|cert| cert.verify_is_valid_for_subject_name(server_name).is_ok())
    } else {
        common.iter().any(|name| name.eq_ignore_ascii_case(host))
    };
    if valid {
        return Ok(());
    }
    // The refusal names each name of the certificate, so that the user sees what it is for.
    let mut names: Vec<String> = alternative
        .iter()
        .filter_map(|name| match name {
            GeneralName::DNSName(dns) => Some((*dns).to_owned()),
            GeneralName::IPAddress(bytes) => ip_text(bytes),
            _ => None,
        })
        .collect();
    for name in common {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let names = if names.is_empty() {
        "no name".to_owned()
    } else {
        names.join(", ")
    };
    Err(format!("the certificate is for {names}, not for {host}"))
}

/// The text of an IP address in a subject alternative name.
fn ip_text(bytes: &[u8]) -> Option<String> {
    match bytes.len() {
        4 => <[u8; 4]>::try_from(bytes)
            .ok()
            .map(|octets| std::net::Ipv4Addr::from(octets).to_string()),
        16 => <[u8; 16]>::try_from(bytes)
            .ok()
            .map(|octets| std::net::Ipv6Addr::from(octets).to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn fingerprint_form() {
        let fixtures = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/tls");
        let der = std::fs::read(format!("{fixtures}/game.der")).unwrap();
        let openssl = std::fs::read_to_string(format!("{fixtures}/game.fingerprint")).unwrap();
        let (_, expected) = openssl.trim_end().split_once('=').unwrap();
        assert_eq!(Fingerprint::of(&der).to_string(), expected);
    }

    #[test]
    fn fingerprint_reads_either_case() {
        let fingerprint = Fingerprint::from_bytes([0xAB; 32]);
        let lower = fingerprint.to_string().to_ascii_lowercase();
        assert_eq!(lower.parse(), Ok(fingerprint));
    }

    #[test]
    fn fingerprint_refuses_other_text() {
        let pairs = |n: usize| vec!["AB"; n].join(":");
        for text in [
            String::new(),
            pairs(31),
            pairs(33),
            pairs(32).replace(':', "-"),
            pairs(32).replacen("AB", "ABC", 1),
            pairs(32).replacen("AB", "ZZ", 1),
            pairs(32).replacen("AB", "+A", 1),
        ] {
            assert!(text.parse::<Fingerprint>().is_err(), "{text:?}");
        }
    }

    #[test]
    fn host_port_keeps_an_ipv6_address_apart() {
        assert_eq!(
            [host_port("game.example.org", 4201), host_port("::1", 4201)],
            ["game.example.org:4201", "[::1]:4201"]
        );
    }

    proptest! {
        #[test]
        fn fingerprint_text_parses_back(bytes in any::<[u8; 32]>()) {
            let fingerprint = Fingerprint::from_bytes(bytes);
            prop_assert_eq!(fingerprint.to_string().parse::<Fingerprint>(), Ok(fingerprint));
        }
    }
}
