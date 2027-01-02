// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `ring` 0.17 for digests, HMAC, random bytes, RSA and Ed25519 signatures, and AEAD with a
//! `LessSafeKey`. `rustc` builds the real crate, which does all of the cryptography, and this calls it. Not here:
//! `agreement`, `hkdf`, `pbkdf2`, `pkcs8` but for the document of a new key, ECDSA keys that sign, and the keys of
//! `aead` that take a `NonceSequence`. A crate that asks `ring` for those, as `rustls` does, does not build.

pub mod error {
    use std::fmt;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Unspecified;

    impl fmt::Display for Unspecified {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("ring::error::Unspecified")
        }
    }

    impl std::error::Error for Unspecified {}

    #[derive(Clone, Debug)]
    pub struct KeyRejected(String);

    impl KeyRejected {
        pub(crate) fn new(why: String) -> KeyRejected {
            KeyRejected(why)
        }
    }

    impl fmt::Display for KeyRejected {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl std::error::Error for KeyRejected {}

    impl From<KeyRejected> for Unspecified {
        fn from(_: KeyRejected) -> Unspecified {
            Unspecified
        }
    }
}

fn check(good: bool) -> Result<(), error::Unspecified> {
    if good { Ok(()) } else { Err(error::Unspecified) }
}

fn write_hex(f: &mut std::fmt::Formatter<'_>, bytes: &[u8]) -> std::fmt::Result {
    for byte in bytes {
        write!(f, "{byte:02x}")?;
    }
    Ok(())
}

pub mod rand {
    use crate::error::Unspecified;

    pub trait SecureRandom {
        fn fill(&self, dest: &mut [u8]) -> Result<(), Unspecified>;
    }

    #[derive(Clone, Debug)]
    pub struct SystemRandom(());

    impl SystemRandom {
        pub fn new() -> SystemRandom {
            SystemRandom(())
        }
    }

    impl SecureRandom for SystemRandom {
        fn fill(&self, dest: &mut [u8]) -> Result<(), Unspecified> {
            crate::check(ring_rustc::fill(dest))
        }
    }
}

pub mod digest {
    use std::fmt;

    use ring_rustc::Hash;

    pub struct Algorithm {
        pub(crate) id: u32,
        name: &'static str,
        output_len: usize,
        block_len: usize,
    }

    impl Algorithm {
        pub fn output_len(&self) -> usize {
            self.output_len
        }

        pub fn block_len(&self) -> usize {
            self.block_len
        }
    }

    impl PartialEq for Algorithm {
        fn eq(&self, other: &Algorithm) -> bool {
            self.id == other.id
        }
    }

    impl Eq for Algorithm {}

    impl fmt::Debug for Algorithm {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.name)
        }
    }

    macro_rules! algorithm {
        ($constant:ident, $id:literal, $name:literal, $output:literal, $block:literal) => {
            pub static $constant: Algorithm =
                Algorithm { id: $id, name: $name, output_len: $output, block_len: $block };
        };
    }

    algorithm!(SHA1_FOR_LEGACY_USE_ONLY, 0, "SHA1", 20, 64);
    algorithm!(SHA256, 1, "SHA256", 32, 64);
    algorithm!(SHA384, 2, "SHA384", 48, 128);
    algorithm!(SHA512, 3, "SHA512", 64, 128);
    algorithm!(SHA512_256, 4, "SHA512_256", 32, 128);

    pub const SHA1_OUTPUT_LEN: usize = 20;
    pub const SHA256_OUTPUT_LEN: usize = 32;
    pub const SHA384_OUTPUT_LEN: usize = 48;
    pub const SHA512_OUTPUT_LEN: usize = 64;
    pub const MAX_OUTPUT_LEN: usize = 64;

    #[derive(Clone, Copy)]
    pub struct Digest {
        value: [u8; 64],
        algorithm: &'static Algorithm,
    }

    impl Digest {
        pub(crate) fn of(algorithm: &'static Algorithm, bytes: Vec<u8>) -> Digest {
            let mut value = [0u8; 64];
            value[..bytes.len()].copy_from_slice(&bytes);
            Digest { value, algorithm }
        }

        pub fn algorithm(&self) -> &'static Algorithm {
            self.algorithm
        }
    }

    impl AsRef<[u8]> for Digest {
        fn as_ref(&self) -> &[u8] {
            &self.value[..self.algorithm.output_len]
        }
    }

    impl fmt::Debug for Digest {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "{:?}:", self.algorithm)?;
            crate::write_hex(f, self.as_ref())
        }
    }

    pub fn digest(algorithm: &'static Algorithm, data: &[u8]) -> Digest {
        Digest::of(algorithm, ring_rustc::digest_of(algorithm.id, data))
    }

    pub struct Context {
        inner: Hash,
        algorithm: &'static Algorithm,
    }

    impl Context {
        pub fn new(algorithm: &'static Algorithm) -> Context {
            Context { inner: ring_rustc::hash_new(algorithm.id), algorithm }
        }

        pub fn update(&mut self, data: &[u8]) {
            ring_rustc::hash_update(&mut self.inner, data);
        }

        pub fn finish(self) -> Digest {
            Digest::of(self.algorithm, ring_rustc::hash_finish(self.inner))
        }

        pub fn algorithm(&self) -> &'static Algorithm {
            self.algorithm
        }
    }

    impl Clone for Context {
        fn clone(&self) -> Context {
            Context { inner: ring_rustc::hash_copy(&self.inner), algorithm: self.algorithm }
        }
    }
}

