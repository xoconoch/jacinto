local source = debug.getinfo(1, "S").source:sub(2)
local root = vim.fn.fnamemodify(source, ":h:h")

local function clients()
	if vim.lsp.get_clients then
		return vim.lsp.get_clients({ name = "jacinto" })
	end
	return vim.lsp.get_active_clients({ name = "jacinto" })
end

local function wait_for(predicate, message)
	if not vim.wait(20000, predicate, 200) then
		print("jacinto smoke failed: " .. message)
		vim.cmd("cquit 1")
	end
end

vim.cmd("edit " .. vim.fn.fnameescape(root .. "/tests/fixtures/sample.md"))

wait_for(function()
	return #clients() > 0 and #vim.diagnostic.get(0) >= 42
end, "expected at least 42 diagnostics, got " .. #vim.diagnostic.get(0))

print("jacinto smoke ok: " .. #vim.diagnostic.get(0) .. " diagnostic(s)")

vim.cmd("edit " .. vim.fn.fnameescape(root .. "/tests/fixtures/sample.mdx"))

wait_for(function()
	return #clients() > 0 and #vim.diagnostic.get(0) > 0
end, "expected MDX diagnostics, got " .. #vim.diagnostic.get(0))

if vim.bo.filetype ~= "markdown.mdx" then
	print("jacinto smoke failed: expected filetype markdown.mdx, got " .. vim.bo.filetype)
	vim.cmd("cquit 1")
end

for _, diagnostic in ipairs(vim.diagnostic.get(0)) do
	if diagnostic.lnum <= 2 then
		print("jacinto smoke failed: MDX import/export was linted on line " .. diagnostic.lnum)
		vim.cmd("cquit 1")
	end
end

print("jacinto mdx smoke ok: " .. #vim.diagnostic.get(0) .. " diagnostic(s)")
vim.cmd("qa!")
