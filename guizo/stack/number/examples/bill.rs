// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the library that comes from openrattleorg/rattle, stack/number, commit
// 4f36dbef49b2921158e45ac58736b33c6f5cbd3e.

//! Adds the prices that it is given, takes ten percent off, and splits the rest in three.

use number::{Decimal, Error, Rounding};

fn bill(prices: &[String]) -> Result<(), Error> {
    let mut total = Decimal::parse("0.00")?;
    for price in prices {
        total = total.add(&Decimal::parse(price)?);
    }
    let paid = total.mul(&Decimal::parse("0.9")?)?.round(2, Rounding::MidpointNearestEven)?;
    let each = paid.div(&Decimal::parse("3")?, 2, Rounding::ToZero)?;
    let left = paid.sub(&each.mul(&Decimal::parse("3")?)?);
    println!("total {total:>10}\npaid  {paid:>10}\neach  {each:>10}\nleft  {left:>10}");
    Ok(())
}

fn main() {
    let prices: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = bill(&prices) {
        eprintln!("bill: {error}");
        std::process::exit(1);
    }
}