pub mod hmac {
    use std::fmt;

    use ring_rustc::{Mac, MacSteps};

    use crate::digest::{self, Digest};
    use crate::error::Unspecified;
    use crate::rand::SecureRandom;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub struct Algorithm(&'static digest::Algorithm);

    impl Algorithm {
        pub fn digest_algorithm(&self) -> &'static digest::Algorithm {
            self.0
        }
    }

    pub static HMAC_SHA1_FOR_LEGACY_USE_ONLY: Algorithm = Algorithm(&digest::SHA1_FOR_LEGACY_USE_ONLY);
    pub static HMAC_SHA256: Algorithm = Algorithm(&digest::SHA256);
    pub static HMAC_SHA384: Algorithm = Algorithm(&digest::SHA384);
    pub static HMAC_SHA512: Algorithm = Algorithm(&digest::SHA512);

    #[derive(Clone, Copy)]
    pub struct Tag(Digest);

    impl AsRef<[u8]> for Tag {
        fn as_ref(&self) -> &[u8] {
            self.0.as_ref()
        }
    }

    pub struct Key {
        inner: Mac,
        algorithm: Algorithm,
    }

    impl Key {
        pub fn new(algorithm: Algorithm, key_value: &[u8]) -> Key {
            Key { inner: ring_rustc::mac_new(algorithm.0.id, key_value), algorithm }
        }

        pub fn generate(algorithm: Algorithm, rng: &dyn SecureRandom) -> Result<Key, Unspecified> {
            let mut value = vec![0u8; algorithm.0.output_len()];
            rng.fill(&mut value)?;
            Ok(Key::new(algorithm, &value))
        }

        pub fn algorithm(&self) -> Algorithm {
            self.algorithm
        }
    }

    impl Clone for Key {
        fn clone(&self) -> Key {
            Key { inner: ring_rustc::mac_copy(&self.inner), algorithm: self.algorithm }
        }
    }

    impl fmt::Debug for Key {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("Key").field("algorithm", self.algorithm.0).finish()
        }
    }

    pub struct Context {
        inner: MacSteps,
        algorithm: Algorithm,
    }

    impl Context {
        pub fn with_key(signing_key: &Key) -> Context {
            Context { inner: ring_rustc::mac_start(&signing_key.inner), algorithm: signing_key.algorithm }
        }

        pub fn update(&mut self, data: &[u8]) {
            ring_rustc::mac_update(&mut self.inner, data);
        }

        pub fn sign(self) -> Tag {
            Tag(Digest::of(self.algorithm.0, ring_rustc::mac_finish(self.inner)))
        }
    }

    pub fn sign(key: &Key, data: &[u8]) -> Tag {
        Tag(Digest::of(key.algorithm.0, ring_rustc::mac_sign(&key.inner, data)))
    }

    pub fn verify(key: &Key, data: &[u8], tag: &[u8]) -> Result<(), Unspecified> {
        crate::check(ring_rustc::mac_verify(&key.inner, data, tag))
    }
}

