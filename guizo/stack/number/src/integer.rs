// SPDX-License-Identifier: Apache-2.0
//
// Adapted from Open Rattle (https://github.com/openrattleorg/rattle), stack/number/src/integer.rt, commit
// 4f36dbef49b2921158e45ac58736b33c6f5cbd3e, under Apache-2.0.
// Modified by the Guizo project: products and quotients work on blocks of nine digits, a text has a limit on its digits, and
// a number is written with the width and the sign that the format asks for.

// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use crate::Error;
use std::cmp::Ordering;
use std::fmt;

/// The digits that `parse` takes at most, here and in `Decimal`. A product or
/// a quotient of two numbers of that size takes milliseconds.
pub const MAX_DIGITS: usize = 20_000;

/// Products and quotients work on blocks of nine digits, the most that a u32
/// holds.
const LIMB_DIGITS: usize = 9;
const LIMB: u64 = 1_000_000_000;

/// A signed integer of arbitrary length. Its base-ten digits are stored
/// least significant first, each in 0..=9. Zero has no digits and no sign;
/// every nonzero value ends in a nonzero digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigInt {
    negative: bool,
    digits: Vec<u8>,
}

impl BigInt {
    /// The canonical integer zero.
    pub fn zero() -> Self {
        Self { negative: false, digits: Vec::new() }
    }

    /// The positive integer one.
    pub fn one() -> Self {
        Self { negative: false, digits: vec![1] }
    }

    /// Canonicalize a sign and magnitude, removing high zero digits.
    fn from_digits(negative: bool, mut digits: Vec<u8>) -> Self {
        trim(&mut digits);
        Self { negative: negative && !digits.is_empty(), digits }
    }

    /// Read ASCII decimal digits with an optional leading '+' or '-'.
    /// Leading zeroes are accepted, but not whitespace or a bare sign.
    /// A text of more than `MAX_DIGITS` digits is `Error::TooLong`.
    pub fn parse(text: &str) -> Result<Self, Error> {
        Self::parse_within(text, MAX_DIGITS)
    }

    /// The same with a limit of your own on the digits of the text, leading
    /// zeroes and all. The time of a product or a quotient grows with the
    /// digits of one side times those of the other, so a text of a stranger
    /// needs a limit.
    pub fn parse_within(text: &str, digits_at_most: usize) -> Result<Self, Error> {
        let bytes = text.as_bytes();
        let negative = bytes.first() == Some(&b'-');
        let start = usize::from(negative || bytes.first() == Some(&b'+'));
        if start == bytes.len() {
            return Err(Error::InvalidNumber);
        }
        if bytes.len() - start > digits_at_most {
            return Err(Error::TooLong);
        }
        let mut digits = Vec::new();
        for &byte in bytes[start..].iter().rev() {
            if !byte.is_ascii_digit() {
                return Err(Error::InvalidNumber);
            }
            digits.push(byte - b'0');
        }
        Ok(Self::from_digits(negative, digits))
    }

    /// Convert a machine integer without loss, including its minimum value.
    pub fn from_i64(value: i64) -> Self {
        // Formatting a machine integer also handles i64::MIN without
        // negating that value in its narrower signed type.
        Self::parse(&value.to_string()).unwrap()
    }

    /// Whether this value is zero.
    pub fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    /// Whether this value is strictly less than zero.
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Return the magnitude as a nonnegative integer.
    pub fn abs(&self) -> Self {
        Self { negative: false, digits: self.digits.clone() }
    }

    /// Return the opposite value, keeping zero nonnegative.
    pub fn negated(&self) -> Self {
        Self { negative: !self.negative && !self.is_zero(), digits: self.digits.clone() }
    }

    /// Whether the integer has odd magnitude.
    pub(crate) fn is_odd(&self) -> bool {
        self.digits.first().copied().unwrap_or(0) % 2 != 0
    }

    /// Multiply by a power of ten, exactly, without changing the sign.
    pub(crate) fn shift10(&self, places: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let mut digits = vec![0; places];
        digits.extend_from_slice(&self.digits);
        Self { negative: self.negative, digits }
    }

