" Copyright 2026 Caio Figueirôa
" SPDX-License-Identifier: Apache-2.0
" After Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
" the idea of files for this editor. No code of it is here.

" The rules for Rust, which the editor has. They do not know `requires` and `ensures`.
runtime! syntax/rust.vim
let b:current_syntax = 'rattle'
