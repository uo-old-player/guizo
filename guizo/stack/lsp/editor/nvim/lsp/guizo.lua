-- Copyright 2026 Caio Figueirôa
-- SPDX-License-Identifier: Apache-2.0

local own = vim.fn.expand("~/.guizo/bin/guizo")
return {
  cmd = { vim.fn.executable("guizo") == 1 and "guizo" or own, "lsp" },
  filetypes = { "rattle" },
  root_markers = { "src" },
}
