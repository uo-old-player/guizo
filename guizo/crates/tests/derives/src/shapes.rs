// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "io", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "io", serde(tag = "kind", rename_all = "lowercase"))]
pub enum Shape { Circle { radius: f64 }, Nothing }

#[derive(Debug, Error)]
pub enum Problem {
    #[error("bad text: {0}")]
    Json(#[from] serde_json::Error),
    #[error("x = {x} is negative")]
    Negative { x: i32 },
}
