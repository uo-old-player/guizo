-- Copyright 2026 Caio Figueirôa
-- SPDX-License-Identifier: Apache-2.0

-- The parser for Rust reads a file of Rattle too, if you have it. Without it the rules in syntax/ color the file.
vim.treesitter.language.register("rust", "rattle")
vim.api.nvim_create_autocmd("FileType", {
  pattern = "rattle",
  callback = function(event) pcall(vim.treesitter.start, event.buf) end,
})
-- It takes lsp/guizo.lua of this folder. Neovim has this function since 0.11.
if vim.lsp.enable then vim.lsp.enable("guizo") end