    /// Render the magnitude as ASCII decimal digits.
    pub(crate) fn magnitude_text(&self) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let mut text = String::new();
        for &digit in self.digits.iter().rev() {
            text.push((b'0' + digit) as char);
        }
        text
    }

    /// Canonical decimal text, with no unnecessary sign or leading zeroes.
    pub fn format(&self) -> String {
        let mut text = String::new();
        if self.negative {
            text.push('-');
        }
        text.push_str(&self.magnitude_text());
        text
    }

    /// The exact sum of two signed integers.
    pub fn add(&self, other: &Self) -> Self {
        if self.negative == other.negative {
            return Self::from_digits(self.negative, add_magnitude(&self.digits, &other.digits));
        }
        match cmp_magnitude(&self.digits, &other.digits) {
            Ordering::Less => Self::from_digits(other.negative, sub_magnitude(&other.digits, &self.digits)),
            Ordering::Equal => Self::zero(),
            Ordering::Greater => Self::from_digits(self.negative, sub_magnitude(&self.digits, &other.digits)),
        }
    }

    /// The exact difference of two signed integers.
    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.negated())
    }

    /// The exact product of two signed integers.
    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let digits = unpack(&mul_limbs(&pack(&self.digits), &pack(&other.digits)));
        Self::from_digits(self.negative != other.negative, digits)
    }

    /// Divide with quotient truncated toward zero. A nonzero remainder
    /// keeps the dividend's sign and has magnitude less than the divisor.
    /// Returns an error for a zero divisor.
    pub fn div_rem(&self, divisor: &Self) -> Result<(Self, Self), Error> {
        if divisor.is_zero() {
            return Err(Error::DivisionByZero);
        }
        if cmp_magnitude(&self.digits, &divisor.digits) == Ordering::Less {
            return Ok((Self::zero(), self.clone()));
        }
        let (quotient, remainder) = div_limbs(&pack(&self.digits), &pack(&divisor.digits));
        Ok((
            Self::from_digits(self.negative != divisor.negative, unpack(&quotient)),
            Self::from_digits(self.negative, unpack(&remainder)),
        ))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => cmp_magnitude(&self.digits, &other.digits),
            (true, true) => cmp_magnitude(&other.digits, &self.digits),
        }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_integral(!self.negative, "", &self.magnitude_text())
    }
}

/// Remove leading zeroes from a little-endian magnitude.
fn trim(digits: &mut Vec<u8>) {
    while digits.last() == Some(&0) {
        digits.pop();
    }
}

/// Compare the unsigned values of two canonical digit vectors.
fn cmp_magnitude(left: &[u8], right: &[u8]) -> Ordering {
    if left.len() != right.len() {
        return left.len().cmp(&right.len());
    }
    for i in (0..left.len()).rev() {
        match left[i].cmp(&right[i]) {
            Ordering::Equal => (),
            order => return order,
        }
    }
    Ordering::Equal
}

/// Add two unsigned digit vectors, including the final carry.
fn add_magnitude(left: &[u8], right: &[u8]) -> Vec<u8> {
    let len = left.len().max(right.len());
    let mut digits = Vec::new();
    let mut carry = 0u8;
    for i in 0..len {
        let sum = left.get(i).copied().unwrap_or(0) + right.get(i).copied().unwrap_or(0) + carry;
        digits.push(sum % 10);
        carry = sum / 10;
    }
    if carry != 0 {
        digits.push(carry);
    }
    digits
}

/// Subtract unsigned magnitudes, borrowing digits as needed.
/// The left magnitude must be at least as large as the right.
fn sub_magnitude(left: &[u8], right: &[u8]) -> Vec<u8> {
    let mut digits = Vec::new();
    let mut borrow = 0i16;
    for (i, &digit) in left.iter().enumerate() {
        let difference = i16::from(digit) - i16::from(right.get(i).copied().unwrap_or(0)) - borrow;
        if difference < 0 {
            digits.push((difference + 10) as u8);
            borrow = 1;
        } else {
            digits.push(difference as u8);
            borrow = 0;
        }
    }
    trim(&mut digits);
    digits
}

/// The digits as blocks of nine, least significant first. The last block of a
/// number that is not zero is not zero.
fn pack(digits: &[u8]) -> Vec<u32> {
    let mut limbs = Vec::with_capacity(digits.len() / LIMB_DIGITS + 1);
    for block in digits.chunks(LIMB_DIGITS) {
        let mut limb = 0u32;
        for &digit in block.iter().rev() {
            limb = limb * 10 + u32::from(digit);
        }
        limbs.push(limb);
    }
    limbs
}

