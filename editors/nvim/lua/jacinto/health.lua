local M = {}

local function get_clients(opts)
	if vim.lsp.get_clients then
		return vim.lsp.get_clients(opts)
	end
	return vim.lsp.get_active_clients(opts)
end

function M.check()
	vim.health.start("jacinto")

	local binary = "jacinto-ls"
	if vim.fn.executable(binary) == 1 then
		vim.health.ok(binary .. " found")
	else
		vim.health.error(binary .. " not found on PATH", {
			"Build it with `cargo build --bin jacinto-ls`.",
			"Or install it from a Jacinto release.",
		})
	end

	local clients = get_clients({ name = "jacinto" })
	if #clients > 0 then
		vim.health.ok(string.format("client attached to %d buffer(s)", #clients[1].attached_buffers))
	else
		vim.health.warn("no Jacinto client attached to the current session")
	end
end

return M
