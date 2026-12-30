//! IGP's half of the system: OpenPGP keys, encrypted messages and signatures, which the original had openpgp.js for.
//! Keys come in as armored text with every call and nothing is kept.

use pgp::composed::{
    ArmorOptions, CleartextSignedMessage, Deserializable, EncryptionCaps, KeyType, Message, MessageBuilder,
    SecretKeyParamsBuilder, SignedPublicKey, SignedPublicSubKey, SignedSecretKey, SubkeyParamsBuilder,
};
use pgp::crypto::ecc_curve::ECCCurve;
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::packet::{PublicKey, PublicSubkey, Signature, SignatureType};
use pgp::ser::Serialize;
use pgp::types::{CompressionAlgorithm, ExpirationDuration, KeyDetails, Password, SigningKey, Tag, Timestamp, VerifyingKey};
use serde_json::{Value, json};

type Result<T> = std::result::Result<T, String>;

const LARGEST: usize = 1 << 20;

fn say(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn text(value: &Value) -> Result<&str> {
    match value.as_str() {
        Some(text) if text.len() <= LARGEST => Ok(text),
        Some(_) => Err("That is too long".into()),
        None => Err("Expected text".into()),
    }
}

fn public_key(armored: &str) -> Result<SignedPublicKey> {
    // A private key works where its public half is wanted, as in openpgp.js.
    if armored.contains("PRIVATE KEY BLOCK") {
        return Ok(secret_key(armored)?.to_public_key());
    }
    SignedPublicKey::from_string(armored).map(|(key, _)| key).map_err(say)
}

fn secret_key(armored: &str) -> Result<SignedSecretKey> {
    SignedSecretKey::from_string(armored).map(|(key, _)| key).map_err(say)
}

fn over(sig: &Signature, made: Timestamp) -> bool {
    let end = |from: Timestamp, after: Option<ExpirationDuration>| Some(u64::from(from.as_secs()) + u64::from(after?.as_secs()?));
    let now = u64::from(Timestamp::now().as_secs());
    let own = sig.created().and_then(|created| end(created, sig.signature_expiration_time()));
    [own, end(made, sig.key_expiration_time())].into_iter().flatten().any(|end| end < now)
}

fn newest<'a>(signatures: impl Iterator<Item = &'a Signature>) -> Option<&'a Signature> {
    signatures.max_by_key(|sig| sig.created().map_or(0, Timestamp::as_secs))
}

/// The key's own word on what it is for, or why it can't be used.
fn check(key: &SignedPublicKey) -> Result<&Signature> {
    let primary = &key.primary_key;
    if key.details.revocation_signatures.iter().any(|sig| sig.verify_key(primary).is_ok()) {
        return Err("The key was revoked".into());
    }
    let users = key.details.users.iter().flat_map(|user| {
        let own = user.signatures.iter().filter(|sig| sig.verify_certification(primary, Tag::UserId, &user.id).is_ok());
        // Only the last word on a name counts, and it can be that the name is no longer used.
        newest(own).filter(|sig| sig.typ() != Some(SignatureType::CertRevocation))
    });
    let direct = key.details.direct_signatures.iter().filter(|sig| sig.verify_key(primary).is_ok());
    let sig = newest(users.chain(direct)).ok_or("The key has no valid self signature")?;
    if over(sig, primary.created_at()) { Err("The key has expired".into()) } else { Ok(sig) }
}

/// The signature that ties a subkey to its key, unless the subkey was revoked or has expired.
fn binding<'a>(primary: &(impl VerifyingKey + Serialize), subkey: &'a SignedPublicSubKey) -> Option<&'a Signature> {
    let own = subkey.signatures.iter().filter(|sig| sig.verify_subkey_binding(primary, &subkey.key).is_ok());
    let sig = newest(own.clone())?;
    if own.clone().any(|sig| sig.typ() == Some(SignatureType::SubkeyRevocation)) || over(sig, subkey.key.created_at()) {
        return None;
    }
    if sig.key_flags().sign() {
        sig.embedded_signature()?.verify_primary_key_binding(&subkey.key, primary).ok()?;
    }
    Some(sig)
}

enum Part<'a> {
    Key(&'a PublicKey),
    Subkey(&'a PublicSubkey),
}

impl Part<'_> {
    fn any(&self) -> &dyn VerifyingKey {
        match self {
            Part::Key(key) => *key,
            Part::Subkey(key) => *key,
        }
    }

    fn made(&self, sig: &Signature, data: &[u8]) -> bool {
        match self {
            Part::Key(key) => sig.verify(*key, data).is_ok(),
            Part::Subkey(key) => sig.verify(*key, data).is_ok(),
        }
    }
}

