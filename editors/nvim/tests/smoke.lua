local source = debug.getinfo(1, "S").source:sub(2)
local root = vim.fn.fnamemodify(source, ":h:h")

vim.cmd("edit " .. vim.fn.fnameescape(root .. "/tests/fixtures/sample.md"))

local function clients()
	if vim.lsp.get_clients then
		return vim.lsp.get_clients({ name = "jacinto" })
	end
	return vim.lsp.get_active_clients({ name = "jacinto" })
end

local ok = vim.wait(20000, function()
	return #clients() > 0 and #vim.diagnostic.get(0) > 0
end, 200)

if not ok then
	print("jacinto smoke failed: no diagnostics")
	vim.cmd("cquit 1")
end

print("jacinto smoke ok: " .. #vim.diagnostic.get(0) .. " diagnostic(s)")
vim.cmd("qa!")
