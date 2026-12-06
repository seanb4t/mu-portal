//! The TLS transport: a TCP connection with a TLS handshake, whose certificate the roots of the
//! system accept or a pin on first use keeps.

use std::fmt;
use std::io;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::future::BoxFuture;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, SignatureScheme};
use tokio_rustls::TlsConnector;
use x509_parser::prelude::{FromDer as _, GeneralName, X509Certificate};

use crate::id::WorldId;
use crate::pins::{CertificatePins, Fingerprint, Pin, PinsError, host_port};
use crate::transport::{Connected, Transport, open_tcp};

/// A certificate that the server refused, or whose pin it could not read or keep. A connect that
/// fails with it does not start a reconnect wait. The text names the `host:port` and the cause.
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

/// The TLS connection to the game at `host` and `port`.
#[derive(Clone)]
pub struct TlsTransport {
    host: String,
    port: u16,
    base: Roots,
    pins: Arc<dyn CertificatePins>,
}

impl fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsTransport")
            .field("host", &self.host)
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

impl TlsTransport {
    /// A transport to `host` and `port`. `base` decides the trust of the roots, and `pins` keeps,
    /// for each `host:port`, the fingerprint of a certificate that fell back or the mark that the
    /// roots trust it.
    #[must_use]
    pub fn new(
        host: impl Into<String>,
        port: u16,
        base: Roots,
        pins: Arc<dyn CertificatePins>,
    ) -> Self {
        Self {
            host: host.into(),
            port,
            base,
            pins,
        }
    }
}

impl Transport for TlsTransport {
    fn connect(&self, world: &WorldId) -> BoxFuture<'static, io::Result<Connected>> {
        let transport = self.clone();
        let world = world.clone();
        Box::pin(async move { transport.open(world).await })
    }
}

impl TlsTransport {
    async fn open(self, world: WorldId) -> io::Result<Connected> {
        let key = host_port(&self.host, self.port);
        let base = self
            .base
            .clone()
            .map_err(|error| io::Error::other(format!("{key}: {error}")))?;
        let server_name = ServerName::try_from(self.host.clone()).map_err(|error| {
            io::Error::new(io::ErrorKind::InvalidInput, format!("{key}: {error}"))
        })?;
        let pin = blocking(&self.pins, {
            let key = key.clone();
            move |pins| pins.pin_of(&key)
        })
        .await?;
        let provider = provider();
        let verifier = Arc::new(PinningVerifier::new(
            base,
            Target {
                host: self.host.clone(),
                key: key.clone(),
                world,
            },
            pin,
            provider.signature_verification_algorithms,
        ));
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(io::Error::other)?
            .dangerous()
            .with_custom_certificate_verifier(Arc::clone(&verifier) as Arc<dyn ServerCertVerifier>)
            .with_no_client_auth();
        let tcp = open_tcp(&self.host, self.port).await?;
        let stream = match TlsConnector::from(Arc::new(config))
            .connect(server_name, tcp)
            .await
        {
            Ok(stream) => stream,
            Err(error) => {
                return Err(match verifier.refusal() {
                    Some(refused) => io::Error::other(refused),
                    None => io::Error::new(error.kind(), format!("{key}: {error}")),
                });
            }
        };
        let mut notes = Vec::new();
        if let Some(pin) = verifier.new_pin() {
            let written = blocking(&self.pins, {
                let key = key.clone();
                move |pins| pins.pin(&key, pin)
            })
            .await?;
            match (pin, written) {
                (Pin::Fingerprint(fingerprint), Ok(())) => notes.push(format!(
                    "pinned the certificate of {key}: SHA-256 {fingerprint}"
                )),
                // With no pin, the next connect would trust any certificate, so a fingerprint
                // that cannot be kept refuses the connect.
                (Pin::Fingerprint(_), Err(error)) => {
                    return Err(io::Error::other(CertificateRefused(format!(
                        "{key}: {error}"
                    ))));
                }
                (Pin::Roots, Ok(())) => {}
                // The roots trust the certificate, so the connect goes on. Without the mark, a
                // later certificate that the roots refuse can fall back to a pin.
                (Pin::Roots, Err(error)) => notes.push(format!(
                    "could not record that the roots of the system trust {key}: {error}"
                )),
            }
        }
        Ok(Connected {
            stream: Box::new(stream),
            notes,
        })
    }
}

/// Runs `call` on the store of the pins off the runtime, because a store can read a file.
async fn blocking<T: Send + 'static>(
    pins: &Arc<dyn CertificatePins>,
    call: impl FnOnce(&dyn CertificatePins) -> Result<T, PinsError> + Send + 'static,
) -> io::Result<Result<T, PinsError>> {
    let pins = Arc::clone(pins);
    tokio::task::spawn_blocking(move || call(pins.as_ref()))
        .await
        .map_err(io::Error::other)
}

/// The game that a handshake reaches.
#[derive(Debug)]
pub struct Target {
    /// The `host` of the world, as its configuration names it.
    pub host: String,
    /// The key of the pin: `host:port`.
    pub key: String,
    /// The world, for the hint of a refusal.
    pub world: WorldId,
}