/// Every part of a key that may sign: the key itself, then its subkeys.
fn signers(key: &SignedPublicKey) -> Result<Vec<Part<'_>>> {
    let own = check(key)?;
    let mut found = Vec::new();
    if own.key_flags().sign() {
        found.push(Part::Key(&key.primary_key));
    }
    for subkey in &key.public_subkeys {
        if binding(&key.primary_key, subkey).is_some_and(|sig| sig.key_flags().sign()) {
            found.push(Part::Subkey(&subkey.key));
        }
    }
    Ok(found)
}

/// The part of a private key that signs, unlocked by its passphrase.
fn signer<'a>(key: &'a SignedSecretKey, passphrase: &Password) -> Result<&'a dyn SigningKey> {
    let public = key.to_public_key();
    let wanted: Vec<_> = signers(&public)?.iter().map(|part| part.any().fingerprint()).collect();
    let Some(wanted) = wanted.last() else {
        return Err("The private key can't sign".into());
    };
    let unlocked = |ok: pgp::errors::Result<pgp::errors::Result<()>>| {
        ok.and_then(|ok| ok).map_err(|_| "The passphrase is wrong".to_owned())
    };
    if key.primary_key.fingerprint() == *wanted {
        unlocked(key.primary_key.unlock(passphrase, |_, _| Ok(())))?;
        return Ok(&key.primary_key);
    }
    let subkey = key.secret_subkeys.iter().find(|subkey| subkey.key.fingerprint() == *wanted).ok_or("The private key can't sign")?;
    unlocked(subkey.key.unlock(passphrase, |_, _| Ok(())))?;
    Ok(&subkey.key)
}

/// `pgpGenerate(name, email, passphrase, "ecc" | "rsa")` gives `{ privateKey, publicKey }`.
fn generate(args: &Value) -> Result<Value> {
    let (name, email, passphrase) = (text(&args[0])?, text(&args[1])?, text(&args[2])?);
    let (signs, encrypts) = match args[3].as_str() {
        Some("rsa") => (KeyType::Rsa(4096), KeyType::Rsa(4096)),
        _ => (KeyType::Ed25519Legacy, KeyType::ECDH(ECCCurve::Curve25519Legacy)),
    };
    let passphrase = (!passphrase.is_empty()).then(|| passphrase.to_owned());
    let subkey = SubkeyParamsBuilder::default()
        .key_type(encrypts)
        .can_encrypt(EncryptionCaps::All)
        .passphrase(passphrase.clone())
        .build()
        .map_err(say)?;
    let key = SecretKeyParamsBuilder::default()
        .key_type(signs)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id(format!("{name} <{email}>"))
        // What openpgp.js writes into a key. Without it others fall back to SHA-1, which is refused here.
        .preferred_symmetric_algorithms([SymmetricKeyAlgorithm::AES256, SymmetricKeyAlgorithm::AES128].into_iter().collect())
        .preferred_hash_algorithms([HashAlgorithm::Sha512, HashAlgorithm::Sha256].into_iter().collect())
        .preferred_compression_algorithms(
            [CompressionAlgorithm::Uncompressed, CompressionAlgorithm::ZLIB, CompressionAlgorithm::ZIP].into_iter().collect(),
        )
        .passphrase(passphrase)
        .subkeys(vec![subkey])
        .build()
        .map_err(say)?
        .generate(&mut rand::rng())
        .map_err(say)?;
    Ok(json!({
        "privateKey": key.to_armored_string(ArmorOptions::default()).map_err(say)?,
        "publicKey": key.to_public_key().to_armored_string(ArmorOptions::default()).map_err(say)?,
    }))
}

/// `pgpKey(armored, passphrase | null)` gives `{ fingerprint, userIDs, locked }`. With a passphrase it fails unless that
/// one opens the key.
fn key(args: &Value) -> Result<Value> {
    let armored = text(&args[0])?;
    let mut locked = false;
    let key = if armored.contains("PRIVATE KEY BLOCK") {
        let key = secret_key(armored)?;
        locked = key.primary_key.secret_params().is_encrypted();
        if let Some(passphrase) = args[1].as_str() {
            let passphrase = Password::from(passphrase);
            key.primary_key
                .unlock(&passphrase, |_, _| Ok(()))
                .and_then(|ok| ok)
                .map_err(|_| "The passphrase is wrong".to_owned())?;
        }
        key.to_public_key()
    } else {
        public_key(armored)?
    };
    let names: Vec<_> = key.details.users.iter().map(|user| String::from_utf8_lossy(user.id.id()).into_owned()).collect();
    Ok(json!({ "fingerprint": key.fingerprint().to_string(), "userIDs": names, "locked": locked }))
}

