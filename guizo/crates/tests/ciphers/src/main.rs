// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `ring` as a program uses it. For Guizo, `from-cargo` puts a stand-in in its place.

use ring::constant_time;
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{self, KeyPair};
use ring::{aead, digest, hmac};

mod key;

use key::RSA_KEY;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hashes() {
    let data = b"the quick brown fox";
    let all: [&'static digest::Algorithm; 4] =
        [&digest::SHA256, &digest::SHA384, &digest::SHA512, &digest::SHA1_FOR_LEGACY_USE_ONLY];
    for algorithm in all {
        let one = digest::digest(algorithm, data);
        let mut steps = digest::Context::new(algorithm);
        steps.update(&data[..5]);
        let early = steps.clone();
        steps.update(&data[5..]);
        println!("{one:?}");
        println!("{} {}", hex(steps.finish().as_ref()) == hex(one.as_ref()), hex(early.finish().as_ref()));
        println!("{algorithm:?} {} {}", algorithm.output_len(), algorithm.block_len());
    }
}

fn macs(rng: &dyn SecureRandom) {
    let key = hmac::Key::new(hmac::HMAC_SHA256, b"key");
    let tag = hmac::sign(&key, b"message");
    println!("{key:?} {}", hex(tag.as_ref()));
    let mut steps = hmac::Context::with_key(&key.clone());
    steps.update(b"mess");
    steps.update(b"age");
    println!("{}", hex(steps.sign().as_ref()));
    println!("{:?}", hmac::verify(&key, b"message", tag.as_ref()));
    println!("{:?}", hmac::verify(&key, b"massage", tag.as_ref()));
    let random = hmac::Key::generate(hmac::HMAC_SHA512, rng).unwrap();
    println!("{}", hmac::sign(&random, b"x").as_ref().len());
}

fn rsa(rng: &SystemRandom) {
    let key = signature::RsaKeyPair::from_der(RSA_KEY)
        .or_else(|_| signature::RsaKeyPair::from_pkcs8(RSA_KEY))
        .unwrap();
    let mut signed = vec![0; key.public().modulus_len()];
    key.sign(&signature::RSA_PKCS1_SHA256, rng, b"a message", &mut signed).unwrap();
    println!("{}", hex(&signed));
    println!("{}", hex(key.public_key().as_ref()));
    let parts: signature::RsaPublicKeyComponents<Vec<u8>> = key.public().into();
    println!("{} {}", hex(&parts.n[..8]), hex(&parts.e));
    let algorithm = &signature::RSA_PKCS1_2048_8192_SHA256;
    println!("{:?}", parts.verify(algorithm, b"a message", &signed));
    println!("{:?}", parts.verify(algorithm, b"another", &signed));
    let public = signature::UnparsedPublicKey::new(algorithm, key.public_key().as_ref());
    println!("{:?}", public.verify(b"a message", &signed));
    println!("{:?}", key.sign(&signature::RSA_PKCS1_SHA256, rng, b"a message", &mut [0; 4]));
    let mut other = vec![0; key.public().modulus_len()];
    key.sign(&signature::RSA_PSS_SHA384, rng, b"a message", &mut other).unwrap();
    let pss = signature::UnparsedPublicKey::new(&signature::RSA_PSS_2048_8192_SHA384, key.public_key().as_ref());
    println!("{:?}", pss.verify(b"a message", &other));
    match signature::RsaKeyPair::from_der(b"nonsense") {
        Ok(_) => println!("accepted"),
        Err(why) => println!("{why} {why:?}"),
    }
}

fn edwards(rng: &SystemRandom) {
    let seed = [7u8; 32];
    let key = signature::Ed25519KeyPair::from_seed_unchecked(&seed).unwrap();
    let signed = key.sign(b"a message");
    println!("{key:?}");
    println!("{}", hex(signed.as_ref()));
    let public = signature::UnparsedPublicKey::new(&signature::ED25519, key.public_key().as_ref().to_vec());
    println!("{:?} {:?}", public.verify(b"a message", signed.as_ref()), public.verify(b"b", signed.as_ref()));
    let document = signature::Ed25519KeyPair::generate_pkcs8(rng).unwrap();
    let made = signature::Ed25519KeyPair::from_pkcs8(document.as_ref()).unwrap();
    let signed = made.sign(b"x");
    let public = signature::UnparsedPublicKey::new(&signature::ED25519, made.public_key().as_ref());
    println!("{} {:?}", document.as_ref().len(), public.verify(b"x", signed.as_ref()));
    let again = signature::Ed25519KeyPair::from_seed_and_public_key(&seed, made.public_key().as_ref());
    println!("{:?}", again.map(|_| ()).map_err(|why| why.to_string()));
}

fn boxes() -> Result<(), ring::error::Unspecified> {
    let all: [&'static aead::Algorithm; 3] = [&aead::AES_128_GCM, &aead::AES_256_GCM, &aead::CHACHA20_POLY1305];
    for algorithm in all {
        let bytes = vec![3u8; algorithm.key_len()];
        let key = aead::LessSafeKey::new(aead::UnboundKey::new(algorithm, &bytes)?);
        let mut data = b"secret words".to_vec();
        let nonce = aead::Nonce::assume_unique_for_key([1; aead::NONCE_LEN]);
        key.seal_in_place_append_tag(nonce, aead::Aad::from(b"header"), &mut data)?;
        println!("{algorithm:?} {}", hex(&data));
        let mut apart = b"secret words".to_vec();
        let nonce = aead::Nonce::try_assume_unique_for_key(&[1; 12])?;
        let tag = key.seal_in_place_separate_tag(nonce, aead::Aad::empty(), &mut apart)?;
        println!("{} {}", hex(&apart), hex(tag.as_ref()));
        let nonce = aead::Nonce::assume_unique_for_key([1; 12]);
        let text = key.clone().open_in_place(nonce, aead::Aad::from(b"header"), &mut data)?;
        println!("{}", String::from_utf8_lossy(text));
        let nonce = aead::Nonce::assume_unique_for_key([2; 12]);
        println!("{:?}", key.open_in_place(nonce, aead::Aad::empty(), &mut apart).map(|text| text.len()));
        println!("{}", aead::UnboundKey::new(algorithm, &bytes[1..]).is_err());
    }
    Ok(())
}

#[allow(deprecated)]
fn main() -> Result<(), ring::error::Unspecified> {
    let rng = SystemRandom::new();
    let mut noise = [0u8; 32];
    rng.fill(&mut noise)?;
    println!("{}", noise != [0u8; 32]);
    hashes();
    macs(&rng);
    rsa(&rng);
    edwards(&rng);
    boxes()?;
    println!("{:?}", constant_time::verify_slices_are_equal(b"ab", b"ab"));
    println!("{:?}", constant_time::verify_slices_are_equal(b"ab", b"ac"));
    let failed: Result<(), ring::error::Unspecified> = Err(ring::error::Unspecified);
    println!("{}", failed.unwrap_err());
    Ok(())
}