/// The digits of those blocks, with zeroes at the high end.
fn unpack(limbs: &[u32]) -> Vec<u8> {
    let mut digits = Vec::with_capacity(limbs.len() * LIMB_DIGITS);
    for &limb in limbs {
        let mut rest = limb;
        for _ in 0..LIMB_DIGITS {
            digits.push((rest % 10) as u8);
            rest /= 10;
        }
    }
    digits
}

/// The product of two numbers in blocks.
fn mul_limbs(left: &[u32], right: &[u32]) -> Vec<u32> {
    let mut product = vec![0u32; left.len() + right.len()];
    for (i, &one) in left.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &other) in right.iter().enumerate() {
            // At most (10^9 - 1)^2 + 2 (10^9 - 1), which is less than 10^18.
            let sum = u64::from(one) * u64::from(other) + u64::from(product[i + j]) + carry;
            product[i + j] = (sum % LIMB) as u32;
            carry = sum / LIMB;
        }
        product[i + right.len()] = carry as u32;
    }
    product
}

/// The number times `by`, which is less than a block, with one block more.
fn scaled(limbs: &[u32], by: u64) -> Vec<u32> {
    let mut out = Vec::with_capacity(limbs.len() + 1);
    let mut carry = 0u64;
    for &limb in limbs {
        let sum = u64::from(limb) * by + carry;
        out.push((sum % LIMB) as u32);
        carry = sum / LIMB;
    }
    out.push(carry as u32);
    out
}

/// The number divided by `by`, which is less than a block, and what is left.
fn div_small(limbs: &[u32], by: u64) -> (Vec<u32>, u32) {
    let mut quotient = vec![0u32; limbs.len()];
    let mut rest = 0u64;
    for i in (0..limbs.len()).rev() {
        let here = rest * LIMB + u64::from(limbs[i]);
        quotient[i] = (here / by) as u32;
        rest = here % by;
    }
    (quotient, rest as u32)
}

/// Quotient and remainder of two numbers in blocks. The divisor ends in a
/// block that is not zero, and the dividend is no shorter. This is algorithm D
/// of Knuth, The Art of Computer Programming, volume 2, section 4.3.1.
fn div_limbs(dividend: &[u32], divisor: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let n = divisor.len();
    if n == 1 {
        let (quotient, rest) = div_small(dividend, u64::from(divisor[0]));
        return (quotient, vec![rest]);
    }
    // Both are scaled, so that the first block of the divisor is at least half
    // of what a block holds. Then a guess from two blocks is at most two off.
    let scale = LIMB / (u64::from(divisor[n - 1]) + 1);
    let mut rest = scaled(dividend, scale);
    let by = scaled(divisor, scale);
    let (top, next) = (u64::from(by[n - 1]), u64::from(by[n - 2]));
    let places = dividend.len() - n + 1;
    let mut quotient = vec![0u32; places];
    for at in (0..places).rev() {
        let high = u64::from(rest[at + n]) * LIMB + u64::from(rest[at + n - 1]);
        let mut guess = high / top;
        let mut left = high % top;
        while guess >= LIMB || guess * next > left * LIMB + u64::from(rest[at + n - 2]) {
            guess -= 1;
            left += top;
            if left >= LIMB {
                break;
            }
        }
        // Take guess times the divisor away.
        let mut carry = 0u64;
        let mut borrow = 0u64;
        for i in 0..n {
            let product = guess * u64::from(by[i]) + carry;
            carry = product / LIMB;
            let (value, less) = less_by(rest[at + i], product % LIMB + borrow);
            rest[at + i] = value;
            borrow = less;
        }
        let (value, less) = less_by(rest[at + n], carry + borrow);
        rest[at + n] = value;
        if less != 0 {
            // The guess was one too many: give the divisor back once.
            guess -= 1;
            let mut carry = 0u64;
            for i in 0..n {
                let sum = u64::from(rest[at + i]) + u64::from(by[i]) + carry;
                rest[at + i] = (sum % LIMB) as u32;
                carry = sum / LIMB;
            }
            // This carry and the borrow from above cancel out.
            rest[at + n] = ((u64::from(rest[at + n]) + carry) % LIMB) as u32;
        }
        quotient[at] = guess as u32;
    }
    rest.truncate(n);
    (quotient, div_small(&rest, scale).0)
}

/// A block less a number of at most one block, and 1 if it had to borrow.
fn less_by(limb: u32, amount: u64) -> (u32, u64) {
    let limb = u64::from(limb);
    if limb >= amount { ((limb - amount) as u32, 0) } else { ((limb + LIMB - amount) as u32, 1) }
}