/// What the verifier decided for the certificate of one handshake.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Decision {
    /// The roots accepted it and the store already has the mark for this `host:port`, or it had
    /// the pinned fingerprint.
    Accepted,
    /// The roots accepted it or it fell back with no pin, so the transport keeps this pin.
    NewPin(Pin),
    /// It is refused, for this reason.
    Refused(CertificateRefused),
}

/// The verifier of one handshake: the roots first, then a pin. Each handshake has its own,
/// which keeps the decision for the transport.
#[derive(Debug)]
pub struct PinningVerifier {
    base: Arc<dyn ServerCertVerifier>,
    target: Target,
    /// The pin of the `host:port`, read before the handshake. An error of the store refuses a
    /// certificate only when it needs a pin.
    pin: Result<Option<Pin>, PinsError>,
    algorithms: WebPkiSupportedAlgorithms,
    decision: Mutex<Option<Decision>>,
}

impl PinningVerifier {
    /// A verifier that asks `base` first, and compares a certificate that falls back with `pin`.
    /// `algorithms` check each handshake signature.
    #[must_use]
    pub fn new(
        base: Arc<dyn ServerCertVerifier>,
        target: Target,
        pin: Result<Option<Pin>, PinsError>,
        algorithms: WebPkiSupportedAlgorithms,
    ) -> Self {
        Self {
            base,
            target,
            pin,
            algorithms,
            decision: Mutex::new(None),
        }
    }

    /// The reason of a refused certificate, after a handshake.
    pub fn refusal(&self) -> Option<CertificateRefused> {
        match self.decided() {
            Some(Decision::Refused(refused)) => Some(refused),
            _ => None,
        }
    }

    /// The pin to keep after a handshake: the mark of the roots for a certificate that the
    /// roots accepted with no mark yet, or the fingerprint of one that fell back with no pin.
    pub fn new_pin(&self) -> Option<Pin> {
        match self.decided() {
            Some(Decision::NewPin(pin)) => Some(pin),
            _ => None,
        }
    }

    /// The decision for a certificate that the roots accepted. It marks the `host:port`, so
    /// that a later certificate that the roots refuse cannot fall back to a pin. A fingerprint pin
    /// gives way to the mark. A store that cannot be read gets the mark too. `FilePins` never
    /// writes over a file that it cannot read, so that write fails, and the world records why.
    fn trusted(&self) -> Result<ServerCertVerified, rustls::Error> {
        match &self.pin {
            Ok(Some(Pin::Roots)) => self.decide(Decision::Accepted),
            Ok(None | Some(Pin::Fingerprint(_))) | Err(_) => {
                self.decide(Decision::NewPin(Pin::Roots))
            }
        }
    }

    fn decided(&self) -> Option<Decision> {
        self.decision
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn decide(&self, decision: Decision) -> Result<ServerCertVerified, rustls::Error> {
        let result = match &decision {
            Decision::Refused(refused) => Err(rustls::Error::General(refused.0.clone())),
            Decision::Accepted | Decision::NewPin(_) => Ok(ServerCertVerified::assertion()),
        };
        *self.decision.lock().unwrap_or_else(PoisonError::into_inner) = Some(decision);
        result
    }

    fn refuse(&self, cause: impl fmt::Display) -> Result<ServerCertVerified, rustls::Error> {
        let key = &self.target.key;
        self.decide(Decision::Refused(CertificateRefused(format!(
            "{key}: {cause}"
        ))))
    }

    /// `result`, with a refusal recorded when the game did not sign with the key of its
    /// certificate. A pin never stands in for this signature.
    fn signature_checked(
        &self,
        result: Result<HandshakeSignatureValid, rustls::Error>,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        if let Err(error) = &result {
            let key = &self.target.key;
            *self.decision.lock().unwrap_or_else(PoisonError::into_inner) =
                Some(Decision::Refused(CertificateRefused(format!(
                    "{key}: the game did not sign with the key of its certificate: {error}"
                ))));
        }
        result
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

    /// The fallback of a certificate that the roots rejected only for a fallback cause.
    fn fallback(
        &self,
        end_entity: &CertificateDer<'_>,
        server_name: &ServerName<'_>,
        error: &rustls::Error,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Err(cause) = check_name(end_entity, server_name, &self.target.host) {
            return self.refuse(cause);
        }
        let fingerprint = Fingerprint::of(end_entity);
        match &self.pin {
            Err(error) => self.refuse(error),
            Ok(None) => self.decide(Decision::NewPin(Pin::Fingerprint(fingerprint))),
            Ok(Some(Pin::Roots)) => self.refuse(format_args!(
                "the roots of the system trusted the game before, and they refuse this \
                 certificate: {error}. If you expect the change, run `mu world \
                 forget-certificate {}`",
                self.target.world
            )),
            Ok(Some(Pin::Fingerprint(pinned))) if *pinned == fingerprint => {
                self.decide(Decision::Accepted)
            }
            Ok(Some(Pin::Fingerprint(pinned))) => self.refuse(format_args!(
                "the certificate changed: the pin is SHA-256 {pinned}, and the game showed SHA-256 \
                 {fingerprint}. If you expect the change, run `mu world forget-certificate {}`",
                self.target.world
            )),
        }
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
            return self.trusted();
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