/// `pgpEncrypt(text, publicKeys, privateKey | null, passphrase)` gives an armored message, signed if there is a private key.
fn encrypt(args: &Value) -> Result<Value> {
    let message = text(&args[0])?;
    let keys = args[1].as_array().ok_or("Expected keys")?.iter().map(|key| public_key(text(key)?)).collect::<Result<Vec<_>>>()?;
    if keys.is_empty() {
        return Err("There is nobody to encrypt for".into());
    }
    let mut rng = rand::rng();
    let own = args[2].as_str().map(secret_key).transpose()?;
    let passphrase = Password::from(args[3].as_str().unwrap_or_default());
    let mut builder = MessageBuilder::from_bytes("", message.as_bytes().to_vec()).seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
    for key in &keys {
        let own = check(key)?;
        let encrypts = |sig: &Signature| sig.key_flags().encrypt_comms() || sig.key_flags().encrypt_storage();
        let subkey = key
            .public_subkeys
            .iter()
            .filter(|subkey| subkey.algorithm().can_encrypt() && binding(&key.primary_key, subkey).is_some_and(encrypts))
            .max_by_key(|subkey| subkey.key.created_at().as_secs());
        match subkey {
            Some(subkey) => builder.encrypt_to_key(&mut rng, &subkey.key).map_err(say)?,
            None if encrypts(own) && key.primary_key.algorithm().can_encrypt() => {
                builder.encrypt_to_key(&mut rng, &key.primary_key).map_err(say)?
            }
            None => return Err(format!("The key {} can't encrypt", key.fingerprint())),
        };
    }
    let part = own.as_ref().map(|own| signer(own, &passphrase)).transpose()?;
    if let Some(part) = part {
        builder.sign(part, passphrase, HashAlgorithm::Sha512);
    }
    builder.to_armored_string(&mut rng, ArmorOptions::default()).map(Into::into).map_err(say)
}

fn known(keys: &Value) -> Vec<SignedPublicKey> {
    keys.as_array().into_iter().flatten().filter_map(|key| public_key(key.as_str()?).ok()).collect()
}

fn issuer(sig: Option<&Signature>, key: Option<&dyn VerifyingKey>) -> String {
    let id = key.map(|key| key.legacy_key_id().to_string());
    id.or_else(|| sig?.issuer_key_id().first().map(ToString::to_string)).unwrap_or_default()
}

/// Reads an opened message and checks its signatures against `keys`.
fn read(mut message: Message<'_>, keys: &[SignedPublicKey]) -> Result<Value> {
    use std::io::Read;
    // A message may be compressed more than once, but not without end.
    for _ in 0..4 {
        if message.is_compressed() {
            message = message.decompress().map_err(say)?;
        }
    }
    let mut data = Vec::new();
    let mut part = [0; 4096];
    loop {
        match message.read(&mut part).map_err(say)? {
            0 => break,
            len => data.extend_from_slice(&part[..len]),
        }
        if data.len() > LARGEST {
            return Err("The message is too long".into());
        }
    }
    let mut signatures = Vec::new();
    if message.is_signed() {
        let parts: Vec<_> = keys.iter().filter_map(|key| signers(key).ok()).flatten().collect();
        let found = parts.iter().find(|part| message.verify(part.any()).is_ok());
        signatures.push(json!({ "keyID": issuer(None, found.map(Part::any)), "valid": found.is_some() }));
    }
    Ok(json!({ "data": String::from_utf8_lossy(&data), "signatures": signatures }))
}

/// `pgpDecrypt(message, privateKey, passphrase, publicKeys)` gives `{ data, signatures: { keyID, valid }[] }`.
fn decrypt(args: &Value) -> Result<Value> {
    let (message, _) = Message::from_string(text(&args[0])?).map_err(say)?;
    if !message.is_encrypted() {
        return Err("The message is not encrypted".into());
    }
    let key = secret_key(text(&args[1])?)?;
    let passphrase = Password::from(args[2].as_str().unwrap_or_default());
    read(message.decrypt(&passphrase, &key).map_err(say)?, &known(&args[3]))
}

/// `pgpSign(text, privateKey, passphrase)` gives a clear text signed message.
fn sign(args: &Value) -> Result<Value> {
    // Spaces at the end of a line aren't part of what is signed, so they aren't sent either.
    let message: Vec<_> = text(&args[0])?.split('\n').map(|line| line.trim_end_matches([' ', '\t', '\r'])).collect();
    let message = message.join("\n");
    let key = secret_key(text(&args[1])?)?;
    let passphrase = Password::from(args[2].as_str().unwrap_or_default());
    let part = Box::new(signer(&key, &passphrase)?);
    let signed = CleartextSignedMessage::sign(&mut rand::rng(), &message, &part, &passphrase).map_err(say)?;
    signed.to_armored_string(ArmorOptions::default()).map(Into::into).map_err(say)
}