pub mod constant_time {
    use crate::error::Unspecified;

    pub fn verify_slices_are_equal(a: &[u8], b: &[u8]) -> Result<(), Unspecified> {
        crate::check(ring_rustc::same(a, b))
    }
}

pub mod pkcs8 {
    /// A new private key, in the PKCS#8 format.
    #[derive(Clone, Copy)]
    pub struct Document {
        pub(crate) bytes: [u8; 128],
        pub(crate) len: usize,
    }

    impl AsRef<[u8]> for Document {
        fn as_ref(&self) -> &[u8] {
            &self.bytes[..self.len]
        }
    }
}

pub mod signature {
    use std::fmt;

    use ring_rustc::{Ed, Rsa};

    use crate::error::{KeyRejected, Unspecified};
    use crate::pkcs8::Document;
    use crate::rand::SecureRandom;

    /// The bytes of a public key.
    #[derive(Clone)]
    pub struct PublicKey {
        bytes: Vec<u8>,
        modulus_len: usize,
        parts: (Vec<u8>, Vec<u8>),
    }

    impl PublicKey {
        /// The length of the modulus of an RSA key, in bytes.
        pub fn modulus_len(&self) -> usize {
            self.modulus_len
        }
    }

    impl AsRef<[u8]> for PublicKey {
        fn as_ref(&self) -> &[u8] {
            &self.bytes
        }
    }

