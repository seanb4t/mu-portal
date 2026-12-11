-- Evennia: `page`, the names with commas, ` = ` and the text. A pose in a page is `:` before the
-- text, so the mark `;` becomes `:`.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page == nil then
		return nil
	end
	local mark = page.mark and ":" or ""
	return "page " .. mux.join(page.names, ",", false) .. " = " .. mark .. page.text
end)
