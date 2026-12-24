local M = {}

local default_config = {
	cmd = { "jacinto-ls", "--stdio" },
	filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
	root_markers = { ".git" },
	settings = {
		jacinto = {
			diagnosticDelayMs = 400,
		},
	},
}

local function has(version)
	return vim.fn.has("nvim-" .. version) == 1
end

local function get_clients(opts)
	if vim.lsp.get_clients then
		return vim.lsp.get_clients(opts)
	end
	return vim.lsp.get_active_clients(opts)
end

local function goto_diagnostic(count)
	if vim.diagnostic.jump then
		vim.diagnostic.jump({ count = count })
	elseif count > 0 then
		vim.diagnostic.goto_next()
	else
		vim.diagnostic.goto_prev()
	end
end

local function jacinto_client(bufnr)
	return get_clients({ name = "jacinto", bufnr = bufnr or 0 })[1]
end

local function diagnostic_at_cursor()
	local line = vim.fn.line(".") - 1
	local diagnostics = vim.diagnostic.get(0, { lnum = line })

	for _, diagnostic in ipairs(diagnostics) do
		if diagnostic.data then
			return diagnostic
		end
	end

	return diagnostics[1]
end

--- Start (or reconfigure) the Jacinto language client.
---
---@param opts table|nil Optional overrides merged into the defaults.
function M.setup(opts)
	M.config = vim.tbl_deep_extend("force", default_config, opts or {})

	M._register_filetypes()

	if has("0.11") then
		vim.lsp.config("jacinto", M.config)
		vim.lsp.enable("jacinto")
	else
		-- Neovim 0.10 fallback: start per matching buffer.
		vim.api.nvim_create_autocmd("FileType", {
			pattern = M.config.filetypes,
			callback = function()
				if not jacinto_client(0) then
					local config = vim.tbl_extend("force", {}, M.config, { name = "jacinto" })
					vim.lsp.start(config)
				end
			end,
		})
	end

	M._create_commands()
end

function M._register_filetypes()
	if not vim.filetype or not vim.filetype.add then
		return
	end

	-- Do not override a detection rule the user or another plugin already set.
	if vim.filetype.match({ filename = "index.mdx" }) then
		return
	end

	vim.filetype.add({
		extension = { mdx = "markdown.mdx" },
	})
end

function M._create_commands()
	vim.api.nvim_create_user_command("JacintoFix", function()
		vim.lsp.buf.code_action({ context = { only = { "quickfix" } } })
	end, { desc = "Apply a Jacinto suggestion" })

	vim.api.nvim_create_user_command("JacintoNext", function()
		goto_diagnostic(1)
	end, { desc = "Go to the next Jacinto diagnostic" })

	vim.api.nvim_create_user_command("JacintoPrev", function()
		goto_diagnostic(-1)
	end, { desc = "Go to the previous Jacinto diagnostic" })

	vim.api.nvim_create_user_command("JacintoAddWord", function()
		local client = jacinto_client(0)
		if not client then
			vim.notify("Jacinto is not attached to this buffer", vim.log.levels.WARN)
			return
		end

		local word = vim.fn.expand("<cword>")
		if word == "" then
			vim.notify("No word under the cursor", vim.log.levels.WARN)
			return
		end

		client:request("workspace/executeCommand", {
			command = "JacintoAddToUserDict",
			arguments = { word, vim.uri_from_bufnr(0) },
		}, nil, 0)
		vim.notify("Added " .. word .. " to the Jacinto dictionary", vim.log.levels.INFO)
	end, { desc = "Add the word under the cursor to the Jacinto user dictionary" })

	vim.api.nvim_create_user_command("JacintoIgnoreLint", function()
		local client = jacinto_client(0)
		if not client then
			vim.notify("Jacinto is not attached to this buffer", vim.log.levels.WARN)
			return
		end

		local diagnostic = diagnostic_at_cursor()
		if not diagnostic or not diagnostic.data then
			vim.notify("No Jacinto diagnostic under the cursor", vim.log.levels.WARN)
			return
		end

		client:request("workspace/executeCommand", {
			command = "JacintoIgnoreLint",
			arguments = { vim.uri_from_bufnr(0), diagnostic.data },
		}, function(err)
			if err then
				vim.notify("Unable to ignore lint: " .. tostring(err), vim.log.levels.ERROR)
			end
		end, 0)
	end, { desc = "Ignore the Jacinto diagnostic under the cursor" })

	vim.api.nvim_create_user_command("JacintoDiagnostics", function()
		vim.diagnostic.setqflist()
	end, { desc = "Put Jacinto diagnostics in the quickfix list" })

	vim.api.nvim_create_user_command("JacintoInfo", function()
		local clients = get_clients({ name = "jacinto" })
		if #clients == 0 then
			vim.notify("Jacinto is not attached", vim.log.levels.WARN)
			return
		end
		local client = clients[1]
		vim.notify(
			string.format(
				"Jacinto %s (pid %s), %d buffer(s)",
				client.server_info and client.server_info.version or "unknown",
				tostring(client.rpc and client.rpc.pid or "?"),
				#client.attached_buffers
			),
			vim.log.levels.INFO
		)
	end, { desc = "Show Jacinto client information" })
end

return M
