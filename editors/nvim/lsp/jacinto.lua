---@brief
---
--- Jacinto language server configuration for Neovim 0.11+.
--- Neovim discovers this file automatically when the plugin is on 'runtimepath'.
return {
	cmd = { "jacinto-ls", "--stdio" },
	filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
	root_markers = { ".git" },
	settings = {
		jacinto = {
			-- Writing-friendly debounce; the server coalesces changes.
			diagnosticDelayMs = 400,
		},
	},
}