    impl fmt::Debug for PublicKey {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("PublicKey(\"")?;
            crate::write_hex(f, &self.bytes)?;
            f.write_str("\")")
        }
    }

    pub trait KeyPair {
        type PublicKey: AsRef<[u8]>;
        fn public_key(&self) -> &Self::PublicKey;
    }

    pub trait RsaEncoding: Sync {
        fn number(&self) -> u32;
    }

    pub struct RsaSigning(u32);

    impl RsaEncoding for RsaSigning {
        fn number(&self) -> u32 {
            self.0
        }
    }

    pub static RSA_PKCS1_SHA256: RsaSigning = RsaSigning(0);
    pub static RSA_PKCS1_SHA384: RsaSigning = RsaSigning(1);
    pub static RSA_PKCS1_SHA512: RsaSigning = RsaSigning(2);
    pub static RSA_PSS_SHA256: RsaSigning = RsaSigning(3);
    pub static RSA_PSS_SHA384: RsaSigning = RsaSigning(4);
    pub static RSA_PSS_SHA512: RsaSigning = RsaSigning(5);

    pub struct RsaKeyPair {
        inner: Rsa,
        public: PublicKey,
    }

    fn rsa(done: Result<Rsa, String>) -> Result<RsaKeyPair, KeyRejected> {
        match done {
            Ok(inner) => {
                let public = PublicKey {
                    bytes: ring_rustc::rsa_public(&inner),
                    modulus_len: ring_rustc::rsa_modulus_len(&inner),
                    parts: ring_rustc::rsa_components(&inner),
                };
                Ok(RsaKeyPair { inner, public })
            }
            Err(why) => Err(KeyRejected::new(why)),
        }
    }

    impl RsaKeyPair {
        pub fn from_der(input: &[u8]) -> Result<RsaKeyPair, KeyRejected> {
            rsa(ring_rustc::rsa_from_der(input))
        }

        pub fn from_pkcs8(pkcs8: &[u8]) -> Result<RsaKeyPair, KeyRejected> {
            rsa(ring_rustc::rsa_from_pkcs8(pkcs8))
        }

        pub fn public(&self) -> &PublicKey {
            &self.public
        }

        /// The real crate draws the random bytes from `rng`. Here the other side draws them from the system.
        pub fn sign(
            &self,
            padding_alg: &'static dyn RsaEncoding,
            _rng: &dyn SecureRandom,
            msg: &[u8],
            signature: &mut [u8],
        ) -> Result<(), Unspecified> {
            crate::check(ring_rustc::rsa_sign(&self.inner, padding_alg.number(), msg, signature))
        }
    }

    impl KeyPair for RsaKeyPair {
        type PublicKey = PublicKey;

        fn public_key(&self) -> &PublicKey {
            &self.public
        }
    }

    impl fmt::Debug for RsaKeyPair {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("RsaKeyPair").field("public", &self.public).finish()
        }
    }

    #[derive(Clone, Copy)]
    pub struct Signature {
        value: [u8; 64],
    }

    impl AsRef<[u8]> for Signature {
        fn as_ref(&self) -> &[u8] {
            &self.value
        }
    }

    pub struct Ed25519KeyPair {
        inner: Ed,
        public_key: PublicKey,
    }

    fn ed(done: Result<Ed, String>) -> Result<Ed25519KeyPair, KeyRejected> {
        match done {
            Ok(inner) => {
                let bytes = ring_rustc::ed_public(&inner);
                let public_key = PublicKey { bytes, modulus_len: 0, parts: (Vec::new(), Vec::new()) };
                Ok(Ed25519KeyPair { inner, public_key })
            }
            Err(why) => Err(KeyRejected::new(why)),
        }
    }

    impl Ed25519KeyPair {
        /// The real crate draws the key from `rng`. Here the other side draws it from the system.
        pub fn generate_pkcs8(_rng: &dyn SecureRandom) -> Result<Document, Unspecified> {
            let made = ring_rustc::ed_generate().ok_or(Unspecified)?;
            let mut bytes = [0u8; 128];
            bytes[..made.len()].copy_from_slice(&made);
            Ok(Document { bytes, len: made.len() })
        }

        pub fn from_pkcs8(pkcs8: &[u8]) -> Result<Ed25519KeyPair, KeyRejected> {
            ed(ring_rustc::ed_from_pkcs8(pkcs8))
        }

        pub fn from_pkcs8_maybe_unchecked(pkcs8: &[u8]) -> Result<Ed25519KeyPair, KeyRejected> {
            ed(ring_rustc::ed_from_pkcs8_maybe_unchecked(pkcs8))
        }

        pub fn from_seed_unchecked(seed: &[u8]) -> Result<Ed25519KeyPair, KeyRejected> {
            ed(ring_rustc::ed_from_seed_unchecked(seed))
        }

        pub fn from_seed_and_public_key(seed: &[u8], public_key: &[u8]) -> Result<Ed25519KeyPair, KeyRejected> {
            ed(ring_rustc::ed_from_seed_and_public_key(seed, public_key))
        }

        pub fn sign(&self, msg: &[u8]) -> Signature {
            let mut value = [0u8; 64];
            value.copy_from_slice(&ring_rustc::ed_sign(&self.inner, msg));
            Signature { value }
        }
    }

    impl KeyPair for Ed25519KeyPair {
        type PublicKey = PublicKey;

        fn public_key(&self) -> &PublicKey {
            &self.public_key
        }
    }

    impl fmt::Debug for Ed25519KeyPair {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("Ed25519KeyPair").field("public_key", &self.public_key).finish()
        }
    }

    pub trait VerificationAlgorithm: Sync {
        fn number(&self) -> u32;
    }

    pub struct EdDSAParameters(u32);

    pub struct RsaParameters(u32);

    pub struct EcdsaVerificationAlgorithm(u32);

    impl VerificationAlgorithm for EdDSAParameters {
        fn number(&self) -> u32 {
            self.0
        }
    }

    impl VerificationAlgorithm for RsaParameters {
        fn number(&self) -> u32 {
            self.0
        }
    }

    impl VerificationAlgorithm for EcdsaVerificationAlgorithm {
        fn number(&self) -> u32 {
            self.0
        }
    }

    pub static ED25519: EdDSAParameters = EdDSAParameters(0);
    pub static RSA_PKCS1_2048_8192_SHA256: RsaParameters = RsaParameters(1);
    pub static RSA_PKCS1_2048_8192_SHA384: RsaParameters = RsaParameters(2);
    pub static RSA_PKCS1_2048_8192_SHA512: RsaParameters = RsaParameters(3);
    pub static RSA_PSS_2048_8192_SHA256: RsaParameters = RsaParameters(4);
    pub static RSA_PSS_2048_8192_SHA384: RsaParameters = RsaParameters(5);
    pub static RSA_PSS_2048_8192_SHA512: RsaParameters = RsaParameters(6);
    pub static ECDSA_P256_SHA256_ASN1: EcdsaVerificationAlgorithm = EcdsaVerificationAlgorithm(7);
    pub static ECDSA_P256_SHA256_FIXED: EcdsaVerificationAlgorithm = EcdsaVerificationAlgorithm(8);
    pub static ECDSA_P384_SHA384_ASN1: EcdsaVerificationAlgorithm = EcdsaVerificationAlgorithm(9);
    pub static ECDSA_P384_SHA384_FIXED: EcdsaVerificationAlgorithm = EcdsaVerificationAlgorithm(10);

    pub struct UnparsedPublicKey<B> {
        algorithm: &'static dyn VerificationAlgorithm,
        bytes: B,
    }

    impl<B: AsRef<[u8]>> UnparsedPublicKey<B> {
        pub fn new(algorithm: &'static dyn VerificationAlgorithm, bytes: B) -> UnparsedPublicKey<B> {
            UnparsedPublicKey { algorithm, bytes }
        }

        pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), Unspecified> {
            let good = ring_rustc::verify(self.algorithm.number(), self.bytes.as_ref(), message, signature);
            crate::check(good)
        }
    }

    impl<B: Clone> Clone for UnparsedPublicKey<B> {
        fn clone(&self) -> UnparsedPublicKey<B> {
            UnparsedPublicKey { algorithm: self.algorithm, bytes: self.bytes.clone() }
        }
    }

    impl<B: AsRef<[u8]>> AsRef<[u8]> for UnparsedPublicKey<B> {
        fn as_ref(&self) -> &[u8] {
            self.bytes.as_ref()
        }
    }

    #[derive(Clone)]
    pub struct RsaPublicKeyComponents<B> {
        pub n: B,
        pub e: B,
    }

    impl<B> RsaPublicKeyComponents<B> {
        pub fn verify(&self, params: &RsaParameters, message: &[u8], signature: &[u8]) -> Result<(), Unspecified>
        where
            B: AsRef<[u8]>,
        {
            let (n, e) = (self.n.as_ref(), self.e.as_ref());
            crate::check(ring_rustc::verify_parts(params.0, n, e, message, signature))
        }
    }

    impl From<&PublicKey> for RsaPublicKeyComponents<Vec<u8>> {
        fn from(public: &PublicKey) -> RsaPublicKeyComponents<Vec<u8>> {
            RsaPublicKeyComponents { n: public.parts.0.clone(), e: public.parts.1.clone() }
        }
    }
}

