// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `ring` calls. All the cryptography is that of the real crate. An algorithm goes over as its
//! number in the front.

use ring::aead;
use ring::digest;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{self, KeyPair};

pub struct Hash {
    inner: digest::Context,
}

pub struct Mac {
    inner: hmac::Key,
}

pub struct MacSteps {
    inner: hmac::Context,
}

pub struct Rsa {
    inner: signature::RsaKeyPair,
}

pub struct Ed {
    inner: signature::Ed25519KeyPair,
}

pub struct Aead {
    inner: aead::LessSafeKey,
}

pub fn fill(bytes: &mut [u8]) -> bool {
    SystemRandom::new().fill(bytes).is_ok()
}

fn hasher(id: u32) -> &'static digest::Algorithm {
    match id {
        0 => &digest::SHA1_FOR_LEGACY_USE_ONLY,
        1 => &digest::SHA256,
        2 => &digest::SHA384,
        3 => &digest::SHA512,
        _ => &digest::SHA512_256,
    }
}

pub fn digest_of(id: u32, data: &[u8]) -> Vec<u8> {
    digest::digest(hasher(id), data).as_ref().to_vec()
}

pub fn hash_new(id: u32) -> Hash {
    Hash { inner: digest::Context::new(hasher(id)) }
}

pub fn hash_update(hash: &mut Hash, data: &[u8]) {
    hash.inner.update(data);
}

pub fn hash_copy(hash: &Hash) -> Hash {
    Hash { inner: hash.inner.clone() }
}

pub fn hash_finish(hash: Hash) -> Vec<u8> {
    hash.inner.finish().as_ref().to_vec()
}

fn macer(id: u32) -> hmac::Algorithm {
    match id {
        0 => hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY,
        1 => hmac::HMAC_SHA256,
        2 => hmac::HMAC_SHA384,
        _ => hmac::HMAC_SHA512,
    }
}

pub fn mac_new(id: u32, key: &[u8]) -> Mac {
    Mac { inner: hmac::Key::new(macer(id), key) }
}

pub fn mac_copy(mac: &Mac) -> Mac {
    Mac { inner: mac.inner.clone() }
}

pub fn mac_sign(mac: &Mac, data: &[u8]) -> Vec<u8> {
    hmac::sign(&mac.inner, data).as_ref().to_vec()
}

pub fn mac_verify(mac: &Mac, data: &[u8], tag: &[u8]) -> bool {
    hmac::verify(&mac.inner, data, tag).is_ok()
}

pub fn mac_start(mac: &Mac) -> MacSteps {
    MacSteps { inner: hmac::Context::with_key(&mac.inner) }
}

pub fn mac_update(steps: &mut MacSteps, data: &[u8]) {
    steps.inner.update(data);
}

pub fn mac_finish(steps: MacSteps) -> Vec<u8> {
    steps.inner.sign().as_ref().to_vec()
}

pub fn rsa_from_der(der: &[u8]) -> Result<Rsa, String> {
    signature::RsaKeyPair::from_der(der).map(|inner| Rsa { inner }).map_err(|why| why.to_string())
}

pub fn rsa_from_pkcs8(der: &[u8]) -> Result<Rsa, String> {
    signature::RsaKeyPair::from_pkcs8(der).map(|inner| Rsa { inner }).map_err(|why| why.to_string())
}

pub fn rsa_public(key: &Rsa) -> Vec<u8> {
    key.inner.public().as_ref().to_vec()
}

pub fn rsa_modulus_len(key: &Rsa) -> usize {
    key.inner.public().modulus_len()
}

/// The modulus and the exponent.
pub fn rsa_components(key: &Rsa) -> (Vec<u8>, Vec<u8>) {
    let parts: signature::RsaPublicKeyComponents<Vec<u8>> = key.inner.public().into();
    (parts.n, parts.e)
}

pub fn rsa_sign(key: &Rsa, padding: u32, message: &[u8], to: &mut [u8]) -> bool {
    let padding: &'static dyn signature::RsaEncoding = match padding {
        0 => &signature::RSA_PKCS1_SHA256,
        1 => &signature::RSA_PKCS1_SHA384,
        2 => &signature::RSA_PKCS1_SHA512,
        3 => &signature::RSA_PSS_SHA256,
        4 => &signature::RSA_PSS_SHA384,
        _ => &signature::RSA_PSS_SHA512,
    };
    key.inner.sign(padding, &SystemRandom::new(), message, to).is_ok()
}

pub fn ed_generate() -> Option<Vec<u8>> {
    signature::Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).ok().map(|made| made.as_ref().to_vec())
}