/// `pgpVerify(message, publicKeys)` gives what `pgpDecrypt` does, for a clear text or an armored signed message.
fn verify(args: &Value) -> Result<Value> {
    let (armored, keys) = (text(&args[0])?, known(&args[1]));
    if !armored.contains("-----BEGIN PGP SIGNED MESSAGE-----") {
        let (message, _) = Message::from_string(armored).map_err(say)?;
        if message.is_encrypted() {
            return Err("The message is encrypted".into());
        }
        return read(message, &keys);
    }
    let (message, _) = CleartextSignedMessage::from_string(armored).map_err(say)?;
    let signed = message.signed_text();
    let parts: Vec<_> = keys.iter().filter_map(|key| signers(key).ok()).flatten().collect();
    let signatures: Vec<_> = message
        .signatures()
        .iter()
        .map(|sig| {
            let found = parts.iter().find(|part| part.made(sig, signed.as_bytes()));
            json!({ "keyID": issuer(Some(sig), found.map(Part::any)), "valid": found.is_some() })
        })
        .collect();
    Ok(json!({ "data": signed.replace("\r\n", "\n"), "signatures": signatures }))
}

pub fn register() {
    use super::illegalcord::spawn;
    use super::natives::register;

    // Making or opening a key takes a while on purpose, so all of them are jobs.
    fn job(run: fn(&Value) -> Result<Value>) -> impl Fn(&Value) -> Result<Value> + Send + Sync + 'static {
        move |args| {
            let args = args.clone();
            spawn(move || run(&args))
        }
    }
    register("pgpGenerate", |args| job(generate)(args));
    register("pgpKey", |args| job(key)(args));
    register("pgpEncrypt", |args| job(encrypt)(args));
    register("pgpDecrypt", |args| job(decrypt)(args));
    register("pgpSign", |args| job(sign)(args));
    register("pgpVerify", |args| job(verify)(args));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(name: &str, passphrase: &str) -> (Value, Value) {
        let made = generate(&json!([name, "test@example.com", passphrase, "ecc"])).unwrap();
        (made["privateKey"].clone(), made["publicKey"].clone())
    }

    #[test]
    fn a_message_opens_only_for_its_readers() {
        let ((ann, ann_public), (ben, ben_public), (cy, _)) = (pair("Ann", "secret"), pair("Ben", ""), pair("Cy", ""));
        let sent = encrypt(&json!(["hello \u{1f512}\nline", [ben_public, ann_public], ann, "secret"])).unwrap();
        let read = decrypt(&json!([sent, ben, "", [ann_public]])).unwrap();
        assert_eq!(read["data"], "hello \u{1f512}\nline");
        assert_eq!(read["signatures"][0]["valid"], true);
        // The writer can read it too, and a signature by somebody unknown is not valid.
        let read = decrypt(&json!([sent, ann, "secret", [ben_public]])).unwrap();
        assert_eq!(read["signatures"][0]["valid"], false);
        assert!(decrypt(&json!([sent, ann, "wrong", []])).is_err());
        assert!(decrypt(&json!([sent, cy, "", []])).is_err());
        assert!(encrypt(&json!(["x", [ben_public], ann, "wrong"])).is_err());
    }

    #[test]
    fn a_changed_text_is_not_signed() {
        let (ann, ann_public) = pair("Ann", "secret");
        let signed = sign(&json!(["- first  \nsecond", ann, "secret"])).unwrap();
        let checked = verify(&json!([signed, [ann_public]])).unwrap();
        assert_eq!(checked["data"], "- first\nsecond");
        assert_eq!(checked["signatures"][0]["valid"], true);
        let changed = signed.as_str().unwrap().replace("second", "third");
        assert_eq!(verify(&json!([changed, [ann_public]])).unwrap()["signatures"][0]["valid"], false);
    }

    #[test]
    fn a_key_says_who_it_is() {
        let (ann, ann_public) = pair("Ann", "secret");
        let (private, public) = (key(&json!([ann, null])).unwrap(), key(&json!([ann_public, null])).unwrap());
        assert_eq!(private["fingerprint"], public["fingerprint"]);
        assert_eq!((&private["locked"], &public["locked"]), (&json!(true), &json!(false)));
        assert_eq!(public["userIDs"], json!(["Ann <test@example.com>"]));
        assert!(key(&json!([ann, "wrong"])).is_err() && key(&json!([ann, "secret"])).is_ok());
        assert!(key(&json!(["-----BEGIN PGP PUBLIC KEY BLOCK-----\n\nAAAA\n-----END PGP PUBLIC KEY BLOCK-----", null])).is_err());
    }
}
