local source = debug.getinfo(1, "S").source:sub(2)
local root = vim.fn.fnamemodify(source, ":h:h")

vim.opt.runtimepath:prepend(root)
vim.cmd("filetype on")

local cmd = { "jacinto-ls", "--stdio" }
if vim.env.JACINTO_LS and vim.env.JACINTO_LS ~= "" then
	cmd = { vim.env.JACINTO_LS, "--stdio" }
end

require("jacinto").setup({ cmd = cmd })