fn ed(done: Result<signature::Ed25519KeyPair, ring::error::KeyRejected>) -> Result<Ed, String> {
    done.map(|inner| Ed { inner }).map_err(|why| why.to_string())
}

pub fn ed_from_pkcs8(der: &[u8]) -> Result<Ed, String> {
    ed(signature::Ed25519KeyPair::from_pkcs8(der))
}

pub fn ed_from_pkcs8_maybe_unchecked(der: &[u8]) -> Result<Ed, String> {
    ed(signature::Ed25519KeyPair::from_pkcs8_maybe_unchecked(der))
}

pub fn ed_from_seed_unchecked(seed: &[u8]) -> Result<Ed, String> {
    ed(signature::Ed25519KeyPair::from_seed_unchecked(seed))
}

pub fn ed_from_seed_and_public_key(seed: &[u8], public: &[u8]) -> Result<Ed, String> {
    ed(signature::Ed25519KeyPair::from_seed_and_public_key(seed, public))
}

pub fn ed_public(key: &Ed) -> Vec<u8> {
    key.inner.public_key().as_ref().to_vec()
}

pub fn ed_sign(key: &Ed, message: &[u8]) -> Vec<u8> {
    key.inner.sign(message).as_ref().to_vec()
}

fn verifier(id: u32) -> &'static dyn signature::VerificationAlgorithm {
    match id {
        0 => &signature::ED25519,
        1 => &signature::RSA_PKCS1_2048_8192_SHA256,
        2 => &signature::RSA_PKCS1_2048_8192_SHA384,
        3 => &signature::RSA_PKCS1_2048_8192_SHA512,
        4 => &signature::RSA_PSS_2048_8192_SHA256,
        5 => &signature::RSA_PSS_2048_8192_SHA384,
        6 => &signature::RSA_PSS_2048_8192_SHA512,
        7 => &signature::ECDSA_P256_SHA256_ASN1,
        8 => &signature::ECDSA_P256_SHA256_FIXED,
        9 => &signature::ECDSA_P384_SHA384_ASN1,
        _ => &signature::ECDSA_P384_SHA384_FIXED,
    }
}

pub fn verify(id: u32, key: &[u8], message: &[u8], signed: &[u8]) -> bool {
    signature::UnparsedPublicKey::new(verifier(id), key).verify(message, signed).is_ok()
}

pub fn verify_parts(id: u32, n: &[u8], e: &[u8], message: &[u8], signed: &[u8]) -> bool {
    let parameters: &signature::RsaParameters = match id {
        1 => &signature::RSA_PKCS1_2048_8192_SHA256,
        2 => &signature::RSA_PKCS1_2048_8192_SHA384,
        3 => &signature::RSA_PKCS1_2048_8192_SHA512,
        4 => &signature::RSA_PSS_2048_8192_SHA256,
        5 => &signature::RSA_PSS_2048_8192_SHA384,
        _ => &signature::RSA_PSS_2048_8192_SHA512,
    };
    signature::RsaPublicKeyComponents { n, e }.verify(parameters, message, signed).is_ok()
}

pub fn aead_new(id: u32, key: &[u8]) -> Option<Aead> {
    let algorithm = match id {
        0 => &aead::AES_128_GCM,
        1 => &aead::AES_256_GCM,
        _ => &aead::CHACHA20_POLY1305,
    };
    let key = aead::UnboundKey::new(algorithm, key).ok()?;
    Some(Aead { inner: aead::LessSafeKey::new(key) })
}

pub fn aead_copy(key: &Aead) -> Aead {
    Aead { inner: key.inner.clone() }
}

/// Encrypts in place and returns the tag.
pub fn aead_seal(key: &Aead, nonce: &[u8], aad: &[u8], data: &mut [u8]) -> Option<Vec<u8>> {
    let nonce = aead::Nonce::try_assume_unique_for_key(nonce).ok()?;
    let tag = key.inner.seal_in_place_separate_tag(nonce, aead::Aad::from(aad), data).ok()?;
    Some(tag.as_ref().to_vec())
}

/// Decrypts in place and returns how many bytes of `data` are the text.
pub fn aead_open(key: &Aead, nonce: &[u8], aad: &[u8], data: &mut [u8]) -> Option<usize> {
    let nonce = aead::Nonce::try_assume_unique_for_key(nonce).ok()?;
    let text = key.inner.open_in_place(nonce, aead::Aad::from(aad), data).ok()?;
    Some(text.len())
}

pub fn same(a: &[u8], b: &[u8]) -> bool {
    #[allow(deprecated)]
    ring::constant_time::verify_slices_are_equal(a, b).is_ok()
}
