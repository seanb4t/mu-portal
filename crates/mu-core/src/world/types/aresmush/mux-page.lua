-- AresMUSH: a page names its receivers with spaces.
local mux = require("@mu/mux")

mu.on_input(function(line)
	local page = mux.page(line)
	if page then
		return page.command .. " " .. mux.join(page.names, " ", false) .. "=" .. (page.mark or "") .. page.text
	end
end)
