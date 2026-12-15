//! Devices in Bluetooth range, identified by the same certificate as on the network.

pub use localsend_nearby::*;

use crate::crypto::cert::fingerprint_from_cert_der;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs8::{DecodePrivateKey, DecodePublicKey};
use rsa::signature::{RandomizedSigner, SignatureEncoding, Verifier};
use rsa::traits::PublicKeyParts;
use rsa::{sha2::Sha256, RsaPrivateKey, RsaPublicKey};
use x509_parser::pem::Pem;

/// Proves the identity with the key of the certificate. Both are RSA, like everywhere in LocalSend.
pub struct CertIdentity {
    certificate: String,
    key: rsa::pss::SigningKey<Sha256>,
}

impl CertIdentity {
    pub fn new(certificate_pem: &str, private_key_pem: &str) -> anyhow::Result<Self> {
        let key = RsaPrivateKey::from_pkcs8_pem(private_key_pem)
            .or_else(|_| RsaPrivateKey::from_pkcs1_pem(private_key_pem))?;
        Ok(Self {
            certificate: BASE64.encode(der(certificate_pem.as_bytes())?),
            key: rsa::pss::SigningKey::new(key),
        })
    }
}

impl Identity for CertIdentity {
    fn prove(&self, message: &[u8]) -> Option<Proof> {
        let signature = self
            .key
            .try_sign_with_rng(&mut rsa::rand_core::OsRng, message)
            .ok()?;
        Some(Proof {
            certificate: self.certificate.clone(),
            signature: BASE64.encode(signature.to_bytes()),
        })
    }

    fn verify(&self, proof: &Proof, message: &[u8]) -> Option<String> {
        let certificate = BASE64.decode(&proof.certificate).ok()?;
        let (rem, parsed) = x509_parser::parse_x509_certificate(&certificate).ok()?;
        if !rem.is_empty() {
            return None;
        }
        let public_key = RsaPublicKey::from_public_key_der(parsed.public_key().raw).ok()?;
        if !(256..=512).contains(&public_key.size()) {
            return None;
        }
        let signature = BASE64.decode(&proof.signature).ok()?;
        let signature = rsa::pss::Signature::try_from(signature.as_slice()).ok()?;
        rsa::pss::VerifyingKey::<Sha256>::new(public_key)
            .verify(message, &signature)
            .ok()?;
        Some(fingerprint_from_cert_der(&certificate))
    }
}

fn der(pem: &[u8]) -> anyhow::Result<Vec<u8>> {
    let (pem, _) = Pem::read(std::io::Cursor::new(pem))?;
    Ok(pem.contents)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::cert::generate_self_signed;

    #[test]
    fn only_the_owner_of_the_certificate_can_prove_its_fingerprint() {
        let own = generate_self_signed().unwrap();
        let other = generate_self_signed().unwrap();
        let identity = CertIdentity::new(&own.certificate_pem, &own.private_key_pem).unwrap();
        let impostor = CertIdentity::new(&other.certificate_pem, &other.private_key_pem).unwrap();

        let proof = identity.prove(b"hello").unwrap();

        assert_eq!(identity.verify(&proof, b"hello"), Some(own.fingerprint));
        assert_eq!(identity.verify(&proof, b"other"), None);
        // Its own signature under the certificate of someone else.
        let forged = Proof {
            certificate: proof.certificate.clone(),
            signature: impostor.prove(b"hello").unwrap().signature,
        };
        assert_eq!(identity.verify(&forged, b"hello"), None);

        // Trailing bytes after the DER certificate must be rejected.
        let mut cert_der = BASE64.decode(&proof.certificate).unwrap();
        cert_der.push(0);
        let trailing = Proof {
            certificate: BASE64.encode(cert_der),
            signature: proof.signature,
        };
        assert_eq!(identity.verify(&trailing, b"hello"), None);
    }
}
