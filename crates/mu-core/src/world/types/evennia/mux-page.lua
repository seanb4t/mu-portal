-- Evennia: `page`, the names with commas, ` = ` and the text. It has no pose with no space in
-- a page.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page == nil then
		return nil
	end
	if page.mark == ";" then
		return mu.refuse("Evennia has no pose with no space in a page.")
	end
	return "page " .. mux.join(page.names, ",", false) .. " = " .. (page.mark or "") .. page.text
end)
