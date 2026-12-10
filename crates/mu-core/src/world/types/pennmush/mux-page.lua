-- PennMUSH: a page names its receivers with spaces, and a name with a space in double quotes.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page then
		return page.command .. " " .. mux.join(page.names, " ", true) .. "=" .. (page.mark or "") .. page.text
	end
end)
