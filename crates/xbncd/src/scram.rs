//! SASL SCRAM-SHA-256 client (RFC 5802, RFC 7677), for logging in to IRC
//! networks without sending the password: only a proof derived from it.

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use ring::{digest, hmac, pbkdf2};
use std::num::NonZeroU32;

/// Iterations accepted from a server (RFC 7677 asks for at least 4096; an
/// absurd number from a hostile server must not freeze the network).
const MIN_ITER: u32 = 4096;
const MAX_ITER: u32 = 200_000;

pub struct Scram {
    password: String,
    client_nonce: String,
    client_first_bare: String,
    /// Expected server signature, once the proof has been sent.
    server_signature: Option<Vec<u8>>,
}

fn sasl_name(s: &str) -> String {
    s.replace('=', "=3D").replace(',', "=2C")
}

fn hmac256(key: &[u8], data: &[u8]) -> Vec<u8> {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), data)
        .as_ref()
        .to_vec()
}

impl Scram {
    pub fn new(user: &str, password: &str) -> Scram {
        let mut n = [0u8; 18];
        ring::rand::SecureRandom::fill(&ring::rand::SystemRandom::new(), &mut n)
            .expect("system random");
        Scram::with_nonce(user, password, &B64.encode(n))
    }

    fn with_nonce(user: &str, password: &str, nonce: &str) -> Scram {
        Scram {
            password: password.to_string(),
            client_nonce: nonce.to_string(),
            client_first_bare: format!("n={},r={nonce}", sasl_name(user)),
            server_signature: None,
        }
    }

    /// The first message: "n,,n=user,r=nonce".
    pub fn client_first(&self) -> String {
        format!("n,,{}", self.client_first_bare)
    }

    /// Answers the server's first message with the proof.
    pub fn client_final(&mut self, server_first: &str) -> Result<String, String> {
        let mut nonce = None;
        let mut salt = None;
        let mut iter = None;
        for part in server_first.split(',') {
            match part.split_at_checked(2) {
                Some(("r=", v)) => nonce = Some(v.to_string()),
                Some(("s=", v)) => salt = Some(B64.decode(v).map_err(|_| "bad salt")?),
                Some(("i=", v)) => {
                    iter = Some(v.parse::<u32>().map_err(|_| "bad iteration count")?)
                }
                Some(("m=", _)) => return Err("unsupported SCRAM extension".into()),
                _ => {}
            }
        }
        let (nonce, salt, iter) = match (nonce, salt, iter) {
            (Some(n), Some(s), Some(i)) => (n, s, i),
            _ => return Err("incomplete server message".into()),
        };
        if !nonce.starts_with(&self.client_nonce) || nonce.len() <= self.client_nonce.len() {
            return Err("the server nonce does not extend ours".into());
        }
        if !(MIN_ITER..=MAX_ITER).contains(&iter) {
            return Err(format!("iteration count {iter} out of range"));
        }
        let mut salted = [0u8; 32];
        pbkdf2::derive(
            pbkdf2::PBKDF2_HMAC_SHA256,
            NonZeroU32::new(iter).expect("checked above"),
            &salt,
            self.password.as_bytes(),
            &mut salted,
        );
        let client_key = hmac256(&salted, b"Client Key");
        let stored_key = digest::digest(&digest::SHA256, &client_key);
        let without_proof = format!("c=biws,r={nonce}");
        let auth = format!("{},{server_first},{without_proof}", self.client_first_bare);
        let signature = hmac256(stored_key.as_ref(), auth.as_bytes());
        let proof: Vec<u8> = client_key
            .iter()
            .zip(&signature)
            .map(|(a, b)| a ^ b)
            .collect();
        let server_key = hmac256(&salted, b"Server Key");
        self.server_signature = Some(hmac256(&server_key, auth.as_bytes()));
        Ok(format!("{without_proof},p={}", B64.encode(proof)))
    }

    /// Checks the server's final message ("v=signature"): proves the server
    /// knew the password too.
    pub fn verify_server(&self, server_final: &str) -> Result<(), String> {
        if let Some(e) = server_final.strip_prefix("e=") {
            return Err(format!("the server refused: {e}"));
        }
        let v = server_final
            .strip_prefix("v=")
            .ok_or("unexpected server message")?;
        let got = B64.decode(v).map_err(|_| "bad server signature")?;
        match &self.server_signature {
            // Compared through HMAC (equal tags only for equal inputs), so
            // the comparison time does not depend on where they differ.
            Some(want)
                if want.len() == got.len()
                    && hmac::verify(
                        &hmac::Key::new(hmac::HMAC_SHA256, b"xbnc-scram"),
                        want,
                        &hmac256(b"xbnc-scram", &got),
                    )
                    .is_ok() =>
            {
                Ok(())
            }
            _ => Err("the server signature does not match".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RFC 7677 section 3 test vector.
    #[test]
    fn rfc7677_example() {
        let mut s = Scram::with_nonce("user", "pencil", "rOprNGfwEbeRWgbNEkqO");
        assert_eq!(s.client_first(), "n,,n=user,r=rOprNGfwEbeRWgbNEkqO");
        let server_first = "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096";
        let fin = s.client_final(server_first).unwrap();
        assert_eq!(
            fin,
            "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,p=dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ="
        );
        s.verify_server("v=6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=")
            .unwrap();
        assert!(s.verify_server("v=AAAA").is_err());
        assert!(s.verify_server("e=invalid-proof").is_err());
    }

    #[test]
    fn hostile_servers_are_refused() {
        let mut s = Scram::with_nonce("a,b=c", "pw", "abc");
        assert_eq!(s.client_first(), "n,,n=a=2Cb=3Dc,r=abc");
        for bad in [
            "r=xyz123,s=QUJD,i=4096",     // nonce not ours
            "r=abc,s=QUJD,i=4096",        // nonce not extended
            "r=abcd,s=QUJD,i=10",         // too few iterations
            "r=abcd,s=QUJD,i=99999999",   // too many
            "r=abcd,i=4096",              // no salt
            "m=ext,r=abcd,s=QUJD,i=4096", // mandatory extension
        ] {
            assert!(s.client_final(bad).is_err(), "{bad}");
        }
        assert!(s.verify_server("v=AAAA").is_err(), "no proof sent yet");
    }
}