pub mod aead {
    use std::fmt;

    use ring_rustc::Aead;

    use crate::error::Unspecified;

    pub const NONCE_LEN: usize = 12;
    pub const MAX_TAG_LEN: usize = 16;

    pub struct Algorithm {
        id: u32,
        name: &'static str,
        key_len: usize,
    }

    impl Algorithm {
        pub fn key_len(&self) -> usize {
            self.key_len
        }

        pub fn tag_len(&self) -> usize {
            MAX_TAG_LEN
        }

        pub fn nonce_len(&self) -> usize {
            NONCE_LEN
        }
    }

    impl PartialEq for Algorithm {
        fn eq(&self, other: &Algorithm) -> bool {
            self.id == other.id
        }
    }

    impl Eq for Algorithm {}

    impl fmt::Debug for Algorithm {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(self.name)
        }
    }

    pub static AES_128_GCM: Algorithm = Algorithm { id: 0, name: "AES_128_GCM", key_len: 16 };
    pub static AES_256_GCM: Algorithm = Algorithm { id: 1, name: "AES_256_GCM", key_len: 32 };
    pub static CHACHA20_POLY1305: Algorithm = Algorithm { id: 2, name: "CHACHA20_POLY1305", key_len: 32 };

    pub struct Nonce([u8; NONCE_LEN]);

    impl Nonce {
        pub fn try_assume_unique_for_key(nonce: &[u8]) -> Result<Nonce, Unspecified> {
            match nonce.try_into() {
                Ok(bytes) => Ok(Nonce(bytes)),
                Err(_) => Err(Unspecified),
            }
        }

        pub fn assume_unique_for_key(nonce: [u8; NONCE_LEN]) -> Nonce {
            Nonce(nonce)
        }
    }

    impl AsRef<[u8; NONCE_LEN]> for Nonce {
        fn as_ref(&self) -> &[u8; NONCE_LEN] {
            &self.0
        }
    }

    #[derive(Clone, Copy)]
    pub struct Aad<A>(A);

    impl<A: AsRef<[u8]>> Aad<A> {
        pub fn from(aad: A) -> Aad<A> {
            Aad(aad)
        }
    }

    impl<A: AsRef<[u8]>> AsRef<[u8]> for Aad<A> {
        fn as_ref(&self) -> &[u8] {
            self.0.as_ref()
        }
    }

    impl Aad<[u8; 0]> {
        pub fn empty() -> Aad<[u8; 0]> {
            Aad([])
        }
    }

    #[derive(Clone, Copy)]
    pub struct Tag([u8; MAX_TAG_LEN]);

    impl AsRef<[u8]> for Tag {
        fn as_ref(&self) -> &[u8] {
            &self.0
        }
    }

    pub struct UnboundKey {
        inner: Aead,
        algorithm: &'static Algorithm,
    }

    impl UnboundKey {
        pub fn new(algorithm: &'static Algorithm, key_bytes: &[u8]) -> Result<UnboundKey, Unspecified> {
            match ring_rustc::aead_new(algorithm.id, key_bytes) {
                Some(inner) => Ok(UnboundKey { inner, algorithm }),
                None => Err(Unspecified),
            }
        }

        pub fn algorithm(&self) -> &'static Algorithm {
            self.algorithm
        }
    }

    pub struct LessSafeKey {
        key: UnboundKey,
    }

    impl Clone for LessSafeKey {
        fn clone(&self) -> LessSafeKey {
            let inner = ring_rustc::aead_copy(&self.key.inner);
            LessSafeKey { key: UnboundKey { inner, algorithm: self.key.algorithm } }
        }
    }

    impl LessSafeKey {
        pub fn new(key: UnboundKey) -> LessSafeKey {
            LessSafeKey { key }
        }

        pub fn algorithm(&self) -> &'static Algorithm {
            self.key.algorithm
        }

        pub fn seal_in_place_separate_tag<A: AsRef<[u8]>>(
            &self,
            nonce: Nonce,
            aad: Aad<A>,
            in_out: &mut [u8],
        ) -> Result<Tag, Unspecified> {
            let made = ring_rustc::aead_seal(&self.key.inner, &nonce.0, aad.as_ref(), in_out).ok_or(Unspecified)?;
            let mut tag = [0u8; MAX_TAG_LEN];
            tag.copy_from_slice(&made);
            Ok(Tag(tag))
        }

        pub fn seal_in_place_append_tag<A, InOut>(
            &self,
            nonce: Nonce,
            aad: Aad<A>,
            in_out: &mut InOut,
        ) -> Result<(), Unspecified>
        where
            A: AsRef<[u8]>,
            InOut: AsMut<[u8]> + for<'in_out> Extend<&'in_out u8>,
        {
            let tag = self.seal_in_place_separate_tag(nonce, aad, in_out.as_mut())?;
            in_out.extend(tag.as_ref());
            Ok(())
        }

        pub fn open_in_place<'in_out, A: AsRef<[u8]>>(
            &self,
            nonce: Nonce,
            aad: Aad<A>,
            in_out: &'in_out mut [u8],
        ) -> Result<&'in_out mut [u8], Unspecified> {
            let len = ring_rustc::aead_open(&self.key.inner, &nonce.0, aad.as_ref(), in_out).ok_or(Unspecified)?;
            Ok(&mut in_out[..len])
        }
    }
}
